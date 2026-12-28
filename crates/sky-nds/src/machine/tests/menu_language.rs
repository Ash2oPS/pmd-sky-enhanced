use super::menu_video::{capture, replay};
use super::*;
use crate::{
    boot::{RAM, half, word},
    hardware::Effect,
};
use sky_inspect::Resources;
use std::path::Path;

const CHECKS: [usize; 3] = [1180, 1268, 1302];
const MESSAGE: [usize; 3] = [439, 435, 475];
const HELP: usize = 16330;

// One offset per string plus the exclusive end. The first pointer also
// bounds the index. Do not follow a pointer until the table is complete.
fn table(bytes: &[u8]) -> Option<usize> {
    let end = u32::from_le_bytes(*bytes.first_chunk()?) as usize;
    if !(8..=4 * 20_000).contains(&end) || !end.is_multiple_of(4) {
        return None;
    }
    let mut at = end;
    for chunk in bytes.get(4..end)?.as_chunks::<4>().0 {
        let next = u32::from_le_bytes(*chunk) as usize;
        let (zero, rest) = bytes.get(at..next)?.split_last()?;
        if *zero != 0 || rest.contains(&0) {
            return None;
        }
        at = next;
    }
    (at == bytes.len()).then_some(end / 4 - 1)
}

fn resource<'a>(files: &Resources<'a>, name: &[u8], limit: usize) -> &'a [u8] {
    let id = files.id(name).unwrap();
    let len = files.len_of(id).unwrap();
    assert!(len <= limit);
    files.read(id, 0, len).unwrap()
}

fn message(data: &[u8], id: usize) -> &[u8] {
    let a = word(data, id * 4) as usize;
    let b = word(data, id * 4 + 4) as usize;
    assert!(b - a <= 512);
    &data[a..b]
}

// Materialize the source font independently of world::letters and the
// runtime tile renderer. Return the advance and the exact foreground mask.
pub(super) fn line(
    font: &[u8],
    s: &[u8],
    ink: &mut [bool],
    mut x: usize,
    y: usize,
) -> Option<usize> {
    for &byte in s {
        if byte < 32 || byte == b'[' {
            return None;
        }
        let offset = 4 + 28 * usize::from(byte - 32);
        let glyph = font.get(offset..offset + 28)?;
        let advance = usize::from(glyph[2]);
        if half(glyph, 0) != u16::from(byte)
            || !(2..=12).contains(&advance)
            || glyph[3] != 2
            || x + advance > 256
            || y + 12 > 192
        {
            return None;
        }
        for row in 0..12 {
            let bits = half(glyph, 4 + 2 * row);
            if bits >> advance != 0 {
                return None;
            }
            for col in 0..advance {
                if bits & 1 << col != 0 {
                    ink[(y + row) * 256 + x + col] = true;
                }
            }
        }
        x += advance;
    }
    Some(x)
}

fn compare(
    ink: &[bool],
    screen: &[u32],
    xs: std::ops::Range<usize>,
    ys: std::ops::Range<usize>,
) -> usize {
    let mut count = 0;
    for y in ys {
        for x in xs.clone() {
            let i = y * 256 + x;
            assert_eq!(ink[i], screen[i] == u32::MAX, "foreground at {x},{y}");
            count += usize::from(ink[i]);
        }
    }
    count
}

fn label(row: &[u8], button: u8) -> Option<&[u8]> {
    let controls = format!("[CLUM_SET:123][CLUM_SET:130][M:B{button}]");
    row.strip_suffix(controls.as_bytes())
}

fn help(font: &[u8], text: &[u8], top: &[u32]) {
    let mut ink = vec![false; 256 * 192];
    let mut rows = text.split(|&v| v == 10);
    let title = rows.next().unwrap().strip_prefix(b"[CN]").unwrap();
    let width = line(font, title, &mut ink, 0, 0).unwrap();
    ink.fill(false);
    line(font, title, &mut ink, 128 - width / 2, 18).unwrap();
    assert!(rows.next().unwrap().is_empty());
    assert!(compare(&ink, top, 18..238, 18..44) > 0);
    for (n, button) in [20, 21, 2, 3, 4, 5, 1, 0].into_iter().enumerate() {
        let y = 44 + 13 * n;
        let plain = label(rows.next().unwrap(), button).unwrap();
        line(font, plain, &mut ink, 20, y).unwrap();
        assert!(compare(&ink, top, 18..145, y..y + 13) > 0);
        // First six icons are compact, the final two use a wide label.
        let occupied = (y..y + 12)
            .flat_map(|j| (145..168).map(move |i| top[j * 256 + i]))
            .filter(|&v| v != 0xff212121)
            .count();
        assert_eq!(
            occupied,
            match n {
                0 | 1 => 54,
                2..=5 => 88,
                _ => 206,
            }
        );
    }
    assert!(rows.next().is_none());
}

fn residency(ram: &[u8], s: &[u8], read: &[Option<u8>]) -> (usize, usize) {
    let at = ram.windows(s.len()).position(|v| v == s).unwrap();
    let addr = (MAIN + at as u32).to_le_bytes();
    let pointers = ram
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|v| **v == addr)
        .count();
    let consumed = read[at..at + s.len() - 1]
        .iter()
        .zip(s)
        .filter(|(actual, expected)| **actual == Some(**expected))
        .count();
    (pointers, consumed)
}

#[test]
fn busproof_eu_offsets_and_font_reject_corruption() {
    let valid = [12, 0, 0, 0, 14, 0, 0, 0, 16, 0, 0, 0, b'A', 0, 0xe9, 0];
    assert_eq!(table(&valid), Some(2));
    for n in 0..valid.len() {
        assert_eq!(table(&valid[..n]), None);
    }
    for (at, bad) in [(0, 13), (4, 12), (4, 17), (8, 15), (13, 1), (15, 1)] {
        let mut corrupt = valid;
        corrupt[at] = bad;
        assert_eq!(table(&corrupt), None);
    }
    assert!(label(b"x[CLUM_SET:123][CLUM_SET:130][M:B3]", 2).is_none());
    let mut ink = vec![false; 256 * 192];
    let mut font = vec![0; 4 + 224 * 28];
    let start = 4 + (0xe9 - 32) * 28;
    font[start..start + 5].copy_from_slice(&[0xe9, 0, 3, 2, 4]);
    assert_eq!(line(&font, &[0xe9], &mut ink, 10, 8), Some(13));
    assert!(ink[8 * 256 + 12]);
    font[start + 4] = 8;
    assert_eq!(line(&font, &[0xe9], &mut ink, 10, 8), None);
    assert_eq!(line(&font, b"[unknown]", &mut ink, 10, 8), None);
}

#[test]
#[ignore = "explicit EU image, inputs and reference frames"]
fn private_language() {
    let path = std::env::var_os("SKY_MENU_IMAGE").unwrap();
    let sha = std::env::var("SKY_MENU_SHA").unwrap();
    let root = std::env::var_os("SKY_MENU_FRAMES").unwrap();
    let input = replay(
        Path::new(&std::env::var_os("SKY_MENU_INPUTS").unwrap()),
        1302,
    );
    for (language, suffix) in [(2, b'f'), (1, b'e'), (3, b'g'), (4, b'i'), (5, b's')] {
        let mut m = Machine::new(Cartridge::open(Path::new(&path), &sha).unwrap());
        let index = Resources::open(&m.hw.cart.bytes, &sha).unwrap();
        let mut name = *b"MESSAGE/text_e.str";
        name[13] = suffix;
        let data = resource(&index, &name, 2 << 20);
        assert_eq!(table(data), Some(18482));
        let texts = MESSAGE.map(|i| message(data, i).to_vec());
        let header = message(data, HELP).to_vec();
        let font = resource(&index, b"FONT/kanji_rd.dat", 8192).to_vec();
        assert_eq!((word(&font, 0), font.len()), (231, 4 + 231 * 28));
        drop(index);
        let defaults = m.hw.spi.user_settings().to_vec();
        assert_eq!(defaults[0x64] & 7, 2);
        if language != 2 {
            m.hw.spi.select_eu_language(language);
            m.hw.mem.bytes[RAM - 0x380..RAM - 0x310].copy_from_slice(m.hw.spi.user_settings());
        }
        for (i, (&a, &b)) in m.hw.spi.user_settings().iter().zip(&defaults).enumerate() {
            assert_eq!(a, if i == 0x64 { b & !7 | language } else { b });
        }
        let mut read = vec![None; RAM];
        for (i, &(keys, touch)) in input.iter().enumerate() {
            let frame = i + 1;
            if frame == 1000 {
                m.hw.audit = Some(Vec::new());
            }
            let check = CHECKS.iter().position(|&n| n == frame);
            assert!(m.frame(keys, touch, check.is_some()).is_ok());
            if let Some(rows) = m.hw.audit.as_mut() {
                for (_, p, e) in rows.drain(..) {
                    if let Effect::Data {
                        backing: Some(a),
                        width,
                        value,
                        write: false,
                        dma: false,
                        ..
                    } = e
                        && p == 0
                        && (a as usize) < RAM
                    {
                        for (dst, byte) in read[a as usize..a as usize + width as usize]
                            .iter_mut()
                            .zip(value.to_le_bytes())
                        {
                            *dst = Some(byte);
                        }
                    }
                }
            }
            let Some(k) = check else { continue };
            let ram = &m.hw.mem.bytes[..RAM];
            assert_eq!(ram[0xb05a8], language - 1);
            let pointer = word(ram, 0x2a839c);
            assert!(word(ram, 0x2a8394) == pointer + 4);
            let at = pointer.checked_sub(MAIN).unwrap() as usize;
            assert!(ram.get(at..at + font.len()) == Some(&font));
            let (top, bottom) = m.screens();
            let text = &texts[k];
            let (pointers, consumed) = residency(ram, text, &read);
            assert_eq!((pointers, consumed), (4, text.len() - 1));
            let mut ink = vec![false; 256 * 192];
            for (row, s) in text[..text.len() - 1].split(|&c| c == 10).enumerate() {
                assert!(row < 2);
                line(&font, s, &mut ink, 20, 146 + 13 * row).unwrap();
            }
            let count = compare(&ink, bottom, 17..238, 144..172);
            if language == 2 {
                let reference = capture(&Path::new(&root).join(format!("{frame}.bmp")));
                assert!(top.iter().chain(bottom).eq(reference.iter()));
                help(&font, &header[..header.len() - 1], top);
                assert_eq!(text.iter().filter(|&&c| c >= 128).count(), [0, 3, 4][k]);
                assert_eq!(text.iter().filter(|&&c| c == 10).count(), [0, 1, 1][k]);
                assert_eq!(count, [412, 745, 620][k]);
                if k == 0 {
                    assert_eq!(residency(ram, &header, &read), (2, header.len() - 1));
                }
            }
            println!(
                "lang={language} frame={frame} pointers={pointers} reads={consumed}/{} ink={count}",
                text.len() - 1
            );
            read.fill(None);
        }
    }
}
