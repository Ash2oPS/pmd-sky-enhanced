use super::*;
use crate::{boot::Overlay, machine::tests::system, world::moves::fixture};
const BASE: usize = 0x10_0000;
const INFO: usize = BASE + 0x7f4;
const PARTY: usize = INFO + 2 * 0x240;
const FOE: usize = INFO + 4 * 0x240;
const ENTITIES: usize = BASE + 0x12dcc;
const HERO: usize = ENTITIES + 2 * 184;
const ENEMY_BODY: usize = ENTITIES + 4 * 184;
const SLOT: usize = FOE + 0x124;
const DATA: usize = 0x18_0000 + 3 * 26;
const AT: u32 = MAIN + HERO as u32;

fn scene() -> Machine {
    let (_, ram) = fixture();
    let mut m = system(&[0], &[0], true);
    m.hw.mem.bytes[..ram.len()].copy_from_slice(&ram);
    // Stand-in overlay pages, independent of the private game. Include the
    // sites used by these tests and leave all underlying instructions zero.
    let start = 0x022d_cb80;
    let size = 0x75000;
    m.hw.cart.bytes = vec![0; size as usize].into_boxed_slice();
    m.hw.cart.overlays = vec![
        Overlay {
            id: 29,
            source: 0..size as usize,
            target: start..start + size,
            bss_end: start + size,
            vacant: false
        };
        30
    ];
    let mem = &mut m.hw.mem;
    mem.store::<4>(BASE + 0xc4, AT);
    mem.store::<1>(BASE + 0x1a21c + 0x20, 3);
    mem.store::<4>(PARTY + 0x110, 1);
    mem.store::<4>(ENEMY_BODY, 1);
    mem.store::<4>(ENEMY_BODY + 4, 8 | (8 << 16));
    mem.store::<1>(ENEMY_BODY + 0x20, 1);
    mem.store::<2>(ENEMY_BODY + 0x26, 92);
    mem.store::<4>(ENEMY_BODY + 0xb4, MAIN + FOE as u32);
    mem.store::<4>(BASE + 0x12b28 + 4 * 4, MAIN + ENEMY_BODY as u32);
    mem.store::<1>(FOE + 6, 1);
    mem.store::<2>(FOE + 16, 33);
    for i in 0..4 {
        mem.store::<4>(FOE + 0x34 + 4 * i, 256);
    }
    mem.store::<4>(FOE + 0x110, 1);
    mem.store::<2>(FOE + 0x4a, u32::from(MOVE));
    mem.store::<1>(FOE + 0x4c, 2);
    mem.store::<1>(SLOT, 5);
    mem.store::<2>(SLOT + 4, 3);
    mem.store::<1>(SLOT + 6, 15);
    mem.store::<2>(DATA, 10);
    m
}
fn service(m: &mut Machine, clock: &mut Clock, regs: &mut [u32; 16]) {
    if !m.a.pending_turn.complete(&m.hw, regs) {
        clock.dispatch(&mut m.hw, regs, &mut m.a.pending_turn);
    }
}
fn request() -> [u32; 16] {
    let mut r = [0; 16];
    r[0] = 15;
    r[6] = AT;
    r[9] = MAIN + PARTY as u32;
    r[14] = AWAIT;
    r[15] = FRAME;
    r
}

#[test]
fn no_command_or_idle_response_on_an_ambiguous_context() {
    let mut m = scene();
    let mut c = Clock::default();
    for _ in 0..ENTRY {
        c.prepare(&mut m, 0, false);
    }
    assert!(c.waiting);
    let at = (END_INPUT - MAIN) as usize;
    for (offset, change) in [
        (at, 1),
        (0x35413c, 1),
        (BASE + 0x1a21c + 0x35, 1),
        (PARTY + 0x4a, 1),
        (HERO + 0x26, 0),
        (BASE + 0x749, 2),
        (BASE + 0xc4, 1),
        (PARTY + 7, 0),
        (PARTY + 0x110, 255),
        (PARTY + 16, 0),
    ] {
        let old = m.hw.mem.bytes[offset];
        m.hw.mem.bytes[offset] = change;
        let mut r = request();
        service(&mut m, &mut c, &mut r);
        assert_eq!(r, request());
        m.hw.mem.bytes[offset] = old;
    }
    for i in [0, 6, 9, 14] {
        let mut r = request();
        r[i] ^= 4;
        let before = r;
        service(&mut m, &mut c, &mut r);
        assert_eq!(r, before);
    }
    let mut r = request();
    service(&mut m, &mut c, &mut r);
    assert_eq!(r[15], END_INPUT);
    assert_eq!(half(&m.hw.mem.bytes, PARTY + 0x4a), 0);
    r[15] = DECIDED;
    r[4] = AT;
    service(&mut m, &mut c, &mut r);
    assert_eq!((r[0], r[15]), (0, END_LEADER));
    assert!(m.a.pending_turn.pending(&m.hw));
    r[0] = AT;
    r[14] = LEADER_TICK;
    r[15] = RECOVER;
    service(&mut m, &mut c, &mut r);
    assert_eq!(r[15], LEADER_TICK);
    r[15] = RECOVER;
    service(&mut m, &mut c, &mut r);
    assert_eq!(r[15], RECOVER);
    assert!(!m.a.pending_turn.pending(&m.hw));
}

#[test]
fn every_speed_has_a_deadline_and_a_late_poll_never_banks_extra_actions() {
    assert_eq!([0, 1, 2, 3, 4].map(|s| delay(36, s)), [72, 36, 18, 12, 9]);
    let mut m = scene();
    let mut c = Clock::default();
    c.prepare(&mut m, 0, false);
    let ptr = MAIN + ENEMY_BODY as u32;
    m.hw.mem.store::<4>(BASE + 0xc4, ptr);
    let mut r = [0; 16];
    r[8] = ptr;
    r[15] = ENEMY;
    r[0] = 4;
    service(&mut m, &mut c, &mut r);
    assert_eq!(r[0], 0);
    c.now = 999;
    c.batch = 999;
    service(&mut m, &mut c, &mut r);
    assert_eq!(r[0], 0, "native veto is authoritative");
    r[0] = 4;
    service(&mut m, &mut c, &mut r);
    assert_eq!(r[0], 4);
    c.now += 600;
    service(&mut m, &mut c, &mut r);
    assert_eq!(
        r[0], 0,
        "the same decision cannot age during a different animation"
    );
    m.hw.mem.store::<2>(ENEMY_BODY + 0x26, 93);
    r[0] = 4;
    service(&mut m, &mut c, &mut r);
    assert_eq!(
        r[0], 4,
        "a new spawn cannot inherit its predecessor's timer"
    );
}

#[test]
fn stale_and_illegal_windups_are_never_replayed() {
    let mut m = scene();
    let intent = |m: &Machine| {
        let ram = &m.hw.mem.bytes;
        Room::read(ram)?.intent(&m.hw, 4)
    };
    let before = intent(&m).unwrap();
    for (offset, value) in [
        (SLOT, 0x25),
        (SLOT, 7),
        (SLOT + 2, 1),
        (SLOT + 6, 0),
        (SLOT + 6, 14),
        (SLOT + 8, 3),
        (SLOT + 4, 5),
        (DATA, 1),
        (DATA + 3, 2),
        (DATA + 4, 0x74),
        (FOE + 0x154, 1),
        (FOE + 0xbd, 1),
        (FOE + 0xd0, 2),
        (FOE, 1),
        (FOE, 2),
        (FOE + 6, 0),
        (FOE + 8, 1),
        (FOE + 0x4c, 5),
        (FOE + 0x4e, 4),
        (FOE + 16, 0),
        (ENEMY_BODY + 0x26, 93),
        (ENEMY_BODY + 4, 9),
        (ENEMY_BODY + 0xb4, 0),
    ] {
        let old = m.hw.mem.bytes[offset];
        m.hw.mem.bytes[offset] = value;
        assert_ne!(
            intent(&m),
            Some(before),
            "unvalidated change at {offset:#x}"
        );
        m.hw.mem.bytes[offset] = old;
    }
    assert_eq!(intent(&m), Some(before));
}

#[test]
fn no_readiness_or_warning_can_cross_floors_or_focus_changes() {
    let mut m = scene();
    let mut c = Clock::default();
    c.prepare(&mut m, 0, false);
    let r = Room::read(&m.hw.mem.bytes).unwrap();
    c.actors[4].intent = r.intent(&m.hw, 4);
    let start = c.charging().unwrap();
    for _ in 0..360 {
        c.prepare(&mut m, 0, true);
    }
    assert_eq!(c.charging(), Some(start));
    assert!(!c.waiting && c.holding);
    c.cancel();
    assert!(!c.waiting && !c.holding);
    m.hw.mem.store::<1>(BASE + 0x749, 4);
    c.prepare(&mut m, 0, false);
    assert_eq!(c.charging(), None);
    assert_eq!(c.now, 1);
}

#[test]
fn gates_for_menus_and_previously_accepted_attacks() {
    let mut m = scene();
    let mut c = Clock::default();
    c.prepare(&mut m, 0, false);
    c.attack_ready = 40;
    let mut r = [0; 16];
    r[4] = AT;
    r[15] = DECIDED;
    m.hw.mem.store::<2>(PARTY + 0x4a, 20);
    service(&mut m, &mut c, &mut r);
    assert_eq!(r[15], DECIDED);
    m.hw.mem.store::<2>(PARTY + 0x4a, 50);
    service(&mut m, &mut c, &mut r);
    assert_eq!((r[15], r[14]), (FRAME, DECIDED));
    c.now = 40;
    r[15] = DECIDED;
    service(&mut m, &mut c, &mut r);
    assert_eq!(r[15], DECIDED);
    r[15] = LOG_PAUSE;
    service(&mut m, &mut c, &mut r);
    assert_eq!(r[15], LOG_PAUSE);
}

#[test]
fn recognition_uses_the_live_actor_and_not_a_list_of_dungeons() {
    let mut m = scene();
    for location in 0..=255 {
        for floor in [1, 2, 7, 50, 99] {
            m.hw.mem.store::<2>(BASE + 0x748, location | (floor << 8));
            let d = Room::read(&m.hw.mem.bytes).unwrap();
            assert!(d.control(d.floor().unwrap()));
        }
    }
    for address in [MAIN, MAIN + 0x90001, MAIN + 0x2dcb80, u32::MAX] {
        for off in [0x354138, 0x35413c] {
            m.hw.mem.store::<4>(off, address);
        }
        assert!(Room::read(&m.hw.mem.bytes).is_none());
    }
}

#[test]
fn only_a_clear_and_visible_attack_lane_can_stop_a_follower() {
    let mut m = scene();
    let mem = &mut m.hw.mem;
    mem.store::<4>(BASE + 0x12b28, MAIN + ENTITIES as u32);
    mem.store::<4>(ENTITIES, 1);
    mem.store::<4>(ENTITIES + 4, 11 | (7 << 16));
    mem.store::<2>(ENTITIES + 0x26, 213);
    mem.store::<4>(ENTITIES + 0xb4, MAIN + INFO as u32);
    mem.store::<1>(INFO + 0x4c, 0);
    mem.store::<2>(INFO + 0x4a, 2);
    mem.store::<2>(INFO + 16, 20);
    mem.store::<1>(DATA + 4, 0x50);
    let middle = BASE + 0x40e0 + (8 * 56 + 9) * 20;
    mem.store::<2>(middle, 1);
    mem.store::<2>(middle + 20, 1);
    mem.store::<4>(middle + 12, 0);
    let threatened = |x: &Machine| {
        let d = Room::read(&x.hw.mem.bytes).unwrap();
        let threat = d.intent(&x.hw, 4).unwrap();
        d.walks_into(&d.member(0).unwrap(), 4, threat)
    };
    assert!(threatened(&m));
    // The safe flank is chosen only if it stays in the room and clear of
    // occupants, floor items and every currently visible attack.
    let side = BASE + 0x40e0 + (7 * 56 + 10) * 20;
    let flank = |m: &Machine| {
        let d = Room::read(&m.hw.mem.bytes).unwrap();
        let mut timers = [Timer::default(); ACTORS];
        timers[4].intent = d.intent(&m.hw, 4);
        d.flank(&d.member(0).unwrap(), (10, 8), &timers)
    };
    m.hw.mem.store::<2>(side, 1);
    assert_eq!(flank(&m), Some(6));
    m.hw.mem.store::<4>(side + 16, 1);
    assert_eq!(flank(&m), None);
    m.hw.mem.store::<4>(side + 16, 0);
    m.hw.mem.store::<2>(side, 0);
    for (offset, change) in [
        (middle, 0),
        (middle + 12, 1),
        (FOE + 0xef, 1),
        (ENEMY_BODY + 0x20, 0),
        (FOE + 0x170, 1),
        (INFO + 0xd0, 2),
        (INFO + 0x104, 1),
        (INFO + 0x4c, 4),
    ] {
        let old = m.hw.mem.bytes[offset];
        m.hw.mem.bytes[offset] = change;
        assert!(!threatened(&m));
        m.hw.mem.bytes[offset] = old;
    }
    // The projected warning and the ally's decision stop at the same
    // distance as the short projectiles when playing the extended data.
    for i in 0..5 {
        m.hw.mem.store::<2>(middle + 20 * i, 1);
        m.hw.mem.store::<4>(middle + 20 * i + 12, 0);
    }
    for id in [413, 415, 310] {
        let row = 0x18_0000 + 26 * id;
        m.hw.mem.bytes.copy_within(DATA..DATA + 26, row);
        m.hw.mem.store::<2>(row + 22, id as u32);
        m.hw.mem.store::<2>(SLOT + 4, id as u32);
        m.hw.mem.store::<4>(ENTITIES + 4, 13 | (7 << 16));
        m.hw.cart.families = false;
        assert!(threatened(&m));
        m.hw.cart.families = true;
        assert_eq!(threatened(&m), id == 310);
        m.hw.mem.store::<4>(ENTITIES + 4, 12 | (7 << 16));
        assert!(threatened(&m));
    }
}
