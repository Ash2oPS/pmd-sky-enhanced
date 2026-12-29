//! Signed edge positions use synthetic commands and two distinct WAN colors.
use super::*;

const ALLY: usize = D + ENTITIES + ENTITY_SIZE;
const CONTROL: usize = ALLY + 0x2c;
const STATS: usize = D + MONSTERS + MONSTER_SIZE;

fn at_edge(flip: bool, previous: bool, x: i32, y: i32) -> Fixture {
    let mut f = two_parts(flip);
    let r = &mut f.ram;
    // The full sequence reader requires a physical team slot.
    r.copy_within(ENTITY..ENTITY + ENTITY_SIZE, ALLY);
    r.copy_within(INFO..INFO + MONSTER_SIZE, STATS);
    put32(r, ENTITY, 0);
    put32(r, D + TABLE + 16, 0);
    put32(r, D + TABLE + 4, ptr(ALLY));
    put32(r, D + TABLE + 0x54, ptr(ALLY));
    put32(r, ALLY + 0xb4, ptr(STATS));
    put(r, STATS + 12, 1);
    put(r, CONTROL + 0x30, 8);
    put(r, CONTROL + 12, 3);

    let (wx, wy) = (x + 172, y + 172);
    let (tx, ty) = (wx / 24, wy / 24);
    put32(r, CELL - 3 * 20 + 12, 0);
    put32(r, D + CELLS + 20 * (56 * ty + tx) as usize + 12, ptr(ALLY));
    put(r, ALLY + 4, tx as u16);
    put(r, ALLY + 6, ty as u16);
    put32(r, ALLY + 12, (wx as u32) << 8);
    put32(r, ALLY + 16, (wy as u32) << 8);
    put(r, CONTROL + 0x1c, x as u16);
    put(r, CONTROL + 0x1e, y as u16);
    if previous {
        put(r, CONTROL, 0x8800);
        put(r, CONTROL + 12, 7);
        put(r, CONTROL + 0x20, 1);
        put32(r, CONTROL + 0x4c, ptr(CLOCK + 24));
        r[CLOCK + 12] = 4;
        put(r, CLOCK + 16, 1);
    }
    for (i, dx, dy) in [
        (2, -8, -16),
        (3, if flip { -16 } else { 8 }, -16),
        (4, -4, -4),
    ] {
        let [a, b, t] = f.attrs[i];
        f.set(
            i,
            [
                (a & !255) | ((y + dy) as u16 & 255),
                (b & !511) | ((x + dx) as u16 & 511),
                t,
            ],
        );
    }
    f
}

#[test]
fn signed_core_strip_and_disk_keep_the_uploaded_step_at_all_eight_edges() {
    for flip in [false, true] {
        for previous in [false, true] {
            for (x, y) in [
                (0, 108),
                (256, 108),
                (128, 0),
                (128, 192),
                (0, 0),
                (256, 0),
                (0, 192),
                (256, 192),
            ] {
                let f = at_edge(flip, previous, x, y);
                let [body, side, disk] = triple(&f).unwrap();
                assert_eq!((body.x, body.y), (x - 8, y - 16));
                assert_eq!((side.x, side.y), (x + if flip { -16 } else { 8 }, y - 16));
                assert_eq!((disk.x, disk.y), (x - 4, y - 4));
                assert_eq!(body.identity | 32, side.identity);
                assert_eq!(body.identity | (1 << 62), disk.identity);
                let step = f
                    .map()
                    .unwrap()
                    .motion(body, disk, Some(side), |n| f.obj[n])
                    .unwrap();
                assert_eq!(
                    (step.member, step.frame, step.x, step.y),
                    (Some(1), 0, x, y)
                );
            }
        }
    }
}

#[test]
fn the_earlier_single_body_needs_the_live_step_and_disk_even_beyond_the_corner() {
    for (x, y) in [(-8, -16), (264, 208), (0, 192), (256, 0)] {
        let mut f = at_edge(false, true, x, y);
        put(&mut f.ram, FRAMES + 0x26, 0x88f8);
        put32(&mut f.ram, GROUP + 0x40, 4);
        f.set(3, f.attrs[4]);
        f.set(4, [0x200, 0, 0]);
        let pair = |f: &Fixture| {
            let mut found = None;
            f.map().unwrap().edge_pairs(
                &f.attrs,
                |n| f.obj[n],
                |_, n| f.palette[n],
                |body, ground, side| {
                    assert!(side.is_none() && found.is_none());
                    found = Some((body.x, body.y, ground.x, ground.y));
                },
            );
            found
        };
        assert_eq!(pair(&f), Some((x - 8, y - 16, x - 4, y - 4)));
        f.ram[CLOCK + 4] ^= 1;
        assert!(pair(&f).is_none());
        f.ram[CLOCK + 4] ^= 1;
        f.set(3, [0x200, 0, 0]);
        assert!(pair(&f).is_none());
    }
}

#[test]
fn an_ascending_landscape_pose_keeps_its_disk_at_the_edge() {
    let mut f = at_edge(false, true, 0, 108);
    put(&mut f.ram, FRAMES + 0x24, 0x41ec);
    put(&mut f.ram, FRAMES + 0x26, 0x88f0);
    put32(&mut f.ram, GROUP + 0x40, 4);
    f.set(2, [0x6058, 0x81f0, 0xc50]);
    f.set(3, f.attrs[4]);
    f.set(4, [0x200, 0, 0]);
    let sample = |f: &Fixture| {
        let mut got = Vec::new();
        f.map().unwrap().edge_pairs(
            &f.attrs,
            |n| f.obj[n],
            |_, n| f.palette[n],
            |body, disk, side| {
                assert!(side.is_none());
                got.push((body.x, body.y, disk.x, disk.y));
            },
        );
        got
    };
    assert_eq!(sample(&f), [(-16, 88, -4, 104)]);
    f.obj[BODY + 511] ^= 1;
    assert!(sample(&f).is_empty());
    f.obj[BODY + 511] ^= 1;
    f.set(3, [0x2068, 1, 0xdd4]);
    assert!(sample(&f).is_empty());
}

#[test]
fn a_wrapped_triple_needs_current_pixels_light_and_both_lists() {
    let mut f = at_edge(true, true, 0, 0);
    assert!(triple(&f).is_some());
    for slot in 2..=4 {
        let [a, b, t] = f.attrs[slot];
        f.set(slot, [a, b ^ 1, t]);
        assert!(triple(&f).is_none());
        f.set(slot, [a, b, t]);
    }
    for at in [BODY, BODY + 511, BODY + 512, BODY + 767] {
        f.obj[at] ^= 1;
        assert!(triple(&f).is_none());
        f.obj[at] ^= 1;
    }
    for at in [
        ALLY + 32,
        STATS + 0xef,
        STATS + 12,
        CONTROL + 12,
        CONTROL + 0x3c,
        CLOCK + 4,
        LIST + 16,
        LIST + 24,
        LIST + 32,
        D + CELLS + 20 * (56 * 7 + 7) + 2,
    ] {
        f.ram[at] ^= 1;
        assert!(triple(&f).is_none(), "guard {at:x}");
        f.ram[at] ^= 1;
    }
    f.palette[15] ^= 1;
    assert!(triple(&f).is_none());
}
