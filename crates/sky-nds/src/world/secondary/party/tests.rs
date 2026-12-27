//! Independent, synthetic 8-bit tiles and a deliberately artificial font.
use super::*;
use crate::world::dungeon::party::Member;

const BASE: usize = 0x11_0000;
const STATE: usize = 0x14_0000;
const FONT: usize = 0x15_0000;
const BUFFER: usize = 0x16_0000;
const SAMPLE: usize = (2 * 28 + 2) * 64;
const CELL: usize = BASE + CELLS + 20 * (6 * 56 + 4) + 2;

fn put16(b: &mut [u8], at: usize, n: u16) {
    b[at..at + 2].copy_from_slice(&n.to_le_bytes());
}

fn put32(b: &mut [u8], at: usize, n: u32) {
    b[at..at + 4].copy_from_slice(&n.to_le_bytes());
}

fn ptr(b: &mut [u8], at: usize, index: usize) {
    put32(b, at, 0x0200_0000 + index as u32);
}

fn mask(code: u8, dy: usize) -> u8 {
    1 | (((code >> dy) & 1) << 1)
}

fn font(ram: &mut [u8]) {
    ram[0xb05a8] = 1;
    ptr(ram, 0x2a8394, FONT + 4);
    ptr(ram, 0x2a839c, FONT);
    put32(ram, FONT, 231);
    for i in 0..231 {
        let p = FONT + 4 + 28 * i;
        let code = if i < 224 {
            32 + i as u16
        } else {
            0x8100 + i as u16
        };
        put16(ram, p, code);
        ram[p + 2] = match code {
            32 => 4,
            46 => 3,
            47 => 5,
            _ => 6,
        };
        ram[p + 3] = 2;
        if code != 32 && code < 128 {
            for y in 0..8 {
                ram[p + 4 + 2 * y] = mask(code as u8, y);
            }
        }
    }
}

fn glyph(text: &mut [u8], x: usize, y: usize, code: u8) {
    let at = |x: usize, y: usize| (y / 8 * 24 + x / 8) * 64 + y % 8 * 8 + x % 8;
    for dy in 0..8 {
        for dx in 0..2 {
            if mask(code, dy) & (1 << dx) != 0 {
                let (x, y) = (x - 32 + dx, y + dy);
                text[at(x, y)] = 23;
                text[at(x + 1, y)] = 19;
                text[at(x, y + 1)] = 19;
            }
        }
    }
}

fn line(text: &mut [u8], row: usize, m: Member) {
    let y = 12 * row;
    // A non-text mark in the name column must not require a transcription.
    text[y / 8 * 24 * 64 + y % 8 * 8] = 255;
    glyph(text, 100, y, b'N');
    glyph(text, 106, y, b'.');
    glyph(text, 178, y, b'/');
    let level = m.level.to_string();
    let hp = m.hp.to_string();
    let max = m.max_hp.to_string();
    for (x, s) in [
        (113, level),
        (178 - 6 * hp.len(), hp),
        (201 - 6 * max.len(), max),
    ] {
        for (i, code) in s.bytes().enumerate() {
            glyph(text, x + 6 * i, y, code);
        }
    }
}

struct Sample {
    ram: Vec<u8>,
    io: Vec<u8>,
    oam: Vec<u8>,
    bg: Vec<u8>,
    party: Party,
}

impl Sample {
    fn new() -> Self {
        let mut ram = vec![0; 0x40_0000];
        let mut io = vec![0; 0x106e];
        let mut oam = vec![0; 2048];
        let mut bg = vec![0; 0x10020];
        put32(&mut ram, GROUP, 14);
        ram[TOP_OPTION] = 3;
        ptr(&mut ram, DUNGEON, BASE);
        ptr(&mut ram, DUNGEON + 4, BASE);
        ptr(&mut ram, STATUS, STATE);
        for (offset, value) in [
            (4, 5),
            (16, 3),
            (20, 0x022e_8944),
            (24, 0x022e_89c8),
            (32, 0x022e_8a80),
        ] {
            put32(&mut ram, STATE + offset, value);
        }
        ram[BASE + FLAGS..BASE + FLAGS + 5].copy_from_slice(&[1, 0, 0, 0, 1]);
        put16(&mut ram, BASE + FOCUS, 4);
        put16(&mut ram, BASE + FOCUS + 2, 6);
        ram[BASE + FOCUS + 0x2f] = 1;
        put16(&mut ram, CELL, 3);
        ram[BASE + MAP + SAMPLE] = 11;
        bg[0x5000 + SAMPLE] = 11;
        for i in 0..128 {
            put16(&mut oam, 1024 + i * 8, 0x200);
        }
        put16(&mut oam, 1024, 24);
        put16(&mut oam, 1026, 32);
        put16(&mut oam, 1028, 0xc070);
        put16(&mut io, 0x304, 0x20f);
        io[0x242] = 0x84;
        io[0x248..0x24a].fill(0x82);
        for (offset, value) in [
            (0, 0x40a1_1f10),
            (8, 0x1b8d_1a80),
            (12, 0x5e1b_5c12),
            (0x50, 0x0808_3f40),
        ] {
            put32(&mut io, 0x1000 + offset, value);
        }
        let s = &mut ram[WINDOWS..WINDOWS + 0xe0];
        put32(s, 0, 0x0202_fd50);
        s[4..10].copy_from_slice(&[4, 17, 24, 6, 1, 255]);
        s[0xb6] = 2;
        s[0xb4] = 3;
        for (offset, value) in [
            (0x12, 1),
            (0x30, 1),
            (0x70, 2),
            (0xb0, 6),
            (0x9e, 10),
            (0x5e, 9),
        ] {
            put16(s, offset, value);
        }
        ptr(s, 0x14, BUFFER);
        put32(s, 0x18, 0x0620_0040);
        put32(s, 0x1c, 192 * 48);
        for i in 0..448 {
            put16(
                &mut bg,
                0xd000 + 68 + 64 * (i / 28) + 2 * (i % 28),
                0x1140 + i as u16,
            );
        }
        for i in 0..144 {
            put16(
                &mut bg,
                0xd000 + 17 * 64 + 8 + 64 * (i / 24) + 2 * (i % 24),
                1 + i as u16,
            );
        }
        for i in 0..768 {
            put16(&mut bg, 0xf000 + 2 * i, 0x6027);
        }
        for j in 0..8 {
            let at = 0xd800 + (16 + j) * 64 + 6;
            let [left, middle, right] = match j {
                0 => [2, 3, 4],
                7 => [7, 8, 9],
                _ => [5, 1, 6],
            };
            put16(&mut bg, at, left);
            put16(&mut bg, at + 50, right);
            for i in 1..25 {
                put16(&mut bg, at + 2 * i, middle);
            }
        }
        font(&mut ram);
        let party = Party {
            floor: 1,
            members: std::array::from_fn(|i| {
                Some(Member {
                    kind: 7,
                    leader: i == 0,
                    level: [1, 9, 10, 100][i],
                    hp: [1, 8, 20, 111][i],
                    max_hp: [9, 21, 20, 999][i],
                })
            }),
        };
        let mut sample = Self {
            ram,
            io,
            oam,
            bg,
            party,
        };
        sample.draw([Some(2), Some(3), Some(0), Some(1)]);
        sample
    }

    fn draw(&mut self, order: [Option<usize>; 4]) {
        let text = &mut self.ram[BUFFER..BUFFER + TEXT_BYTES];
        text.fill(0);
        for (i, index) in order.iter().enumerate() {
            if let Some(slot) = index {
                line(text, i, self.party.members[*slot].unwrap());
            }
        }
        self.bg[64..64 + TEXT_BYTES].copy_from_slice(text);
    }

    fn read(&self) -> Option<Panel> {
        self.read_at(false)
    }

    fn read_at(&self, pending_scroll: bool) -> Option<Panel> {
        probe(
            &self.ram,
            &self.io,
            &self.oam,
            |at| half(&self.bg, at),
            &self.party,
            pending_scroll,
        )
    }
}

#[test]
fn team_rows_are_linked_by_all_visible_numbers_not_slot_or_species() {
    let mut s = Sample::new();
    let panel = s.read().unwrap();
    assert_eq!(panel.map, Some([16, 0, 224, 128]));
    assert_eq!(
        panel.rows.map(|r| r.map(|r| r.slot)),
        [Some(2), Some(3), Some(0), Some(1)]
    );
    let row = panel.rows[3].unwrap();
    assert_eq!(row.name, [32, 172, 68, 12]);
    assert_eq!(row.level, [100, 172, 48, 12]);
    assert_eq!(row.hp, [148, 172, 76, 12]);
    s.party.members[1] = None;
    s.party.members[2] = None;
    s.draw([Some(0), None, Some(3), None]);
    assert_eq!(
        s.read().unwrap().rows.map(|r| r.map(|r| r.slot)),
        [Some(0), None, Some(3), None]
    );
}

#[test]
fn duplicate_mismatched_or_extra_members_keep_the_native_panel() {
    let mut s = Sample::new();
    s.party.members[1] = s.party.members[0];
    s.draw([Some(0), Some(1), Some(2), Some(3)]);
    assert!(s.read().is_none());
    s.party.members[1] = None;
    assert!(s.read().is_none());
    s.draw([Some(0), Some(2), None, None]);
    assert!(s.read().is_none());
    s.draw([Some(0), Some(2), Some(3), None]);
    assert!(s.read().is_some());
    s.party.members[3].as_mut().unwrap().hp -= 1;
    assert!(s.read().is_none());
}

#[test]
fn malformed_columns_and_non_text_decorations_must_not_be_dropped() {
    let mut s = Sample::new();
    // Both stores agree, but a name is missing, a glyph has extra ink, or
    // the numeric space carries an independent icon the caller cannot move.
    for (x, value) in [(32, 0), (101, 9), (144, 131)] {
        let at = (x - 32) / 8 * 64 + (x - 32) % 8;
        let old = s.ram[BUFFER + at];
        s.ram[BUFFER + at] = value;
        s.bg[64 + at] = value;
        assert!(s.read().is_none());
        s.ram[BUFFER + at] = old;
        s.bg[64 + at] = old;
    }
    assert!(s.read().is_some());
}

#[test]
fn no_marker_is_invented_and_empty_is_distinct_from_unknown() {
    let mut s = Sample::new();
    put16(&mut s.oam, 1024, 0x200);
    s.ram[BASE + FLAGS + 1] = 1;
    s.ram[BASE + FLAGS + 3] = 1;
    assert!(s.read().unwrap().map.is_some());
    s.ram[BASE + MAP + SAMPLE] = 0;
    assert!(s.read().is_none());
    s.bg[0x5000 + SAMPLE] = 0;
    assert!(s.read().unwrap().map.is_none());
    put16(&mut s.oam, 1024, 24);
    assert!(s.read().is_none());
}

#[test]
fn move_list_can_follow_a_teammate_while_the_map_marks_the_leader() {
    let mut s = Sample::new();
    s.ram[BASE + FOCUS + 0x2f] = 0;
    put16(&mut s.ram, BASE + FOCUS, 5);
    put16(&mut s.ram, CELL + 20, 3);
    s.party.members[0].as_mut().unwrap().leader = false;
    s.party.members[2].as_mut().unwrap().leader = true;
    let entity = BASE + 0x12dcc + 2 * 184;
    put32(&mut s.ram, entity, 1);
    put16(&mut s.ram, entity + 4, 4);
    put16(&mut s.ram, entity + 6, 6);
    assert!(s.read().is_some());
    assert!(s.read_at(true).is_none());
    put16(&mut s.oam, 1026, 36);
    assert!(s.read().is_none());
    put16(&mut s.oam, 1026, 32);
    put32(&mut s.ram, entity, 0);
    assert!(s.read().is_none());
}

#[test]
fn sprint_needs_a_prior_focus_and_balanced_cell_changes() {
    let mut s = Sample::new();
    put16(&mut s.ram, BASE + FOCUS, 5);
    put16(&mut s.ram, BASE + FOCUS + 4, 4);
    put16(&mut s.ram, BASE + FOCUS + 6, 6);
    s.ram[BASE + FOCUS + 0x2c] = 1;
    for cell in 1..=2 {
        put16(&mut s.ram, CELL + cell * 20, 3);
    }
    for pixel in 0..16 {
        let left = SAMPLE + (pixel / 4) * 8 + pixel % 4;
        s.bg[0x5000 + left] = 14;
        s.ram[BASE + MAP + left] = if pixel < 12 { 6 } else { 14 };
        s.bg[0x5000 + left + 4] = if pixel < 12 { 6 } else { 7 };
        // Three extra terrain pixels change shade when the marker leaves.
        s.ram[BASE + MAP + left + 4] = if (12..15).contains(&pixel) { 14 } else { 7 };
        s.ram[BASE + MAP + left + 64] = 14;
    }
    assert!(s.read().is_none());
    assert_eq!(s.read_at(true).unwrap().map, Some([16, 0, 224, 128]));
    for (at, value) in [
        (BASE + FOCUS + 4, 5),
        (BASE + FOCUS + 0x2c, 0),
        (BASE + MAP + SAMPLE, 14),
        (BASE + MAP + SAMPLE + 4, 6),
        (BASE + MAP + SAMPLE + 64, 0),
        (BASE + MAP + SAMPLE + 64, 33),
        (CELL + 40, 0),
    ] {
        let old = s.ram[at];
        s.ram[at] = value;
        assert!(s.read_at(true).is_none());
        s.ram[at] = old;
    }
    // The target may blink off even while the old map is still displayed.
    put16(&mut s.oam, 1024, 0x200);
    assert!(s.read_at(true).is_some());
    s.bg[0x5000 + SAMPLE] = 6;
    assert!(s.read_at(true).is_none());
}

#[test]
fn hidden_map_pixels_and_edge_overlap_are_never_published() {
    let mut s = Sample::new();
    put16(&mut s.oam, 1024, 0x200);
    for (offset, value) in [
        (CELL, 0),
        (CELL, 1),
        (CELL, 2),
        (CELL, 7),
        (BASE + FLAGS + 4, 0),
    ] {
        let old = s.ram[offset];
        s.ram[offset] = value;
        assert!(s.read().is_none());
        s.ram[offset] = old;
    }
    assert!(s.read().is_some());
    s.ram[BASE + MAP + 0x6fff] = 1;
    s.bg[0xbfff] = 1;
    assert!(s.read().is_none());
}

#[test]
fn changed_windows_transitions_and_layer_conflicts_keep_native_b() {
    let mut s = Sample::new();
    assert!(s.read().is_some());
    for at in [
        GROUP,
        TOP_OPTION,
        DUNGEON + 4,
        STATE + 4,
        STATE + 16,
        STATE + 24,
        WINDOWS + 9,
        WINDOWS + 0xb6,
        BASE + FLAGS + 4,
        BUFFER + TEXT_BYTES - 1,
    ] {
        s.ram[at] ^= 1;
        assert!(s.read().is_none());
        s.ram[at] ^= 1;
    }
    for at in [0x305, 0x242, 0x1001, 0x1014, 0x1050, 0x106c] {
        s.io[at] ^= 2;
        assert!(s.read().is_none());
        s.io[at] ^= 2;
    }
    for at in [
        0,
        64,
        0xc000,
        0xd000 + 68,
        0xd800 + 1024 + 6,
        0xe010,
        0xf000,
        0x10000,
    ] {
        s.bg[at] ^= 1;
        assert!(s.read().is_none());
        s.bg[at] ^= 1;
    }
    for at in [1024, 1026, 1028, 1033] {
        s.oam[at] ^= 2;
        assert!(s.read().is_none());
        s.oam[at] ^= 2;
    }
    let next = WINDOWS + 0xe0;
    s.ram[next + 0xb6] = 2;
    assert!(s.read().is_some()); // An A menu is independent.
    s.ram[next + 8] = 1;
    assert!(s.read().is_none());
}

#[test]
fn short_storage_and_bad_pointers_cannot_reach_the_tile_reader() {
    let mut s = Sample::new();
    let unexpected = |_| panic!("unexpected BG access");
    assert!(probe(&s.ram[..STATUS], &s.io, &s.oam, unexpected, &s.party, false).is_none());
    assert!(probe(&s.ram, &s.io[..0x106d], &s.oam, unexpected, &s.party, false).is_none());
    assert!(probe(&s.ram, &s.io, &s.oam[..2047], unexpected, &s.party, false).is_none());
    for at in [STATUS, WINDOWS + 0x14] {
        let value = word(&s.ram, at);
        for address in [0, 0x0209_0001, 0x022d_cb7c, u32::MAX] {
            put32(&mut s.ram, at, address);
            assert!(probe(&s.ram, &s.io, &s.oam, unexpected, &s.party, false).is_none());
        }
        put32(&mut s.ram, at, value);
    }
}

#[test]
fn the_applied_upload_keeps_b_and_only_a_complete_queued_enemy_can_disappear() {
    let mut s = Sample::new();
    s.ram[BASE + FLAGS + 2] = 1;
    assert!(s.read().is_some());
    s.ram[BASE + FLAGS + 1] = 1;
    assert!(s.read().is_none());
    s.ram[BASE + FLAGS + 2] = 0;
    for i in 0..16 {
        let at = SAMPLE + (i / 4) * 8 + i % 4;
        s.ram[BASE + MAP + at] = 14;
        s.bg[0x5000 + at] = if 0x6ff6 & (1 << i) != 0 { 2 } else { 14 };
    }
    assert!(s.read().is_some());
    s.ram[BASE + FLAGS + 1] = 0;
    assert!(s.read().is_none());
    s.ram[BASE + FLAGS + 1] = 1;
    s.bg[0x5000 + SAMPLE + 1] = 14;
    assert!(s.read().is_none());
    s.bg[0x5000 + SAMPLE] = 2;
    assert!(s.read().is_none());
}

#[test]
fn sprint_accepts_a_centered_item_but_rejects_a_partial_or_shifted_one() {
    let mut c = [Change::default(); 4];
    c[0].count = 12;
    c[0].incoming = 12;
    c[0].cell = (6, 22);
    c[1].count = 12;
    c[1].outgoing = 12;
    c[1].cell = (5, 23);
    for mask in [0x0660, 0x0260, 0x0cc0, 0x6006] {
        c[0].item = mask;
        assert_eq!(exchanged(&c, (6, 22)), mask == 0x0660);
    }
}
