//! Both the hit offset and an independent two-pixel sideways residual
//! have to match the *previous* walk. The queued pose is never displayed.
use super::*;

fn first_run(hit: bool) -> (Vec<u8>, Commands) {
    let (mut r, mut attrs) = impact();
    let cam = D + CAMERA;
    r[cam + 0x2c] = 1;
    r[cam + 0x24] = 1;
    write(&mut r, cam + 4, 10 | 8 << 16);
    write(&mut r, cam + 12, 124 | 98 << 16);
    write(&mut r, ALLY + 8, 11 | 8 << 16);
    for x in [9, 10, 11] {
        short(&mut r, D + CELLS + 20 * cell((x, 8)).unwrap() + 2, 3);
        short(&mut r, D + CELLS + 20 * cell((x, 9)).unwrap() + 2, 3);
    }
    write(&mut r, GROUPS, RAM_BASE + DIR as u32 + 64);
    short(&mut r, GROUPS + 4, 8);
    for dir in 0..8 {
        for p in [DIR, DIR + 64] {
            write(&mut r, p + 4 * dir, RAM_BASE + CLOCK as u32);
        }
    }
    // A clean control at the first tick of either the hit or the turn.
    let dy = if hit { -2i32 } else { 0 };
    for at in [CTRL + 0x20, CTRL + 0x24, HIT + 4, HIT + 8] {
        write(&mut r, at, (dy as u32) << 16);
    }
    short(&mut r, CTRL + 6, 2);
    short(&mut r, CTRL + 12, 0);
    if !hit {
        short(&mut r, ALLY + 0xae, 0x0707);
        short(&mut r, ALLY + 0xb0, 0x0101);
        short(&mut r, CTRL + 0x76, 7);
        short(&mut r, CTRL + 0x78, 1);
        write(&mut r, DIR + 4, RAM_BASE + HIT as u32);
    }
    let (x, y) = if hit { (152, 112) } else { (154, 108) };
    attrs[1] = [0x2000 | (y - 16), 0x8000 | (x - 16), 0xc60];
    attrs[3] = [0x6000 | (y - 4), x - 8, 0xc00 | 469];
    let mut queued = [attrs[0], attrs[1], attrs[2], attrs[3]];
    queued[1] = [0x2000 | ((92 + dy) as u16), 0x8088, 0xc60];
    queued[3] = [0x6000 | ((104 + dy) as u16), 144, 0xc00 | 469];
    for (i, row) in queued.iter().enumerate() {
        let n = i as u16;
        let mark = [
            0x2000 | (106 - 8 * (n >> 1)),
            ((3 - n) << 12) | (152 - 8 * (n & 1)),
            0xe00,
        ];
        for (j, (&part, &command)) in mark.iter().zip(row).enumerate() {
            short(&mut r, LIST + i * 8 + j * 2, part);
            short(&mut r, LIST + (i + 4) * 8 + j * 2, command);
        }
    }
    (r, attrs)
}

fn follows(r: &[u8], attrs: &Commands, hidden: bool, bad: usize) -> bool {
    let mut d = impact_room(r);
    d.origin = (124, 98);
    if hidden {
        d.slots[cell((11, 8)).unwrap()] |= HIDDEN;
    }
    let byte = pixels(bad);
    let mut found = false;
    d.edge_pairs(
        attrs,
        byte,
        |_, _| 0,
        |body, disk, strip| {
            if body.attributes[2] != 0xc60 {
                return;
            }
            assert!(!found && strip.is_none());
            assert_eq!((body.attributes, disk.attributes), (attrs[1], attrs[3]));
            assert!(d.motion(body, disk, None, byte).is_none());
            let foot = d.footing(body, disk, None, byte).unwrap();
            assert_eq!((foot.member, foot.leader), (Some(1), false));
            let (x, y) = if r[ALLY + 0xae] == 6 {
                (152, 112)
            } else {
                (154, 108)
            };
            assert_eq!((foot.x, foot.y), (x, y));
            let old = Motion {
                id: foot.id,
                kind: 37,
                member: Some(1),
                leader: false,
                animation: 0,
                direction: 4,
                frame: 0,
                frames: 2,
                elapsed: 1,
                duration: 9,
                x,
                y,
            };
            assert!(d.held_motion(old, body, disk, None, byte) == Some(old));
            assert!(
                d.held_motion(Motion { x: x + 2, ..old }, body, disk, None, byte)
                    .is_none()
            );
            found = true;
        },
    );
    found
}

#[test]
fn hit_and_sideways_turn_require_both_native_pairs_and_the_old_cell() {
    for hit in [true, false] {
        let (mut r, attrs) = first_run(hit);
        assert!(follows(&r, &attrs, false, 0));
        assert!(!follows(&r, &attrs, true, 0));
        for at in [0x60 * 128, 0x60 * 128 + 1023, 469 * 128] {
            assert!(!follows(&r, &attrs, false, at));
        }
        for at in [
            LIST,
            LIST + 24 + 4,
            LIST + 40,
            LIST + 56,
            GFX + 0x40,
            D + CAMERA + 4,
            D + CAMERA + 12,
            D + CAMERA + 0x24,
            D + CAMERA + 0x35,
            ALLY + 8,
            ALLY + 20,
            ALLY + 0x20,
            INFO + 6,
            INFO + 7,
            CTRL + 12,
            CTRL + 0x3c,
            HIT + 8,
            D + CELLS + 20 * cell((11, 8)).unwrap() + 2,
            DATA + 0x500 + 4,
        ] {
            let bit = if at == DATA + 0x500 + 4 { 8 } else { 1 };
            r[at] ^= bit;
            assert!(!follows(&r, &attrs, false, 0), "admitted {at:#x} hit={hit}");
            r[at] ^= bit;
        }
        for i in [1, 3] {
            let mut rows = attrs;
            rows[i][1] += 1;
            assert!(!follows(&r, &rows, false, 0));
        }
        let mut duplicate = attrs;
        duplicate[2] = duplicate[3];
        assert!(!follows(&r, &duplicate, false, 0));
        // Two prior directions could have owned the same displayed body
        // but require different disks. Do not select one by OAM order.
        let alternate = CLOCK + 120;
        r.copy_within(CLOCK..CLOCK + 24, alternate);
        short(&mut r, alternate + 8, 1);
        write(&mut r, DIR + 64 + 28, RAM_BASE + alternate as u32);
        assert!(!follows(&r, &attrs, false, 0));
    }
}
