use super::*;

const LIST: u32 = 0x0202_aef0;
const TEXT: u32 = 0x0202_fd50;
const BAG: u32 = 0x022b_d7b4;
const RANK: u32 = 0x022f_f944;
const CONTROLS: u32 = 0x0203_0204;
const DIALOGUE: u32 = 0x0202_f77c;
const ADVANCED: u32 = 0x0203_0ddc;

fn put16(b: &mut [u8], at: usize, n: u16) {
    b[at..at + 2].copy_from_slice(&n.to_le_bytes());
}
fn put32(b: &mut [u8], at: usize, n: u32) {
    b[at..at + 4].copy_from_slice(&n.to_le_bytes());
}
fn slot(id: usize) -> usize {
    TABLE + id * STRIDE
}
fn ctx(id: usize) -> usize {
    0x21_0000 + id * 0x200
}

struct Frame {
    ram: Vec<u8>,
    io: Vec<u8>,
    bg: [Vec<u8>; 2],
}

impl Frame {
    fn new() -> Self {
        let mut f = Self {
            ram: vec![0; 0x40_0000],
            io: vec![0; 0x1018],
            bg: std::array::from_fn(|_| vec![0; 0xe000]),
        };
        put32(&mut f.ram, GROUP, 13);
        put16(&mut f.io, 0x304, 0x20f);
        put32(&mut f.io, 0, 0xc021_1f18);
        put32(&mut f.io, 0x1000, 0x40a1_1f10);
        put16(&mut f.io, 0xa, 0x1b80);
        put16(&mut f.io, 0x1008, 0x1a80);
        put16(&mut f.io, 0x100a, 0x1b8d);
        f
    }

    fn read(&self) -> Windows {
        Windows::read(
            &self.ram,
            &self.io,
            |i| half(&self.bg[0], i),
            |i| half(&self.bg[1], i),
        )
    }

    fn reject_a(&self) {
        let snapshot = self.read();
        assert!(!snapshot.complete(0));
        assert!(snapshot.iter().all(|w| w.engine != 0));
    }

    fn add(&mut self, id: usize, update: u32, style: i8, rect: [u8; 4], tile: u16, z: u16) {
        let b = usize::from(update == CONTROLS);
        let s = &mut self.ram[slot(id)..slot(id) + STRIDE];
        let [x, y, w, h] = rect.map(usize::from);
        put32(s, 0, update);
        s[4..8].copy_from_slice(&rect);
        s[8] = b as u8;
        s[9] = style as u8;
        put32(s, 12, 0x0200_0000 + ctx(id) as u32);
        put16(s, 0x12, tile);
        put32(s, 0x14, 0x0210_0000 + id as u32 * 0x10000);
        put32(
            s,
            0x18,
            0x0600_0000 + b as u32 * 0x20_0000 + 64 * u32::from(tile),
        );
        put32(s, 0x1c, (w * h * 64) as u32);
        let attr = if style == -9 { 0x1000 } else { 0 };
        put16(s, 0x30, tile | attr);
        put16(s, 0x5e, if b == 0 { z + 1 } else { 9 });
        put16(s, 0x9e, z);
        put16(s, 0x70, 2);
        put16(s, 0xb0, 6);
        s[0xb4] = if matches!(style, -8 | -9) {
            0
        } else if update == RANK {
            1
        } else {
            3
        };
        s[0xb6] = 2;
        if b == 0 {
            let [a, c, d, e] = rect.map(|v| 8 * u16::from(v));
            let back = if style == -4 {
                [a, c, d, e]
            } else {
                [a - 1, c - 2, d + 2, e + 6]
            };
            for (n, v) in back.into_iter().enumerate() {
                put16(s, 0x34 + 2 * n, v);
            }
            for (n, v) in [a - 8, c - 8, d + 16, e + 16].into_iter().enumerate() {
                put16(s, 0x74 + 2 * n, v);
            }
        }
        let base = if b == 0 { 0xd800 } else { 0xd000 };
        for j in 0..h {
            for i in 0..w {
                put16(
                    &mut self.bg[b],
                    base + (y + j) * 64 + (x + i) * 2,
                    (tile + (j * w + i) as u16) | attr,
                );
            }
        }
        if b == 1 {
            for j in 0..h + 2 {
                for i in 0..w + 2 {
                    let t = match (i, j) {
                        (0, 0) => 2,
                        (0, v) if v == h + 1 => 7,
                        (0, _) => 5,
                        (u, 0) if u == w + 1 => 4,
                        (_, 0) => 3,
                        (u, v) if u == w + 1 && v == h + 1 => 9,
                        (u, _) if u == w + 1 => 6,
                        (_, v) if v == h + 1 => 8,
                        _ => 1,
                    };
                    put16(
                        &mut self.bg[b],
                        0xd800 + (y - 1 + j) * 64 + (x - 1 + i) * 2,
                        0x2000 | t,
                    );
                }
            }
        }
    }

    fn select(&mut self, id: usize, first: u32, step: u32, row: u32, count: u32, marker: u32) {
        let p = slot(id);
        let update = word(&self.ram, p);
        let x = u32::from(self.ram[p + 4]) * 8;
        let y = u32::from(self.ram[p + 5]) * 8;
        put32(&mut self.ram, p + 0xbc, marker);
        put32(&mut self.ram, p + 0xc4, x);
        put32(&mut self.ram, p + 0xc8, y + first + step * row);
        for (off, v) in [
            (0, update),
            (0xb8, first),
            (0xbc, step * 256),
            (0xc0, row),
            (0xc4, count),
            (0xc8, count),
            (0xd0, 0xffff_ffff),
            (0xd4, count),
        ] {
            put32(&mut self.ram, ctx(id) + off, v);
        }
    }

    fn list() -> Self {
        let mut f = Self::new();
        f.add(1, LIST, -1, [2, 2, 7, 9], 1, 25);
        f.select(1, 1, 14, 0, 5, 1);
        f
    }

    fn questionnaire() -> Self {
        let mut f = Self::new();
        put32(&mut f.ram, GROUP, 4);
        f.add(0, TEXT, -2, [2, 2, 28, 14], 1, 25);
        f.add(1, TEXT, -2, [2, 18, 20, 4], 393, 23);
        f.add(2, CONTROLS, -1, [2, 2, 28, 20], 1, 10);
        f.add(3, LIST, -1, [24, 18, 4, 4], 473, 21);
        f.select(3, 2, 14, 0, 2, 1);
        f.add(4, TEXT, -9, [3, 14, 2, 2], 489, 19);
        f
    }

    fn moves(page: u32, anchor_y: u32, actions: u32) -> Self {
        let mut f = Self::new();
        put32(&mut f.ram, GROUP, 14);
        f.add(1, DIALOGUE, -1, [2, 16, 28, 4], 1, 25);
        put32(&mut f.ram, ctx(1), DIALOGUE);
        f.add(2, ADVANCED, -2, [2, 2, 18, 12], 113, 23);
        let child = actions != 0;
        put32(&mut f.ram, slot(2) + 0xbc, if child { 2 } else { 1 });
        put32(&mut f.ram, slot(2) + 0xc4, 16);
        put32(&mut f.ram, slot(2) + 0xc8, anchor_y);
        for (off, value) in [
            (0, ADVANCED),
            (0xb8, 41),
            (0xbc, 14 * 256),
            (0xc4, 1),
            (0xc8, 1),
            (0xcc, page),
            (0xd0, 3),
            (0xd4, 3),
            (0x104, 0x0040_9823),
            (0x1a0, 2),
            (0x1a4, 0x0204_04a4),
            (0x1bc, if child { 7 } else { 3 }),
        ] {
            put32(&mut f.ram, ctx(2) + off, value);
        }
        if child {
            let (height, first) = if actions == 5 { (9, 1) } else { (11, 2) };
            f.add(3, LIST, -1, [22, 2, 8, height], 329, 21);
            f.select(3, first, 14, 0, actions, 1);
        }
        f
    }
}

#[test]
fn empty_and_destroyed_slots_do_not_read_backgrounds() {
    let mut f = Frame::list();
    f.ram[slot(1) + 0xb6] = 0;
    f.ram[slot(1) + 8] = 255;
    let snapshot = Windows::read(&f.ram, &f.io, |_| panic!(), |_| panic!());
    assert!(snapshot.complete(0) && snapshot.complete(1));
    assert!(!snapshot.complete(2));
    assert_eq!(snapshot.iter().count(), 0);
    for (ram, io) in [
        (&f.ram[..TABLE + STRIDE * LIMIT - 1], &f.io[..]),
        (&f.ram[..], &f.io[..0x1017]),
    ] {
        let snapshot = Windows::read(ram, io, |_| panic!(), |_| panic!());
        assert!(!snapshot.complete(0) && !snapshot.complete(1));
    }
}

#[test]
fn list_anchor_follows_selection_without_inferring_text_or_blink() {
    let mut f = Frame::list();
    for row in 0..5 {
        f.select(1, 1, 14, row, 5, 1);
        let w = f.read();
        let v = w.iter().next().unwrap();
        assert_eq!(
            (v.id, v.kind, v.engine, v.layer, v.top),
            (1, Kind::ParentMenu, 0, 1, false)
        );
        assert_eq!(v.content, [16, 16, 56, 72]);
        assert_eq!(v.frame, [8, 8, 72, 88]);
        assert_eq!(v.backdrop, [15, 14, 58, 78]);
        assert_eq!(v.cursor, Some((16, 17 + 14 * row as i32)));
        assert_eq!(v.focus, Some(Focus::Active));
        assert_eq!(v.menu.unwrap().selected, u16::try_from(row).unwrap());
    }
    f.ram[ctx(1)..ctx(1) + 0xd8].fill(0);
    let w = f.read();
    assert!(w.complete(0));
    let v = w.iter().next().unwrap();
    assert!(v.menu.is_none());
    assert_eq!(v.cursor, Some((16, 73)));
}

#[test]
fn move_cursor_and_page_number_are_independent_of_the_internal_one_item_list() {
    for (page, y) in [
        (0, 36),
        (0, 52),
        (0, 68),
        (1, 68),
        (1, 36),
        (1, 52),
        (2, 36),
    ] {
        let f = Frame::moves(page, y, 0);
        let w = f.read();
        assert!(w.complete(0));
        let mut windows = w.iter();
        let details = windows.next().unwrap();
        assert_eq!(details.kind, Kind::Dialogue);
        assert_eq!(details.frame, [8, 120, 240, 48]);
        assert_eq!((details.cursor, details.focus), (None, None));
        let moves = windows.next().unwrap();
        assert_eq!(moves.kind, Kind::AdvancedText);
        assert_eq!(moves.frame, [8, 8, 160, 112]);
        assert_eq!(moves.focus, Some(Focus::Active));
        assert_eq!(moves.cursor, Some((16, y as i32)));
        assert_eq!(moves.menu, None);
        assert!(windows.next().is_none());
    }
    // Synthetic capacity boundary, not a claim about a captured fourth move.
    let mut f = Frame::moves(3, 84, 0);
    for offset in [0xd0, 0xd4] {
        put32(&mut f.ram, ctx(2) + offset, 4);
    }
    assert!(f.read().complete(0));
}

#[test]
fn action_menu_keeps_the_move_cursor_and_supplies_its_own_selection() {
    for (count, first, height) in [(5, 1, 88), (6, 2, 104)] {
        let mut f = Frame::moves(2, 36, count);
        for row in 0..count {
            f.select(3, first, 14, row, count, 1);
            let w = f.read();
            let mut windows = w.iter().skip(1);
            let parent = windows.next().unwrap();
            assert_eq!(parent.focus, Some(Focus::Parent));
            assert_eq!(parent.cursor, Some((16, 36)));
            assert!(parent.menu.is_none());
            let actions = windows.next().unwrap();
            assert_eq!(actions.kind, Kind::ParentMenu);
            assert_eq!(actions.frame, [168, 8, 80, height]);
            assert_eq!(actions.focus, Some(Focus::Active));
            assert_eq!(actions.menu.unwrap().selected, row as u16);
            assert_eq!(actions.cursor, Some((176, (16 + first + row * 14) as i32)));
        }
    }
}

#[test]
fn wrong_move_context_layout_or_focus_never_leaves_a_partial_group() {
    let mut f = Frame::moves(2, 36, 5);
    f.add(0, CONTROLS, -1, [2, 2, 28, 20], 1, 10);
    assert!(f.read().complete(0));
    for at in [
        GROUP,
        slot(1),
        slot(1) + 4,
        slot(1) + 0xbc,
        ctx(1),
        slot(2),
        slot(2) + 4,
        slot(2) + 0xc4,
        slot(2) + 0xc8,
        slot(2) + 0xbc,
        ctx(2),
        ctx(2) + 0xb8,
        ctx(2) + 0xbc,
        ctx(2) + 0xc0,
        ctx(2) + 0xc4,
        ctx(2) + 0xc8,
        ctx(2) + 0xcc,
        ctx(2) + 0xd0,
        ctx(2) + 0xd4,
        ctx(2) + 0x104,
        ctx(2) + 0x1a0,
        ctx(2) + 0x1a4,
        ctx(2) + 0x1a8,
        ctx(2) + 0x1bc,
        ctx(2) + 0x1c3,
        slot(3) + 0xbc,
    ] {
        f.ram[at] ^= 1;
        f.reject_a();
        assert!(f.read().complete(1), "offset {at:#x}");
        f.ram[at] ^= 1;
    }
    for id in 1..=3 {
        f.ram[slot(id) + 0xb6] = 0;
        f.reject_a();
        f.ram[slot(id) + 0xb6] = 2;
    }
    f.select(3, 1, 14, 0, 4, 1);
    f.reject_a();
    f.select(3, 1, 14, 0, 5, 1);
    put32(&mut f.ram, slot(2) + 12, 0x023e_fe40);
    f.reject_a();
}

#[test]
fn move_windows_need_every_live_tile_and_both_depths_before_publication() {
    let mut f = Frame::moves(0, 36, 0);
    for (id, x, y, width, height) in [(1, 2, 16, 28, 4), (2, 2, 2, 18, 12)] {
        for j in 0..height {
            for i in 0..width {
                let at = BG1_MAP + 64 * (j + y) + 2 * (i + x);
                f.bg[0][at] ^= 1;
                f.reject_a();
                f.bg[0][at] ^= 1;
            }
        }
        let z = half(&f.ram, slot(id) + 0x9e);
        put16(&mut f.ram, slot(id) + 0x9e, z - 1);
        put16(&mut f.ram, slot(id) + 0x5e, z);
        f.reject_a();
        put16(&mut f.ram, slot(id) + 0x9e, z);
        put16(&mut f.ram, slot(id) + 0x5e, z + 1);
    }
    assert!(f.read().complete(0));
    f.bg[0].fill(0);
    f.reject_a();
}

#[test]
fn known_callbacks_are_distinct_from_focus_and_are_not_guessed_from_shape() {
    for (update, kind) in [
        (LIST, Kind::ParentMenu),
        (0x0202_b8bc, Kind::SimpleMenu),
        (0x0202_c058, Kind::AdvancedMenu),
        (0x0202_d90c, Kind::OptionsMenu),
        (0x0203_1530, Kind::TeamSelection),
    ] {
        let mut f = Frame::new();
        f.add(19, update, -1, [26, 11, 4, 4], 43, 21);
        f.select(19, 2, 14, 1, 2, 1);
        let w = f.read();
        let v = w.iter().next().unwrap();
        assert_eq!((v.id, v.kind, v.cursor), (19, kind, Some((208, 104))));
        assert_eq!(v.menu.unwrap().selected, 1);
        assert!(v.focus == Some(Focus::Active));
        put32(&mut f.ram, slot(19), 0x0202_b8b8);
        f.reject_a();
    }
}

#[test]
fn inventory_retains_selection_beneath_an_active_child() {
    let mut f = Frame::new();
    f.add(4, BAG, -1, [2, 2, 18, 17], 1, 25);
    f.add(2, LIST, -1, [22, 2, 8, 7], 343, 21);
    f.select(4, 16, 13, 1, 2, 2);
    f.select(2, 0, 14, 0, 4, 1);
    let w = f.read();
    let mut entries = w.iter();
    let bag = entries.next().unwrap();
    let menu = entries.next().unwrap();
    assert_eq!(
        (bag.kind, bag.cursor, bag.focus),
        (Kind::InventoryMenu, Some((16, 45)), Some(Focus::Parent))
    );
    assert_eq!(bag.menu.unwrap().step_q8, 13 * 256);
    assert_eq!(
        (menu.id, menu.cursor, menu.focus),
        (2, Some((176, 16)), Some(Focus::Active))
    );
    put32(&mut f.ram, slot(4) + 0xbc, 1);
    f.reject_a();
    put32(&mut f.ram, slot(4) + 0xbc, 2);
    put32(&mut f.ram, GROUP, 14);
    f.reject_a();
    put32(&mut f.ram, GROUP, 13);
    f.ram[slot(2) + 0xb6] = 0;
    f.reject_a();
}

#[test]
fn validate_pages_and_fractional_stride_against_the_current_anchor() {
    let mut f = Frame::list();
    f.select(1, 1, 14, 2, 3, 1);
    for (off, value) in [(0xbc, 14 * 256 + 128), (0xc8, 5), (0xcc, 2), (0xd4, 13)] {
        put32(&mut f.ram, ctx(1) + off, value);
    }
    f.reject_a();
    put32(&mut f.ram, slot(1) + 0xc8, 46);
    let w = f.read();
    let m = w.iter().next().unwrap().menu.unwrap();
    assert_eq!(
        (m.selected, m.visible, m.capacity, m.page, m.total),
        (2, 3, 5, 2, 13)
    );
    for (off, value) in [
        (0, 0),
        (0, 0x0202_b8bc),
        (0xb8, 99),
        (0xbc, 0),
        (0xc0, 3),
        (0xc4, 0),
        (0xc8, 2),
        (0xc8, 65535),
        (0xcc, 3),
        (0xd4, 12),
        (0xd4, 0x1_0001),
    ] {
        let at = ctx(1) + off;
        let old = word(&f.ram, at);
        put32(&mut f.ram, at, value);
        f.reject_a();
        put32(&mut f.ram, at, old);
    }
}

#[test]
fn only_the_verified_nested_text_can_cover_rank_cells() {
    let mut f = Frame::new();
    f.add(5, RANK, -1, [2, 17, 28, 5], 98, 21);
    f.reject_a();
    f.add(0, TEXT, -8, [3, 18, 4, 4], 238, 19);
    let w = f.read();
    let mut entries = w.iter();
    assert_eq!(entries.next().unwrap().kind, Kind::Rank);
    let nested = entries.next().unwrap();
    assert_eq!(nested.parent, Some(5));
    assert_eq!(nested.frame, nested.content);
    let p = 0xd800 + 18 * 64 + 3 * 2;
    put16(&mut f.bg[0], p, 127);
    f.reject_a();
    put16(&mut f.bg[0], p, 238);
    f.ram[slot(5) + 0xb6] = 0;
    f.reject_a();
}

#[test]
fn controls_use_separate_maps_and_follow_the_physical_screen_swap() {
    let mut f = Frame::list();
    f.add(0, CONTROLS, -1, [2, 2, 28, 20], 1, 10);
    for swap in [false, true] {
        put16(&mut f.io, 0x304, if swap { 0x820f } else { 0x20f });
        let w = f.read();
        assert_eq!(w.iter().count(), 2);
        let controls = w.iter().find(|w| w.kind == Kind::Controls).unwrap();
        assert_eq!(
            (controls.engine, controls.layer, controls.top),
            (1, 0, !swap)
        );
        assert_eq!(controls.frame, [8, 8, 240, 176]);
        assert_eq!(w.iter().find(|w| w.engine == 0).unwrap().top, swap);
    }
    for p in [0xd000 + 2 * 64 + 4, 0xd800 + 64 + 2, 0xd800 + 22 * 64 + 60] {
        f.bg[1][p] ^= 1;
        let w = f.read();
        assert!(w.complete(0) && !w.complete(1));
        assert_eq!(w.iter().count(), 1);
        f.bg[1][p] ^= 1;
    }
}

#[test]
fn mirrored_portrait_requires_both_column_reversal_and_a_flip_on_every_tile() {
    let mut f = Frame::new();
    f.add(0, 0x0202_fa00, -4, [2, 4, 5, 5], 1, 25);
    assert!(!f.read().iter().next().unwrap().flipped);
    for j in 0..5 {
        for i in 0..5 {
            put16(
                &mut f.bg[0],
                0xd800 + (4 + j) * 64 + 2 * (2 + i),
                0x400 + (5 + j * 5 - i) as u16,
            );
        }
    }
    let snapshot = f.read();
    let v = snapshot.iter().next().unwrap();
    assert!(v.flipped);
    assert_eq!(v.content, v.backdrop);
    f.bg[0][0xd800 + 6 * 64 + 9] ^= 4;
    f.reject_a();
}

#[test]
fn corrupt_or_transitional_slots_withhold_only_the_affected_engine() {
    let mut f = Frame::list();
    f.add(0, CONTROLS, -1, [2, 2, 28, 20], 1, 10);
    f.add(2, TEXT, -2, [13, 4, 17, 2], 64, 23);
    for off in [
        4, 5, 6, 7, 9, 0x12, 0x14, 0x18, 0x1c, 0x30, 0x34, 0x5e, 0x70, 0x74, 0x9e, 0xb0, 0xb4, 0xb6,
    ] {
        f.ram[slot(2) + off] ^= 1;
        f.reject_a();
        assert!(f.read().complete(1));
        f.ram[slot(2) + off] ^= 1;
    }
    for value in [1, 3, 255] {
        f.ram[slot(2) + 0xb6] = value;
        f.reject_a();
    }
    f.ram[slot(2) + 0xb6] = 2;
    f.ram[slot(2) + 8] = 2;
    let bad = f.read();
    assert!(!bad.complete(0) && !bad.complete(1));
    assert_eq!(bad.iter().count(), 0);
}

#[test]
fn wrong_maps_scroll_mappings_and_inconsistent_anchors_are_refused() {
    let mut f = Frame::list();
    for (off, mask) in [
        (0, 0x80),
        (0, 8),
        (1, 2),
        (2, 1),
        (3, 1),
        (10, 0x80),
        (11, 1),
        (20, 1),
        (22, 1),
        (0x304, 2),
        (0x304, 4),
    ] {
        f.io[off] ^= mask;
        f.reject_a();
        f.io[off] ^= mask;
    }
    for (off, v) in [
        (0xc, 0x0200_0000),
        (0xc, 0x022a_921c),
        (0xc, 0x023e_fffc),
        (0xc, 0xffff_fffc),
        (0x14, 0x0240_0000),
        (0x14, 0x0210_0001),
        (0x14, 0x023e_fffc),
        (0xbc, 4),
        (0xc4, 17),
        (0xc8, u32::MAX),
    ] {
        let old = word(&f.ram, slot(1) + off);
        put32(&mut f.ram, slot(1) + off, v);
        f.reject_a();
        put32(&mut f.ram, slot(1) + off, old);
    }
    f.bg[0][0xd800 + 64 * 10 + 2 * 8] ^= 1;
    f.reject_a();
}

#[test]
fn no_aliases_ambiguous_depths_or_unexplained_overlap() {
    for (rect, tile, depth) in [
        ([13, 4, 17, 2], 63, 23),
        ([13, 4, 17, 2], 64, 25),
        ([8, 10, 8, 2], 64, 23),
    ] {
        let mut f = Frame::list();
        f.add(2, TEXT, -2, rect, tile, depth);
        f.reject_a();
    }
}

#[test]
fn questionnaire_list_and_options_have_independent_first_row_offsets() {
    for (update, rect, first, count, row, y) in [
        (LIST, [2, 2, 8, 4], 2, 2, 0, 18),
        (LIST, [24, 18, 4, 4], 2, 2, 0, 146),
        (0x0202_b8bc, [23, 2, 7, 6], 3, 3, 0, 19),
        (0x0202_d90c, [2, 2, 25, 20], 17, 9, 2, 61),
        (0x0202_d90c, [2, 2, 16, 6], 17, 2, 0, 33),
    ] {
        let mut f = Frame::new();
        f.add(1, update, -1, rect, 1, 25);
        f.select(1, first, 14, row, count, 1);
        let w = f.read();
        let v = w.iter().next().unwrap();
        assert_eq!(v.cursor, Some((i32::from(rect[0]) * 8, y)));
        assert_eq!(u32::from(v.menu.unwrap().visible), count);
    }
}

#[test]
fn a_transition_in_front_of_a_dialogue_suppresses_the_entire_engine() {
    let mut f = Frame::new();
    f.add(0, 0x0202_fa00, -4, [1, 10, 5, 5], 1, 25);
    f.add(1, 0x0202_f77c, -3, [2, 17, 28, 5], 26, 23);
    f.add(2, 0x0202_b8bc, -1, [26, 11, 4, 4], 166, 21);
    f.select(2, 2, 14, 1, 2, 1);
    f.ram[slot(0) + 0xb6] = 1;
    f.reject_a();
    f.ram[slot(0) + 0xb6] = 2;
    let w = f.read();
    let mut entries = w.iter();
    assert_eq!(entries.next().unwrap().kind, Kind::Portrait);
    assert_eq!(entries.next().unwrap().kind, Kind::Dialogue);
    assert_eq!(entries.next().unwrap().kind, Kind::SimpleMenu);
    put32(&mut f.ram, slot(1) + 0xbc, 4);
    let w = f.read();
    let dialogue = w.iter().nth(1).unwrap();
    assert_eq!(
        (dialogue.focus, dialogue.cursor, dialogue.menu),
        (None, None, None)
    );
}

#[test]
fn changing_key_latches_does_not_invent_a_different_selection() {
    let mut f = Frame::list();
    let w = f.read();
    for pressed in [0, 1, 0x40, 0x80, 0x3ff] {
        put16(&mut f.io, 0x130, 0x3ff ^ pressed);
        assert!(f.read().iter().eq(w.iter()));
    }
}

#[test]
fn mismatched_secondary_plane_fails_independently_of_the_primary_plane() {
    let mut f = Frame::list();
    f.add(0, CONTROLS, -1, [2, 2, 28, 20], 1, 10);
    for offset in [0x1001, 0x1008, 0x1009, 0x100a, 0x1010, 0x1014] {
        f.io[offset] ^= 1;
        let w = f.read();
        assert!(w.complete(0) && !w.complete(1));
        assert_eq!(w.iter().count(), 1);
        f.io[offset] ^= 1;
    }
}

#[test]
fn ground_window_heap_is_valid_only_inside_the_observed_additional_pages() {
    let mut f = Frame::list();
    let pos = 0x36_e000;
    f.ram.copy_within(ctx(1)..ctx(1) + 0xd8, pos);
    put32(&mut f.ram, slot(1) + 12, 0x0200_0000 + pos as u32);
    put32(&mut f.ram, slot(1) + 0x14, 0x0236_9000);
    let w = f.read();
    let list = w.iter().next().unwrap();
    assert_eq!(list.menu.unwrap().visible, 5);
    assert_eq!(list.cursor, Some((16, 17)));
    for group in [0, 4, 14] {
        put32(&mut f.ram, GROUP, group);
        f.reject_a();
    }
    put32(&mut f.ram, GROUP, 13);
    for v in [0x0236_8ffc, 0x0236_9001, 0x0236_fffc] {
        put32(&mut f.ram, slot(1) + 0x14, v);
        f.reject_a();
    }
    put32(&mut f.ram, slot(1) + 0x14, 0x0236_9000);
    put32(&mut f.ram, slot(1) + 12, 0x0236_fffc);
    f.reject_a();
}

#[test]
fn questionnaire_child_obscures_four_cells_using_a_separate_palette() {
    let mut f = Frame::questionnaire();
    let w = f.read();
    assert!(w.complete(0) && w.complete(1));
    assert_eq!(w.iter().count(), 5);
    let child = w.iter().find(|r| r.id == 4).unwrap();
    assert_eq!(
        (child.kind, child.parent, child.tile),
        (Kind::Text, Some(0), 489)
    );
    assert_eq!(child.content, [24, 112, 16, 16]);
    assert_eq!(child.frame, child.content);
    let list = w.iter().find(|r| r.id == 3).unwrap();
    assert_eq!(list.cursor, Some((192, 146)));
    assert_eq!(list.menu.unwrap().selected, 0);
    f.select(3, 2, 14, 1, 2, 1);
    let next = f.read();
    let list = next.iter().find(|r| r.id == 3).unwrap();
    assert_eq!(list.cursor, Some((192, 160)));
    assert_eq!(list.menu.unwrap().selected, 1);
    // A background marker with no foreground list can be a closing menu.
    put32(&mut f.ram, slot(3) + 0xbc, 2);
    f.reject_a();
    assert!(f.read().complete(1));
}

#[test]
fn refuse_a_partial_or_unowned_questionnaire_child() {
    let mut f = Frame::questionnaire();
    let first = 0xd800 + 14 * 64 + 3 * 2;
    for offset in [first, first + 2, first + 64, first + 66] {
        f.bg[0][offset + 1] ^= 0x10;
        f.reject_a();
        f.bg[0][offset + 1] ^= 0x10;
    }
    f.io[3] ^= 0x40;
    f.reject_a();
    f.io[3] ^= 0x40;
    for (at, bits) in [
        (slot(4) + 0x31, 0x10),
        (slot(4) + 0xb4, 1),
        (slot(4) + 4, 1),
        (slot(0) + 0xb6, 2),
        (GROUP, 1),
    ] {
        f.ram[at] ^= bits;
        f.reject_a();
        f.ram[at] ^= bits;
    }
    put16(&mut f.ram, slot(4) + 0x9e, 17);
    put16(&mut f.ram, slot(4) + 0x5e, 18);
    f.reject_a();
}

#[test]
fn all_twenty_slots_and_truncated_heap_are_bounded() {
    let mut f = Frame::new();
    for i in 0..LIMIT {
        f.add(
            i,
            TEXT,
            -2,
            [2 + i as u8, 2, 1, 1],
            1 + i as u16,
            25 - i as u16,
        );
    }
    let full = f.read();
    assert!(full.complete(0));
    assert_eq!(full.iter().count(), 20);
    assert!(size_of::<Windows>() <= 2048);
    f.add(0, TEXT, -2, [2, 2, 1, 1], 1, 25);
    put32(&mut f.ram, slot(0) + 12, 0x0237_1000);
    f.ram.truncate(0x37_1003);
    f.reject_a();
}
