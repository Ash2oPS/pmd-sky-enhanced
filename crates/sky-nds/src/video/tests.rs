//! Public bus-level tests. All data is synthesized from indices and bit fields.
use super::Video;

const PAL: u32 = 0x0500_0000;
const BG: u32 = 0x0600_0000;
const OBJ: u32 = 0x0640_0000;
const LCD: u32 = 0x0680_0000;
const OAM: u32 = 0x0700_0000;
const B: u32 = 0x20_0000;
const RED: u32 = 0xffff_0000;
const BLUE: u32 = 0xff00_00ff;
const GREEN: u32 = 0xff00_ff00;
const BLACK: u32 = 0xff00_0000;
const WHITE: u32 = u32::MAX;

struct Rig {
    hw: Video,
    io: [u8; 8192],
}

impl Rig {
    fn new() -> Self {
        let mut rig = Self {
            hw: Video::new(),
            io: [0; 8192],
        };
        rig.reg(0x304, 0x8203);
        rig.mode(0, 0);
        rig.mode(1, 0);
        for (i, spec) in [0x81, 0x82, 0x84, 0x84].into_iter().enumerate() {
            rig.hw.set_bank(i, spec);
        }
        for i in 0..256 {
            rig.put(OAM + 8 * i, 0x200);
        }
        rig
    }
    fn reg(&mut self, offset: usize, value: u16) {
        self.io[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
        self.hw.notify_io_write(offset);
    }
    fn word(&mut self, offset: usize, value: u32) {
        self.reg(offset, value as u16);
        self.reg(offset + 2, (value >> 16) as u16);
    }
    fn mode(&mut self, engine: usize, bits: u32) {
        self.word(0x1000 * engine, 0x10000 | bits);
    }
    fn put(&mut self, address: u32, data: u16) {
        for (i, value) in data.to_le_bytes().into_iter().enumerate() {
            self.hw.write8(true, address + i as u32, value);
        }
    }
    fn get(&self, address: u32) -> u16 {
        u16::from_le_bytes([
            self.hw.read8(true, address),
            self.hw.read8(true, address + 1),
        ])
    }
    fn sprite(&mut self, index: u32, a: u16, b: u16, c: u16) {
        let addr = OAM + 8 * index;
        self.put(addr, a);
        self.put(addr + 2, b);
        self.put(addr + 4, c);
    }
    fn line(&mut self, y: usize) {
        self.hw.render_line(y, &self.io);
    }
    fn top(&self, y: usize) -> &[u32] {
        &self.hw.screens().0[y * 256..y * 256 + 256]
    }
    fn bottom(&self, y: usize) -> &[u32] {
        &self.hw.screens().1[y * 256..y * 256 + 256]
    }
}

#[test]
fn physical_banks_overlap_broadcast_and_detach_without_copy() {
    let boundaries = [
        0, 0x20000, 0x40000, 0x60000, 0x80000, 0x90000, 0x94000, 0x98000, 0xa0000, 0xa4000,
    ];
    let mut v = Video::new();
    for (i, limits) in boundaries.windows(2).enumerate() {
        let tag = 1 + i as u8;
        v.set_bank(i, 0x80);
        v.write8(true, LCD + limits[0], tag);
        v.write8(true, LCD + limits[1] - 1, !tag);
    }
    for (i, limits) in boundaries.windows(2).enumerate() {
        let tag = 1 + i as u8;
        assert_eq!(v.read8(true, LCD + limits[0]), tag);
        assert_eq!(v.read8(true, LCD + limits[1] - 1), !tag);
    }
    v.set_bank(0, 0x81);
    v.set_bank(1, 0x81);
    assert_eq!(v.read8(true, BG), 3);
    v.write8(true, BG + 0x80000, 37);
    for bank in [0, 1] {
        v.set_bank(bank, 0x80);
        assert_eq!(v.read8(true, LCD + 0x20000 * bank as u32), 37);
    }
    assert_eq!(v.read8(true, BG), 0);
    v.set_bank(0, 0x83);
    assert_eq!(v.read8(true, LCD), 0);
    v.set_bank(0, 0x99);
    assert_eq!(v.read8(true, BG + 0x60000), 37);
}

#[test]
fn arm7_sees_only_c_and_d_in_assigned_slots() {
    let mut v = Video::new();
    for space in [PAL, OAM] {
        v.write8(true, space + 0x7ff, 0x90);
        v.write8(false, space + 0x7ff, 0x41);
        assert_eq!(v.read8(false, space + 0x7ff), 0);
        assert_eq!(v.read8(true, space + 0xfff), 0x90);
    }
    for (bank, value) in [(2, 0x82), (3, 0x8a)] {
        v.set_bank(bank, value);
    }
    assert_eq!(v.vramstat(), 3);
    v.write8(false, BG, 0x35);
    v.write8(false, BG + 0x20000, 0xa4);
    assert_eq!(v.read8(true, BG), 0);
    assert_eq!(v.read8(false, BG + 0x40000), 0x35);
    v.set_bank(3, 0x82);
    assert_eq!(v.read8(false, BG), 0xb5);
    v.set_bank(2, 0x84);
    assert_eq!(v.vramstat(), 2);
    assert_eq!(v.read8(true, BG + B), 0x35);
    v.set_bank(3, 0x84);
    assert_eq!(v.vramstat(), 0);
    assert_eq!(v.read8(true, OBJ + B), 0xa4);
    assert_eq!(v.read8(false, BG), 0);
}

#[test]
fn small_banks_remap_without_crossing_domains() {
    let mut v = Video::new();
    for (bank, control, address) in [
        (4, 0x82, OBJ),
        (5, 0x99, BG + 0x14000),
        (6, 0x92, OBJ + 0x10000),
        (7, 0x81, BG + B),
        (8, 0x81, BG + B + 0x8000),
    ] {
        v.set_bank(bank, control);
        v.write8(true, address + 0x3fff, bank as u8);
    }
    v.set_bank(8, 0x82);
    for (bank, addr) in [
        (4, OBJ),
        (5, BG + 0x14000),
        (6, OBJ + 0x10000),
        (7, BG + B),
        (8, OBJ + B),
    ] {
        assert_eq!(v.read8(true, addr + 0x3fff), bank);
    }
    assert_eq!(v.read8(true, BG + B + 0x8000 + 0x3fff), 0);
}

#[test]
fn panel_order_power_blank_and_master_brightness() {
    let mut r = Rig::new();
    r.put(PAL, 31);
    r.put(PAL + 0x400, 0x7c00);
    r.line(0);
    assert_eq!(r.top(0), [RED; 256]);
    assert_eq!(r.bottom(0), [BLUE; 256]);
    r.reg(0x304, 0x203);
    r.line(1);
    assert_eq!(r.top(1)[0], BLUE);
    assert_eq!(r.bottom(1)[0], RED);
    r.reg(0x6c, 0x801f);
    r.reg(0x106c, 0x4008);
    r.line(2);
    assert_eq!(r.bottom(2)[0], BLACK);
    assert_eq!(r.top(2)[0], 0xff7d7dff);
    r.mode(0, 0x80);
    r.reg(0x304, 0x3);
    r.line(3);
    assert_eq!(r.top(3), [WHITE; 256]);
    assert_eq!(r.bottom(3), [WHITE; 256]);
    r.reg(0x304, 0x8202);
    r.line(4);
    assert_eq!(r.bottom(4), [WHITE; 256]);
    r.hw.render_line(1, &[]);
    r.line(192);
    assert_eq!(r.bottom(1)[0], RED);
}

#[test]
fn sub_scanlines_reuse_only_identical_text_inputs() {
    let mut r = Rig::new();
    let check = |r: &mut Rig, line: usize| {
        r.line(line);
        let expected = [r.top(line).to_vec(), r.bottom(line).to_vec()];
        r.hw.sub.valid.fill(false);
        r.line(line);
        assert_eq!(r.top(line), expected[0]);
        assert_eq!(r.bottom(line), expected[1]);
    };
    r.mode(1, 0x1110);
    r.reg(0x1008, 4);
    r.put(PAL + 1026, 31);
    r.put(BG + B + 16384, 0x0011);
    r.line(0);
    assert_eq!(r.bottom(0)[0], RED);
    // Equal stores must keep the second panel eligible for reuse.
    r.put(BG + B + 16384, 0x0011);
    r.put(PAL + 1026, 31);
    assert!(
        r.hw.sub
            .reuse(0, &r.io[0x1000..], 0x8203, r.hw.memory.take_sub_change())
    );
    r.put(PAL + 1026, 31 << 5);
    check(&mut r, 0);
    assert_eq!(r.bottom(0)[0], GREEN);
    r.put(BG + B + 16384, 0x1100);
    check(&mut r, 0);
    r.reg(0x1010, 2);
    check(&mut r, 0);
    r.put(PAL + 1538, 31 << 10);
    r.put(OBJ + B, 0x11);
    check(&mut r, 0);
    r.sprite(128, 0, 0, 0);
    check(&mut r, 0);
    assert_eq!(r.bottom(0)[0], BLUE);
    r.put(OBJ + B, 0);
    check(&mut r, 0);
    assert_eq!(r.bottom(0)[0], GREEN);
    r.hw.set_bank(2, 0x80);
    check(&mut r, 0);
    assert_eq!(r.bottom(0)[0], BLACK);
    r.hw.set_bank(2, 0x84);
    check(&mut r, 0);
    r.reg(0x106c, 0x4010);
    check(&mut r, 0);
    r.reg(0x106c, 0);
    check(&mut r, 0);
    r.reg(0x304, 0x203);
    check(&mut r, 0);
    assert_eq!(r.top(0)[0], GREEN);
    for mode in [0x1180, 0x1102] {
        r.mode(1, mode);
        r.line(0);
        assert!(!r.hw.sub.valid[0]);
        r.mode(1, 0x1110);
        check(&mut r, 0);
    }
}

fn text4_rig() -> Rig {
    let mut r = Rig::new();
    r.mode(0, 0x0100_0100);
    r.reg(8, 0xc000);
    for slot in 0..256 {
        r.put(PAL + 2 * slot, (slot & 31) as u16);
    }
    // A nonlinear arrangement of four 32 x 32 screen blocks.
    for block in 0..4 {
        for tile in 0..1024 {
            let tx = (block % 2) * 32 + tile % 32;
            let ty = (block / 2) * 32 + tile / 32;
            let entry =
                ((tx + ty * 7) % 16) | (tx % 2) << 10 | (ty % 2) << 11 | ((tx + ty) % 16) << 12;
            r.put(BG + 2048 * block + 2 * tile, entry as u16);
        }
    }
    for t in 0..16 {
        for p in (0..64).step_by(2) {
            let low = (t + p % 8 + 3 * (p / 8)) % 16;
            let pair = low | (((low + 1) % 16) << 4);
            r.hw.write8(true, BG + 65536 + t * 32 + p / 2, pair as u8);
        }
    }
    r
}

#[test]
fn scroll_flips_mosaic_and_quadrants_match_all_reference_pixels() {
    let mut r = text4_rig();
    for (sx, sy, mx, my) in [(249, 251, 1, 1), (510, 500, 3, 7)] {
        r.reg(8, 0xc040);
        r.reg(0x10, sx as u16);
        r.reg(0x12, sy as u16);
        r.reg(0x4c, (((my - 1) << 4) | (mx - 1)) as u16);
        for y in 0..192 {
            r.line(y);
            for x in 0..256 {
                let px = (x / mx * mx + sx) % 512;
                let py = (y / my * my + sy) % 512;
                let (col, row) = (px / 8, py / 8);
                let u = if col % 2 == 0 { px % 8 } else { 7 - px % 8 };
                let v = if row % 2 == 0 { py % 8 } else { 7 - py % 8 };
                let index = (col + 7 * row + u + 3 * v) % 16;
                let channel = if index == 0 {
                    0
                } else {
                    index + 16 * ((col + row) % 2)
                };
                let expected = (channel * 8 + channel / 4) as u32;
                assert_eq!(r.top(y)[x], BLACK | expected << 16, "x={x} y={y} sx={sx}");
            }
        }
    }
}

#[test]
fn extended_palettes_use_the_selected_slot_and_engine() {
    let mut r = Rig::new();
    r.hw.set_bank(5, 0x80);
    r.hw.set_bank(7, 0x80);
    r.put(LCD + 0x90000 + 3 * 512 + 10, 31);
    r.put(LCD + 0x98000 + 2 * 8192 + 3 * 512 + 10, 0x3e0);
    r.hw.set_bank(5, 0x8c);
    r.hw.set_bank(7, 0x82);
    for engine in 0..2 {
        r.mode(engine, 0x4000_0100);
        r.reg(8 + engine * 4096, 0x2084);
        let base = BG + engine as u32 * B;
        r.put(base, 0x3001);
        r.put(base + 0x4000 + 64, 5);
    }
    r.line(0);
    assert_eq!(&r.top(0)[0..2], &[RED, BLACK]);
    assert_eq!(&r.bottom(0)[0..2], &[GREEN, BLACK]);
    r.hw.set_bank(4, 0x80);
    r.put(LCD + 0x80000 + 3 * 512 + 10, 0x7c00);
    r.hw.set_bank(4, 0x84);
    r.reg(8, 0x84);
    r.line(0);
    assert_eq!(r.top(0)[0], BLUE);
}

#[test]
fn affine_wrap_and_equal_value_reference_reload() {
    let mut r = Rig::new();
    r.mode(0, 0x402);
    r.reg(0x0c, 4);
    r.reg(0x20, 0x100);
    r.reg(0x26, 0x100);
    r.word(0x28, 0x0fff_ff00);
    r.put(PAL + 2, 31);
    r.put(PAL + 4, 0x3e0);
    r.put(BG + 0x4000, 1);
    r.put(BG + 0x4008, 2);
    r.put(BG + 0x4006, 0x0200);
    r.line(0);
    assert_eq!(&r.top(0)[0..2], &[BLACK, RED]);
    r.line(1);
    assert_eq!(r.top(1)[1], GREEN);
    r.reg(0xc, 0x2004);
    r.word(0x2c, 0);
    r.line(2);
    assert_eq!(&r.top(2)[0..2], &[GREEN, RED]);
    r.line(3);
    assert_eq!(r.top(3)[1], GREEN);
    r.line(0);
    assert_eq!(r.top(0)[1], RED);
}

#[test]
fn extended_tile_bitmap_direct_and_large_modes() {
    let mut r = Rig::new();
    r.mode(0, 0x405);
    r.reg(0x0c, 4);
    r.reg(0x20, 256);
    r.reg(0x26, 256);
    r.put(BG, 0x0401);
    r.put(BG + 0x4000 + 64 + 6, 0x0100);
    r.put(PAL + 2, 0x7c00);
    r.line(0);
    assert_eq!(r.top(0)[0], BLUE);
    r.reg(0x0c, 0x180);
    r.put(BG + 0x4000, 0x0100);
    r.line(0);
    assert_eq!(&r.top(0)[0..2], &[BLACK, BLUE]);
    r.reg(0x0c, 0x184);
    r.put(BG + 0x4000, 0x801f);
    r.put(BG + 0x4002, 0x7c00);
    r.line(0);
    assert_eq!(&r.top(0)[0..2], &[RED, BLACK]);
    r.mode(0, 0x406);
    r.reg(0x0c, 0x4000);
    r.word(0x28, 920 * 256);
    r.put(BG + 1024 + 920, 1);
    r.line(1);
    assert_eq!(r.top(1)[0], BLUE);
}

#[test]
fn object_wrap_flips_linear_and_2d_addressing() {
    let mut r = Rig::new();
    r.mode(0, 0x10_1010);
    r.put(PAL + 0x200 + 2, 31);
    r.put(PAL + 0x200 + 4, 0x3e0);
    // Wide 16x8 at (-4,-1) with both axes mirrored. Left edge samples (11,6).
    r.sprite(0, 0x40ff, 0x31fc, 3);
    r.put(OBJ + 3 * 64 + 32 + 6 * 4, 0x1000);
    r.line(0);
    assert_eq!(&r.top(0)[0..2], &[RED, BLACK]);
    // Tall 8x16. Second tile row starts 1024 bytes after the first in 2D.
    r.mode(0, 0x1000);
    r.sprite(0, 0xa000, 5, 3);
    r.put(OBJ + 2 * 32 + 1024, 0x0201);
    r.line(8);
    assert_eq!(&r.top(8)[5..7], &[RED, GREEN]);
    r.mode(0, 0x8000_1000);
    r.hw.set_bank(6, 0x80);
    r.put(LCD + 0x94000 + 2, 0x7c00);
    r.hw.set_bank(6, 0x85);
    r.line(8);
    assert_eq!(&r.top(8)[5..7], &[BLUE, BLACK]);
}

#[test]
fn affine_object_double_size_has_a_transparent_border_and_a_fixed_center() {
    let mut r = Rig::new();
    r.mode(0, 0x1000);
    // Matrix 31. Signed quarter-turn around (4,4) in 8x8, bounding box 16x16.
    r.sprite(0, 0x300, 0x3e00, 1);
    r.put(OAM + 31 * 32 + 6 + 8, 256);
    r.put(OAM + 31 * 32 + 6 + 16, (-256i16) as u16);
    r.put(PAL + 0x202, 31);
    r.put(PAL + 0x204, 0x3e0);
    r.put(OBJ + 32 + 4 * 4 + 2, 1);
    r.put(OBJ + 32 + 3 * 4 + 2, 2);
    r.line(8);
    assert_eq!(&r.top(8)[7..10], &[BLACK, RED, GREEN]);
    r.line(1);
    assert_eq!(r.top(1), [BLACK; 256]);
}

#[test]
fn overlapping_objects_obey_priority_then_index_and_never_blend_together() {
    let mut r = Rig::new();
    r.mode(0, 0x1100);
    r.reg(8, 4);
    r.put(BG + 16384, 0x1111);
    r.put(PAL + 2, 0x7c00);
    r.put(OBJ, 0x1111);
    r.put(OBJ + 32, 0x2222);
    r.put(PAL + 0x202, 31);
    r.put(PAL + 0x204, 0x3e0);
    r.sprite(0, 0, 0, 0);
    r.sprite(1, 0, 0, 1);
    r.line(0);
    assert_eq!(r.top(0)[0], RED);
    r.sprite(0, 0, 0, 0x400);
    r.line(0);
    assert_eq!(r.top(0)[0], GREEN);
    r.sprite(1, 0, 0, 0x401);
    r.line(0);
    assert_eq!(r.top(0)[0], BLUE);
    r.sprite(0, 0x400, 0, 0);
    r.sprite(1, 0, 0, 1);
    r.reg(0x50, 0x1100);
    r.reg(0x52, 0x0808);
    r.line(0);
    assert_eq!(r.top(0)[0], 0xff7b007b);
    r.reg(0x50, 0x1000);
    r.line(0);
    assert_eq!(r.top(0)[0], RED);
}

#[test]
fn bitmap_objects_use_coverage_alpha_stride_and_mapping() {
    let mut r = Rig::new();
    r.mode(0, 0x1020);
    r.put(PAL, 0x7c00);
    r.reg(0x50, 0x2000);
    r.sprite(0, 0xc00, 4, 0x7021);
    r.put(OBJ + (8 * 256 + 8) * 2, 0x801f);
    r.put(OBJ + (8 * 256 + 9) * 2, 0x001f);
    r.line(0);
    assert_eq!(&r.top(0)[4..6], &[0xff7b007b, BLUE]);
    r.mode(0, 0x40_1040);
    r.sprite(0, 0xc00, 4, 0xf002);
    r.put(OBJ + 2 * 256, 0x83e0);
    r.line(0);
    assert_eq!(r.top(0)[4], GREEN);
    r.sprite(0, 0xc00, 4, 2);
    r.line(0);
    assert_eq!(r.top(0)[4], BLUE);
}

#[test]
fn window_precedence_wrapping_and_effect_permissions() {
    let mut r = Rig::new();
    r.mode(0, 0xf100);
    r.reg(8, 4);
    r.put(PAL, 0x7c00);
    r.put(PAL + 2, 31);
    r.put(BG + 16384, 0x1111);
    r.put(BG + 16386, 0x1111);
    r.put(OBJ, 0x1111);
    r.put(OBJ + 2, 0x1111);
    r.sprite(0, 0x800, 3, 0);
    r.reg(0x40, 0xfc03);
    r.reg(0x42, 0x0106);
    r.reg(0x44, 0x0001);
    r.reg(0x46, 0x0001);
    r.reg(0x48, 0x0021);
    r.reg(0x4a, 0x0100);
    r.reg(0x50, 0x2041);
    r.reg(0x52, 0x0808);
    r.line(0);
    assert_eq!(r.top(0)[0], 0xff7b007b);
    assert_eq!(r.top(0)[2], 0xff7b007b);
    assert_eq!(r.top(0)[3], BLUE);
    assert_eq!(r.top(0)[6], RED);
    assert_eq!(r.top(0)[11], BLUE);
    assert_eq!(r.top(0)[255], 0xff7b007b);
    r.reg(0x50, 0xa1);
    r.reg(0x54, 31);
    r.line(0);
    assert_eq!(r.top(0)[0], WHITE);
    assert_eq!(r.top(0)[6], RED);
    r.reg(0x50, 0xe1);
    r.line(0);
    assert_eq!(r.top(0)[0], BLACK);
}

#[test]
fn display_capture_uses_graphics_before_master_and_wraps_only_in_its_bank() {
    let mut r = Rig::new();
    r.hw.set_bank(0, 0x80);
    r.hw.set_bank(1, 0x80);
    r.put(PAL, 31);
    r.reg(0x6c, 0x8010);
    r.word(0x64, 0x803c_0000);
    r.line(0);
    assert!(r.hw.capture_active());
    assert_eq!(r.top(0)[0], BLACK);
    assert_eq!(r.get(LCD + 0x18000), 0x801f);
    r.put(PAL, 0x3e0);
    r.line(64);
    assert_eq!(r.get(LCD), 0x83e0);
    assert_eq!(r.get(LCD + 0x20000), 0);
    r.word(0x64, 0);
    r.line(65);
    assert!(!r.hw.capture_active());
    r.word(0x64, 0x803c_0000);
    r.line(66);
    assert!(!r.hw.capture_active());
    r.word(0, 0x2_0000);
    r.reg(0x6c, 0);
    r.line(0);
    assert_eq!(r.top(0)[0], GREEN);
    // A skipped host frame must not carry a previous capture latch into
    // a mid-frame request. FIFO words cannot outlive this visible interval.
    assert!(r.hw.end_visible());
    r.hw.fifo_write(0x001f_001f);
    assert!(!r.hw.end_visible());
    r.word(0, 0x3_0000);
    r.line(125);
    assert_eq!(r.top(125)[0], BLACK);
    assert!(!r.hw.end_visible());
    r.line(0);
    assert!(r.hw.end_visible());
}

#[test]
fn capture_feedback_uses_masked_alpha_and_fifo_in_packed_order() {
    let mut r = Rig::new();
    r.hw.set_bank(0, 0x80);
    r.put(PAL, 31);
    r.put(LCD, 0xfc00);
    r.put(LCD + 2, 0x7c00);
    r.word(0x64, 0xc000_0808);
    r.line(0);
    assert_eq!(r.get(LCD), 0xbc0f);
    assert_eq!(r.get(LCD + 2), 0x800f);
    r.word(0, 0x3_0000);
    r.word(0x64, 0xa200_0000);
    r.hw.fifo_write(0x03e0_7c00);
    r.line(0);
    assert_eq!(&r.top(0)[0..3], &[BLUE, GREEN, BLACK]);
    assert_eq!(r.get(LCD), 0xfc00);
    assert_eq!(r.get(LCD + 2), 0x83e0);
    for _ in 0..150 {
        r.hw.fifo_write(0x001f_001f);
    }
    r.line(1);
    assert_eq!(r.top(1), [RED; 256]);
    r.line(2);
    assert_eq!(r.top(2), [BLACK; 256]);
}

#[test]
fn reserved_register_values_and_sparse_mappings_are_bounded() {
    let mut r = Rig::new();
    let mut state = 1234567u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 24) as u8
    };
    for i in 0..256 {
        for bank in 0..9 {
            r.hw.set_bank(bank, (i as u8).wrapping_add(31 * bank as u8));
        }
        for j in 0..2048 {
            r.hw.write8(true, OAM + j, next());
        }
        for engine in [0, 0x1000] {
            for j in 0..0x6e {
                r.io[engine + j] = next();
            }
            r.mode(
                engine / 4096,
                0x1f00 | u32::from(next() & 0x7f) | (u32::from(next()) << 24),
            );
        }
        r.line(i % 192);
        assert!(
            r.top(i % 192)
                .iter()
                .chain(r.bottom(i % 192))
                .all(|p| p >> 24 == 255)
        );
    }
}

fn load_scene() -> Rig {
    let mut r = Rig::new();
    for engine in 0..2 {
        let local = 4096 * engine;
        r.mode(engine, 0x1f10);
        r.reg(local + 0x50, 0x3f5f);
        r.reg(local + 0x52, 0x060a);
        for bg in 0..4 {
            r.reg(local + 8 + 2 * bg, (bg * 257 + 4) as u16);
            r.reg(local + 16 + 4 * bg, (7 * bg) as u16);
            r.reg(local + 18 + 4 * bg, (11 * bg) as u16);
        }
        let base = engine as u32 * B;
        for i in 0..512 {
            let channel = (i * 89 + 37) % 32768;
            r.put(PAL + 1024 * engine as u32 + 2 * i, channel as u16);
        }
        for i in 0..4096 {
            r.put(BG + base + 2 * i, ((i & 127) | ((i & 63) << 10)) as u16);
        }
        for i in 0..2048 {
            let p = (i * 179 + 3) as u16;
            r.put(BG + base + 16384 + 2 * i, p);
            r.put(OBJ + base + 2 * i, p.rotate_left(5));
        }
        for i in 0..128 {
            let y = if i % 3 == 0 { 0x400 } else { 0 } | (i * 37 % 192);
            let x = 0x8000 | (i * 79 % 256);
            r.sprite(
                (engine * 128 + i) as u32,
                y as u16,
                x as u16,
                (i * 1024 + i % 96) as u16,
            );
        }
    }
    r
}

#[test]
fn two_engine_frames_reproduce_identically() {
    use std::{hint::black_box, time::Instant};
    let mut r = load_scene();
    let mut draw = || {
        for y in 0..192 {
            r.line(y);
        }
        let (a, b) = black_box(r.hw.screens());
        assert_eq!(a, b);
        a.iter()
            .fold(0u32, |hash, pixel| hash.rotate_left(7) ^ pixel)
    };
    let expected = draw();
    // Recorded before adding the packed text-row fetch. This is a regression
    // check, not an independent hardware oracle.
    assert_eq!(expected, 3_067_145);
    assert_eq!(draw(), expected);
    if std::env::var_os("SKY_VIDEO_BENCH").is_none() {
        return;
    }
    for mode in ["full", "backdrop"] {
        if mode == "backdrop" {
            r.mode(0, 0);
            r.mode(1, 0);
        }
        let mut times = [0u128; 120];
        for i in 0..132 {
            let start = Instant::now();
            for y in 0..192 {
                r.line(y);
            }
            black_box(r.hw.screens());
            let us = start.elapsed().as_micros();
            if i >= 12 {
                times[i - 12] = us;
            }
        }
        times.sort_unstable();
        println!(
            "mode={mode} n={} p50={} p95={} p99={} max={} unit=us",
            times.len(),
            times[59],
            times[113],
            times[118],
            times[119]
        );
    }
}
