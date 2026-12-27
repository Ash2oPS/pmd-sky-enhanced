//! Synthetic metadata only. The reader never needs portrait pixels.
use super::super::windows::Windows;
use super::*;

const ID: u8 = 19;
const SLOT: usize = TABLE + ID as usize * STRIDE;
const CONTEXT: usize = 0x38_9000;
const POS: [u8; 2] = [17, 7];
const TILE: u16 = 104;

fn put16(b: &mut [u8], at: usize, n: u16) {
    b[at..at + 2].copy_from_slice(&n.to_le_bytes());
}

fn put32(b: &mut [u8], at: usize, n: u32) {
    b[at..at + 4].copy_from_slice(&n.to_le_bytes());
}

fn header(kind: u16, expression: u8) -> [u8; HEADER] {
    let mut b = [0; HEADER];
    b[0] = ID;
    b[4] = 3;
    for base in [0x08, 0x18] {
        put16(&mut b, base, kind);
        b[base + 2] = expression;
        b[base + 3] = 4;
        b[base + 4] = POS[0];
        b[base + 8] = POS[1];
    }
    b[0x2a] = 1;
    b[0x2c] = 3;
    b
}

fn fixture() -> Vec<u8> {
    let mut ram = vec![0; CONTEXT + BOX_SIZE];
    let s = &mut ram[SLOT..SLOT + STRIDE];
    put32(s, 0, UPDATE);
    s[4..10].copy_from_slice(&[POS[0], POS[1], 5, 5, 0, 252]);
    put32(s, 12, RAM_BASE + CONTEXT as u32);
    put16(s, 0x12, TILE);
    put32(s, 0x14, 0x0210_4000);
    put32(s, 0x18, 0x0600_0000 + 64 * u32::from(TILE));
    put32(s, 0x1c, 1600);
    put16(s, 0x30, TILE);
    for (offset, rect) in [(0x34, [136, 56, 40, 40]), (0x74, [128, 48, 56, 56])] {
        for (i, n) in rect.into_iter().enumerate() {
            put16(s, offset + 2 * i, n);
        }
    }
    put16(s, 0x5e, 22);
    put16(s, 0x70, 2);
    put16(s, 0x9e, 21);
    put16(s, 0xb0, 6);
    s[0xb4] = 3;
    s[0xb6] = 2;
    put32(&mut ram, 0xafad4, 13);
    ram[CONTEXT..CONTEXT + HEADER].copy_from_slice(&header(673, 11));
    ram
}

fn windows(ram: &[u8], flip: bool, wrong_cell: Option<usize>) -> Windows {
    let mut io = [0; 0x1018];
    put32(&mut io, 0, 0xc021_1f18);
    put16(&mut io, 0xa, 0x1b80);
    put16(&mut io, 0x304, 7);
    Windows::read(
        ram,
        &io,
        |at| {
            let offset = (at - 0xd800) / 2;
            let (x, y) = (offset % 32 - 17, offset / 32 - 7);
            let col = if flip { 4 - x } else { x };
            let tile = TILE + (5 * y + col) as u16;
            let mirror = flip ^ (Some(5 * y + x) == wrong_cell);
            tile | (u16::from(mirror) << 10)
        },
        |_| 0,
    )
}

#[test]
fn committed_expression_and_full_secondary_record_come_from_the_request() {
    let mut ram = fixture();
    let window = *windows(&ram, false, None).iter().next().unwrap();
    let expected = Request {
        kind: 673,
        expression: 11,
        mirrored: false,
        allow_default: false,
    };
    assert_eq!(request(&ram, &window), Some(expected));
    // A native lookup falls back to the neutral image. It must not replace
    // the requested emotion when an independent resolver can provide it.
    ram[CONTEXT + 0x0a] = 0;
    assert_eq!(request(&ram, &window), None);
    ram[CONTEXT + 0x17] = 1;
    ram[CONTEXT + 0x27] = 1;
    assert_eq!(
        request(&ram, &window),
        Some(Request {
            allow_default: true,
            ..expected
        })
    );
    ram[CONTEXT + 0x0a] = 7;
    assert_eq!(request(&ram, &window), None);
    ram[CONTEXT + 0x1a] = 7;
    assert_eq!(request(&ram, &window).unwrap().expression, 7);
}

#[test]
fn a_dedicated_reverse_and_hardware_mirroring_are_mutually_exclusive() {
    let mut ram = fixture();
    let normal = *windows(&ram, false, None).iter().next().unwrap();
    let reflected = *windows(&ram, true, None).iter().next().unwrap();
    ram[CONTEXT + 0x14] = 1;
    ram[CONTEXT + 0x24] = 1;
    ram[CONTEXT + 0x16] = 1;
    assert!(request(&ram, &reflected).unwrap().mirrored);
    assert!(request(&ram, &normal).is_none());
    ram[CONTEXT + 0x15] = 1;
    assert!(request(&ram, &reflected).is_none());
    ram[CONTEXT + 0x16] = 0;
    assert!(request(&ram, &normal).unwrap().mirrored);
    assert!(request(&ram, &reflected).is_none());
    for cell in 0..25 {
        assert!(windows(&ram, true, Some(cell)).iter().next().is_none());
    }
}

#[test]
fn stale_reused_or_out_of_heap_contexts_have_no_identity() {
    let mut ram = fixture();
    let window = *windows(&ram, false, None).iter().next().unwrap();
    for end in [
        0,
        SLOT,
        SLOT + STRIDE - 1,
        CONTEXT,
        CONTEXT + HEADER,
        ram.len() - 1,
    ] {
        assert!(request(&ram[..end], &window).is_none());
    }
    for at in [0, 4, 5, 6, 7, 8, 9, 0x12, 0x14, 0x18, 0x1c, 0xb6] {
        ram[SLOT + at] ^= 1;
        assert!(request(&ram, &window).is_none());
        ram[SLOT + at] ^= 1;
    }
    for ptr in [
        0,
        u32::MAX,
        RAM_BASE + CONTEXT as u32 + 1,
        0x0210_4000,
        RAM_BASE + TABLE as u32 - HEADER as u32,
        0x023e_fff0,
    ] {
        put32(&mut ram, SLOT + 12, ptr);
        assert!(request(&ram, &window).is_none());
    }
    put32(&mut ram, SLOT + 12, RAM_BASE + CONTEXT as u32);
    assert!(request(&ram, &window).is_some());
    let mut wrong = window;
    wrong.id = 20;
    assert!(request(&ram, &wrong).is_none());
    wrong = window;
    wrong.kind = Kind::Dialogue;
    assert!(request(&ram, &wrong).is_none());
}

#[test]
fn disjoint_heaps_accept_last_complete_box_and_reject_a_single_word_overrun() {
    let mut ram = fixture();
    let window = *windows(&ram, false, None).iter().next().unwrap();
    for last in [TABLE, 0x370000, ram.len()] {
        let at = last - BOX_SIZE;
        ram[at..at + HEADER].copy_from_slice(&header(673, 11));
        put32(&mut ram, SLOT + 12, RAM_BASE + at as u32);
        assert!(request(&ram, &window).is_some());
        assert!(allocation(&ram, RAM_BASE + at as u32 + 4, BOX_SIZE).is_none());
    }
    let alt = RAM_BASE + 0x36_9000;
    let ordinary = RAM_BASE + 0x37_0000;
    assert!(allocation(&ram, alt, BOX_SIZE).is_some());
    put32(&mut ram, 0xafad4, 14);
    assert!(allocation(&ram, alt, BOX_SIZE).is_none());
    assert!(allocation(&ram, ordinary, BOX_SIZE).is_some());
    assert!(allocation(&[], ordinary, BOX_SIZE).is_none());
    assert!(allocation(&ram, ordinary, usize::MAX).is_none());
    for at in [CONTEXT - 1596, CONTEXT, CONTEXT + 4] {
        put32(&mut ram, SLOT + 0x14, RAM_BASE + at as u32);
        assert!(request(&ram, &window).is_none());
    }
}

#[test]
fn bounded_fields_hide_stale_faces_including_the_pending_update() {
    let b = header(17, 6);
    for end in 0..HEADER {
        assert!(parse(&b[..end], ID, POS, false).is_none());
    }
    for at in [
        0, 4, 5, 8, 10, 11, 12, 16, 20, 21, 22, 23, 24, 26, 27, 28, 32, 36, 37, 38, 39, 40, 41, 42,
        44,
    ] {
        let mut bad = b;
        bad[at] ^= 1;
        assert!(parse(&bad, ID, POS, false).is_none(), "{at:#x}");
    }
    for state in [0, 1, 2, 4, 5, 255] {
        let mut bad = b;
        bad[4] = state;
        assert!(parse(&bad, ID, POS, false).is_none());
    }
    for kind in [0, 600, 1155, u16::MAX] {
        assert!(parse(&header(kind, 0), ID, POS, false).is_none());
    }
    for kind in [1, 599, 601, 1154] {
        for emotion in 0..=u8::MAX {
            assert_eq!(
                parse(&header(kind, emotion), ID, POS, false).is_some(),
                emotion < 20
            );
        }
    }
    let mut bad = b;
    bad[11] = 32;
    bad[27] = 32;
    assert!(parse(&bad, ID, POS, false).is_none());
    let mut bad = b;
    bad[20] = 255;
    bad[21] = 255;
    bad[22] = 255;
    assert!(parse(&bad, ID, POS, false).is_none());
}
