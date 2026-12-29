//! A floor can be visible before the numeric HUD is ready.
use super::*;

const SOUTH: (usize, usize) = (23, 13);
const WEST: (usize, usize) = (22, 12);

fn formation(starting: bool) -> Fixture {
    let mut f = team_fixture();
    clear_queue(&mut f);
    let (ox, oy) = center(HOME);
    write32(&mut f.ram, CAM + 4, packed(HOME.0, HOME.1));
    pair(&mut f, CAM + 12, (ox, oy));
    f.ram[CAM + 0x20] = 3;
    f.ram[CAM + 0x24] = 1;
    f.ram[CAM + 0x31] = u8::from(!starting);
    f.ram[CAM + 0x38..CAM + 0x44].fill(0xff);
    write32(&mut f.ram, tile(25, 12) + 12, 0);
    for (i, shown) in [HOME, WEST, EAST, SOUTH].into_iter().enumerate() {
        let a = ACTOR + i * ENTITY_SIZE;
        let c = a + 0x2c;
        let info = INFO + i * 0x240;
        let ptr = RAM_BASE + a as u32;
        let dir = [0, 2, 6, 4][i];
        let (x, y) = center(shown);
        let target = match (starting, i) {
            (true, 0) => NORTH,
            (true, 3) => HOME,
            _ => shown,
        };
        write32(&mut f.ram, START + 0x12b28 + i * 4, ptr);
        write32(&mut f.ram, START + 0x12b78 + i * 4, ptr);
        write32(&mut f.ram, tile(target.0, target.1) + 12, ptr);
        write32(&mut f.ram, a, 1);
        write32(&mut f.ram, a + 4, packed(target.0, target.1));
        if target == shown {
            pair(&mut f, a + 8, (-2, -2));
        } else {
            write32(&mut f.ram, a + 8, packed(shown.0, shown.1));
        }
        write32(&mut f.ram, a + 0xb4, RAM_BASE + info as u32);
        f.ram[info + 6] = 0;
        f.ram[info + 7] = u8::from(i == 0);
        f.ram[info + 10] = 10 + i as u8;
        write16(&mut f.ram, info + 4, 100 + i as u16);
        write16(&mut f.ram, info + 12, i as u16);
        write16(&mut f.ram, info + 16, 20 + i as u16);
        write16(&mut f.ram, info + 18, 30 + i as u16);
        f.ram[a + 0x20] = 1;
        write16(&mut f.ram, a + 0x26, 34 + i as u16);
        place(&mut f, a + 12, (x, y));
        place(&mut f, a + 20, (x, y));
        write16(&mut f.ram, a + 0xae, 0x0707);
        f.ram[a + 0xb0] = if target == shown { dir } else { 4 };
        f.ram[a + 0xb1] = dir;
        write32(&mut f.ram, c, 0x0231_8000);
        write16(&mut f.ram, c + 0x1a, 0xc00);
        pair(&mut f, c + 0x1c, (128 + x - ox, 108 + y - oy));
        write16(&mut f.ram, c + 0x3a, 3);
        write16(&mut f.ram, c + 0x3c, 3);
        write16(&mut f.ram, c + 0x76, 7);
        write16(&mut f.ram, c + 0x78, u16::from(dir));
    }
    f
}

fn probe(f: &Fixture, a: u16, b: u16) -> Option<Dungeon<'_>> {
    let mut io = [0; 0x106e];
    io[..0x54].copy_from_slice(&f.terrain_io());
    write16(&mut io, 0x6c, a);
    write16(&mut io, 0x106c, b);
    Dungeon::probe(&f.ram, &io, |at| {
        if (MAP..MAP + 4096).contains(&at) {
            f.map[(at - MAP) / 2]
        } else {
            0
        }
    })
}

#[test]
fn a_fixed_beach_arena_cross_fades_with_the_leader_on_the_spawn_tile() {
    let mut f = formation(false);
    f.ram[CAM + 0x21] = 0;
    f.ram[CAM + 0x23] = 1;
    write16(&mut f.ram, START + GEN + 0x10, 170);
    for (a, b) in [(0x4001, 0x8001), (0, 0)] {
        assert_eq!(probe(&f, a, b).unwrap().camera(), center(HOME));
        for at in [
            CAM + 0x21,
            CAM + 0x24,
            CAM + 0x31,
            CAM + 0x38,
            ACTOR + 8,
            ACTOR + 0x20,
            START + GEN + 0x10,
            START + GEN + 0x8c1c,
        ] {
            f.ram[at] ^= 1;
            assert!(probe(&f, a, b).is_none());
            f.ram[at] ^= 1;
        }
    }
    for (a, b) in [(0x4001, 0), (0, 0x8001), (0x4001, 0x4001), (0x4002, 0x8002)] {
        assert!(probe(&f, a, b).is_none());
    }
}

#[test]
fn the_spawn_pose_stays_on_screen_through_the_first_reservation() {
    for (starting, brightness) in [(false, 0x8001), (false, 0), (true, 0)] {
        let f = formation(starting);
        let d = probe(&f, brightness, brightness).unwrap();
        let (x, y) = center(HOME);
        assert_eq!(d.camera(), (x, y));
        assert!(!d.pending_scroll() && !d.delayed_marker());
        assert!(d.party().is_none());
        assert_eq!(d.panel_party().is_some(), starting);
        assert_eq!(
            d.actors()
                .map(|a| (a.x - x, a.y - y, a.direction))
                .collect::<Vec<_>>(),
            [(128, 108, 0), (104, 108, 2), (152, 108, 6), (128, 132, 4)]
        );
        assert!(d.extension(x - 1, y + 96).is_some());
        assert!(d.extension(x + 256, y + 96).is_some());
    }
}

#[test]
fn a_dim_floor_keeps_the_two_member_formation_during_an_idle_pose_change() {
    let mut f = formation(false);
    f.ram[CAM + 0x21] = 2;
    f.ram[CAM + 0x24] = 0;
    // Two empty party slots. The active table already has enemies here.
    for (i, (x, y)) in [(2, EAST), (3, SOUTH)] {
        let a = ACTOR + i * ENTITY_SIZE;
        f.ram[a..a + ENTITY_SIZE].fill(0);
        write32(&mut f.ram, tile(x, y) + 12, 0);
        let other = a + 2 * ENTITY_SIZE;
        write32(&mut f.ram, START + 0x12b78 + i * 4, RAM_BASE + other as u32);
    }
    for pending in [false, true] {
        if pending {
            write32(&mut f.ram, CTRL, 0x0231_8800);
            write16(&mut f.ram, CTRL + 0x3a, 11);
        }
        let d = probe(&f, 0, 0).unwrap();
        assert_eq!(d.camera(), center(HOME));
        assert_eq!(d.actors().count(), 2);
        assert!(!d.pending_scroll());
        assert!(d.party().is_none() && d.panel_party().is_none());
        assert!(
            d.extension(center(HOME).0 - 1, center(HOME).1 + 96)
                .is_some()
        );
        for at in [
            CAM + 4,
            CAM + 12,
            CAM + 0x31,
            START + GEN + 0x8c1c,
            ACTOR + 8,
            PARTNER + 20,
            PARTNER + 0x26,
            CTRL,
            CTRL + 1,
            ACTOR + 2 * ENTITY_SIZE + 0xb4,
            ACTOR + 3 * ENTITY_SIZE,
        ] {
            f.ram[at] ^= 1;
            assert!(probe(&f, 0, 0).is_none(), "{pending} {at:#x}");
            f.ram[at] ^= 1;
        }
        f.ram[CTRL + 1] ^= 8;
        assert!(probe(&f, 0, 0).is_none());
        f.ram[CTRL + 1] ^= 8;
        assert!(probe(&f, 0, 0x8001).is_none());
    }
    write16(&mut f.ram, CTRL + 0x3c, 1024);
    assert!(probe(&f, 0, 0).is_none());
}

#[test]
fn other_fades_and_inconsistent_party_or_spawn_states_keep_native() {
    for starting in [false, true] {
        let mut f = formation(starting);
        for (a, b) in [
            (0, 0x8001),
            (0x8001, 0),
            (0x8002, 0x8002),
            (0x8010, 0x8010),
            (0x4001, 0x4001),
        ] {
            assert!(probe(&f, a, b).is_none());
        }
        assert_eq!(probe(&f, 0x8001, 0x8001).is_some(), !starting);
        for at in [
            START + GEN + 0x8c1c,
            START + GEN + 0x8c1e,
            CAM + 0x38,
            CAM + 0x31,
            CAM + 0x23,
            CAM + 0x24,
            CAM + 0x2d,
            CAM + 4,
            CAM + 6,
            CAM + 12,
            CAM + 14,
            tile(WEST.0, WEST.1) + 2,
            tile(WEST.0, WEST.1) + 12,
            START + 0x12b78 + 4,
            INFO + 0x240 + 6,
            INFO + 0x240 + 7,
        ] {
            f.ram[at] ^= 1;
            assert!(probe(&f, 0, 0).is_none(), "{starting} {at:#x}");
            f.ram[at] ^= 1;
        }
        for i in 0..4 {
            let a = ACTOR + i * ENTITY_SIZE;
            for offset in [
                4, 8, 10, 13, 17, 21, 25, 0x20, 0x48, 0x4a, 0x68, 0xa2, 0xa4, 0xae, 0xb0,
            ] {
                f.ram[a + offset] ^= 1;
                assert!(probe(&f, 0, 0).is_none(), "{starting} {i} {offset:#x}");
                f.ram[a + offset] ^= 1;
            }
        }
        for id in [0, 34] {
            write16(&mut f.ram, PARTNER + 0x26, id);
            assert!(probe(&f, 0, 0).is_none());
        }
        write16(&mut f.ram, PARTNER + 0x26, 35);
        assert!(probe(&f, 0, 0).is_some());
        let (x, y) = center(HOME);
        f.map[Fixture::index(x + 255, y + 191)] ^= 1;
        assert!(probe(&f, 0, 0).is_none());
    }
}
