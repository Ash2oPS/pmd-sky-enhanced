//! Independent, synthetic 8-bit tiles and a deliberately artificial font.
use super::*;
use crate::world::dungeon::party::Member;

#[path = "tests/stairs.rs"]
mod stairs;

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
        self.observed(pending_scroll, None)
    }

    fn observed(&self, pending_scroll: bool, previous: Option<&Witness>) -> Option<Panel> {
        probe(
            &self.ram,
            &self.io,
            &self.oam,
            |at| half(&self.bg, at),
            &self.party,
            pending_scroll,
            previous,
        )
    }

    fn focus(&mut self, slot: usize) {
        for i in 0..4 {
            let at = BASE + 0x12dcc + 184 * i;
            put32(&mut self.ram, at, 1);
            put16(&mut self.ram, at + 0x26, 10 + i as u16);
            ptr(&mut self.ram, BASE + 0x12b28 + 4 * i, at);
        }
        put16(&mut self.ram, BASE + 0x12dcc + 4, 4);
        put16(&mut self.ram, BASE + 0x12dcc + 6, 6);
        ptr(
            &mut self.ram,
            BASE + FOCUS + 16,
            BASE + 0x12dcc + 184 * slot,
        );
        self.ram[BASE + FOCUS + 0x20] = 3;
        self.ram[BASE + FOCUS + 0x2f] = u8::from(slot == 0);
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
    assert!(
        probe(
            &s.ram[..STATUS],
            &s.io,
            &s.oam,
            unexpected,
            &s.party,
            false,
            None
        )
        .is_none()
    );
    assert!(
        probe(
            &s.ram,
            &s.io[..0x106d],
            &s.oam,
            unexpected,
            &s.party,
            false,
            None
        )
        .is_none()
    );
    assert!(
        probe(
            &s.ram,
            &s.io,
            &s.oam[..2047],
            unexpected,
            &s.party,
            false,
            None
        )
        .is_none()
    );
    for at in [STATUS, WINDOWS + 0x14] {
        let value = word(&s.ram, at);
        for address in [0, 0x0209_0001, 0x022d_cb7c, u32::MAX] {
            put32(&mut s.ram, at, address);
            assert!(probe(&s.ram, &s.io, &s.oam, unexpected, &s.party, false, None).is_none());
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

#[test]
fn delayed_level_and_health_read_the_current_b_pixels_through_the_focus_change() {
    let mut s = Sample::new();
    s.focus(0);
    let initial = s.read().unwrap();
    s.party.members[2].as_mut().unwrap().level += 1;
    assert!(s.read().is_none()); // No adjacent witness.
    let mut last = s.observed(false, Some(&initial.witness)).unwrap();
    assert!(last.rows == initial.rows && last.witness.lag == Some(Lag::Level(2)));
    s.focus(2);
    last = s.observed(false, Some(&last.witness)).unwrap();
    assert!(last.rows == initial.rows);
    s.draw([Some(2), Some(3), Some(0), Some(1)]);
    last = s.observed(false, Some(&last.witness)).unwrap();
    assert!(last.witness.lag.is_none() && last.witness.printed == s.party);
    let partner = s.party.members[2].as_mut().unwrap();
    partner.hp += 3;
    partner.max_hp += 3;
    for _ in 0..32 {
        last = s.observed(false, Some(&last.witness)).unwrap();
        assert!(last.rows == initial.rows && last.witness.lag == Some(Lag::Health(2)));
    }
    // The marker may blink off. A changed map or a torn text upload is
    // never taken from the previous observation.
    put16(&mut s.oam, 1024, 0x200);
    assert!(s.observed(false, Some(&last.witness)).is_some());
    s.bg[0x5000 + SAMPLE] ^= 1;
    assert!(s.observed(false, Some(&last.witness)).is_none());
    s.bg[0x5000 + SAMPLE] ^= 1;
    s.bg[64] ^= 1;
    assert!(s.observed(false, Some(&last.witness)).is_none());
    s.draw([Some(2), Some(3), Some(0), Some(1)]);
    assert!(s.read().unwrap().witness.printed == s.party);
}

#[test]
fn delayed_rows_cannot_cross_identity_floor_order_or_visibility_changes() {
    let mut s = Sample::new();
    s.focus(0);
    let prior = s.read().unwrap().witness;
    let old = s.party;
    s.party.members[2].as_mut().unwrap().level += 1;
    let promoted = s.party;
    for at in [
        WINDOWS + 0xb6,
        BASE + 0x12dcc + 2 * 184 + 0x26,
        BASE + 0x12dcc + 0x26,
        BASE + FOCUS + 0x20,
        BASE + FOCUS + 0x2c,
        BASE + FOCUS + 0x35,
        CELL,
    ] {
        s.ram[at] ^= 1;
        assert!(s.observed(false, Some(&prior)).is_none(), "{at:#x}");
        s.ram[at] ^= 1;
    }
    s.party.floor += 1;
    assert!(s.observed(false, Some(&prior)).is_none());
    s.party = promoted;
    s.party.members[2].as_mut().unwrap().kind += 1;
    assert!(s.observed(false, Some(&prior)).is_none());
    s.party = promoted;
    s.party.members[1].as_mut().unwrap().level += 1;
    assert!(s.observed(false, Some(&prior)).is_none());
    s.party = promoted;
    s.party.members[2].as_mut().unwrap().level += 1;
    assert!(s.observed(false, Some(&prior)).is_none());
    s.party = promoted;
    let held = s.observed(false, Some(&prior)).unwrap().witness;
    s.party = old;
    s.party.members[1].as_mut().unwrap().level += 1;
    assert!(s.observed(false, Some(&held)).is_none());
    s.party = old;
    s.draw([Some(3), Some(2), Some(0), Some(1)]);
    s.party = promoted;
    assert!(s.observed(false, Some(&prior)).is_none());
}

#[test]
fn health_growth_needs_the_focused_nonleader_and_the_verified_pair_of_deltas() {
    let mut s = Sample::new();
    s.focus(0);
    let prior = s.read().unwrap().witness;
    let partner = s.party.members[2].as_mut().unwrap();
    partner.hp += 3;
    partner.max_hp += 3;
    assert!(s.observed(false, Some(&prior)).is_none());
    s.focus(1);
    assert!(s.observed(false, Some(&prior)).is_none());
    s.focus(2);
    assert!(s.observed(false, Some(&prior)).is_some());
    s.party.members[2].as_mut().unwrap().hp -= 1;
    assert!(s.observed(false, Some(&prior)).is_none());
    s.party.members[2].as_mut().unwrap().max_hp -= 1;
    assert!(s.observed(false, Some(&prior)).is_none());
}

#[test]
fn delayed_numbers_must_remain_unique_and_the_current_glyphs_must_decode() {
    let mut s = Sample::new();
    s.focus(0);
    let mut collision = s.party.members[2].unwrap();
    collision.level += 1;
    s.party.members[1] = Some(collision);
    s.draw([Some(2), Some(3), Some(0), Some(1)]);
    let prior = s.read().unwrap().witness;
    s.party.members[2] = Some(collision);
    assert!(s.observed(false, Some(&prior)).is_none());
    s.party = prior.printed;
    s.party.members[1].as_mut().unwrap().level += 1;
    assert!(s.observed(false, Some(&prior)).is_some());
    let at = (113 - 32) / 8 * 64 + (113 - 32) % 8;
    s.ram[BUFFER + at] = 0;
    s.bg[64 + at] = 0;
    assert!(s.observed(false, Some(&prior)).is_none());
}

#[test]
fn leader_heal_checks_the_complete_live_window_including_the_name_column() {
    let mut s = Sample::new();
    s.focus(0);
    let prior = s.read().unwrap().witness;
    let tiles = s.bg[64..64 + TEXT_BYTES].to_vec();
    s.party.members[0].as_mut().unwrap().hp += 1;
    s.draw([Some(2), Some(3), Some(0), Some(1)]);
    s.bg[64..64 + TEXT_BYTES].copy_from_slice(&tiles);
    assert!(s.read().is_none());
    assert!(s.observed(false, Some(&prior)).is_some());
    s.bg[64] ^= 1;
    assert!(s.observed(false, Some(&prior)).is_none());
    s.bg[64] ^= 1;
    s.party.members[0].as_mut().unwrap().hp += 1;
    s.draw([Some(2), Some(3), Some(0), Some(1)]);
    s.bg[64..64 + TEXT_BYTES].copy_from_slice(&tiles);
    assert!(s.observed(false, Some(&prior)).is_none());
}

#[test]
fn a_single_teammate_heal_can_interrupt_the_ram_redraw_for_one_step_only() {
    let mut s = Sample::new();
    s.focus(0);
    let prior = s.read().unwrap().witness;
    s.party.members[1].as_mut().unwrap().hp += 1;
    s.ram[BUFFER + TEXT_BYTES / 2..BUFFER + TEXT_BYTES].fill(0);
    assert!(s.read().is_none());
    let current = s.observed(false, Some(&prior)).unwrap();
    assert!(current.witness.lag == Some(Lag::Heal(1)));
    assert!(s.observed(false, Some(&current.witness)).is_none());
    s.party.members[0].as_mut().unwrap().hp += 1;
    assert!(s.observed(false, Some(&prior)).is_none());
    s.party.members[0].as_mut().unwrap().hp -= 1;
    s.bg[64] ^= 1; // The name is still nonblank, but its pixels have changed.
    assert!(s.observed(false, Some(&prior)).is_none());
}

#[test]
fn return_to_leader_needs_the_previous_promotion_and_a_complete_queued_marker() {
    let mut s = Sample::new();
    s.focus(2);
    put16(&mut s.ram, CELL + 20, 3);
    for i in 0..16 {
        let at = SAMPLE + (i / 4) * 8 + i % 4 + 4;
        s.ram[BASE + MAP + at] = 14;
        s.bg[0x5000 + at] = 14;
    }
    let old = s.read().unwrap().witness;
    let partner = s.party.members[2].as_mut().unwrap();
    partner.hp += 3;
    partner.max_hp += 3;
    let promoted = s.observed(false, Some(&old)).unwrap().witness;
    s.focus(0);
    s.ram[BASE + FOCUS + 0x3c..BASE + FOCUS + 0x44].fill(0xff);
    s.ram[BASE + FLAGS + 1] = 1;
    for i in 0..16 {
        let at = SAMPLE + (i / 4) * 8 + i % 4 + 4;
        if 0x6ff6 & (1 << i) != 0 {
            s.ram[BASE + MAP + at] = 2;
        }
    }
    assert!(s.observed(true, Some(&old)).is_none());
    let returning = s.observed(true, Some(&promoted)).unwrap().witness;
    s.ram[BUFFER..BUFFER + TEXT_BYTES].fill(0);
    assert!(s.observed(true, Some(&returning)).is_some());
    for at in [CELL + 20, BASE + FLAGS + 1, BASE + FOCUS + 0x40] {
        s.ram[at] ^= 1;
        assert!(s.observed(true, Some(&returning)).is_none());
        s.ram[at] ^= 1;
    }
    s.ram[BASE + MAP + SAMPLE + 5] = 14;
    assert!(s.observed(true, Some(&returning)).is_none());
}

fn column(s: &mut Sample, ys: [u16; 4]) {
    for (i, y) in ys.iter().enumerate() {
        let at = BASE + 0x12dcc + 184 * i;
        let previous = word(&s.ram, at + 4);
        put32(&mut s.ram, at + 8, previous);
        put16(&mut s.ram, at + 4, 4);
        put16(&mut s.ram, at + 6, *y);
    }
    for y in 5..=10 {
        put16(&mut s.ram, BASE + CELLS + 20 * (y * 56 + 4) + 2, 3);
        let base = ((y - 2) / 2 * 28 + 2) * 64 + (y % 2) * 32;
        for i in 0..16 {
            let at = base + (i / 4) * 8 + i % 4;
            let present = ys[1..].contains(&(y as u16)) && 0x6ff6 & (1 << i) != 0;
            s.ram[BASE + MAP + at] = if present { 6 } else { 14 };
        }
    }
}

#[test]
fn a_distant_marker_requires_a_verified_four_member_step_and_the_exact_mask() {
    let mut s = Sample::new();
    s.focus(0);
    column(&mut s, [6, 7, 8, 10]);
    s.bg[0x5000..0xc000].copy_from_slice(&s.ram[BASE + MAP..BASE + MAP + 0x7000]);
    let prior = s.read().unwrap().witness;
    column(&mut s, [5, 6, 7, 9]);
    // The camera is still on the source. It may also advance before B.
    assert!(s.read().is_none());
    assert!(s.observed(false, Some(&prior)).is_some());
    put16(&mut s.ram, BASE + FOCUS + 2, 5);
    put16(&mut s.ram, BASE + FOCUS + 4, 4);
    put16(&mut s.ram, BASE + FOCUS + 6, 6);
    assert!(s.observed(true, Some(&prior)).is_some());
    for at in [
        BASE + 0x12dcc + 3 * 184 + 10,
        BASE + 0x12dcc + 3 * 184 + 0x26,
        BASE + CELLS + 20 * (10 * 56 + 4) + 2,
        BASE + FOCUS + 6,
    ] {
        s.ram[at] ^= 1;
        assert!(s.observed(true, Some(&prior)).is_none());
        s.ram[at] ^= 1;
    }
    let far = 0x5000 + (4 * 28 + 2) * 64;
    s.bg.swap(far, far + 1); // The pixel count still matches.
    assert!(s.observed(true, Some(&prior)).is_none());
}

#[test]
fn ordinary_stairs_require_both_full_masks_the_occupant_and_the_previous_formation() {
    // At (4, 5), either a follower leaves the stairs or the leader arrives.
    const STAIRS: usize = BASE + 0x40c4 + 0x8c20;
    const TILE: usize = BASE + CELLS + 20 * (5 * 56 + 4);
    const PIXELS: usize = (28 + 2) * 64 + 32;
    let paint = |tiles: &mut [u8]| {
        for i in 0..16 {
            tiles[PIXELS + (i / 4) * 8 + i % 4] = if 0xf99f & (1 << i) != 0 { 5 } else { 14 };
        }
    };
    for leaving in [true, false] {
        let mut s = Sample::new();
        s.focus(0);
        put16(&mut s.ram, STAIRS, 4);
        put16(&mut s.ram, STAIRS + 2, 5);
        put16(&mut s.ram, TILE, 0x201);
        column(&mut s, if leaving { [6, 5, 7, 8] } else { [6, 7, 8, 9] });
        if !leaving {
            paint(&mut s.ram[BASE + MAP..]);
        }
        s.bg[0x5000..0xc000].copy_from_slice(&s.ram[BASE + MAP..BASE + MAP + 0x7000]);
        let prior = s.read().unwrap().witness;
        if leaving {
            column(&mut s, [7, 6, 8, 9]);
            paint(&mut s.ram[BASE + MAP..]);
        } else {
            column(&mut s, [5, 6, 7, 8]);
            ptr(&mut s.ram, TILE + 12, BASE + 0x12dcc);
        }
        put16(&mut s.ram, BASE + FOCUS + 2, if leaving { 7 } else { 5 });
        put16(&mut s.ram, BASE + FOCUS + 4, 4);
        put16(&mut s.ram, BASE + FOCUS + 6, 6);
        put16(&mut s.ram, BASE + FOCUS + 8, (-20_i16) as u16);
        put16(&mut s.ram, BASE + FOCUS + 10, 52);
        assert!(s.observed(true, Some(&prior)).is_some());
        assert!(s.read_at(true).is_none());
        assert!(s.observed(false, Some(&prior)).is_none());
        for at in [
            STAIRS,
            TILE,
            TILE + 2,
            TILE + 12,
            TILE + 16,
            BASE + 0x12dcc + 184 + 0x26,
        ] {
            s.ram[at] ^= 1;
            assert!(
                s.observed(true, Some(&prior)).is_none(),
                "{leaving} {at:#x}"
            );
            s.ram[at] ^= 1;
        }
        for i in 0..16 {
            let at = PIXELS + (i / 4) * 8 + i % 4;
            s.ram[BASE + MAP + at] ^= 1;
            assert!(s.observed(true, Some(&prior)).is_none());
            s.ram[BASE + MAP + at] ^= 1;
            s.bg[0x5000 + at] ^= 1;
            assert!(s.observed(true, Some(&prior)).is_none());
            s.bg[0x5000 + at] ^= 1;
        }
        // A shifted 12-pixel pattern or modified negative space is invalid.
        if leaving {
            s.ram.swap(BASE + MAP + PIXELS, BASE + MAP + PIXELS + 9);
        } else {
            s.bg.swap(0x5000 + PIXELS, 0x5000 + PIXELS + 9);
        }
        assert!(s.observed(true, Some(&prior)).is_none());
    }
}

#[test]
fn a_heal_before_text_redraw_requires_the_healed_member_to_be_moving() {
    let mut s = Sample::new();
    s.focus(0);
    column(&mut s, [6, 7, 8, 9]);
    s.bg[0x5000..0xc000].copy_from_slice(&s.ram[BASE + MAP..BASE + MAP + 0x7000]);
    let prior = s.read().unwrap().witness;
    s.party.members[1].as_mut().unwrap().hp += 1;
    assert!(s.observed(false, Some(&prior)).is_none());
    column(&mut s, [5, 7, 8, 6]); // The last step is too large.
    assert!(s.observed(false, Some(&prior)).is_none());
    column(&mut s, [6, 7, 8, 9]);
    column(&mut s, [5, 6, 8, 9]); // Valid exchange, but a stationary member heals.
    s.party.members[1].as_mut().unwrap().hp -= 1;
    s.party.members[3].as_mut().unwrap().hp += 1;
    assert!(s.observed(false, Some(&prior)).is_none());
    s.party.members[1].as_mut().unwrap().hp += 1;
    s.party.members[3].as_mut().unwrap().hp -= 1;
    column(&mut s, [6, 7, 8, 9]);
    column(&mut s, [5, 6, 7, 8]);
    assert!(s.read().is_none());
    let held = s.observed(false, Some(&prior)).unwrap().witness;
    assert!(held.lag == Some(Lag::Heal(1)));
    assert!(s.observed(false, Some(&held)).is_none());
    // One missing exchange pixel invalidates the reservation.
    s.ram[BASE + MAP + SAMPLE + 1] = 14;
    assert!(s.observed(false, Some(&prior)).is_none());
}
