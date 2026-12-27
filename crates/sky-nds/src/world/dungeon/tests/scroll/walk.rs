//! Synthetic C2SP transitions. The camera, entity and queue move separately.
use super::*;

#[path = "walk/spawn.rs"]
mod spawn;

const CAM: usize = START + CAMERA;
const GFX: usize = 0x20_0000;
const LIST: usize = GFX + 0x100;
const GRAPHICS: usize = 0xb0508;
const LEADER: u32 = BASE + ENTITIES as u32;
const PARTNER: usize = ACTOR + ENTITY_SIZE;
const HOME: (usize, usize) = (23, 12);
const NORTH: (usize, usize) = (23, 11);
const EAST: (usize, usize) = (24, 12);

fn center((x, y): (usize, usize)) -> (i32, i32) {
    (x as i32 * 24 - 116, y as i32 * 24 - 92)
}

fn pair(f: &mut Fixture, at: usize, (x, y): (i32, i32)) {
    write16(&mut f.ram, at, x as u16);
    write16(&mut f.ram, at + 2, y as u16);
}

fn place(f: &mut Fixture, at: usize, (x, y): (i32, i32)) {
    write32(&mut f.ram, at, ((x + 128) << 8) as u32);
    write32(&mut f.ram, at + 4, ((y + 108) << 8) as u32);
}

fn clear_queue(f: &mut Fixture) {
    for (offset, value) in [
        (GRAPHICS, RAM_BASE + GFX as u32),
        (GFX + 0x20, 112),
        (GFX + 0x38, 0x0700_0000),
        (GFX + 0x3c, RAM_BASE + LIST as u32),
        (GFX + 0x40, 0),
        (GFX + 0x64, 0x0640_0000),
    ] {
        write32(&mut f.ram, offset, value);
    }
    for row in 0..112 {
        write32(&mut f.ram, LIST + row * 8, 0x200);
    }
}

fn reject_flips(f: &mut Fixture, offsets: &[usize]) {
    assert!(f.probe().is_some());
    for &at in offsets {
        f.ram[at] ^= 1;
        assert!(f.probe().is_none(), "changed byte at {at:#x}");
        f.ram[at] ^= 1;
    }
}

// The next direction is north. The previous image is still walking east.
fn reserved(display: (i32, i32), focused: bool) -> Fixture {
    let mut f = team_fixture();
    f.pan(display.0, display.1);
    f.ram[CAM + 0x20] = 3;
    f.ram[CAM + 0x24] = 1;
    write32(&mut f.ram, tile(HOME.0, HOME.1) + 12, 0);
    write32(&mut f.ram, tile(NORTH.0, NORTH.1) + 12, LEADER);
    write32(&mut f.ram, ACTOR + 4, packed(NORTH.0, NORTH.1));
    write32(&mut f.ram, ACTOR + 8, packed(HOME.0, HOME.1));
    write32(&mut f.ram, CAM + 4, packed(HOME.0, HOME.1));
    if focused {
        write32(&mut f.ram, CAM, packed(NORTH.0, NORTH.1));
        pair(&mut f, CAM + 8, center(HOME));
    }
    pair(&mut f, CAM + 12, display);
    place(&mut f, ACTOR + 12, center(HOME));
    place(&mut f, ACTOR + 20, display);
    f.ram[ACTOR + 0xae] = 7;
    f.ram[ACTOR + 0xaf] = 0;
    f.ram[ACTOR + 0xb0] = 4;
    f.ram[ACTOR + 0xb1] = 2;
    write16(&mut f.ram, CTRL + 0x78, 2);
    f
}

#[test]
fn the_last_two_pixels_of_a_walk_can_turn_before_the_scroll_latches() {
    let (x, y) = center(HOME);
    for dx in [-2, 0, 2] {
        for dy in [-2, 0, 2] {
            if (dx, dy) == (0, 0) {
                continue;
            }
            let old = (x + dx, y + dy);
            let mut f = reserved(old, true);
            let map = f.probe().unwrap();
            assert_eq!(map.camera(), old);
            assert!(map.pending_scroll());
            assert!(!map.sprinting());
            assert!(map.fragments().next().is_none());
            reject_flips(
                &mut f,
                &[
                    CAM + 4,
                    CAM + 6,
                    CAM + 8,
                    CAM + 10,
                    CAM + 12,
                    CAM + 14,
                    CAM + 0x2c,
                    CAM + 0x2f,
                    CAM + 0x35,
                    ACTOR + 8,
                    ACTOR + 10,
                    ACTOR + 12,
                    ACTOR + 16,
                ],
            );
            for (px, py) in [old, (old.0 + 255, old.1 + 191)] {
                let n = Fixture::index(px, py);
                f.map[n] ^= 1;
                assert!(f.probe().is_none());
                f.map[n] ^= 1;
            }
            f.pan(x, y);
            assert!(!f.probe().unwrap().pending_scroll());
        }
    }
    for (dx, dy) in [(-3, 0), (0, 1), (4, -2), (2, -1), (0, 24)] {
        assert!(reserved((x + dx, y + dy), true).probe().is_none());
    }
}

#[test]
fn an_incoming_turn_uses_the_previous_body_until_the_queue_is_rebuilt() {
    let (x, y) = center(HOME);
    for old in [(x, y), (x - 2, y), (x + 2, y - 2)] {
        let mut f = reserved(old, false);
        assert!(f.probe().is_none());
        clear_queue(&mut f);
        let map = f.probe().unwrap();
        assert_eq!(map.camera(), old);
        assert!(!map.pending_scroll() && !map.sprinting());
        let shown = map.actors().next().unwrap();
        assert_eq!(
            (shown.x, shown.y, shown.direction),
            (old.0 + 128, old.1 + 108, 2)
        );
        let body = map.fragments().next().unwrap();
        assert_eq!((body.x, body.y), (112, 76));
        reject_flips(
            &mut f,
            &[
                CAM + 0x20,
                CAM + 0x2c,
                CAM + 0x2f,
                CAM + 0x35,
                ACTOR + 4,
                ACTOR + 8,
                ACTOR + 10,
                ACTOR + 12,
                ACTOR + 16,
                ACTOR + 20,
                ACTOR + 24,
                INFO + 7,
                INFO + 0x10,
                tile(NORTH.0, NORTH.1) + 2,
                tile(NORTH.0, NORTH.1) + 12,
            ],
        );
        // An unrecognized pose suppresses the actor, not the valid map.
        for at in [
            CTRL + 0x78,
            CTRL + 0x1c,
            ACTOR + 0xb1,
            ACTOR + 0xae,
            ACTOR + 0xaf,
        ] {
            f.ram[at] ^= 1;
            assert!(f.probe().unwrap().fragments().next().is_none());
            f.ram[at] ^= 1;
        }
    }
    for old in [(x + 1, y), (x, y - 4), (x + 2, y + 3)] {
        let mut f = reserved(old, false);
        clear_queue(&mut f);
        assert!(f.probe().is_none());
    }
}

// The last 2 px of a normal walk and the following 24 px run are
// committed in RAM while the controller still owns the older picture.
fn advanced_run(dx: i32, dy: i32, direction: u8) -> Fixture {
    let (x, y) = center(HOME);
    let shown = (x - 2 * dx, y - 2 * dy);
    let offset = |k| {
        (
            (HOME.0 as i32 + k * dx) as usize,
            (HOME.1 as i32 + k * dy) as usize,
        )
    };
    let next = offset(1);
    let behind = offset(-1);
    let mut f = team_fixture();
    f.pan(shown.0, shown.1);
    clear_queue(&mut f);
    f.ram[CAM + 0x20] = 3;
    f.ram[CAM + 0x24] = 1;
    write32(&mut f.ram, CAM + 4, packed(HOME.0, HOME.1));
    pair(&mut f, CAM + 12, (x - 4 * dx, y - 4 * dy));
    write32(&mut f.ram, tile(EAST.0, EAST.1) + 12, 0);
    for (actor, old, target, previous, prior) in [
        (ACTOR, HOME, next, shown, direction),
        (
            PARTNER,
            behind,
            HOME,
            (x - 22 * dx, y - 22 * dy),
            direction ^ 4,
        ),
    ] {
        let c = actor + 0x2c;
        write32(
            &mut f.ram,
            tile(target.0, target.1) + 12,
            RAM_BASE + actor as u32,
        );
        write32(&mut f.ram, actor + 4, packed(target.0, target.1));
        write32(&mut f.ram, actor + 8, packed(old.0, old.1));
        place(&mut f, actor + 12, center(target));
        place(&mut f, actor + 20, previous);
        f.ram[actor + 0x20] = 1;
        write16(
            &mut f.ram,
            actor + 0x26,
            if actor == ACTOR { 34 } else { 35 },
        );
        f.ram[actor + 0xb0] = direction;
        f.ram[actor + 0xb1] = prior;
        write32(&mut f.ram, c, 0x0231_8000);
        write16(&mut f.ram, c + 0x1a, 0xc00);
        pair(
            &mut f,
            c + 0x1c,
            (previous.0 + 128 - shown.0, previous.1 + 108 - shown.1),
        );
        let frame = half(&f.ram, c + 0x3a);
        write16(&mut f.ram, c + 0x3c, frame);
        write16(&mut f.ram, c + 0x78, u16::from(prior));
    }
    f
}

#[test]
fn a_reserved_run_keeps_the_old_feet_until_both_cameras_move() {
    let (x, y) = center(HOME);
    for (dx, dy, dir) in [
        (0, 1, 0),
        (1, 1, 1),
        (1, 0, 2),
        (1, -1, 3),
        (0, -1, 4),
        (-1, -1, 5),
        (-1, 0, 6),
        (-1, 1, 7),
    ] {
        let mut f = advanced_run(dx, dy, dir);
        let d = f.probe().unwrap();
        let (ox, oy) = d.camera();
        assert_eq!((ox, oy), (x - 2 * dx, y - 2 * dy));
        assert!(!d.delayed_marker() && !d.pending_scroll() && !d.sprinting());
        let positions = d
            .actors()
            .map(|a| (a.x - ox, a.y - oy, a.direction))
            .collect::<Vec<_>>();
        assert_eq!(
            positions,
            [(128, 108, dir), (128 - 20 * dx, 108 - 20 * dy, dir ^ 4)]
        );
        let leader = d.fragments().next().unwrap();
        assert_eq!((leader.x, leader.y), (112, 76));
        let n = Fixture::index(ox + 255, oy + 191);
        f.map[n] ^= 1;
        assert!(f.probe().is_none());
    }
}

#[test]
fn a_reserved_run_rejects_an_early_or_incomplete_party_transfer() {
    let mut f = advanced_run(0, 1, 0);
    reject_flips(
        &mut f,
        &[
            GFX + 0x40,
            LIST + 111 * 8 + 4,
            CAM + 4,
            CAM + 6,
            CAM + 8,
            CAM + 10,
            CAM + 12,
            CAM + 14,
            CAM + 0x20,
            CAM + 0x23,
            CAM + 0x24,
            CAM + 0x2c,
            CAM + 0x2f,
            CAM + 0x35,
            ACTOR + 4,
            ACTOR + 8,
            ACTOR + 12,
            ACTOR + 16,
            ACTOR + 20,
            ACTOR + 24,
            ACTOR + 0xae,
            ACTOR + 0xb0,
            ACTOR + 0xb1,
            CTRL,
            CTRL + 0x1a,
            CTRL + 0x1c,
            CTRL + 0x3c,
            CTRL + 0x76,
            CTRL + 0x78,
            PARTNER + 8,
            PARTNER + 12,
            PARTNER + 20,
            PARTNER + 24,
            PARTNER + 0x2c + 0x1e,
            PARTNER + 0x2c + 0x78,
            tile(HOME.0, HOME.1) + 12,
            tile(NORTH.0, NORTH.1) + 2,
            tile(HOME.0, HOME.1 + 1) + 2,
            INFO + 0x240 + 6,
            INFO + 0x240 + 7,
        ],
    );
    for offset in [1, 2, 23, 24, 25, 27] {
        let (x, y) = center(HOME);
        place(&mut f, ACTOR + 12, (x, y - 2 + offset));
        // A 2 px finish is the pre-existing ordinary reservation.
        assert_eq!(f.probe().is_some(), offset == 2);
    }
    let mut f = advanced_run(0, 1, 0);
    write32(&mut f.ram, tile(HOME.0, HOME.1) + 12, 0);
    write32(&mut f.ram, PARTNER, 0);
    assert!(f.probe().is_none());
}

#[test]
fn a_reset_needs_the_entire_disabled_queue_at_valid_guest_addresses() {
    let mut f = reserved(center(HOME), false);
    clear_queue(&mut f);
    assert!(scanout::cleared_queue(&f.ram));
    reject_flips(
        &mut f,
        &[
            GRAPHICS,
            GFX + 0x20,
            GFX + 0x38,
            GFX + 0x3c,
            GFX + 0x40,
            GFX + 0x64,
        ],
    );
    for row in 0..112 {
        for field in [0, 2, 4] {
            let at = LIST + 8 * row + field;
            f.ram[at] ^= 1;
            assert!(!scanout::cleared_queue(&f.ram), "row {row}, field {field}");
            f.ram[at] ^= 1;
        }
    }
    for at in [GRAPHICS, GFX + 0x3c] {
        let valid = word(&f.ram, at);
        for bad in [
            0,
            u32::MAX,
            RAM_BASE + 0x8fffc,
            valid + 2,
            RAM_BASE + 0x2dcb7c,
        ] {
            write32(&mut f.ram, at, bad);
            assert!(f.probe().is_none());
        }
        write32(&mut f.ram, at, valid);
    }
    assert!(f.probe().is_some());
}

#[test]
fn only_a_real_follower_can_take_the_leaders_old_cell() {
    let mut f = reserved(center(HOME), false);
    clear_queue(&mut f);
    let at = tile(HOME.0, HOME.1) + 12;
    for ptr in [
        LEADER,
        LEADER + 1,
        LEADER + 2 * ENTITY_SIZE as u32,
        u32::MAX,
    ] {
        write32(&mut f.ram, at, ptr);
        assert!(f.probe().is_none());
    }
    write32(&mut f.ram, at, RAM_BASE + PARTNER as u32);
    assert!(f.probe().is_none());
    write32(&mut f.ram, tile(EAST.0, EAST.1) + 12, 0);
    write32(&mut f.ram, PARTNER + 4, packed(HOME.0, HOME.1));
    write32(&mut f.ram, PARTNER + 8, packed(EAST.0, EAST.1));
    reject_flips(
        &mut f,
        &[
            PARTNER + 4,
            PARTNER + 0xb4,
            INFO + 0x240 + 6,
            INFO + 0x240 + 7,
        ],
    );
    for previous in [packed(HOME.0, HOME.1), packed(25, 12)] {
        write32(&mut f.ram, PARTNER + 8, previous);
        assert!(f.probe().is_none());
    }
}

#[test]
fn the_followers_previous_step_cannot_originate_outside_the_floor() {
    for ((x, y), next, prior, invalid) in [
        ((0, 0), 1, 1, [(-1, 0), (0, -1)]),
        ((55, 31), 54, 30, [(56, 31), (55, 32)]),
    ] {
        let old = center((x, y));
        let mut f = reserved(old, false);
        clear_queue(&mut f);
        for (u, v) in [EAST, NORTH] {
            write32(&mut f.ram, tile(u, v) + 12, 0);
        }
        let current = packed(x, y);
        for field in [CAM, CAM + 4, ACTOR + 8, PARTNER + 4] {
            write32(&mut f.ram, field, current);
        }
        write32(&mut f.ram, ACTOR + 4, packed(next, y));
        write32(&mut f.ram, tile(next, y) + 12, LEADER);
        write32(&mut f.ram, PARTNER + 8, packed(x, prior));
        write32(&mut f.ram, tile(x, y) + 12, RAM_BASE + PARTNER as u32);
        place(&mut f, ACTOR + 12, old);
        assert!(f.probe().is_some());
        for point in invalid {
            pair(&mut f, PARTNER + 8, point);
            assert!(f.probe().is_none(), "off-map origin {point:?}");
        }
    }
}

const PARTNER_CELL: (usize, usize) = (26, 12);

fn member_change(returning: bool) -> Fixture {
    let mut f = team_fixture();
    // Keep the second focus more than one cell away to exclude a legitimate
    // adjacent sprint independently of the partner transition.
    write32(&mut f.ram, tile(EAST.0, EAST.1) + 12, 0);
    write32(
        &mut f.ram,
        tile(PARTNER_CELL.0, PARTNER_CELL.1) + 12,
        RAM_BASE + PARTNER as u32,
    );
    write32(
        &mut f.ram,
        PARTNER + 4,
        packed(PARTNER_CELL.0, PARTNER_CELL.1),
    );
    let (shown, target, entity) = if returning {
        (PARTNER_CELL, HOME, LEADER)
    } else {
        (HOME, PARTNER_CELL, RAM_BASE + PARTNER as u32)
    };
    let display = center(shown);
    f.pan(display.0, display.1);
    clear_queue(&mut f);
    write32(&mut f.ram, CAM, packed(target.0, target.1));
    write32(&mut f.ram, CAM + 4, packed(shown.0, shown.1));
    pair(&mut f, CAM + 8, center(target));
    pair(&mut f, CAM + 12, display);
    write32(&mut f.ram, CAM + 16, entity);
    f.ram[CAM + 0x20] = 3;
    f.ram[CAM + 0x24] = 1;
    f.ram[CAM + 0x2f] = u8::from(returning);
    f.ram[CAM + 0x3c..CAM + 0x44].fill(0xff);
    f
}

#[test]
fn the_blank_dialogue_interval_keeps_the_old_member_in_both_directions() {
    for returning in [false, true] {
        let mut f = member_change(returning);
        let map = f.probe().unwrap();
        assert_eq!(
            map.camera(),
            center(if returning { PARTNER_CELL } else { HOME })
        );
        assert!(!map.pending_scroll() && map.changing_member());
        assert!(map.party().is_none());
        let party = map.panel_party().unwrap();
        assert!(party.members[0].unwrap().leader);
        assert!(!party.members[1].unwrap().leader);
        reject_flips(
            &mut f,
            &[
                CAM + 4,
                CAM + 6,
                CAM + 12,
                CAM + 14,
                CAM + 0x20,
                CAM + 0x24,
                CAM + 0x2c,
                CAM + 0x2f,
                CAM + 0x35,
                CAM + 0x3e,
                INFO + 7,
                INFO + 0x240 + 6,
                PARTNER + 4,
            ],
        );
        if returning {
            reject_flips(&mut f, &[GFX + 0x40, LIST + 111 * 8]);
        }
        let now = center(if returning { HOME } else { PARTNER_CELL });
        f.pan(now.0, now.1);
        assert!(f.probe().is_none());
        let numbers = if returning {
            [4, 8, 23, 36]
        } else {
            [4, 11, 43, 48]
        };
        for (i, n) in numbers.into_iter().enumerate() {
            write16(&mut f.ram, CAM + 0x3c + i * 2, n);
        }
        assert_eq!(f.probe().unwrap().party().unwrap().floor, 4);
    }
}

#[test]
fn the_first_step_marker_requires_a_partial_not_an_empty_or_matching_list() {
    let mut f = reserved(center(HOME), true);
    clear_queue(&mut f);
    // Valid headers for the live command reader, without any pictures.
    const MD: usize = 0x16_0000;
    write32(&mut f.ram, 0xb12d0, RAM_BASE + MD as u32 + 8);
    f.ram[MD..MD + 4].copy_from_slice(b"MD\0\0");
    write32(&mut f.ram, MD + 4, 1155);
    write32(&mut f.ram, 0xb0524, RAM_BASE + 0x1a_0000);
    let mut oam = [0u8; 1024];
    for row in oam.as_chunks_mut::<8>().0 {
        write16(row, 0, 0x200);
    }
    for (i, word) in [0x204c, 0x8070, 0x2807, 0, 0x6068, 120, 0xdd5]
        .into_iter()
        .enumerate()
    {
        write16(&mut oam, 2 * i, word);
    }
    let pending = |f: &Fixture, oam: &[u8]| {
        let mut scene = f.probe().unwrap();
        assert!(!scene.pending_scroll());
        scene.check_step_start(oam);
        scene.pending_scroll()
    };
    assert!(!pending(&f, &oam));
    write32(&mut f.ram, GFX + 0x40, 2);
    f.ram[LIST..LIST + 16].copy_from_slice(&oam[..16]);
    assert!(!pending(&f, &oam));
    f.ram[LIST + 2] += 2;
    assert!(pending(&f, &oam));
    assert!(!pending(&f, &oam[..1023]));
    for at in [
        CAM + 4,
        CAM + 12,
        ACTOR + 8,
        ACTOR + 12,
        ACTOR + 16,
        GFX + 0x20,
        MD + 4,
    ] {
        f.ram[at] ^= 1;
        assert!(!pending(&f, &oam), "changed {at:#x}");
        f.ram[at] ^= 1;
    }
    write16(&mut f.ram, LIST, 0x200);
    assert!(!pending(&f, &oam));
}

#[test]
fn the_last_fade_level_keeps_a_stationary_view_without_publishing_the_team() {
    fn scene<'a>(f: &'a Fixture, io: &[u8]) -> Option<Dungeon<'a>> {
        Dungeon::probe(&f.ram, io, |at| {
            if (MAP..MAP + 4096).contains(&at) {
                f.map[(at - MAP) / 2]
            } else {
                0
            }
        })
    }

    let mut f = team_fixture();
    let (x, y) = center(HOME);
    clear_queue(&mut f);
    f.ram[CAM + 0x20] = 3;
    f.ram[CAM + 0x24] = 1;
    f.ram[CAM + 0x31] = 1;
    f.ram[CAM + 0x3c..CAM + 0x44].fill(0xff);
    write32(&mut f.ram, CAM + 4, packed(HOME.0, HOME.1));
    write32(&mut f.ram, ACTOR + 8, packed(HOME.0, HOME.1));
    pair(&mut f, CAM + 12, (x, y));
    place(&mut f, ACTOR + 20, (x, y));
    let mut io = [0; 0x106e];
    io[..0x54].copy_from_slice(&f.terrain_io());
    write16(&mut io, 0x6c, 0x8001);
    write16(&mut io, 0x106c, 0x8001);
    let view = scene(&f, &io).unwrap();
    assert_eq!(view.camera(), (x, y));
    assert!(!view.changing_member() && !view.pending_scroll() && !view.sprinting());
    assert!(view.party().is_none() && view.panel_party().is_none());
    assert!(view.extension(x - 1, y + 96).is_some());

    assert!(scene(&f, &io[..0x106d]).is_none());
    for at in [0x6c, 0x106c] {
        for other in [0, 0x4001, 0x8002] {
            write16(&mut io, at, other);
            assert!(scene(&f, &io).is_none());
        }
        write16(&mut io, at, 0x8001);
    }
    for at in [
        CAM + 4,
        CAM + 6,
        CAM + 12,
        CAM + 14,
        CAM + 0x23,
        CAM + 0x24,
        CAM + 0x2d,
        CAM + 0x31,
        START + 0x12b28,
        START + 0x12b78,
        INFO + 6,
        INFO + 7,
        ACTOR + 8,
        ACTOR + 10,
        ACTOR + 12,
        ACTOR + 16,
        ACTOR + 20,
        ACTOR + 24,
        ACTOR + 0xb4,
        CTRL + 0x1c,
        CTRL + 0x1e,
    ] {
        f.ram[at] ^= 1;
        assert!(scene(&f, &io).is_none(), "changed byte at {at:#x}");
        f.ram[at] ^= 1;
    }
    f.map[Fixture::index(x + 255, y + 191)] ^= 1;
    assert!(scene(&f, &io).is_none());
}

#[test]
fn a_finished_run_uses_the_latched_feet_only_during_reset() {
    let (x, y) = center(HOME);
    for previous in [(x, y), (x - 2, y + 2)] {
        let mut f = reserved(previous, true);
        pair(&mut f, CAM + 8, center(NORTH));
        place(&mut f, ACTOR + 12, center(NORTH));
        assert!(f.probe().is_none());
        clear_queue(&mut f);
        let map = f.probe().unwrap();
        assert_eq!(map.camera(), previous);
        assert!(!map.pending_scroll() && !map.sprinting());
        let actor = map.actors().next().unwrap();
        assert_eq!(
            (actor.x, actor.y, actor.direction),
            (previous.0 + 128, previous.1 + 108, 2)
        );
        reject_flips(
            &mut f,
            &[
                ACTOR + 8,
                ACTOR + 12,
                ACTOR + 16,
                ACTOR + 20,
                ACTOR + 24,
                CAM + 0x20,
                INFO + 7,
                GFX + 0x40,
                LIST + 111 * 8 + 4,
            ],
        );
    }
}
