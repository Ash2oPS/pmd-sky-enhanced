use super::image::decode;
use flate2::{Compression, write::ZlibEncoder};
use std::io::Write;

pub(super) fn rgba(w: usize, h: usize, pixel: impl Fn(usize, usize) -> [u8; 4]) -> Vec<u8> {
    let mut image = Vec::new();
    let mut encoder = png::Encoder::new(&mut image, w as u32, h as u32);
    encoder.set_color(png::ColorType::Rgba);
    let mut samples = Vec::new();
    for y in 0..h {
        for x in 0..w {
            samples.extend_from_slice(&pixel(x, y));
        }
    }
    encoder
        .write_header()
        .unwrap()
        .write_image_data(&samples)
        .unwrap();
    image
}

fn chunk(tag: &[u8; 4], bytes: &[u8]) -> Vec<u8> {
    let mut out = (bytes.len() as u32).to_be_bytes().to_vec();
    out.extend_from_slice(tag);
    out.extend_from_slice(bytes);
    out.extend_from_slice(&crc32fast::hash(&out[4..]).to_be_bytes());
    out
}

fn compressed(scanlines: &[u8]) -> Vec<u8> {
    let mut zip = ZlibEncoder::new(Vec::new(), Compression::fast());
    zip.write_all(scanlines).unwrap();
    zip.finish().unwrap()
}

fn fixture(depth: u8, color: u8, optional: &[u8], data: &[u8]) -> Vec<u8> {
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    png.extend(chunk(
        b"IHDR",
        &[0, 0, 0, 2, 0, 0, 0, 1, depth, color, 0, 0, 0],
    ));
    png.extend_from_slice(optional);
    png.extend(chunk(b"IDAT", &data[..data.len() / 2]));
    png.extend(chunk(b"IDAT", &data[data.len() / 2..]));
    png.extend(chunk(b"IEND", &[]));
    png
}

#[test]
fn subbyte_indices_grayscale_and_transparency_preserve_raw_samples() {
    let palette = chunk(b"PLTE", &[22, 23, 24, 11, 12, 13]);
    let mut indexed = palette.clone();
    indexed.extend(chunk(b"tRNS", &[0]));
    let data = compressed(&[0, 0x80]);
    let colors = decode(fixture(1, 3, &indexed, &data), 2, 1).unwrap();
    assert_eq!(colors, [[13, 12, 11, 255], [0; 4]]);
    for (depth, bytes, gray) in [
        (1, vec![0x80], 255),
        (2, vec![0x80], 170),
        (4, vec![0x90], 153),
        (8, vec![11, 0], 11),
    ] {
        let data = compressed(&[&[0][..], &bytes].concat());
        let pixels = decode(fixture(depth, 0, &chunk(b"tRNS", &[0, 0]), &data), 2, 1).unwrap();
        assert_eq!(pixels, [[gray, gray, gray, 255], [0; 4]]);
    }
    let data = compressed(&[0, 11, 12, 13, 0, 0, 0]);
    let png = fixture(8, 2, &chunk(b"tRNS", &[0; 6]), &data);
    assert_eq!(decode(png, 2, 1).unwrap(), [[13, 12, 11, 255], [0; 4]]);
    let png = fixture(8, 4, &[], &compressed(&[0, 11, 255, 12, 0]));
    assert_eq!(decode(png, 2, 1).unwrap(), [[11, 11, 11, 255], [0; 4]]);
    // Sample 2 exceeds this two-entry palette, even at depth 8.
    let bad = fixture(8, 3, &palette, &compressed(&[0, 2, 0]));
    assert!(decode(bad, 2, 1).is_err());
}

#[test]
fn rejects_malformed_streams_and_excess_inflated_data() {
    let valid = compressed(&[0, 0, 255]);
    let mut extra = valid.clone();
    extra.push(0);
    for data in [
        compressed(&[0, 0]),
        compressed(&[5, 0, 0]),
        compressed(&vec![0; 1024 * 1024]),
        valid[..valid.len() - 1].to_vec(),
        extra,
    ] {
        assert!(decode(fixture(8, 0, &[], &data), 2, 1).is_err());
    }
    let png = fixture(8, 0, &[], &valid);
    for n in 0..png.len() {
        assert!(decode(png[..n].to_vec(), 2, 1).is_err());
    }
    for i in 0..png.len() {
        let mut bad = png.clone();
        bad[i] ^= 0x01;
        assert!(decode(bad, 2, 1).is_err());
    }
    for tag in [b"acTL", b"fcTL", b"fdAT", b"BADX", b"tRNS", b"PLTE"] {
        assert!(decode(fixture(8, 0, &chunk(tag, &[]), &valid), 2, 1).is_err());
    }
    let metadata = chunk(b"iCCP", &[1, 2, 3]);
    assert!(decode(fixture(8, 0, &metadata, &valid), 2, 1).is_ok());
    assert!(decode(fixture(8, 0, &metadata.repeat(256), &valid), 2, 1).is_err());
    assert!(decode(fixture(16, 0, &[], &valid), 2, 1).is_err());
    assert!(decode(fixture(8, 3, &[], &valid), 2, 1).is_err());
    assert!(decode(rgba(2, 1, |_, _| [0, 0, 0, 127]), 2, 1).is_err());
    assert!(decode(png.clone(), 4096, 1024).is_err());
    assert!(decode([png, vec![0]].concat(), 2, 1).is_err());
}
