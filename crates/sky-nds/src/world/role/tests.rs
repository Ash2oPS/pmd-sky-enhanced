//! Synthetic C2SP profiles. No game content or recorded frames.
use super::*;

const START: usize = 0x10_0000;
const CONTROL: usize = 0x18_0000;
const CAST: usize = 0x11_0000;
const ANIM: usize = CAST + 0x198;
const SLOT: usize = 1;
const ENTITY: usize = START + ENTITIES + SLOT * 184;
const MEMBER: usize = START + INFO + SLOT * 0x240;
const FOCUS: usize = START + CAMERA;
const LOCATION: usize = START + CELLS + 20 * (9 * 56 + 7);
const OBJECT: usize = 24 * 8;

fn write16(target: &mut [u8], at: usize, n: u16) {
    target[at..at + 2].copy_from_slice(&n.to_le_bytes());
}
fn write32(target: &mut [u8], at: usize, n: u32) {
    target[at..at + 4].copy_from_slice(&n.to_le_bytes());
}
fn ptr(at: usize) -> u32 {
    0x0200_0000 + at as u32
}

struct Fixture {
    ram: Vec<u8>,
    io: [u8; 0x106e],
    oam: [u8; 2048],
}

impl Fixture {
    fn new(group: u32) -> Self {
        let mut ram = vec![0; 0x40_0000];
        let mut io = [0; 0x106e];
        ram[MODE] = 2;
        write32(&mut ram, GROUP, group);
        write32(&mut io, 0, 0xc021_1f18);
        write32(&mut io, 0x1000, 0x40a1_1f10);
        write16(&mut io, 0x304, 0x020f);
        write16(&mut io, 0xe, 0x5e1b);
        write16(&mut io, 0x100e, 0x5e1b);
        Self {
            ram,
            io,
            oam: [0; 2048],
        }
    }

    fn dungeon() -> Self {
        let mut f = Self::new(14);
        let r = &mut f.ram;
        for (off, value) in [
            (TOP, ptr(CONTROL)),
            (DUNGEON, ptr(START)),
            (DUNGEON + 4, ptr(START)),
            (CONTROL + 4, 5),
            (CONTROL + 16, 2),
            (CONTROL + 20, 0x022e_8eb0),
            (CONTROL + 28, 0x022e_8efc),
            (CONTROL + 32, 0x022e_8f38),
            (FOCUS, 7 | 9 << 16),
            (FOCUS + 16, ptr(ENTITY)),
            (ENTITY, 1),
            (ENTITY + 4, 7 | 9 << 16),
            (ENTITY + 0xb4, ptr(MEMBER)),
            (LOCATION + 12, ptr(ENTITY)),
            (START + TABLE + 4 * SLOT, ptr(ENTITY)),
        ] {
            write32(r, off, value);
        }
        write16(r, MEMBER + 12, SLOT as u16);
        write16(r, MEMBER + 16, 42);
        // An unfocused leader, no useful HUD cache, and no viable terrain.
        r[FOCUS + 0x3c..FOCUS + 0x44].fill(0xff);
        f
    }

    fn ground() -> Self {
        let mut f = Self::new(13);
        let r = &mut f.ram;
        let blocks = 0x14_0000;
        let grid = 0x15_0000;
        let frames = 0x16_0000;
        let part = 0x17_0000;
        write32(r, 0x325800, ptr(START));
        write32(r, 0x32583c, ptr(CAST));
        for (off, value) in [
            (0, 1),
            (0x1be, 4),
            (0x1c8, 2),
            (0x1d2, 2),
            (0x1e4, 1),
            (0x210, 1),
            (0x214, 1),
        ] {
            write16(r, START + off, value);
        }
        r[START + 0x1e0..START + 0x1e4].copy_from_slice(&[33, 24, 11, 8]);
        for (off, value) in [
            (0x200, 8),
            (0x218, 11),
            (0x21c, 8),
            (0x220, 8),
            (0x228, 0x022e_f3ec),
            (0x22c, ptr(blocks)),
            (0x234, ptr(grid)),
            (0x244, 8),
            (0x2dc, ptr(blocks)),
            (0x2e4, ptr(grid)),
        ] {
            write32(r, START + off, value);
        }
        for i in 0..9 {
            write16(r, blocks + 18 + 2 * i, 1);
        }
        for i in 0..8 * 64 {
            write16(r, grid + 2 * i, 1);
        }
        for (at, value) in [
            (CAST + 2, 12),
            (CAST + 4, 1),
            (CAST + 0x40, 3),
            (CAST + 0x12a, 0x300),
            (ANIM + 2, 0x231),
            (ANIM + 0x10, 0xf3ff),
            (ANIM + 0x12, 0xffff),
            (ANIM + 0x14, 0xf3ff),
            (ANIM + 0x1a, 0x0800),
            (ANIM + 0x1c, 64),
            (ANIM + 0x1e, 80),
            (ANIM + 0x32, 77),
            (part + 6, 0x0900),
        ] {
            write16(r, at, value);
        }
        r[ANIM + 0x41] = 3;
        for (at, value) in [
            (CAST + 0x38, 0x0232_23ac),
            (CAST + 0x3c, ptr(CAST)),
            (CAST + 0x15c, 70 * 256),
            (CAST + 0x164, 74 * 256),
            (CAST + 0x160, 78 * 256),
            (CAST + 0x168, 82 * 256),
            (ANIM + 0x54, ptr(frames)),
            (frames, ptr(part)),
        ] {
            write32(r, at, value);
        }
        write16(&mut f.oam, OBJECT, 80);
        write16(&mut f.oam, OBJECT + 2, 64);
        write16(&mut f.oam, OBJECT + 4, 0x384d);
        f
    }

    fn role(&self) -> Option<Role> {
        detect(&self.ram, &self.io, &self.oam, |engine, at| {
            assert_eq!(engine, 0);
            assert!(at.is_multiple_of(2) && (0xf000..0x10000).contains(&at));
            1
        })
    }
}

#[test]
fn the_dungeon_profile_survives_sprint_and_a_teammate_menu() {
    let mut f = Fixture::dungeon();
    assert_eq!(
        detect(&f.ram, &f.io, &f.oam, |_, _| panic!("BG read")),
        Some(Role::Dungeon)
    );
    f.ram[FOCUS + 0x2c] = 1;
    f.ram[FOCUS + 0x35] = 1;
    write16(&mut f.io, 0xc, 0x5c11);
    write32(&mut f.io, 0x50, 0x0a05_3b44);
    write16(&mut f.io, 0x1c, 299);
    assert_eq!(f.role(), Some(Role::Dungeon));
    f.ram[OPTION] = 3;
    write32(&mut f.ram, CONTROL + 16, 3);
    assert_eq!(f.role(), None);
    for (i, p) in [0x022e_8944, 0x022e_89c8, 0x022e_8a04, 0x022e_8a80]
        .into_iter()
        .enumerate()
    {
        write32(&mut f.ram, CONTROL + 20 + 4 * i, p);
    }
    assert_eq!(f.role(), Some(Role::Dungeon));
}

#[test]
fn a_controller_alone_cannot_keep_a_stale_camera_or_member() {
    let mut f = Fixture::dungeon();
    for at in [
        TOP,
        DUNGEON + 4,
        CONTROL + 4,
        CONTROL + 16,
        CONTROL + 20,
        CONTROL + 24,
        CONTROL + 28,
        CONTROL + 32,
        FOCUS + 16,
        FOCUS + 0x22,
        FOCUS + 0x29,
        FOCUS + 0x34,
        ENTITY,
        ENTITY + 4,
        ENTITY + 0xb4,
        LOCATION + 12,
        START + TABLE + 4 * SLOT,
        MEMBER + 6,
        MEMBER + 12,
    ] {
        f.ram[at] ^= 1;
        assert_eq!(f.role(), None, "change at {at:#x}");
        f.ram[at] ^= 1;
    }
    for value in [0, 1000, 0xffff] {
        write16(&mut f.ram, MEMBER + 16, value);
        assert_eq!(f.role(), None);
    }
}

#[test]
fn reject_invalid_indices_addresses_and_truncated_inputs() {
    let mut f = Fixture::dungeon();
    let no_bg = |_, _| 0;
    assert_eq!(detect(&f.ram[..0x3fffff], &f.io, &f.oam, no_bg), None);
    assert_eq!(detect(&f.ram, &f.io[..0x106d], &f.oam, no_bg), None);
    assert_eq!(detect(&f.ram, &f.io, &f.oam[..2047], no_bg), None);
    for bad in [0, 0x0200_0000, 0x022d_cb7c, 0xffff_ffff] {
        for off in [TOP, DUNGEON, DUNGEON + 4, FOCUS + 16] {
            let old = word(&f.ram, off);
            write32(&mut f.ram, off, bad);
            assert_eq!(f.role(), None);
            write32(&mut f.ram, off, old);
        }
    }
    for value in [56, 32 << 16, u32::MAX] {
        write32(&mut f.ram, FOCUS, value);
        assert_eq!(f.role(), None);
    }
}

#[test]
fn reject_swapped_outputs_capture_fade_and_title_even_after_a_good_frame() {
    for mut f in [Fixture::dungeon(), Fixture::ground()] {
        assert!(f.role().is_some());
        for (reg, bit) in [
            (0x305, 128),
            (0x304, 1),
            (0x304, 2),
            (0x305, 2),
            (0, 128),
            (0x1000, 128),
            (0x6c, 1),
            (0x67, 128),
            (14, 64),
            (0x100e, 64),
        ] {
            f.io[reg] ^= bit;
            assert_eq!(f.role(), None);
            f.io[reg] ^= bit;
        }
        f.ram[MODE] = 0;
        assert_eq!(f.role(), None);
        f.ram[MODE] = 2;
        write32(&mut f.ram, GROUP, 4);
        assert_eq!(f.role(), None);
    }
}

#[test]
fn a_brightness_blend_can_fade_without_touching_master_brightness() {
    for engine in [0, 0x1000] {
        let mut f = Fixture::dungeon();
        write16(&mut f.io, engine + 0x54, 7);
        write16(&mut f.io, engine + 0x50, 0x3f41);
        assert_eq!(f.role(), Some(Role::Dungeon));
        for mode in [0x00bf, 0x00ff] {
            write16(&mut f.io, engine + 0x50, mode);
            assert_eq!(f.role(), None);
        }
    }
}

#[test]
fn a_dark_secondary_panel_can_be_intentional_in_a_ground_scene() {
    let mut g = Fixture::ground();
    write16(&mut g.io, 0x106c, 0x8010);
    assert_eq!(g.role(), Some(Role::Ground));
    g.ram[CAST + 4] = 0;
    assert_eq!(g.role(), None);
    let mut d = Fixture::dungeon();
    write16(&mut d.io, 0x106c, 0x8010);
    assert_eq!(d.role(), None);
}

#[test]
fn require_a_live_ground_map_and_one_unique_a_object() {
    let mut f = Fixture::ground();
    assert_eq!(f.role(), Some(Role::Ground));
    assert_eq!(detect(&f.ram, &f.io, &f.oam, |_, _| 0), None);
    f.oam.copy_within(OBJECT..OBJECT + 8, OBJECT + 8);
    assert_eq!(f.role(), None);
    f.oam[OBJECT + 8..OBJECT + 16].fill(0);
    f.oam.copy_within(OBJECT..OBJECT + 8, 1024);
    f.oam[OBJECT + 4] ^= 1;
    assert_eq!(f.role(), None);
    f.oam[OBJECT + 4] ^= 1;
    f.ram[CAST + 0x3c] ^= 1;
    assert_eq!(f.role(), None);
}

#[test]
fn a_wrapped_object_position_is_not_an_onscreen_anchor() {
    let mut f = Fixture::ground();
    // Valid actor center one pixel left of a camera at x=8.
    write32(&mut f.ram, CAST + 0x15c, 6 * 256);
    write32(&mut f.ram, CAST + 0x164, 8 * 256);
    write16(&mut f.ram, ANIM + 0x1c, 0xffff);
    write16(&mut f.oam, OBJECT + 2, 511);
    assert_eq!(f.role(), None);
}
