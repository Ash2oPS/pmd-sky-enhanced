use super::*;

#[path = "tests/edge.rs"]
mod edge;
#[path = "tests/scanout.rs"]
mod scanout;

const START: usize = 0x000d_0000;
const TABLES: usize = 0x000e_0000;
const PEOPLE: usize = 0x0010_0000;

fn write16(data: &mut [u8], at: usize, n: u16) {
    data[at..at + 2].copy_from_slice(&n.to_le_bytes());
}
fn write32(data: &mut [u8], at: usize, n: u32) {
    data[at..at + 4].copy_from_slice(&n.to_le_bytes());
}
fn ptr(at: usize) -> u32 {
    0x0200_0000 + at as u32
}

struct Fixture {
    ram: Vec<u8>,
    io: [u8; 32],
}

fn pattern(bg: usize, x: usize, y: usize) -> u16 {
    let code = if bg == 2 { 0x3400 } else { 0xa800 };
    let cell = ((x / 3) + 2 * (y / 3)) % 3;
    code | (1 + cell * 9 + x % 3 + 3 * (y % 3)) as u16
}

impl Fixture {
    fn new(count: usize) -> Self {
        let mut ram = vec![0; 0x40_0000];
        let mut io = [0; 32];
        write32(&mut ram, OVERLAY_GROUP, 13);
        write32(&mut ram, MAP_POINTER, ptr(START));
        write32(&mut ram, ACTOR_POINTER, ptr(PEOPLE));
        write32(&mut io, 0, 0x10c00);
        for (off, value) in [
            (0, 1),
            (0x1be, 55),
            (0x1e4, count as u16),
            (0x210, 1),
            (0x214, count as u16),
        ] {
            write16(&mut ram, START + off, value);
        }
        ram[START + 0x1e0..START + 0x1e4].copy_from_slice(&[54, 42, 18, 14]);
        for (off, value) in [
            (0x218, 18),
            (0x21c, 14),
            (0x220, 176),
            (0x224, 144),
            (0x228, if count == 1 { 0x022e_f3ec } else { 0x022e_f6d8 }),
            (0x25c, 21),
            (0x260, 10),
        ] {
            write32(&mut ram, START + off, value);
        }
        for (slot, bg) in (4 - count..4).enumerate() {
            write16(&mut io, 8 + bg * 2, if bg == 2 { 0x5c12 } else { 0x5e1b });
            write16(&mut io, 16 + bg * 4, 21);
            write16(&mut io, 18 + bg * 4, 10);
            let tiles = TABLES + 0x10000 * slot;
            let grid = tiles + 0x8000;
            for (off, p) in [(0x22c, tiles), (0x2dc, tiles), (0x234, grid), (0x2e4, grid)] {
                write32(&mut ram, START + off + 4 * slot, ptr(p));
            }
            write16(&mut ram, START + 0x1c8 + slot * 12, 24);
            write16(&mut ram, START + 0x1ca + slot * 12, 4);
            write16(&mut ram, START + 0x1d2 + slot * 12, 4);
            for row in 0..14 {
                for col in 0..64 {
                    let id = if col < 18 {
                        1 + (col + 2 * row) % 3
                    } else {
                        0xffff
                    };
                    write16(&mut ram, grid + row * 128 + col * 2, id as u16);
                }
            }
            for cell in 0..3 {
                for dot in 0..9 {
                    write16(
                        &mut ram,
                        tiles + 18 * (1 + cell) + dot * 2,
                        pattern(bg, cell * 3 + dot % 3, dot / 3),
                    );
                }
            }
        }
        let mut this = Self { ram, io };
        this.pan(117, 58);
        this
    }

    fn pan(&mut self, x: u32, y: u32) {
        for off in [0x200, 0x244] {
            write32(&mut self.ram, START + off, x);
            write32(&mut self.ram, START + off + 4, y);
        }
    }

    // Decode the two screen blocks back to world coordinates, independently
    // of the mapping tables in the mock RAM.
    fn vram(&self, at: usize) -> u16 {
        let (bg, offset) = if at >= 0xf000 {
            (3, at - 0xf000)
        } else {
            (2, at - 0xe000)
        };
        let x = offset % 64 / 2 + 32 * (offset / 2048);
        let y = offset % 2048 / 64;
        let (cx, cy) = pair(&self.ram, START + 0x200);
        pattern(bg, x + cx as usize / 8 - 2, y + cy as usize / 8 - 1)
    }

    fn probe(&self) -> Option<Ground<'_>> {
        Ground::probe(&self.ram, &self.io, |at| self.vram(at))
    }
}

#[test]
fn one_and_two_planes_resolve_the_whole_map_and_stop_at_its_boundaries() {
    for count in [1, 2] {
        let f = Fixture::new(count);
        let mut calls = 0;
        let g = Ground::probe(&f.ram, &f.io, |at| {
            calls += 1;
            f.vram(at)
        })
        .unwrap();
        assert_eq!(calls, 9 * count);
        assert_eq!(g.camera(), (117, 58));
        assert_eq!(g.bounds(), (432, 336));
        assert_eq!(g.layers(), 4 - count..4);
        for bg in g.layers() {
            for y in 0..336 {
                for x in 0..432 {
                    assert_eq!(
                        g.entry(bg, x, y),
                        Some(pattern(bg, x as usize / 8, y as usize / 8))
                    );
                }
            }
            for (x, y) in [(-1, 0), (0, -1), (432, 1), (1, 336), (i32::MIN, i32::MAX)] {
                assert_eq!(g.entry(bg, x, y), None);
            }
        }
        for bg in [3 - count, 4, usize::MAX] {
            assert_eq!(g.entry(bg, 0, 0), None);
        }
    }
}

#[test]
fn a_verified_front_can_cover_the_back_but_an_empty_window_is_not_a_scene() {
    for count in [1, 2] {
        let mut f = Fixture::new(count);
        let grid = TABLES + 0x10000 * (count - 1) + 0x8000;
        f.ram[grid..grid + 128 * 14].fill(0);
        let sparse = |at| if at < 0xf000 { f.vram(at) } else { 0 };
        assert_eq!(Ground::probe(&f.ram, &f.io, sparse).is_some(), count == 2);
        assert!(
            Ground::probe(&f.ram, &f.io, |at| if at == 0xf000 + 4 * 64 + 16 {
                1
            } else {
                sparse(at)
            })
            .is_none()
        );
    }
}

#[test]
fn narrow_scenery_between_empty_anchors_must_also_match_vram() {
    let mut f = Fixture::new(1);
    let grid = TABLES + 0x8000;
    f.ram[grid..grid + 128 * 14].fill(0);
    write16(&mut f.ram, grid + 4 * 128 + 7 * 2, 1);
    // World tile (21,12) maps to screen tile (9,6).
    let tile = |at: usize| {
        let x = (at - 0xf000) % 64 / 2;
        let y = (at - 0xf000) % 2048 / 64;
        if at < 0xf800 && (9..12).contains(&x) && (6..9).contains(&y) {
            0xa800 | (1 + x - 9 + 3 * (y - 6)) as u16
        } else {
            0
        }
    };
    assert!(Ground::probe(&f.ram, &f.io, tile).is_some());
    assert!(Ground::probe(&f.ram, &f.io, |_| 0).is_none());
}

#[test]
fn camera_motion_keeps_identity_but_a_new_map_variant_changes_it() {
    let mut f = Fixture::new(2);
    let id = f.probe().unwrap().identity();
    f.pan(141, 82);
    assert_eq!(f.probe().unwrap().identity(), id);
    write16(&mut f.ram, START + 0x1be, 56);
    assert_ne!(f.probe().unwrap().identity(), id);
}

#[test]
fn stale_vram_in_either_plane_and_inconsistent_camera_fail_closed() {
    let mut f = Fixture::new(2);
    for bg in [2, 3] {
        for selected in 0..9 {
            let mut visits = 0;
            let state = Ground::probe(&f.ram, &f.io, |at| {
                let bad = visits == (bg - 2) * 9 + selected;
                visits += 1;
                f.vram(at) ^ u16::from(bad)
            });
            assert!(state.is_none());
        }
    }
    write16(&mut f.io, 0x18, 22);
    assert!(f.probe().is_none());
    write16(&mut f.io, 0x18, 21);
    write32(&mut f.ram, START + 0x244, 125);
    assert!(f.probe().is_none());
    f.pan(118, 58);
    assert!(f.probe().is_none());
    f.pan(181, 58);
    assert!(f.probe().is_none());
}

#[test]
fn missing_memory_overlay_and_unverified_modes_never_probe_vram() {
    let mut f = Fixture::new(1);
    let stop = |_| panic!("reached the texture before validating its descriptor");
    assert!(Ground::probe(&f.ram[..0x3f_ffff], &f.io, stop).is_none());
    assert!(Ground::probe(&f.ram, &f.io[..31], stop).is_none());
    for (offset, value) in [
        (OVERLAY_GROUP, 14),
        (MAP_POINTER, 0),
        (MAP_POINTER, 0x0240_0000),
        (MAP_POINTER, 0x022d_cb7c),
        (MAP_POINTER, ptr(START) + 1),
        (START + 0x214, 0x0001_0001),
        (START + 0x1e4, 3),
        (START + 0x228, 0),
        (START + 0x2dc, ptr(TABLES + 4)),
        (START + 0x2e4, u32::MAX),
        (START + 0x1c8, 0xffff_ffff),
        (START + 0x1d2, 1025),
    ] {
        let old = word(&f.ram, offset);
        write32(&mut f.ram, offset, value);
        assert!(Ground::probe(&f.ram, &f.io, stop).is_none());
        write32(&mut f.ram, offset, old);
    }
    for display in [0x10000, 0x10880, 0x10801, 0x01010800, 0x20800] {
        write32(&mut f.io, 0, display);
        assert!(Ground::probe(&f.ram, &f.io, stop).is_none());
    }
}

#[test]
fn invalid_offscreen_indices_are_never_renderable() {
    let mut f = Fixture::new(1);
    write16(&mut f.ram, TABLES + 0x8000, 0xffff);
    let g = f.probe().unwrap();
    assert_eq!(g.entry(3, 0, 0), None);
    write16(&mut f.ram, TABLES + 0x8000, 1);
    write16(&mut f.ram, TABLES + 18, 28);
    assert_eq!(f.probe().unwrap().entry(3, 0, 0), None);
    write16(&mut f.ram, TABLES + 0x8000, 0);
    assert_eq!(f.probe().unwrap().entry(3, 0, 0), Some(0));
}

#[test]
fn live_actor_uses_fixed_point_world_center_and_rejects_stale_records() {
    let mut f = Fixture::new(1);
    let slot = PEOPLE + ACTOR_BYTES;
    for (offset, value) in [(0, 1), (2, 72), (4, 1), (0x40, 3), (0x42, 1), (0x15a, 6)] {
        write16(&mut f.ram, slot + offset, value);
    }
    for (offset, value) in [
        (0x38, 0x0232_23ac),
        (0x3c, ptr(slot)),
        (0x15c, 512),
        (0x160, 768),
        (0x164, 2561),
        (0x168, 4351),
        (0x16c, 768),
    ] {
        write32(&mut f.ram, slot + offset, value);
    }
    let g = f.probe().unwrap();
    assert_eq!(
        g.actors().collect::<Vec<_>>(),
        [Actor {
            id: 1,
            kind: 72,
            x: 6,
            y: 9,
            direction: 6,
            height: 3
        }]
    );
    for (offset, value) in [
        (4, 0),
        (0x38, 0),
        (0x3c, ptr(PEOPLE)),
        (0x15c, i32::MAX as u32),
        (0x164, u32::MAX),
    ] {
        let old = word(&f.ram, slot + offset);
        write32(&mut f.ram, slot + offset, value);
        assert_eq!(f.probe().unwrap().actors().count(), 0);
        write32(&mut f.ram, slot + offset, old);
    }
    write32(&mut f.ram, ACTOR_POINTER, u32::MAX);
    assert_eq!(f.probe().unwrap().actors().count(), 0);
}

const CTRL: usize = PEOPLE + 0x198;
const FRAMES: usize = 0x0011_0000;
const FRAGMENTS: usize = 0x0011_4002;

fn with_fragment() -> Fixture {
    let mut f = Fixture::new(1);
    write32(&mut f.io, 0, 0x0021_1c10);
    for (offset, value) in [
        (PEOPLE + 2, 78),
        (PEOPLE + 4, 1),
        (PEOPLE + 0x40, 3),
        (PEOPLE + 0x12a, 0x300),
        (CTRL + 2, 0x231),
        (CTRL + 0x10, 0xf3ff),
        (CTRL + 0x12, 0xffff),
        (CTRL + 0x14, 0xf3ff),
        (CTRL + 0x1a, 0x800),
        (CTRL + 0x1c, (-48i16) as u16),
        (CTRL + 0x1e, 20),
        (CTRL + 0x20, (-2i16) as u16),
        (CTRL + 0x22, 3),
        (CTRL + 0x32, 39),
        (CTRL + 0x40, 0x0509),
        (CTRL + 0x70, 47),
        (FRAGMENTS + 4, 0x40ec),
        (FRAGMENTS + 6, 0x98f2),
        (FRAGMENTS + 8, 0xc00),
    ] {
        write16(&mut f.ram, offset, value);
    }
    for (offset, value) in [
        (PEOPLE + 0x38, 0x0232_23ac),
        (PEOPLE + 0x3c, ptr(PEOPLE)),
        (PEOPLE + 0x15c, 61 * 256),
        (PEOPLE + 0x160, 70 * 256),
        (PEOPLE + 0x164, 77 * 256),
        (PEOPLE + 0x168, 86 * 256),
        (CTRL + 0x54, ptr(FRAMES)),
        (FRAMES, ptr(FRAGMENTS)),
        (FRAMES + 4, ptr(FRAGMENTS + 10)),
    ] {
        write32(&mut f.ram, offset, value);
    }
    f
}

#[test]
fn fragment_key_tracks_actors_through_an_animation_but_not_across_reuse() {
    let mut f = with_fragment();
    let one = || f.probe().unwrap().fragments().next().unwrap();
    let first = one();
    assert_eq!((first.x, first.y), (-64, 3));
    assert_eq!(first.attributes, [0x4003, 0x91c0, 0x5827]);
    write16(&mut f.ram, FRAGMENTS + 16, 0x98f4);
    write16(&mut f.ram, CTRL + 0x3a, 1);
    let second = f.probe().unwrap().fragments().next().unwrap();
    assert_eq!((second.x, second.y), (-62, 23));
    assert_eq!(first.identity, second.identity);
    for (offset, new) in [
        (PEOPLE + 2, 79),
        (CTRL + 0x70, 48),
        (CTRL + 0x32, 40),
        (CTRL + 0x40, 0x0609),
    ] {
        let old = half(&f.ram, offset);
        write16(&mut f.ram, offset, new);
        let other = f.probe().unwrap().fragments().next().unwrap();
        assert_ne!(other.identity, first.identity);
        write16(&mut f.ram, offset, old);
    }
}

#[test]
fn two_fragments_have_distinct_keys_and_bad_termination_rejects_both() {
    let mut f = with_fragment();
    let mono = f.probe().unwrap().fragments().next().unwrap();
    write16(&mut f.ram, FRAGMENTS + 6, 0x90f2);
    write16(&mut f.ram, FRAGMENTS + 16, 0x2904);
    write16(&mut f.ram, FRAGMENTS + 18, 0xc02);
    let parts: Vec<_> = f.probe().unwrap().fragments().collect();
    assert_eq!(parts.len(), 2);
    assert_ne!(parts[0].identity, mono.identity);
    assert_ne!(parts[0].identity, parts[1].identity);
    assert_eq!(parts[1].attributes, [23, 0x21d2, 0x5829]);
    write16(&mut f.ram, FRAGMENTS + 16, 0x2104);
    assert_eq!(f.probe().unwrap().fragments().count(), 0);
}

#[test]
fn hidden_stale_distant_or_unknown_fragments_never_claim_an_object() {
    let mut f = with_fragment();
    for (offset, new) in [
        (PEOPLE + 0x12a, 0x380),
        (PEOPLE + 0x12a, 0x360),
        (PEOPLE + 0x12a, 0x700),
        (PEOPLE + 0x12a, 0xb00),
        (CTRL + 0x1c, 576),
        (CTRL + 0x20, (-3i16) as u16),
        (CTRL + 0x70, 96),
        (CTRL + 0x60, 1),
        (CTRL + 0x32, 1024),
        (CTRL + 0x40, 0x1009),
        (CTRL + 0x3a, 1024),
        (CTRL + 0x12, 0),
        (FRAGMENTS, 0xffff),
        (FRAGMENTS + 4, 0xc000),
        (FRAGMENTS + 8, 0x1000),
    ] {
        let old = half(&f.ram, offset);
        write16(&mut f.ram, offset, new);
        assert_eq!(f.probe().unwrap().fragments().count(), 0);
        write16(&mut f.ram, offset, old);
    }
    for (offset, new) in [
        (CTRL + 0x54, u32::MAX),
        (FRAMES, ptr(FRAGMENTS + 1)),
        (FRAMES, 0x022d_cb7e),
    ] {
        let old = word(&f.ram, offset);
        write32(&mut f.ram, offset, new);
        assert_eq!(f.probe().unwrap().fragments().count(), 0);
        write32(&mut f.ram, offset, old);
    }
    write32(&mut f.io, 0, 0x10c00);
    assert_eq!(f.probe().unwrap().fragments().count(), 0);
}
