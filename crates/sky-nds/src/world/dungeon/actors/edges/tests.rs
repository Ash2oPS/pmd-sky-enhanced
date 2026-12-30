//! Standalone fabricated edge actors. No game assets or snapshots.
use super::super::super::{DUNGEON_PTR, OVERLAY_GROUP, PATTERNS, POINTERS, RAM_BASE};
use super::super::TABLE;
use super::*;

#[path = "tests/border.rs"]
mod boundaries;

const D: usize = 0x100000;
const ENTITY: usize = D + ENTITIES + 4 * ENTITY_SIZE;
const CTRL: usize = ENTITY + 0x2c;
const INFO: usize = D + MONSTERS + 4 * MONSTER_SIZE;
const CELL: usize = D + CELLS + 20 * (11 * 56 + 18);
const GROUP: usize = 0x120000;
const LIST: usize = GROUP + 0x100;
const MD: usize = 0x130000;
const SPRITES: usize = 0x150000;
const ASSET: usize = 0x160000;
const FRAMES: usize = ASSET + 0x200;
const RUNS: usize = ASSET + 0x300;
const DATA: usize = ASSET + 0x400;
const PALETTE: usize = ASSET + 0x500;
const CLOCK: usize = ASSET + 0x600;
const BODY: usize = 0x50 * 128;
const SHADE: usize = 465 * 128;

fn ptr(n: usize) -> u32 {
    RAM_BASE + n as u32
}
fn put(r: &mut [u8], at: usize, n: u16) {
    r[at..at + 2].copy_from_slice(&n.to_le_bytes());
}
fn put32(r: &mut [u8], at: usize, n: u32) {
    r[at..at + 4].copy_from_slice(&n.to_le_bytes());
}

struct Fixture {
    ram: Vec<u8>,
    attrs: [[u16; 3]; 128],
    obj: Vec<u8>,
    palette: [u16; 256],
}

impl Fixture {
    fn new() -> Self {
        let mut ram = vec![0; DUNGEON_PTR + 8];
        let r = &mut ram;
        for (at, value) in [
            (OVERLAY_GROUP, 14),
            (DUNGEON_PTR, ptr(D)),
            (DUNGEON_PTR + 4, ptr(D)),
            (D + CAMERA, 12 | (11 << 16)),
            (D + CAMERA + 8, 172 | (172 << 16)),
            (D + CAMERA + 16, ptr(D + ENTITIES)),
            (GRAPHICS, ptr(GROUP)),
            (GROUP + 0x20, 112),
            (GROUP + 0x38, 0x07000000),
            (GROUP + 0x3c, ptr(LIST)),
            (GROUP + 0x40, 3),
            (GROUP + 0x64, 0x06400000),
            (SPECIES, ptr(MD + 8)),
            (MD + 4, SPECIES_COUNT as u32),
            (WAN, ptr(SPRITES)),
            (SPRITES + 0x30, ptr(ASSET)),
            (ASSET, ptr(ASSET + 0x20)),
            (ASSET + 4, ptr(ASSET + 0x40)),
            (ASSET + 0x20, ptr(FRAMES)),
            (ASSET + 0x40, ptr(RUNS)),
            (ASSET + 0x44, ptr(PALETTE)),
            (FRAMES, ptr(FRAMES + 0x20)),
            (RUNS, ptr(RUNS + 0x20)),
            (RUNS + 0x24, 32),
            (RUNS + 0x2c, ptr(DATA)),
            (RUNS + 0x30, 96),
            (PALETTE, ptr(PALETTE + 0x20)),
            (PALETTE + 4, 0x00100000),
            (PALETTE + 8, 0x00ff0000),
        ] {
            put32(r, at, value);
        }
        r[MD..MD + 4].copy_from_slice(b"MD\0\0");
        r[MD + 8 + 3 * SPECIES_BYTES + 0x2e] = 1;
        r[SPRITES + 0x21] = 2;
        r[INFO + 6] = 1;
        r[D + MONSTERS + 7] = 1;
        r[D + CAMERA + 0x24] = 1;
        r[D + CAMERA + 0x2f] = 1;
        r[CLOCK] = 6;
        for (at, value) in [
            (SPRITES + 0x2c, 1),
            (SPRITES + 0x24, 8),
            (MD + 8 + 3 * SPECIES_BYTES + 16, 8),
            (ASSET + 8, 1),
            (ASSET + 0x40 + 14, 1),
            (FRAMES + 0x24, 0x01f0),
            (FRAMES + 0x26, 0x48f8),
            (FRAMES + 0x28, 0x0c00),
        ] {
            put(r, at, value);
        }
        for n in 0..56 * 32 {
            let at = D + CELLS + n * 20;
            put32(r, D + POINTERS + n * 4, ptr(at));
            put(r, at + 2, 3);
            r[at + 7] = 255;
        }
        put(r, CELL + 2, 0);
        for k in 0..9 {
            put(r, D + PATTERNS + 2 * k, k as u16 + 1);
        }
        for (index, slot, x, px, tile) in [(0, 0, 12, 128, 8), (1, 4, 18, 272, 0x50)] {
            let e = D + ENTITIES + slot * ENTITY_SIZE;
            let c = e + 0x2c;
            let m = D + MONSTERS + slot * MONSTER_SIZE;
            for (at, value) in [
                (D + TABLE + 4 * slot, ptr(e)),
                (D + TABLE + 0x50 + index * 4, ptr(e)),
                (D + CELLS + (56 * 11 + x) * 20 + 12, ptr(e)),
                (e, 1),
                (e + 4, x as u32 | (11 << 16)),
                (e + 12, (px + 172) << 8),
                (e + 16, 280 << 8),
                (e + 0xb4, ptr(m)),
                (c, 0x02318000),
                (c + 0x1c, px | (108 << 16)),
                (c + 0x48, ptr(CLOCK)),
                (c + 0x4c, ptr(CLOCK + 12)),
                (c + 0x54, ptr(FRAMES)),
                (c + 0x58, ptr(RUNS)),
                (c + 0x5c, ptr(PALETTE)),
            ] {
                put32(r, at, value);
            }
            for (at, value) in [
                (e + 0x26, 21 + slot as u16),
                (m + 2, 3),
                (m + 4, 3),
                (m + 16, 42),
                (c + 4, 1),
                (c + 6, 3),
                (c + 0x10, 0xf3ff),
                (c + 0x12, 0xffff),
                (c + 0x14, 0xf3ff),
                (c + 0x1a, 0xc00),
                (c + 0x32, tile),
            ] {
                put(r, at, value);
            }
            r[e + 32] = 1;
            r[m + 0x10a] = 99;
            r[m + 0x160] = 1;
            r[m + 0x220] = 1;
        }
        let mut obj = vec![0; 128 * 1024];
        // Deliberately different from any live pose. A sparse zero prefix
        // followed by arbitrary packed indices and a rectangular shadow.
        r[DATA..DATA + 96].fill(0x36);
        obj[BODY + 32..BODY + 128].fill(0x36);
        obj[SHADE..SHADE + 64].fill(9);
        let mut palette = [0; 256];
        for (n, v) in palette.iter_mut().take(16).enumerate() {
            r[PALETTE + 0x20 + n * 4] = (8 * n) as u8;
            *v = n as u16;
        }
        let mut f = Self {
            ram,
            attrs: [[0x200, 0, 0]; 128],
            obj,
            palette,
        };
        f.set(0, [92, 0x4000 | 120, 0xc08]);
        f.set(1, [0x6000 | 104, 120, 0xdd5]);
        f.set(2, [0x6000 | 104, 264, 0xdd1]);
        f
    }
    fn set(&mut self, slot: usize, attrs: [u16; 3]) {
        self.attrs[slot] = attrs;
        for (k, v) in attrs.into_iter().enumerate() {
            put(&mut self.ram, LIST + 8 * slot + 2 * k, v);
        }
    }
    fn io() -> [u8; 8192] {
        let mut io = [0; 8192];
        put32(&mut io, 0, 0xc0211f18);
        for (at, v) in [
            (0x0c, 0x4002),
            (0x0e, 0x4603),
            (0x1c, 172),
            (0x1e, 172),
            (0x50, 0x3e41),
            (0x52, 0x0808),
        ] {
            put(&mut io, at, v);
        }
        io
    }
    fn bg(at: usize) -> u16 {
        if at < 0x3000 {
            return 0;
        }
        let n = (at - 0x3000) / 2;
        let x = n % 32 + 32 * (n / 1024);
        let y = (n / 32 + 11) % 32 + 21;
        (1 + x % 3 + 3 * (y % 3)) as u16
    }
    fn map(&self) -> Option<Dungeon<'_>> {
        Dungeon::probe(&self.ram, &Self::io(), Self::bg)
    }
    fn pairs(&self) -> Vec<(Fragment, Fragment)> {
        let mut result = Vec::new();
        if let Some(map) = self.map() {
            map.edge_pairs(
                &self.attrs,
                |n| self.obj[n],
                |wide, n| {
                    assert!(!wide);
                    self.palette[n]
                },
                |body, shade, side| {
                    assert!(side.is_none());
                    result.push((body, shade));
                },
            );
        }
        result
    }
}

#[test]
fn continuous_motion_projects_only_the_live_pair_on_both_surfaces() {
    use crate::video::{
        Video,
        presentation::{DisplayList, ONE, Surface},
    };
    let mut f = Fixture::new();
    let mut video = Video::new();
    let mut io = Fixture::io();
    put(&mut io, 0x304, 3);
    video.set_bank(0, 0x81);
    video.set_bank(1, 0x82);
    io[0x245] = 0x85;
    video.set_bank(5, 0x80);
    video.write8(true, 0x0689_0004, 224);
    video.write8(true, 0x0689_0005, 3);
    video.set_bank(5, io[0x245]);
    let mut upload = |at: u32, bytes: &[u8]| {
        for (i, &v) in bytes.iter().enumerate() {
            video.write8(true, at + i as u32, v);
        }
    };
    for (i, attrs) in f.attrs.iter().enumerate() {
        for (j, value) in attrs.iter().enumerate() {
            upload(0x0700_0000 + (8 * i + 2 * j) as u32, &value.to_le_bytes());
        }
    }
    for at in (0x3000..0x4000).step_by(2) {
        upload(0x0600_0000 + at as u32, &Fixture::bg(at).to_le_bytes());
    }
    upload(0x0500_0202, &[31, 0, 224, 3]);
    upload(0x0640_0000 + 8 * 128, &[0x11; 128]);
    upload(0x0640_0000 + 469 * 128, &[2; 128]);
    let original = video.scanout_storage().2.to_vec();
    let target = Surface::new(480, 240).unwrap();
    let mut stage = DisplayList::new();
    let mut wide = vec![0; target.pixel_count()];
    let mut sample = |f: &Fixture, requested: &[(u16, i32, i32)], dx: i32, dy: i32| {
        video.set_motion(requested, &f.ram, &io);
        stage.prepare(&mut video, &f.ram, &io, 0, target);
        for y in 0..192 {
            video.render_line(y, &io);
        }
        video.end_visible();
        stage.finish(&mut video);
        assert!(stage.draw(target, ONE, &mut wide));
        assert!(video.scanout_storage().2 == original);
        let [left, top, ..] = stage.original_rect();
        for (px, py, rgb) in [(128, 99, 0xffff_0000), (128, 110, 0xff00_ff00)] {
            let (x, y) = (px + dx, py + dy);
            assert_eq!(video.screens().1[(256 * y + x) as usize], rgb);
            assert_eq!(wide[(480 * (top + y) + left + x) as usize], rgb);
            if dx.abs() >= 16 {
                assert_eq!(video.screens().1[(256 * py + px) as usize], 0xff00_0000);
                assert_eq!(wide[(480 * (top + py) + left + px) as usize], 0xff00_0000);
            }
        }
    };
    sample(&f, &[], 0, 0);
    sample(&f, &[(21, 318, 269)], 18, -7);
    sample(&f, &[(21, 293, 279)], -7, 3);
    sample(&f, &[], 0, 0);
    sample(&f, &[(22, 318, 269)], 0, 0);
    sample(&f, &[(21, 500, 273)], 0, 0);
    f.ram[D + ENTITIES + 0x20] = 0;
    sample(&f, &[(21, 318, 269)], 0, 0);
}

#[test]
fn live_shadow_and_stream_bridge_the_right_edge_without_discovering_the_tile() {
    let mut f = Fixture::new();
    let map = f.map().unwrap();
    assert!(!map.known(444, 279));
    assert_eq!(map.fragments().count(), 1);
    let pairs = f.pairs();
    assert_eq!(pairs.len(), 1);
    let (p, s) = pairs[0];
    assert_eq!((p.x, p.y, p.attributes), (264, 92, [92, 0x4108, 0xc50]));
    assert_eq!((s.x, s.y, s.attributes), (264, 104, [0x6068, 264, 0xdd1]));
    assert_ne!(p.identity, s.identity);
    assert!(!map.known(444, 279));
    f.set(2, [0x6068, 263, 0xdd1]);
    assert!(f.pairs().is_empty());
    put(&mut f.ram, CELL + 2, 3);
    assert_eq!(f.pairs(), pairs);
}

#[test]
fn visibility_and_pose_guards_are_independently_required() {
    let mut f = Fixture::new();
    assert_eq!(f.pairs().len(), 1);
    for at in [
        ENTITY + 32,
        ENTITY + 0x28,
        ENTITY + 0xb3,
        INFO + 0xef,
        INFO + 0x170,
        INFO + 0x172,
        INFO + 0x174,
        INFO + 0x160,
        INFO + 0x165,
        INFO + 0x10b,
        INFO + 0x218,
        INFO + 0x23f,
        INFO + 4,
        INFO + 0x220,
        D + CAMERA + 0x22,
        D + CAMERA + 0x23,
        D + CAMERA + 0x24,
        D + CAMERA + 0x29,
        D + CAMERA + 0x31,
        D + CAMERA + 0x34,
        D + MONSTERS + 0xf1,
        D + MONSTERS + 7,
        CTRL + 0x1c,
        CTRL + 0x3c,
        CTRL + 0x4c,
        CTRL + 2,
        CLOCK + 2,
        MD + 4,
        SPRITES + 0x21,
        SPRITES + 0x24,
        ASSET + 0x20,
        ASSET + 0x44,
        FRAMES + 0x26,
        LIST + 16,
    ] {
        f.ram[at] ^= 1;
        assert!(f.pairs().is_empty(), "guard {at:x}");
        f.ram[at] ^= 1;
    }
}

#[test]
fn stale_pixels_zero_runs_and_unused_palette_entries_close_the_path() {
    let mut f = Fixture::new();
    assert_eq!(f.pairs().len(), 1);
    for n in [BODY, BODY + 37, BODY + 127, SHADE + 12, SHADE + 109] {
        f.obj[n] ^= 1;
        assert!(f.pairs().is_empty(), "byte {n}");
        f.obj[n] ^= 1;
    }
    f.palette[15] ^= 1;
    assert!(f.pairs().is_empty());
    f.palette[15] ^= 1;
    for length in [0, 31, 33, 1024, u32::MAX] {
        put32(&mut f.ram, RUNS + 0x24, length);
        assert!(f.pairs().is_empty());
    }
}

#[test]
fn alias_duplicate_or_stale_group_does_not_authorize_an_actor() {
    let mut f = Fixture::new();
    assert_eq!(f.pairs().len(), 1);
    f.attrs[0][1] ^= 1;
    assert!(f.pairs().is_empty());
    f.attrs[0][1] ^= 1;
    f.set(3, f.attrs[2]);
    assert!(f.pairs().is_empty());
    put32(&mut f.ram, GROUP + 0x40, 4);
    assert!(f.pairs().is_empty());
    f.set(3, [0x200, 0, 0]);
    put32(&mut f.ram, GROUP + 0x40, 3);
    let leader = D + ENTITIES;
    put(&mut f.ram, leader + 0x26, 25);
    assert!(f.pairs().is_empty());
    put(&mut f.ram, leader + 0x26, 21);
    put(&mut f.ram, leader + 0x2c + 0x32, 0x4f);
    f.set(0, [92, 0x4078, 0xc4f]);
    assert!(f.pairs().is_empty());
}

fn two_parts(flip: bool) -> Fixture {
    let mut f = Fixture::new();
    let r = &mut f.ram;
    // Keep the leader on its original single-part pose.
    let leader = FRAMES + 0x1000;
    r.copy_within(FRAMES + 0x20..FRAMES + 0x2a, leader + 4);
    put32(r, leader, ptr(leader + 4));
    put32(r, D + ENTITIES + 0x2c + 0x54, ptr(leader));
    const SECOND: usize = ASSET + 0x700;
    const GROUPS: usize = ASSET + 0x800;
    r[INFO + 6] = 0;
    r[INFO + 0x220] = 0;
    r[MD + 8 + 3 * SPECIES_BYTES + 0x2e] = 0;
    r[CTRL + 0x41] = 16;
    put32(r, GROUP + 0x40, 5);
    put32(r, CELL + 12, 0);
    put32(r, CELL - 3 * 20 + 12, ptr(ENTITY));
    put(r, ENTITY + 4, 15);
    put32(r, ENTITY + 12, 372 << 8);
    put(r, CTRL + 0x1c, 200);
    put32(r, CTRL + 0x50, ptr(FRAMES + 4));
    put32(r, ASSET + 0x24, ptr(FRAMES + 4));
    put32(r, ASSET + 0x28, ptr(GROUPS));
    put(r, ASSET + 0x2c, 8);
    put(r, ASSET + 0x4e, 2);
    put32(r, GROUPS, ptr(GROUPS + 64));
    put(r, GROUPS + 4, 8);
    for n in 0..8 {
        put32(r, GROUPS + 64 + n * 4, ptr(CLOCK));
    }
    let bit = if flip { 0x1000 } else { 0 };
    let side = if flip { 184 } else { 208 };
    let words = [
        0,
        0,
        0x81f0,
        0x80f8 | bit,
        0xc00,
        1,
        0,
        0x81f0,
        (0x4800 | bit) + (side + 56),
        0xc02,
    ];
    for (n, v) in words.iter().enumerate() {
        put(r, FRAMES + 0x20 + 2 * n, *v);
    }
    put32(r, RUNS + 4, ptr(RUNS + 0x40));
    put32(r, RUNS + 0x20, ptr(DATA));
    put32(r, RUNS + 0x24, 256);
    put32(r, RUNS + 0x30, 0);
    put32(r, RUNS + 0x40, ptr(SECOND));
    put32(r, RUNS + 0x44, 128);
    r[DATA..DATA + 256].fill(0x33);
    r[SECOND..SECOND + 128].fill(0x77);
    f.obj[BODY..BODY + 512].fill(3);
    f.obj[BODY + 512..BODY + 768].fill(7);
    for n in 0..36 {
        f.obj[468 * 128 + n] = 1 + (n % 3) as u8;
    }
    f.set(2, [0xa000 | 92, 0x8000 | bit | 192, 0xc50]);
    f.set(3, [0xa000 | 92, 0x4000 | bit | side, 0xc54]);
    f.set(4, [0x2000 | 104, 196, 0xdd4]);
    f
}

fn triple(f: &Fixture) -> Option<[Fragment; 3]> {
    let mut out = None;
    f.map()?.edge_pairs(
        &f.attrs,
        |n| f.obj[n],
        |wide, n| {
            assert!(wide);
            f.palette[n]
        },
        |body, shadow, side| {
            assert!(out.is_none());
            out = Some([body, side.unwrap(), shadow]);
        },
    );
    out
}

#[test]
fn paired_wide_body_needs_both_allocations_and_the_submitted_shadow() {
    for flip in [false, true] {
        let mut f = two_parts(flip);
        let [body, side, shade] = triple(&f).unwrap();
        assert_eq!(side.identity, body.identity | 32);
        assert_eq!(shade.identity, body.identity | 1 << 62);
        assert_eq!(side.x - body.x, if flip { -8 } else { 16 });
        assert_eq!(f.map().unwrap().fragments().count(), 1);
        for at in [BODY, BODY + 511, BODY + 512, BODY + 767] {
            f.obj[at] ^= 1;
            assert!(triple(&f).is_none());
            f.obj[at] ^= 1;
        }
        for at in [FRAMES + 0x2a, FRAMES + 0x30, FRAMES + 0x32, GROUP + 0x40] {
            f.ram[at] ^= 1;
            assert!(triple(&f).is_none());
            f.ram[at] ^= 1;
        }
        for slot in 2..=4 {
            let old = f.attrs[slot];
            f.set(slot, [old[0], old[1] ^ 2, old[2]]);
            assert!(triple(&f).is_none());
            f.set(slot, old);
        }
        f.set(3, [0x200, 0, 0]);
        assert!(triple(&f).is_none());
    }
}

fn during_sprint() -> Fixture {
    let mut f = Fixture::new();
    let r = &mut f.ram;
    r[D + CAMERA + 0x2c] = 1;
    put32(r, D + CAMERA, 13 | (11 << 16));
    put32(r, D + CAMERA + 4, 12 | (11 << 16));
    put32(r, D + CAMERA + 8, 196 | (172 << 16));
    put32(r, D + CAMERA + 12, 172 | (172 << 16));
    let leader = D + ENTITIES;
    put(r, leader + 4, 13);
    put32(r, leader + 12, 324 << 8);
    let at = D + CELLS + 20 * (11 * 56 + 12);
    put32(r, at + 12, 0);
    put32(r, at + 32, ptr(leader));
    put32(r, CELL + 12, 0);
    put32(r, CELL - 20 + 12, ptr(ENTITY));
    put(r, CELL - 20 + 2, 0);
    put(r, ENTITY + 4, 17);
    put32(r, ENTITY + 8, 18 | (11 << 16));
    put32(r, ENTITY + 12, 420 << 8);
    put(r, CTRL + 0x1c, 224);
    put(r, CTRL, 0x8800);
    put(r, CTRL + 0x3a, 1);
    put32(r, CTRL + 0x4c, ptr(CLOCK + 24));
    put32(r, CTRL + 0x50, ptr(FRAMES + 8));
    put32(r, ASSET + 0x24, ptr(FRAMES + 8));
    put32(r, FRAMES + 4, ptr(FRAMES + 0x40));
    r.copy_within(FRAMES + 0x20..FRAMES + 0x2a, FRAMES + 0x40);
    put(r, FRAMES + 0x44, 0x01ee);
    r[CLOCK + 12] = 6;
    put(r, CLOCK + 14, 1);
    put32(r, GROUP + 0x40, 4);
    // New group in RAM. The old shadow in OAM is still the actual one.
    put(r, LIST + 18, 216);
    put(r, LIST + 24, 92);
    put(r, LIST + 26, 0x40d8);
    put(r, LIST + 28, 0xc50);
    f
}

#[test]
fn old_shadow_and_loaded_frame_survive_exactly_the_pending_interval() {
    let previous = Fixture::new().pairs();
    let mut f = during_sprint();
    assert!(f.map().unwrap().pending_scroll());
    assert_eq!(f.pairs(), previous);
    for at in [
        ENTITY + 8,
        CLOCK + 2,
        CLOCK + 4,
        CTRL + 0x3c,
        LIST + 18,
        LIST + 26,
        FRAMES + 0x24,
    ] {
        f.ram[at] ^= 1;
        assert!(f.pairs().is_empty(), "guard {at:x}");
        f.ram[at] ^= 1;
    }
    f.attrs[2][1] = 216;
    assert!(f.pairs().is_empty());
}

#[test]
fn visible_sprint_pose_uses_the_unique_resident_shape_and_shadow() {
    let mut f = during_sprint();
    // The logical record is already pointing to image 1 two rows higher.
    // The native pair uses image 0, at its own position in the panel.
    f.attrs[2] = [92, 0x40d8, 0xc50];
    f.attrs[3] = [0x6068, 216, 0xdd1];
    let out = f.pairs();
    assert_eq!(out.len(), 1);
    assert_eq!(
        (out[0].0.x, out[0].0.y, out[0].1.x, out[0].1.y),
        (216, 92, 216, 104)
    );
    let prior = Fixture::new().pairs();
    assert_eq!(out[0].0.identity, prior[0].0.identity);
    assert_eq!(out[0].1.identity, prior[0].1.identity);
    f.attrs[4] = f.attrs[3];
    assert!(f.pairs().is_empty());
    f.attrs[4] = [0x200, 0, 0];
    f.obj[BODY + 96] ^= 1;
    assert!(f.pairs().is_empty());
}

#[test]
fn expanded_obj_nibbles_keep_zero_runs_and_bank_ownership() {
    let mut f = Fixture::new();
    f.ram[CTRL + 0x41] = 19;
    let r = &f.ram;
    let map = f.map().unwrap();
    let c = &r[CTRL..CTRL + 124];
    let actor = map.animation(4).unwrap();
    let pose = actor.pose(r).unwrap();
    let expanded = |n: usize| {
        let i = n - BODY;
        f.obj[BODY + i / 2] >> ((i & 1) * 4) & 15
    };
    assert!(texture(r, c, &pose, &expanded).is_some());
    assert!(texture(r, c, &pose, &|n| expanded(n) ^ u8::from(n == BODY + 65)).is_none());
    assert!(
        colors(r, c, &|wide, n| {
            assert!(wide);
            f.palette[n - 3 * 256]
        })
        .is_some()
    );
}
