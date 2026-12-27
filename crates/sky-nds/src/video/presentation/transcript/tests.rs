use super::*;

const TABLE: usize = 0x2a_921c;
const FONT: usize = 0x18_0000;

fn half(bytes: &mut [u8], offset: usize, n: u16) {
    bytes[offset..offset + 2].copy_from_slice(&n.to_le_bytes());
}

fn word(bytes: &mut [u8], offset: usize, n: u32) {
    bytes[offset..offset + 4].copy_from_slice(&n.to_le_bytes());
}

struct TestFrame {
    ram: Vec<u8>,
    io: [u8; 0x1100],
    memory: Memory,
}

impl TestFrame {
    fn new() -> Self {
        let mut ram = vec![0; 0x40_0000];
        let mut io = [0; 0x1100];
        let mut memory = Memory::new();
        memory.assign(0, 0x81);
        memory.assign(2, 0x84);
        word(&mut io, 0, 0xc021_1f18);
        word(&mut io, 0x1000, 0x40a1_1f10);
        half(&mut io, 0x304, 0x20f);
        half(&mut io, 0xa, 0x1b80);
        half(&mut io, 0x1008, 0x1a80);
        half(&mut io, 0x100a, 0x1b8d);
        word(&mut ram, 0xa_fad4, 13);
        ram[0xb_05a8] = 1;
        word(&mut ram, 0x2a_839c, 0x0200_0000 + FONT as u32);
        word(&mut ram, 0x2a_8394, 0x0200_0004 + FONT as u32);
        word(&mut ram, FONT, 231);
        for i in 0..231 {
            let p = FONT + 4 + 28 * i;
            let code = if i < 224 {
                32 + i as u16
            } else {
                0x8100 + i as u16
            };
            half(&mut ram, p, code);
            ram[p + 2] = 4;
            ram[p + 3] = 2;
            if code == 0xe9 {
                for (j, mask) in [5, 4, 3, 7].into_iter().enumerate() {
                    ram[p + 4 + j * 2] = mask;
                }
            }
        }
        Self { ram, io, memory }
    }

    fn map(&mut self, engine: usize, base: usize, x: usize, y: usize, value: u16) {
        let at = 0x0600_0000 + engine * 0x20_0000 + base + 64 * y + 2 * x;
        for (i, b) in value.to_le_bytes().into_iter().enumerate() {
            self.memory.store(true, (at + i) as u32, b);
        }
    }

    // Panel data, tile map and context are independent witnesses.
    fn panel(&mut self, id: usize, kind: Kind, rect: [u8; 4], tile: u16, depth: u16) {
        let (callback, style, engine) = match kind {
            Kind::ParentMenu => (0x0202_aef0, -1i8, 0),
            Kind::Controls => (0x0203_0204, -1, 1),
            Kind::Rank => (0x022f_f944, -1, 0),
            Kind::Text => (0x0202_fd50, -8, 0),
            _ => unreachable!(),
        };
        let [x, y, w, h] = rect.map(usize::from);
        let ctx = 0x21_0000 + id * 0x400;
        let s = TABLE + id * 224;
        let slot = &mut self.ram[s..s + 224];
        slot[4..8].copy_from_slice(&rect);
        slot[8] = engine as u8;
        slot[9] = style as u8;
        slot[0xb4] = match kind {
            Kind::Rank => 1,
            Kind::Text => 0,
            _ => 3,
        };
        slot[0xb6] = 2;
        word(slot, 0, callback);
        word(slot, 0xc, 0x0200_0000 + ctx as u32);
        word(slot, 0x14, 0x0210_0000 + id as u32 * 0x10000);
        word(
            slot,
            0x18,
            0x0600_0000 + engine as u32 * 0x20_0000 + 64 * u32::from(tile),
        );
        word(slot, 0x1c, (w * h * 64) as u32);
        for (off, value) in [
            (0x12, tile),
            (0x30, tile),
            (0x70, 2),
            (0xb0, 6),
            (0x9e, depth),
            (0x5e, if engine == 1 { 9 } else { depth + 1 }),
        ] {
            half(slot, off, value);
        }
        if engine == 0 {
            let [l, t, a, b] = rect.map(|n| 8 * u16::from(n));
            for (off, values) in [
                (0x34, [l - 1, t - 2, a + 2, b + 6]),
                (0x74, [l - 8, t - 8, a + 16, b + 16]),
            ] {
                for (i, n) in values.into_iter().enumerate() {
                    half(slot, off + 2 * i, n);
                }
            }
        }
        if kind == Kind::ParentMenu {
            word(slot, 0xbc, 1);
            word(slot, 0xc4, (8 * x) as u32);
            word(slot, 0xc8, (8 * y + 15) as u32);
            for (off, value) in [
                (0, callback),
                (0xb8, 1),
                (0xbc, 14 << 8),
                (0xc0, 1),
                (0xc4, 2),
                (0xc8, 2),
                (0xd4, 2),
            ] {
                word(&mut self.ram, ctx + off, value);
            }
        }
        for j in 0..h {
            for i in 0..w {
                let base = if engine == 0 { 0xd800 } else { 0xd000 };
                self.map(engine, base, x + i, y + j, tile + (j * w + i) as u16);
            }
        }
        if engine == 1 {
            for j in 0..h + 2 {
                for i in 0..w + 2 {
                    let row = usize::from(j > 0) + usize::from(j > h);
                    let col = usize::from(i > 0) + usize::from(i > w);
                    let n = [[2, 3, 4], [5, 1, 6], [7, 8, 9]][row][col];
                    self.map(1, 0xd800, x + i - 1, y + j - 1, 0x5000 | n);
                }
            }
        }
    }

    fn mark(&mut self, id: usize, x: usize, y: usize, index: u8) {
        let s = TABLE + id * 224;
        let engine = usize::from(self.ram[s + 8]);
        let width = usize::from(self.ram[s + 6]);
        let tile = usize::from(self.ram[s + 0x12]) + usize::from(self.ram[s + 0x13]) * 256;
        let start = 0x0600_0000 + engine * 0x20_0000;
        let rows = [5, 4, 3, 7, 0];
        for (j, &mask) in rows.iter().enumerate() {
            for i in 0..4 {
                let lit = mask & (1 << i) != 0;
                let shade =
                    (i > 0 && mask & (1 << (i - 1)) != 0) || (j > 0 && rows[j - 1] & (1 << i) != 0);
                let value = if lit {
                    index
                } else if shade {
                    19
                } else {
                    0
                };
                let (u, v) = (x + i, y + j);
                let at = start + 64 * (tile + v / 8 * width + u / 8) + 8 * (v % 8) + u % 8;
                self.memory.store(true, at as u32, value);
            }
        }
    }

    fn pair() -> Self {
        let mut f = Self::new();
        f.panel(1, Kind::ParentMenu, [2, 2, 5, 5], 37, 25);
        f.panel(0, Kind::Controls, [4, 3, 6, 4], 61, 10);
        f.mark(1, 7, 6, 23);
        f.mark(0, 15, 7, 25);
        f
    }

    fn read(&self, t: &mut Transcript) {
        t.sample(&self.ram, &self.io, &self.memory);
    }
}

#[test]
fn empty_valid_and_missing_frames_have_distinct_status() {
    let ram = vec![0; 0x40_0000];
    let io = [0; 0x1100];
    let memory = Memory::new();
    let mut transcript = Transcript::new();
    assert!(!transcript.complete(0));
    transcript.sample(&ram, &io, &memory);
    assert!(transcript.complete(0) && transcript.complete(1));
    assert!(!transcript.complete(2));
    assert!(transcript.windows().is_empty());
    transcript.sample(&ram[..256], &io, &memory);
    assert!(!transcript.complete(0) && !transcript.complete(1));
    assert!(transcript.windows().is_empty());
}

#[test]
fn both_planes_cross_tile_boundaries_and_screen_swap_keeps_ownership() {
    let mut f = TestFrame::pair();
    let mut t = Transcript::default();
    f.read(&mut t);
    let [a, b] = t.windows() else {
        panic!("expected two active windows")
    };
    assert_eq!((a.engine, a.layer, a.top, a.id), (0, 1, false, 1));
    assert_eq!((b.engine, b.layer, b.top, b.id), (1, 0, true, 0));
    assert_eq!(a.focus, Some(Focus::Active));
    assert_eq!(a.cursor, Some((16, 31)));
    assert_eq!(a.menu.unwrap().selected, 1);
    assert!(b.menu.is_none());
    for (record, x, y, index) in [(a, 23, 22, 23), (b, 47, 31, 25)] {
        assert_eq!(record.status, Status::Exact);
        let [point] = t.glyphs(record) else {
            panic!("expected one glyph")
        };
        assert_eq!((point.x, point.y, point.color), (x, y, index));
        assert_eq!(point.unicode, 'é');
        assert_eq!(point.argb, None);
    }
    half(&mut f.io, 0x304, 0x820f);
    f.read(&mut t);
    assert!(t.windows()[0].top && !t.windows()[1].top);
}

#[test]
fn separate_extended_palette_slots_and_standard_palettes_do_not_alias() {
    let mut f = TestFrame::pair();
    let mut t = Transcript::new();
    f.memory.assign(4, 0x80);
    f.memory.assign(7, 0x80);
    for (base, slot, index, color) in [
        (0x80000, 0, 23, 0x7c00),
        (0x80000, 1, 23, 0x001f),
        (0x98000, 0, 25, 0x03e0),
        (0x98000, 1, 25, 0x7fff),
    ] {
        f.memory.capture(base + slot * 8192 + 2 * index, color);
    }
    f.memory.assign(4, 0x84);
    f.memory.assign(7, 0x82);
    let colors = |t: &Transcript| [0, 1].map(|i| t.glyphs(&t.windows()[i])[0].argb);
    f.read(&mut t);
    assert_eq!(colors(&t), [Some(0xffff0000), Some(0xff00ff00)]);
    f.io[3] &= !0x40;
    f.io[0x1003] &= !0x40;
    f.memory.store(true, 0x0500_0000 + 2 * 23 + 1, 0x7c);
    f.read(&mut t);
    assert_eq!(colors(&t), [Some(0xff0000ff), Some(0xff000000)]);
}

#[test]
fn embedded_child_never_exposes_overwritten_parent_cells() {
    let mut f = TestFrame::new();
    f.panel(3, Kind::Rank, [2, 17, 28, 5], 5, 19);
    f.panel(4, Kind::Text, [3, 18, 4, 4], 220, 17);
    f.mark(3, 11, 9, 23);
    f.mark(3, 64, 5, 29);
    f.mark(4, 5, 3, 30);
    let mut t = Transcript::new();
    f.read(&mut t);
    let [parent, child] = t.windows() else {
        panic!("expected embedded panel")
    };
    assert_eq!(child.parent, Some(parent.id));
    assert_eq!(t.glyphs(parent).len(), 1);
    assert_eq!(t.glyphs(parent)[0].color, 29);
    // A letter-shaped mark is not a trusted rank badge.
    assert_eq!(child.status, Status::Rejected);
    assert!(t.glyphs(child).is_empty());
    for i in 0..1024 {
        f.memory.store(
            true,
            0x0600_0000 + 220 * 64 + i,
            if i % 3 == 0 { 49 + (i % 15) as u8 } else { 0 },
        );
    }
    f.read(&mut t);
    let [parent, child] = t.windows() else {
        panic!("expected embedded panel")
    };
    assert_eq!(child.status, Status::NonText);
    assert!(t.glyphs(child).is_empty());
    assert_eq!(t.glyphs(parent).len(), 1);
    assert_eq!(t.glyphs(parent)[0].color, 29);
}

#[test]
fn graphical_confirmation_badge_does_not_use_palette_zero() {
    let mut f = TestFrame::new();
    word(&mut f.ram, 0xa_fad4, 4);
    f.panel(0, Kind::Text, [2, 2, 28, 14], 5, 19);
    f.ram[TABLE + 9] = (-2i8) as u8;
    f.ram[TABLE + 0xb4] = 3;
    f.panel(1, Kind::Text, [3, 14, 2, 2], 405, 13);
    f.ram[TABLE + 224 + 9] = (-9i8) as u8;
    half(&mut f.ram, TABLE + 224 + 0x30, 0x1000 | 405);
    for j in 0..2 {
        for i in 0..2 {
            f.map(
                0,
                0xd800,
                3 + i,
                14 + j,
                0x1000 | (405 + (j * 2 + i) as u16),
            );
        }
    }
    // Both the hidden parent and the badge would spell a valid character
    // if their indices were read as ordinary text.
    f.mark(0, 10, 99, 23);
    f.mark(0, 64, 5, 29);
    f.mark(1, 5, 4, 30);
    let mut t = Transcript::new();
    f.read(&mut t);
    let [parent, badge] = t.windows() else {
        panic!("expected a confirmation badge")
    };
    assert_eq!(badge.parent, Some(parent.id));
    assert_eq!(t.glyphs(parent).len(), 1);
    assert_eq!(t.glyphs(parent)[0].color, 29);
    assert_eq!(badge.status, Status::NonText);
    assert!(t.glyphs(badge).is_empty());
    f.io[3] &= !0x40;
    f.read(&mut t);
    assert!(!t.complete(0));
}

#[test]
fn invalid_tile_map_only_removes_the_affected_engine() {
    let mut f = TestFrame::pair();
    let mut t = Transcript::new();
    f.map(0, 0xd800, 2, 2, 0x1000 | 37);
    f.read(&mut t);
    assert!(!t.complete(0) && t.complete(1));
    let [b] = t.windows() else {
        panic!("expected engine B only")
    };
    assert_eq!((b.engine, b.status), (1, Status::Exact));
    f.map(0, 0xd800, 2, 2, 37);
    f.map(1, 0xd800, 3, 2, 0);
    f.read(&mut t);
    assert!(t.complete(0) && !t.complete(1));
    let [a] = t.windows() else {
        panic!("expected engine A only")
    };
    assert_eq!((a.engine, a.status), (0, Status::Exact));
}

#[test]
fn missing_font_and_full_occlusion_never_return_old_text() {
    let mut f = TestFrame::pair();
    let mut t = Transcript::new();
    f.read(&mut t);
    assert_eq!(t.glyphs.len(), 2);
    for (offset, value) in [
        (0x6c, 0x8010),
        (0x6c, 0x4010),
        (0x50, 0x42),
        (0x50, 0x82),
        (0x0, 0x3f18),
    ] {
        let prior = f.io;
        half(&mut f.io, offset, value);
        half(&mut f.io, 0x54, 16);
        f.read(&mut t);
        assert!(t.complete(0));
        assert_eq!(t.windows()[0].status, Status::Rejected);
        assert!(t.glyphs(&t.windows()[0]).is_empty());
        assert_eq!(t.windows()[1].status, Status::Exact);
        f.io = prior;
    }
    f.ram[FONT] = 0;
    f.read(&mut t);
    assert!(t.complete(0) && t.complete(1));
    assert!(t.windows().iter().all(|w| w.status == Status::Rejected));
    assert!(t.glyphs.is_empty());
}

#[test]
fn borrowed_windows_cannot_index_another_reader_and_buffers_are_reused() {
    let f = TestFrame::pair();
    let mut t = Transcript::new();
    let mut other = Transcript::new();
    let allocations = (t.records.as_ptr(), t.glyphs.as_ptr(), t.scratch.as_ptr());
    f.read(&mut other);
    for _ in 0..4 {
        f.read(&mut t);
        let a = &t.windows()[0];
        assert!(other.glyphs(a).is_empty());
        assert_eq!(t.glyphs(a).len(), 1);
        assert!(t.scratch.iter().all(|g| *g == letters::Glyph::default()));
        t.clear();
        assert!(t.windows().is_empty() && t.glyphs.is_empty());
        assert!(!t.complete(0) && !t.complete(1));
        assert_eq!(
            allocations,
            (t.records.as_ptr(), t.glyphs.as_ptr(), t.scratch.as_ptr())
        );
    }
}

#[test]
fn oversized_window_and_full_output_refuse_without_reallocation() {
    let mut f = TestFrame::new();
    f.panel(1, Kind::ParentMenu, [2, 2, 28, 20], 1, 25);
    for row in 0..10 {
        for column in 0..56 {
            f.mark(1, 4 * column, 2 + 13 * row, 23);
        }
    }
    let mut t = Transcript::new();
    f.read(&mut t);
    assert_eq!(t.windows()[0].status, Status::Rejected);
    assert!(t.glyphs.is_empty());
    assert!(t.scratch.iter().all(|g| *g == letters::Glyph::default()));
    let f = TestFrame::pair();
    let data = windows::Windows::read(
        &f.ram,
        &f.io,
        |p| f.memory.half(BG[0], p),
        |p| f.memory.half(BG[1], p),
    );
    let font = letters::Letters::read(&f.ram).unwrap();
    let first = data.iter().next().unwrap();
    let mut record = Window::from(first);
    t.glyphs.resize(GLYPHS, Glyph::default());
    let capacity = t.glyphs.capacity();
    t.decode(first, None, &mut record, &font, &f.io, &f.memory);
    assert_eq!(record.status, Status::Rejected);
    assert_eq!(t.glyphs.len(), GLYPHS);
    assert_eq!(t.glyphs.capacity(), capacity);
    assert!(t.scratch.iter().all(|g| *g == letters::Glyph::default()));
}
