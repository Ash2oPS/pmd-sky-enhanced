//! Only synthetic glyphs and synthetic window indices.
use super::*;

const START: usize = 0x0013_0000;

fn address(at: usize) -> u32 {
    0x0200_0000 + at as u32
}

fn write32(data: &mut [u8], at: usize, n: u32) {
    data[at..at + 4].copy_from_slice(&n.to_le_bytes());
}

fn record(code: u8) -> usize {
    START + 4 + usize::from(code - 32) * RECORD
}

fn fixture() -> Vec<u8> {
    let mut ram = vec![0; 0x40_0000];
    ram[LANGUAGE] = 1;
    write32(&mut ram, FONT, address(START));
    write32(&mut ram, ENTRIES, address(START + 4));
    write32(&mut ram, START, COUNT as u32);
    for i in 0..COUNT {
        let p = START + 4 + i * RECORD;
        let code = if i < 224 {
            32 + i as u16
        } else {
            0x8100 + i as u16
        };
        ram[p..p + 2].copy_from_slice(&code.to_le_bytes());
        ram[p + 2] = 4;
        ram[p + 3] = 2;
    }
    for (code, rows) in [
        (b'A', [1u8, 5, 6, 2, 1]),
        (0xe9, [4, 0, 7, 5, 3]),
        (0x8d, [6, 4, 0, 2, 6]),
    ] {
        for (i, row) in rows.into_iter().enumerate() {
            ram[record(code) + 4 + 2 * (i + 1)] = row;
        }
    }
    ram
}

fn window(x: i32, y: i32) -> u8 {
    // Independent horizontal extents, including both shadow directions.
    let fg = |x: i32, y: i32| {
        if matches!((x, y), (5, 4 | 5 | 8) | (7, 5 | 6) | (6, 6 | 7)) {
            23
        } else if matches!((x, y), (11, 4 | 6 | 7) | (9, 6..=8) | (10, 6 | 8)) {
            35
        } else {
            0
        }
    };
    let ink = fg(x, y);
    if ink == 0 && (fg(x - 1, y) | fg(x, y - 1)) != 0 {
        19
    } else {
        ink
    }
}

#[test]
fn absolute_positions_color_advance_and_accent_are_exact() {
    let ram = fixture();
    let font = Letters::read(&ram).unwrap();
    let mut output = [Glyph::default(); 2];
    let mut calls = 0;
    let report = font
        .decode(
            [3, 2, 16, 16],
            |x, y| {
                calls += 1;
                window(x, y)
            },
            &mut output,
        )
        .unwrap();
    assert_eq!(calls, 256);
    assert_eq!((report.count, report.lines), (2, 1));
    assert_eq!(report.decorations, 0);
    assert_eq!(output[0].character(), Some('A'));
    assert_eq!(output[1].character(), Some('é'));
    assert_eq!((output[0].x, output[0].y), (5, 3));
    assert_eq!((output[1].x, output[1].y), (9, 3));
    assert_eq!((output[1].advance, output[1].color), (4, 35));
    assert_eq!(output[0].run, output[1].run);
}

#[test]
fn malformed_font_and_disagreeing_pointers_fail_before_use() {
    let mut ram = fixture();
    assert!(Letters::read(&ram[..FONT + 4]).is_none());
    for (at, value) in [
        (FONT, u32::MAX),
        (FONT, address(START + 1)),
        (ENTRIES, address(START + 8)),
        (START, 224),
        (LANGUAGE, 0),
    ] {
        let prior = word(&ram, at);
        write32(&mut ram, at, value);
        assert!(Letters::read(&ram).is_none());
        write32(&mut ram, at, prior);
    }
    for (at, value) in [
        (record(32) + 2, 5),
        (record(32) + 4, 1),
        (record(0xe9), 0xea),
        (record(b'A') + 2, 2),
        (record(b'A') + 2, 13),
        (record(b'A') + 3, 1),
        (record(b'A') + 4, u8::MAX),
        (START + 4 + 224 * RECORD + 1, 0),
    ] {
        let prior = ram[at];
        ram[at] = value;
        assert!(Letters::read(&ram).is_none());
        ram[at] = prior;
    }
    let end = address(0x2d_cb7c);
    write32(&mut ram, FONT, end);
    write32(&mut ram, ENTRIES, end + 4);
    assert!(Letters::read(&ram).is_none());
}

#[test]
fn distinct_columns_lines_icons_and_separators_are_accounted_for() {
    let ram = fixture();
    let font = Letters::read(&ram).unwrap();
    let scene = |x, y| match (x, y) {
        (1..=62, 12) => 23,
        (1..=62, 13) => 19,
        (52, 3) => 130,
        _ => window(x, y) | window(x - 24, y) | window(x, y - 16),
    };
    let mut out = [Glyph::default(); 6];
    let rect = [0, 0, 64, 32];
    let report = font.decode(rect, scene, &mut out).unwrap();
    assert_eq!(
        (report.count, report.lines, report.decorations),
        (6, 2, 125)
    );
    assert_eq!(out.map(|g| g.run), [0, 0, 1, 1, 2, 2]);
    assert_eq!(out.map(|g| g.x), [5, 9, 29, 33, 5, 9]);
    assert_eq!(out.map(|g| g.y), [3, 3, 3, 3, 19, 19]);
    let nonzero = (0..32)
        .flat_map(|y| (0..64).map(move |x| scene(x, y)))
        .filter(|&c| c != 0)
        .count();
    assert_eq!(report.ink + report.decorations, nonzero);
    let broken = |x, y| if (x, y) == (30, 13) { 0 } else { scene(x, y) };
    assert!(font.decode(rect, broken, &mut out).is_none());
}

#[test]
fn duplicate_codes_or_baselines_never_produce_a_guess() {
    for dy in [0, 1] {
        let mut ram = fixture();
        for (from, to) in [(b'A', b'B'), (0xe9, b'C')] {
            let src = record(from) + 4;
            ram.copy_within(src..src + 16, record(to) + 4 + 2 * dy);
        }
        let font = Letters::read(&ram).unwrap();
        let mut out = [Glyph::default(); 2];
        assert!(font.decode([0, 0, 16, 16], window, &mut out).is_none());
        assert!(out.iter().all(|g| *g == Glyph::default()));
    }
}

#[test]
fn two_decompositions_with_the_same_width_are_ambiguous_unless_colors_disambiguate() {
    let mut ram = fixture();
    let joined = record(b'B');
    ram[joined + 2] = 8;
    for y in 0..EM {
        let row = 4 + 2 * y;
        ram[joined + row] = ram[record(b'A') + row] | ram[record(0xe9) + row] << 4;
    }
    let font = Letters::read(&ram).unwrap();
    let mut out = [Glyph::default(); 2];
    let plain = |x, y| match window(x, y) {
        35 => 23,
        c => c,
    };
    let rect = [0, 0, 16, 16];
    assert!(font.decode(rect, plain, &mut out).is_none());
    assert_eq!(font.decode(rect, window, &mut out).unwrap().count, 2);
}

#[test]
fn small_output_and_late_errors_discard_partial_results() {
    let ram = fixture();
    let font = Letters::read(&ram).unwrap();
    let mut out = [Glyph::default(); 4];
    assert!(font.decode([0, 0, 16, 16], window, &mut out[..1]).is_none());
    assert!(out.iter().all(|g| *g == Glyph::default()));
    let split = |x, y| {
        if (x, y) == (9, 24) {
            23
        } else {
            window(x, y) | window(x, y - 16)
        }
    };
    assert!(font.decode([0, 0, 16, 32], split, &mut out).is_none());
    assert!(out.iter().all(|g| *g == Glyph::default()));
}

#[test]
fn clipping_wrong_indices_or_wrong_shadows_fail_closed() {
    let ram = fixture();
    let font = Letters::read(&ram).unwrap();
    let mut out = [Glyph::default(); 2];
    for (px, py, value) in [
        (6, 4, 0),
        (6, 4, 130),
        (5, 4, 25),
        (7, 4, 19),
        (11, 4, 0),
        (3, 3, 90),
        (10, 5, 45),
    ] {
        let altered = |x, y| {
            if (x, y) == (px, py) {
                value
            } else {
                window(x, y)
            }
        };
        assert!(font.decode([0, 0, 16, 16], altered, &mut out).is_none());
    }
    for rect in [[0, 0, 12, 16], [0, 0, 16, 9], [0, 4, 16, 10]] {
        assert!(font.decode(rect, window, &mut out).is_none());
    }
}

#[test]
fn empty_windows_and_invalid_rectangles_have_no_result() {
    let ram = fixture();
    let font = Letters::read(&ram).unwrap();
    let mut out = [Glyph::default(); 2];
    let mut calls = 0;
    for rect in [
        [-1, 0, 8, 8],
        [0, -1, 8, 8],
        [0, 0, 0, 8],
        [0, 0, 8, 0],
        [0, 0, 8, -1],
        [249, 0, 8, 8],
        [0, 185, 8, 8],
        [i32::MAX, 0, 8, 8],
        [0, 0, i32::MAX, 8],
        [0, i32::MIN, 8, 8],
    ] {
        assert!(
            font.decode(
                rect,
                |_, _| {
                    calls += 1;
                    0
                },
                &mut out
            )
            .is_none()
        );
    }
    assert_eq!(calls, 0);
    assert!(
        font.decode(
            [0, 0, 256, 192],
            |_, _| {
                calls += 1;
                0
            },
            &mut out
        )
        .is_none()
    );
    assert_eq!(calls, 256 * 192);
    assert!(font.decode([0, 0, 32, 12], |_, _| 129, &mut out).is_none());
}

#[test]
fn french_ordinals_ligatures_and_special_symbols_have_explicit_mappings() {
    for (code, expected) in [
        (0x8d, 'ᵉ'),
        (0x8c, 'Œ'),
        (0x9c, 'œ'),
        (0xe9, 'é'),
        (0xe8, 'è'),
        (0xe7, 'ç'),
        (0xbd, '♂'),
        (0xbe, '♀'),
        (0x81f4, '♪'),
        (0x81aa, '↑'),
    ] {
        let glyph = Glyph {
            code,
            ..Glyph::default()
        };
        assert_eq!(glyph.character(), Some(expected));
    }
    for code in [0, 0x81, 0x96, 0x97, 0x81ff] {
        assert!(
            Glyph {
                code,
                ..Glyph::default()
            }
            .character()
            .is_none()
        );
    }
}

#[test]
fn uncommon_icon_detail_requires_four_neighboring_graphic_indices() {
    let ram = fixture();
    let font = Letters::read(&ram).unwrap();
    let mut out = [Glyph::default(); 2];
    let icon_window = |x, y| match (x, y) {
        (21, 5) => 153,
        (20 | 22, 5) => 130,
        (21, 4 | 6) => 240,
        _ => window(x, y),
    };
    let rect = [0, 0, 32, 16];
    let report = font.decode(rect, icon_window, &mut out).unwrap();
    assert_eq!((report.count, report.decorations), (2, 5));
    for pair in [(20, 5), (22, 5), (21, 4), (21, 6)] {
        let missing = |x, y| if (x, y) == pair { 0 } else { icon_window(x, y) };
        assert!(font.decode(rect, missing, &mut out).is_none());
    }
    for (px, py) in [(0, 5), (31, 5), (21, 0), (21, 15)] {
        let cropped = |x: i32, y: i32| {
            if (x, y) == (px, py) {
                153
            } else if (x - px).abs() + (y - py).abs() == 1 {
                130
            } else {
                window(x, y)
            }
        };
        assert!(font.decode(rect, cropped, &mut out).is_none());
    }
}
