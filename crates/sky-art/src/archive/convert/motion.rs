use super::{BTreeMap, Error, Result, Source, image, require, xml::Sheet};

const SUFFIXES: [&str; 3] = ["-Anim.png", "-Offsets.png", "-Shadow.png"];
const MAX_PNG: usize = 5 << 20;

pub(super) fn present(files: &BTreeMap<String, String>, name: &str) -> Result<bool> {
    let mut count = 0;
    for suffix in SUFFIXES {
        let filename = format!("{name}{suffix}");
        if let Some(found) = files.get(&filename.to_ascii_lowercase()) {
            require(*found == filename)?;
            count += 1;
        }
    }
    require(count == 0 || count == SUFFIXES.len())?;
    Ok(count != 0)
}

pub(super) fn encode(
    src: &mut impl Source,
    dir: &str,
    name: &str,
    sheet: &Sheet,
    out: &mut Vec<u8>,
) -> Result<()> {
    let frames = sheet.ends.len();
    let stride = sheet.width * frames;
    require(frames <= 64 && stride <= 4096)?;
    let mut read = |suffix: &str| {
        src.check()?;
        src.read(&format!("{dir}/{name}{suffix}"), MAX_PNG)
    };
    let png = read(SUFFIXES[0])?;
    let height = image::height(&png)?;
    require(height == sheet.height || height == sheet.height * 8)?;
    let directions = height / sheet.height;
    let planes = [
        image::decode(png, stride, height)?,
        image::decode(read(SUFFIXES[1])?, stride, height)?,
        image::decode(read(SUFFIXES[2])?, stride, height)?,
    ];
    out[6] = directions as u8;
    out[7] = frames as u8;
    for end in &sheet.ends {
        out.extend_from_slice(&end.to_le_bytes());
    }
    for direction in 0..directions {
        src.check()?;
        for i in 0..frames {
            let start = direction * sheet.height * stride + i * sheet.width;
            pose(sheet, start, stride, &planes, out)?;
        }
    }
    Ok(())
}

fn pose(
    sheet: &Sheet,
    start: usize,
    stride: usize,
    [colors, offsets, shadows]: &[Vec<[u8; 4]>; 3],
    out: &mut Vec<u8>,
) -> Result<()> {
    let (mut left, mut top) = (sheet.width, sheet.height);
    let (mut right, mut bottom) = (0, 0);
    let mut anchor = None;
    let mut markers = 0;
    for y in 0..sheet.height {
        for x in 0..sheet.width {
            let i = start + stride * y + x;
            if colors[i][3] != 0 {
                left = left.min(x);
                top = top.min(y);
                right = right.max(x + 1);
                bottom = bottom.max(y + 1);
            }
            if let [b, g, r, 255] = offsets[i] {
                // Overlapping hands and center combine additively. Opaque
                // black is a separate head marker, not a missing pixel.
                require([b, g, r].into_iter().all(|v| matches!(v, 0 | 255)))?;
                let bits = (b & 1) | (g & 2) | (r & 4);
                let bits = if bits == 0 { 8 } else { bits };
                require(markers & bits == 0)?;
                markers |= bits;
            }
            if shadows[i] == [255; 4] {
                require(anchor.replace((x, y)).is_none())?;
            }
        }
    }
    require(markers & 2 != 0 && right > left)?;
    let (x, y) = anchor.ok_or(Error::Invalid)?;
    // Extra transparent margins in a source cell are harmless. Its ink and
    // white anchor must fit together inside the player's 128-pixel profile.
    // This also bounds both signed differences to the range -127..=127.
    require(right.max(x + 1) - left.min(x) <= 128 && bottom.max(y + 1) - top.min(y) <= 128)?;
    out.extend_from_slice(&[
        (right - left) as u8,
        (bottom - top) as u8,
        (x as i16 - left as i16) as u8,
        (y as i16 - top as i16) as u8,
    ]);
    for row in top..bottom {
        let at = start + row * stride;
        out.extend_from_slice(colors[at + left..at + right].as_flattened());
    }
    Ok(())
}
