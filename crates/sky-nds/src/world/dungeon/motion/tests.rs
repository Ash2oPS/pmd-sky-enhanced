//! A fictitious two-step creature with two flat, distinct byte patterns.
use super::super::super::super::{CAMERA, CELL_COUNT, CELLS, RAM_BASE, Scene, cell};
use super::super::super::TABLE;
use super::*;

const D: usize = 0x10_0000;
const E: usize = D + ENTITIES;
const M: usize = D + MONSTERS;
const C: usize = E + 0x2c;
const MD: usize = 0x12_0000;
const FILES: usize = 0x14_0000;
const ASSET: usize = FILES + 0x1000;
const ANIM: usize = ASSET + 0x100;
const PICS: usize = ASSET + 0x120;
const GROUPS: usize = ASSET + 0x200;
const DIR: usize = ASSET + 0x300;
const CLOCK: usize = ASSET + 0x400;
const FRAMES: usize = ASSET + 0x600;
const FIRST: usize = ASSET + 0x640;
const SECOND: usize = ASSET + 0x660;
const RUNS: usize = ASSET + 0x700;
const A: usize = RUNS + 0x20;
const B: usize = RUNS + 0x40;
const DATA: usize = ASSET + 0x800;

fn write(r: &mut [u8], at: usize, n: u32) {
    r[at..at + 4].copy_from_slice(&n.to_le_bytes());
}

fn short(r: &mut [u8], at: usize, n: u16) {
    r[at..at + 2].copy_from_slice(&n.to_le_bytes());
}

fn map(r: &[u8]) -> Dungeon<'_> {
    Dungeon {
        scene: Scene {
            data: &r[D..D + CAMERA + 72],
            address: RAM_BASE + D as u32,
            focus: (10, 9),
            room: 0xff,
            range: 2,
            lit: true,
            revealed: false,
            resetting: false,
        },
        ram: r,
        awaiting_start: false,
        linear_objects: true,
        terrain: None,
        origin: (124, 124),
        slots: [1; CELL_COUNT],
    }
}

fn fixture() -> Vec<u8> {
    let mut r = vec![0; 0x2d_cb80];
    for (at, to) in [
        (D + TABLE, E),
        (D + TABLE + 0x50, E),
        (E + 0xb4, M),
        (D + CELLS + 20 * cell((10, 9)).unwrap() + 12, E),
        (SPECIES, MD + 8),
        (WAN, FILES),
        (FILES + 0x30, ASSET),
        (ASSET, ANIM),
        (ASSET + 4, PICS),
        (C + 0x48, CLOCK),
        (C + 0x4c, CLOCK + 12),
        (C + 0x50, FRAMES + 8),
        (C + 0x54, FRAMES),
        (C + 0x58, RUNS),
        (C + 0x5c, DATA + 0x400),
        (ANIM, FRAMES),
        (ANIM + 4, FRAMES + 8),
        (ANIM + 8, GROUPS),
        (GROUPS + 7 * 8, DIR),
        (DIR + 8, CLOCK),
        (PICS, RUNS),
        (PICS + 4, DATA + 0x400),
        (FRAMES, FIRST),
        (FRAMES + 4, SECOND),
        (RUNS, A),
        (RUNS + 4, B),
        (A, DATA),
        (B, DATA + 256),
    ] {
        write(&mut r, at, RAM_BASE + to as u32);
    }
    for (at, n) in [
        (E, 1),
        (E + 4, 10 | 9 << 16),
        (E + 12, 252 << 8),
        (E + 16, 232 << 8),
        (D + CAMERA + 8, 124 | 124 << 16),
        (C, 0x0231_8000),
        (C + 0x1c, 128 | 108 << 16),
        (MD + 4, SPECIES_COUNT as u32),
        (A + 4, 256),
        (B + 4, 256),
    ] {
        write(&mut r, at, n);
    }
    for (at, n) in [
        (E + 0x20, 1),
        (E + 0x26, 31),
        (E + 0xae, 0x0707),
        (E + 0xb0, 0x0202),
        (M + 2, 37),
        (M + 4, 37),
        (M + 6, 0x0100),
        (M + 0x10, 40),
        (C + 4, 1),
        (C + 6, 3),
        (C + 8, 2),
        (C + 12, 4),
        (C + 0x10, 0xf3ff),
        (C + 0x12, 0xffff),
        (C + 0x14, 0xf3ff),
        (C + 0x1a, 0xc00),
        (C + 0x30, 8),
        (C + 0x32, 0x50),
        (C + 0x76, 7),
        (C + 0x78, 2),
        (MD + 8 + 37 * SPECIES_BYTES + 0x10, 8),
        (FILES + 0x24, 8),
        (FILES + 0x2c, 1),
        (ASSET + 8, 1),
        (ANIM + 12, 8),
        (PICS + 14, 2),
        (GROUPS + 7 * 8 + 4, 8),
        (CLOCK, 5),
        (CLOCK + 12, 4),
        (CLOCK + 14, 1),
        (SECOND, 1),
    ] {
        short(&mut r, at, n);
    }
    for at in [FIRST, SECOND] {
        short(&mut r, at + 4, 0x81f0);
        short(&mut r, at + 6, 0x88f8);
        short(&mut r, at + 8, 0xc00);
    }
    r[FILES + 0x21] = 2;
    r[C + 0x41] = 16;
    r[MD..MD + 4].copy_from_slice(b"MD\0\0");
    r[DATA..DATA + 256].fill(0x33);
    r[DATA + 256..DATA + 512].fill(0x77);
    r
}

fn parts(r: &[u8]) -> (Fragment, Fragment) {
    let world = map(r);
    let source = world.animation(0).unwrap();
    let body = source.first_part(r, 0).unwrap().body;
    (body, shadow(&source, body, 0, true))
}

fn read(r: &[u8], body: Fragment, ground: Fragment) -> Option<Motion> {
    map(r).motion(body, ground, None, |_| 3)
}

#[test]
fn matches_the_displayed_step_to_both_clocks_and_an_anchor() {
    let r = fixture();
    let (b, g) = parts(&r);
    let m = read(&r, b, g).unwrap();
    assert_eq!((m.kind, m.member, m.leader), (37, Some(0), true));
    assert_eq!((m.animation, m.direction, m.frame, m.frames), (7, 2, 0, 2));
    assert_eq!((m.x, m.y, m.elapsed, m.duration), (128, 108, 2, 9));
    assert_eq!(m.id, b.identity);
    assert!(map(&r).held_motion(m, b, g, None, |_| 3).is_none());
}

#[test]
fn rejects_stale_identity_duplicate_generation_and_unbound_resources() {
    let mut r = fixture();
    let (b, g) = parts(&r);
    for at in [
        E + 0x26,
        E + 0xaf,
        E + 0xb1,
        M + 2,
        M + 4,
        M + 12,
        M + 0xef,
        C + 0x78,
        MD + 8 + 37 * SPECIES_BYTES + 0x10,
        FILES + 0x24,
        ANIM + 12,
        PICS + 4,
        GROUPS + 7 * 8 + 4,
        DIR + 8,
        CLOCK + 4,
        C + 6,
        C + 10,
        C + 12,
        C + 0x4c,
    ] {
        r[at] ^= 1;
        assert!(read(&r, b, g).is_none(), "accepted {at:x}");
        r[at] ^= 1;
    }
    assert!(
        map(&r)
            .motion(b, g, None, |at| if at == 0x50 * 128 + 511 { 2 } else { 3 })
            .is_none()
    );
    assert!(read(&r, b, shifted(g, 1, 0)).is_none());
    assert!(read(&r, b, Fragment { x: i32::MAX, ..g }).is_none());
    // A second file with identical species metadata is not the home file.
    r.copy_within(FILES..FILES + 56, FILES + 56);
    short(&mut r, C + 0x70, 1);
    assert!(read(&r, b, g).is_none());
    short(&mut r, C + 0x70, 0);
    // Even a valid-looking pointer beyond the end of the frame table
    // must not be interpreted as a drawable frame.
    write(&mut r, FRAMES + 8, RAM_BASE + FIRST as u32);
    short(&mut r, CLOCK + 2, 2);
    short(&mut r, C + 0x3a, 2);
    short(&mut r, C + 0x3c, 2);
    assert!(read(&r, b, g).is_none());
    assert!(map(&r).footing(b, g, None, |_| 3).is_none());
    short(&mut r, CLOCK + 2, 0);
    short(&mut r, C + 0x3a, 0);
    short(&mut r, C + 0x3c, 0);
    assert!(read(&r, b, g).is_some());
    write(&mut r, E + ENTITY_SIZE, 1);
    short(&mut r, E + ENTITY_SIZE + 0x26, 31);
    assert!(read(&r, b, g).is_none());
}

#[test]
fn dirty_control_uses_the_uploaded_step_and_bounds_the_permitted_lag() {
    let mut r = fixture();
    let (b, g) = parts(&r);
    short(&mut r, C, 0x8800);
    short(&mut r, C + 0x3a, 1);
    write(&mut r, C + 0x4c, RAM_BASE + CLOCK as u32 + 24);
    for i in 0..=3 {
        short(&mut r, C + 6, 4 - i);
        short(&mut r, C + 12, 7 + i);
        let selected = read(&r, b, g).map(|p| (p.frame, p.elapsed));
        assert_eq!(selected, (i < 3).then_some((0, 4)));
    }
    short(&mut r, C, 0x8000);
    assert!(read(&r, b, g).is_none());
    short(&mut r, C + 0x3c, 1);
    short(&mut r, C + 6, 0);
    short(&mut r, C + 12, 11);
    assert!(map(&r).motion(b, g, None, |_| 7).is_none());
    short(&mut r, C, 0xa000);
    let last = map(&r).motion(b, g, None, |_| 7).unwrap();
    assert_eq!((last.frame, last.elapsed, last.duration), (1, 8, 9));
}

#[test]
fn duplicate_possible_steps_and_unterminated_or_unknown_groups_fail_closed() {
    let mut r = fixture();
    let (b, g) = parts(&r);
    short(&mut r, C, 0x8800);
    short(&mut r, C + 0x3a, 1);
    write(&mut r, C + 0x4c, RAM_BASE + CLOCK as u32 + 36);
    short(&mut r, C + 6, 4);
    short(&mut r, C + 12, 8);
    short(&mut r, CLOCK + 12, 1);
    short(&mut r, CLOCK + 14, 0);
    short(&mut r, CLOCK + 24, 4);
    short(&mut r, CLOCK + 26, 1);
    assert!(read(&r, b, g).is_none());
    let header = &r[ANIM..ANIM + 14];
    assert!(Sequence::read(&r, header, 7, 2).is_some());
    assert!(Sequence::read(&r, header, 3, 2).is_none());
    assert!(Sequence::read(&r, header, 7, 8).is_none());
    for i in 0..33 {
        r[CLOCK + 12 * i] = 1;
    }
    assert!(Sequence::read(&r, &r[ANIM..ANIM + 14], 7, 2).is_none());
}

#[test]
fn sprint_uses_an_existing_submission_and_rechecks_the_old_attachment() {
    let mut r = fixture();
    let (b, g) = parts(&r);
    let m = read(&r, b, g).unwrap();
    r[D + CAMERA + 0x2c] = 1;
    short(&mut r, D + CAMERA + 8, 148);
    short(&mut r, C + 0x1c, 104);
    short(&mut r, C + 0x76, 0);
    short(&mut r, E + 0xae, 0);
    let d = map(&r);
    assert!(d.motion(b, g, None, |_| 3).is_none());
    assert!(d.held_motion(m, b, g, None, |_| 3) == Some(m));
    assert!(d.held_motion(m, b, g, None, |_| 7).is_none());
    assert!(
        d.held_motion(m, b, shifted(g, 24, 0), None, |_| 3)
            .is_none()
    );
    for bad in [
        Motion { id: m.id ^ 1, ..m },
        Motion {
            kind: m.kind + 1,
            ..m
        },
        Motion { member: None, ..m },
        Motion { leader: false, ..m },
        Motion { frame: 1, ..m },
        Motion { elapsed: 9, ..m },
    ] {
        assert!(d.held_motion(bad, b, g, None, |_| 3).is_none());
    }
}

#[test]
fn split_body_requires_the_second_geometry_and_every_uploaded_pixel() {
    let mut r = fixture();
    short(&mut r, FIRST + 6, 0x80f8);
    short(&mut r, FIRST + 10, 1);
    short(&mut r, FIRST + 14, 0x81f0);
    short(&mut r, FIRST + 16, 0x4908);
    short(&mut r, FIRST + 18, 0xc02);
    write(&mut r, B + 4, 128);
    let (b, g) = parts(&r);
    let mut s = shifted(b, 16, 0);
    s.identity |= 32;
    s.attributes[1] = (s.attributes[1] & 511) | 0x4000;
    s.attributes[2] += 4;
    let bytes = |a| if a < 0x50 * 128 + 512 { 3 } else { 7 };
    let d = map(&r);
    assert!(d.motion(b, g, Some(s), bytes).is_some());
    assert!(d.motion(b, g, None, bytes).is_none());
    assert!(d.motion(b, g, Some(shifted(s, 1, 0)), bytes).is_none());
    assert!(
        d.motion(b, g, Some(s), |a| if a == 0x50 * 128 + 767 {
            0
        } else {
            bytes(a)
        })
        .is_none()
    );
}

#[test]
fn attack_file_can_change_but_both_resources_must_match_the_species() {
    let mut r = fixture();
    r.copy_within(FILES..FILES + 56, FILES + 56);
    short(&mut r, FILES + 56 + 0x22, 1);
    short(&mut r, C + 0x70, 1);
    r[E + 0x28] = 1;
    let (b, g) = parts(&r);
    for index in [1u16, 4] {
        r.copy_within(GROUPS + 56..GROUPS + 64, GROUPS + 8 * usize::from(index));
        short(&mut r, E + 0xae, index * 0x101);
        short(&mut r, C + 0x76, index);
        let m = read(&r, b, g).unwrap();
        assert_eq!((m.animation, m.kind), (index as u8, 37));
        for at in [FILES + 0x24, FILES + 56 + 0x24, E + 0x28] {
            r[at] ^= 1;
            assert!(read(&r, b, g).is_none());
            r[at] ^= 1;
        }
    }
}

#[test]
fn mirrored_strip_extends_left_without_changing_the_foot() {
    let mut r = fixture();
    short(&mut r, FIRST + 6, 0x90f8);
    short(&mut r, FIRST + 10, 1);
    short(&mut r, FIRST + 14, 0x81f0);
    short(&mut r, FIRST + 16, 0x58f0);
    short(&mut r, FIRST + 18, 0xc02);
    write(&mut r, B + 4, 128);
    let (b, g) = parts(&r);
    let mut s = shifted(b, -8, 0);
    s.identity |= 32;
    s.attributes[1] = (s.attributes[1] & 511) | 0x5000;
    s.attributes[2] += 4;
    let bytes = |a| if a < 0x50 * 128 + 512 { 3 } else { 7 };
    let m = map(&r).motion(b, g, Some(s), bytes).unwrap();
    assert_eq!((m.x, m.y), (128, 108));
    s.attributes[1] ^= 0x1000;
    assert!(map(&r).motion(b, g, Some(s), bytes).is_none());
}

#[test]
fn wide_nonmember_shadow_and_body_have_independent_offsets() {
    let mut r = fixture();
    short(&mut r, M + 6, 1);
    r[M + 0x220] = 1;
    r[MD + 8 + 37 * SPECIES_BYTES + 0x2e] = 1;
    r[C + 0x41] = 3;
    for at in [CLOCK + 4, C + 0x20] {
        short(&mut r, at, 4);
        short(&mut r, at + 2, (-2i16) as u16);
        short(&mut r, at + 4, (-5i16) as u16);
        short(&mut r, at + 6, 1);
    }
    let d = map(&r);
    let source = d.animation(0).unwrap();
    let b = source.first_part(&r, 0).unwrap().body;
    let g = shadow(&source, b, 1, false);
    let m = d.motion(b, g, None, |_| 0x33).unwrap();
    assert_eq!((m.x, m.y, m.member, m.leader), (123, 109, None, false));
    assert_ne!((b.x + 8, b.y + 16), (m.x, m.y));
    r[M + 7] = 1;
    assert!(map(&r).motion(b, g, None, |_| 0x33).is_none());
}

#[path = "tests/footing.rs"]
mod footing;
#[path = "tests/impact.rs"]
mod impact;
#[path = "tests/resident.rs"]
mod resident;
