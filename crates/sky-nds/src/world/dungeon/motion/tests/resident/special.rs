use super::*;

fn palette(r: &mut [u8]) {
    write(r, DATA + 0x400, RAM_BASE + DATA as u32 + 0x500);
    write(r, DATA + 0x404, 0x0010_0000);
    write(r, DATA + 0x408, 0x00ff_0000);
}

#[test]
fn reset_in_a_steady_grid_requires_the_same_disk_and_a_known_body() {
    let (mut r, attrs) = base(true, false);
    prepare(&mut r, &[]);
    write(&mut r, GFX + 0x40, 2);
    assert_eq!(sample(&r, &attrs, false, false).len(), 1);
    next_step(&mut r, false);
    short(&mut r, C, 0x8000);
    short(&mut r, C + 0x3c, 1);
    let shown = sample(&r, &attrs, false, false);
    assert_eq!(shown.len(), 1);
    assert!(shown[0].1.is_none());
    assert!(sample(&r, &attrs, true, false).is_empty());
    assert!(sample(&r, &attrs, false, true).is_empty());
    short(&mut r, CLOCK + 8, 1);
    assert!(sample(&r, &attrs, false, false).is_empty());
}

#[test]
fn a_new_single_pose_must_not_erase_a_submitted_strip() {
    let (mut r, mut attrs) = base(false, false);
    next_step(&mut r, false);
    palette(&mut r);
    write(&mut r, DIR, RAM_BASE + CLOCK as u32);
    short(&mut r, FIRST + 6, 0x80f8);
    short(&mut r, FIRST + 10, 1);
    short(&mut r, FIRST + 14, 0x81f0);
    short(&mut r, FIRST + 16, 0x4908);
    short(&mut r, FIRST + 18, 0xc02);
    write(&mut r, B + 4, 128);
    attrs[2] = attrs[1];
    attrs[1] = [0xa000 | 92, 0x4000 | 136, 0x0c54];
    let check = |r: &[u8], attrs: &Commands, corrupt: usize| {
        let d = panel(r);
        let byte = |at: usize| {
            if at == corrupt {
                return 0;
            }
            if (468 * 128..468 * 128 + 36).contains(&at) {
                return (at % 3 + 1) as u8;
            }
            match at.checked_sub(0x50 * 128) {
                Some(0..512) => 3,
                Some(512..768) => 7,
                _ => 0,
            }
        };
        let mut count = 0;
        d.edge_pairs(
            attrs,
            byte,
            |_, _| 0,
            |main, disk, side| {
                assert_eq!(main.attributes, attrs[0]);
                assert_eq!(side.unwrap().attributes, attrs[1]);
                assert_eq!(disk.attributes, attrs[2]);
                assert_eq!(d.motion(main, disk, side, byte).unwrap().frame, 0);
                count += 1;
            },
        );
        count
    };
    prepare(&mut r, &attrs[..3]);
    assert_eq!(check(&r, &attrs, 0), 1);
    let other = E + ENTITY_SIZE;
    write(&mut r, other, 1);
    short(&mut r, other + 0x26, 32);
    for start in [0x4f, 0x50, 0x54, 0x55] {
        short(&mut r, other + 0x2c + 0x32, start);
        assert_eq!(check(&r, &attrs, 0), 0);
    }
    write(&mut r, other, 0);
    for addr in [0x50 * 128, 0x50 * 128 + 767] {
        assert_eq!(check(&r, &attrs, addr), 0);
    }
    prepare(&mut r, &[]);
    assert_eq!(check(&r, &attrs, 0), 1);
    short(&mut r, C + 0x3c, 1);
    assert_eq!(check(&r, &attrs, 0), 0);
    short(&mut r, C + 0x3c, 0);
    attrs[1][1] += 1;
    assert_eq!(check(&r, &attrs, 0), 0);
}

#[test]
fn matching_disk_commands_require_a_reciprocal_midpoint() {
    let (mut r, mut attrs) = base(false, false);
    palette(&mut r);
    // Two distinct team allocations, one cell apart, facing each other.
    short(&mut r, D + CAMERA + 8, 136);
    write(&mut r, E + 8, 11 | 9 << 16);
    write(&mut r, E + 12, 264 << 8);
    short(&mut r, E + 0xae, 0);
    short(&mut r, E + 0xb0, 0x0606);
    short(&mut r, C + 0x76, 0);
    short(&mut r, C + 0x78, 6);
    r.copy_within(GROUPS + 56..GROUPS + 64, GROUPS);
    write(&mut r, DIR + 24, RAM_BASE + CLOCK as u32);
    r[M + 0x220] = 1;
    r[MD + 8 + 37 * SPECIES_BYTES + 0x2e] = 1;
    short(&mut r, FIRST + 4, 0x01f0);
    short(&mut r, FIRST + 6, 0x88f0);
    write(&mut r, A + 4, 512);
    r[DATA..DATA + 512].fill(0x33);
    let e = E + ENTITY_SIZE;
    let m = M + MONSTER_SIZE;
    let c = e + 0x2c;
    r.copy_within(E..E + ENTITY_SIZE, e);
    r.copy_within(M..M + MONSTER_SIZE, m);
    for at in [
        D + TABLE + 4,
        D + TABLE + 0x54,
        D + CELLS + 20 * cell((11, 9)).unwrap() + 12,
    ] {
        write(&mut r, at, RAM_BASE + e as u32);
    }
    write(&mut r, e + 0xb4, RAM_BASE + m as u32);
    write(&mut r, e + 4, 11 | 9 << 16);
    write(&mut r, e + 8, 10 | 9 << 16);
    short(&mut r, e + 0x26, 32);
    short(&mut r, e + 0xb0, 0x0202);
    short(&mut r, c + 0x78, 2);
    short(&mut r, c + 0x32, 0x60);
    r[m + 7] = 0;
    short(&mut r, m + 12, 1);
    attrs[0] = [0x205c, 0x8070, 0xc50];
    attrs[1] = [0x205c, 0x8070, 0xc60];
    attrs[2] = [0x6068, 120, 0xc00 | 469];
    attrs[3] = attrs[2];
    prepare(&mut r, &attrs[..4]);
    let check = |r: &[u8], attrs: &Commands, corrupt: usize| {
        let mut d = panel(r);
        d.origin = (136, 124);
        let byte = |at: usize| {
            if at == corrupt {
                return 0;
            }
            if (469 * 128..469 * 128 + 96).contains(&at) {
                return (at % 3 + 1) as u8;
            }
            if (469 * 128..470 * 128).contains(&at) {
                return 0;
            }
            3
        };
        let mut mask = 0;
        d.edge_pairs(
            attrs,
            byte,
            |_, _| 0,
            |main, disk, side| {
                assert_eq!(disk.attributes, attrs[2]);
                let found = d.motion(main, disk, side, byte).unwrap();
                assert_eq!((found.x, found.y), (128, 108));
                mask |= 1 << found.member.unwrap();
            },
        );
        mask
    };
    assert_eq!(check(&r, &attrs, 0), 3);
    // At the same midpoint the other way round, a walking partner can
    // already be on the second step of its own animation.
    let mut reversed = r.clone();
    for (a, old, new, dir) in [(E, 10, 11, 2), (e, 11, 10, 6)] {
        short(&mut reversed, a + 8, old);
        short(&mut reversed, a + 4, new);
        write(
            &mut reversed,
            D + CELLS + 20 * cell((i32::from(new), 9)).unwrap() + 12,
            RAM_BASE + a as u32,
        );
        short(&mut reversed, a + 0xb0, dir * 0x101);
        short(&mut reversed, a + 0x2c + 0x78, dir);
    }
    short(&mut reversed, CLOCK + 14, 0);
    write(&mut reversed, c + 0x4c, RAM_BASE + CLOCK as u32 + 24);
    short(&mut reversed, c + 6, 4);
    short(&mut reversed, c + 12, 7);
    assert_eq!(check(&reversed, &attrs, 0), 3);
    short(&mut reversed, c + 6, 3);
    assert_eq!(check(&reversed, &attrs, 0), 0);
    short(&mut r, e + 0x26, 31);
    assert_eq!(check(&r, &attrs, 0), 0);
    short(&mut r, e + 0x26, 32);
    for at in [
        e + 8,
        e + 12,
        e + 0x20,
        m + 0x170,
        c + 0x78,
        C + 6,
        LIST + 24,
    ] {
        r[at] ^= 1;
        assert_eq!(
            check(&r, &attrs, 0),
            0,
            "admitted crossing after changing {at:x}"
        );
        r[at] ^= 1;
    }
    for at in [0x50 * 128, 0x60 * 128, 469 * 128] {
        assert_eq!(check(&r, &attrs, at), 0);
    }
    attrs[4] = attrs[3];
    prepare(&mut r, &attrs[..5]);
    assert_eq!(check(&r, &attrs, 0), 0);
}
