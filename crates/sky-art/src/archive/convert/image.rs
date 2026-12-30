//! Static PNG decoding for the two local artwork formats. Keep raw palette
//! indices and grayscale samples until their bounds and transparency are known.
use super::{Error, Result, require};
use flate2::{Decompress, FlushDecompress, Status};
use png::ColorType;
use std::io::Cursor;

fn word(data: &[u8], at: usize) -> Result<u32> {
    let b = data
        .get(at..)
        .and_then(|b| b.first_chunk())
        .ok_or(Error::Invalid)?;
    Ok(u32::from_be_bytes(*b))
}

pub(super) fn height(data: &[u8]) -> Result<usize> {
    Ok(word(data, 20)? as usize)
}

// A decoder can stop when all requested pixels are present. Check the exact
// zlib stream length separately, including Adam7 scanline filter bytes.
fn scanlines(data: &[u8], w: usize, h: usize, bits: usize, interlaced: bool) -> Result<()> {
    let size = |width: usize, height: usize| {
        if width == 0 {
            0
        } else {
            height * (1 + (width * bits).div_ceil(8))
        }
    };
    let expected = if interlaced {
        [
            (0, 0, 8, 8),
            (4, 0, 8, 8),
            (0, 4, 4, 8),
            (2, 0, 4, 4),
            (0, 2, 2, 4),
            (1, 0, 2, 2),
            (0, 1, 1, 2),
        ]
        .into_iter()
        .map(|(x, y, dx, dy)| {
            size(
                w.saturating_sub(x).div_ceil(dx),
                h.saturating_sub(y).div_ceil(dy),
            )
        })
        .sum()
    } else {
        size(w, h)
    };
    let mut zlib = Decompress::new(true);
    let status = zlib
        .decompress(data, &mut vec![0; expected + 1], FlushDecompress::Finish)
        .map_err(|_| Error::Invalid)?;
    require(
        status == Status::StreamEnd
            && zlib.total_out() == expected as u64
            && zlib.total_in() == data.len() as u64,
    )
}

// Check every chunk's CRC, but pass only pixels and transparency to the
// decoder. In particular, never inflate embedded profiles or text chunks.
fn validate(bytes: &mut Vec<u8>, w: usize, h: usize) -> Result<()> {
    require(
        (1..=4096).contains(&w)
            && (1..=4096).contains(&h)
            && w * h <= 1_048_576
            && bytes.len() <= 5 << 20
            && bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
    )?;
    let mut at = 8;
    let mut kept = at;
    let mut compressed = Vec::new();
    let (mut depth, mut color, mut bits, mut interlaced) = (0, 0, 0, false);
    let mut palette = 0;
    let (mut transparency, mut started, mut ended) = (false, false, false);
    for n in 0..256 {
        require(bytes.len() - at >= 12)?;
        let size = word(bytes, at)? as usize;
        require(size <= bytes.len() - at - 12)?;
        let end = at + 8 + size;
        let tag = &bytes[at + 4..at + 8];
        let data = &bytes[at + 8..end];
        require(
            tag.iter().all(u8::is_ascii_alphabetic)
                && tag[2].is_ascii_uppercase()
                && crc32fast::hash(&bytes[at + 4..end]) == word(bytes, end)?
                && (n != 0 || tag == b"IHDR"),
        )?;
        ended |= started && tag != b"IDAT";
        match tag {
            b"IHDR" => {
                require(
                    n == 0
                        && size == 13
                        && word(data, 0)? as usize == w
                        && word(data, 4)? as usize == h
                        && data[10..12] == [0, 0]
                        && data[12] <= 1,
                )?;
                depth = data[8] as usize;
                color = data[9];
                let channels = match color {
                    0 | 3 => 1,
                    2 => 3,
                    4 => 2,
                    6 => 4,
                    _ => return Err(Error::Invalid),
                };
                require(depth == 8 || channels == 1 && matches!(depth, 1 | 2 | 4))?;
                bits = channels * depth;
                interlaced = data[12] == 1;
            }
            b"PLTE" => {
                require(
                    !started
                        && !transparency
                        && palette == 0
                        && (3..=768).contains(&size)
                        && size.is_multiple_of(3)
                        && !matches!(color, 0 | 4)
                        && (color != 3 || size / 3 <= 1 << depth),
                )?;
                palette = size / 3;
            }
            b"tRNS" => {
                require(
                    !started
                        && !transparency
                        && match color {
                            0 => size == 2 && u16::from_be_bytes([data[0], data[1]]) < 1 << depth,
                            2 => size == 6 && (data[0] | data[2] | data[4]) == 0,
                            3 => size > 0 && size <= palette,
                            _ => false,
                        },
                )?;
                transparency = true;
            }
            b"IDAT" => {
                require(!ended && (color != 3 || palette > 0))?;
                started = true;
                compressed.extend_from_slice(data);
            }
            b"IEND" => {
                require(started && size == 0 && end + 4 == bytes.len())?;
                bytes.copy_within(at..end + 4, kept);
                bytes.truncate(kept + 12);
                return scanlines(&compressed, w, h, bits, interlaced);
            }
            b"acTL" | b"fcTL" | b"fdAT" => return Err(Error::Invalid),
            _ => {
                require(tag[0].is_ascii_lowercase())?;
                at = end + 4;
                continue;
            }
        }
        bytes.copy_within(at..end + 4, kept);
        kept += size + 12;
        at = end + 4;
    }
    Err(Error::Invalid)
}

pub(super) fn decode(mut bytes: Vec<u8>, w: usize, h: usize) -> Result<Vec<[u8; 4]>> {
    validate(&mut bytes, w, h)?;
    let decoder =
        png::Decoder::new_with_limits(Cursor::new(&bytes), png::Limits { bytes: 8 << 20 });
    let mut reader = decoder.read_info().map_err(|_| Error::Invalid)?;
    let len = reader.output_buffer_size().ok_or(Error::Invalid)?;
    require(len <= w * h * 4)?;
    let mut samples = vec![0; len];
    let info = reader
        .next_frame(&mut samples)
        .map_err(|_| Error::Invalid)?;
    reader.finish().map_err(|_| Error::Invalid)?;
    require(info.width as usize == w && info.height as usize == h && info.buffer_size() == len)?;
    let palette = reader.info().palette.as_deref().unwrap_or_default();
    let alpha = reader.info().trns.as_deref().unwrap_or_default();
    let depth = info.bit_depth as usize;
    let mask = 255u8 >> (8 - depth);
    let mut pixels = Vec::with_capacity(w * h);
    for row in samples.chunks_exact(info.line_size) {
        for x in 0..w {
            let sample = || (row[x * depth / 8] >> (8 - depth - x * depth % 8)) & mask;
            let [r, g, b, a] = match info.color_type {
                ColorType::Grayscale => {
                    let value = sample();
                    let v = value * (255 / mask);
                    [v, v, v, if alpha == [value] { 0 } else { 255 }]
                }
                ColorType::Indexed => {
                    let i = usize::from(sample());
                    let &[r, g, b] = palette.as_chunks::<3>().0.get(i).ok_or(Error::Invalid)?;
                    [r, g, b, alpha.get(i).copied().unwrap_or(255)]
                }
                ColorType::GrayscaleAlpha => {
                    let [v, a] = row.as_chunks::<2>().0[x];
                    [v, v, v, a]
                }
                ColorType::Rgb => {
                    let rgb @ [r, g, b] = row.as_chunks::<3>().0[x];
                    [r, g, b, if alpha == rgb { 0 } else { 255 }]
                }
                ColorType::Rgba => row.as_chunks::<4>().0[x],
            };
            pixels.push(match a {
                0 => [0; 4],
                255 => [b, g, r, 255],
                _ => return Err(Error::Invalid),
            });
        }
    }
    Ok(pixels)
}
