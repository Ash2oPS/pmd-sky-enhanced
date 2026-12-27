use super::*;

// Synthetic constellation. Both map rings wrap in both axes.
const CENTERS: [(u16, u16); 5] = [(11, 15), (35, 39), (75, 23), (95, 79), (43, 91)];

struct Sample {
    ram: Vec<u8>,
    io: Vec<u8>,
    oam: Vec<u8>,
    bg: Vec<u16>,
}

fn put(data: &mut [u8], at: usize, value: u16) {
    data[at..at + 2].copy_from_slice(&value.to_le_bytes());
}

impl Sample {
    fn new() -> Self {
        let mut s = Self {
            ram: vec![0; 0x400000],
            io: vec![0; 0x1100],
            oam: vec![0; 2048],
            bg: vec![0; 0x10000],
        };
        s.ram[GROUP] = 13;
        s.ram[TOP_OPTION] = 3;
        for (reg, value) in [
            (0x242, 0x8384),
            (0x248, 0x8282),
            (0x304, 0x0200),
            (0x1000, 0x1f10),
            (0x1002, 0x40a1),
            (0x1008, 0x1a80),
            (0x100a, 0x1b8d),
            (0x100c, 0x5c12),
            (0x100e, 0x5e1b),
            (0x1018, 509),
            (0x101a, 253),
            (0x101c, 509),
            (0x101e, 253),
            (0x1050, 0x3f40),
            (0x1052, 0x0808),
        ] {
            put(&mut s.io, reg, value);
        }
        for at in (1024..2048).step_by(8) {
            put(&mut s.oam, at, 0x200);
        }
        s.object(0, 60, 0x8000 | 96, 0x0800);
        for (i, (x, y)) in CENTERS.into_iter().enumerate() {
            s.object(i + 1, y - 4, x - 4, 0x1807);
            s.place(i, x + 13, y + 21);
        }
        s.bg[0xe000 / 2..0xf000 / 2].fill(0xd005);
        s.bg[0xf000 / 2..0x10000 / 2].fill(0x6004);
        s.bg[0x10000 / 2 + 5 * 16] = 1;
        s.bg[0x18000 / 2 + 4 * 16] = 2;
        s
    }

    fn object(&mut self, slot: usize, a: u16, b: u16, c: u16) {
        let at = 1024 + slot * 8;
        put(&mut self.oam, at, a);
        put(&mut self.oam, at + 2, b);
        put(&mut self.oam, at + 4, c);
    }

    fn place(&mut self, slot: usize, x: u16, y: u16) {
        let at = PLACEMENTS + slot * 8;
        put(&mut self.ram, at, MAIN_MAP);
        put(&mut self.ram, at + 2, u16::MAX);
        put(&mut self.ram, at + 4, x);
        put(&mut self.ram, at + 6, y);
    }

    fn test(&self) -> bool {
        let mut calls = 0;
        let result = world_map(&self.ram, &self.io, &self.oam, |at| {
            calls += 1;
            assert!(at < 0x20000 && at & 1 == 0);
            self.bg[at / 2]
        });
        assert!(calls <= 64 + 2 * 768 + 4 * 33 * 25);
        result
    }
}

#[test]
fn accepts_a_unique_offset_and_ignores_duplicate_destinations() {
    let mut s = Sample::new();
    assert!(s.test());
    s.place(RECORDS - 1, CENTERS[0].0 + 13, CENTERS[0].1 + 21);
    s.oam[..1024].fill(255);
    s.object(1, 0x200, 0, 0);
    assert!(s.test());
    s.object(2, 0x200, 0, 0);
    assert!(!s.test());
}

#[test]
fn rejects_two_valid_offsets_and_mismatched_fine_scroll() {
    let mut s = Sample::new();
    for (i, (x, y)) in CENTERS.into_iter().enumerate() {
        s.place(30 + i, x + 77, y + 21);
    }
    assert!(!s.test());
    let mut s = Sample::new();
    s.io[0x1018] ^= 1;
    s.io[0x101c] ^= 1;
    assert!(!s.test());
}

#[test]
fn rejects_unproved_missing_or_malformed_placements() {
    let mut s = Sample::new();
    for (offset, value) in [(0, MAIN_MAP + 1), (2, 3), (4, 513), (6, 17), (6, 512)] {
        let old = half(&s.ram, PLACEMENTS + offset);
        put(&mut s.ram, PLACEMENTS + offset, value);
        assert!(!s.test());
        put(&mut s.ram, PLACEMENTS + offset, old);
    }
    s.ram[PLACEMENTS..PLACEMENTS + 8 * RECORDS].fill(0);
    assert!(!s.test());
}

#[test]
fn rejects_extra_objects_clipping_duplicates_and_other_marker_types() {
    let mut s = Sample::new();
    for (slot, a, b, c) in [
        (0, 0x200, 0x8000, 0x0800),
        (0, 0, 0x8000 | 225, 0x0800),
        (1, 140, 500, 0x1807),
        (1, 186, 30, 0x1807),
        (1, 0x100, 30, 0x1807),
        (1, 35, 31, 0x1807),
        (2, 35, 31, 0x1808),
        (127, 0, 0, 0),
    ] {
        let backup = s.oam.clone();
        s.object(slot, a, b, c);
        assert!(!s.test());
        s.oam = backup;
    }
}

#[test]
fn rejects_commands_cutscenes_transitions_and_screen_swap_before_reading_bg() {
    let mut s = Sample::new();
    for index in [GROUP, TOP_OPTION, WORLD_MODE] {
        s.ram[index] ^= 1;
        assert!(!world_map(&s.ram, &s.io, &s.oam, |_| unreachable!()));
        s.ram[index] ^= 1;
    }
    for (index, mask) in [
        (0x242, 0x80),
        (0x243, 7),
        (0x248, 1),
        (0x249, 0x80),
        (0x305, 0x80),
        (0x305, 2),
        (0x1000, 0x80),
        (0x100c, 4),
        (0x1010, 1),
        (0x101a, 1),
        (0x1050, 4),
        (0x1054, 2),
        (0x106d, 0x80),
    ] {
        s.io[index] ^= mask;
        assert!(!world_map(&s.ram, &s.io, &s.oam, |_| unreachable!()));
        s.io[index] ^= mask;
    }
}

#[test]
fn rejects_stale_text_and_missing_visible_tiles_even_on_the_last_pixel() {
    let mut s = Sample::new();
    for at in [0x3e, 0xc03e, 0xd000, 0xd5fe, 0xd800, 0xddfe] {
        s.bg[at / 2] = 1;
        assert!(!s.test());
        s.bg[at / 2] = 0;
    }
    for at in [
        0xeffe,
        0xfffe,
        0xe000 + (23 * 32 + 31) * 2,
        0xf000 + (23 * 32 + 31) * 2,
        0x10000 + 5 * 32,
        0x18000 + 4 * 32,
    ] {
        let old = s.bg[at / 2];
        s.bg[at / 2] = 0;
        assert!(!s.test());
        s.bg[at / 2] = old;
    }
    s.bg[0xe000 / 2] ^= 1 << 12;
    assert!(!s.test());
}

#[test]
fn truncated_views_never_reach_the_tile_reader() {
    let s = Sample::new();
    for (ram, io, oam) in [
        (0, 0, 0),
        (WORLD_MODE + 3, s.io.len(), 2048),
        (s.ram.len(), 0x106d, 2048),
        (s.ram.len(), s.io.len(), 2047),
    ] {
        assert!(!world_map(
            &s.ram[..ram],
            &s.io[..io],
            &s.oam[..oam],
            |_| { unreachable!() }
        ));
    }
}
