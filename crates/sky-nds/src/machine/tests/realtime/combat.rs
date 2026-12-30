use super::*;

pub(super) fn charge() -> (Machine, Shortcuts) {
    let mut m = resumed();
    lane(&mut m);
    let mut c = Shortcuts::new(&m);
    c.set_realtime(true);
    for _ in 0..400 {
        step(&mut m, &mut c, 0, BLANK);
        if c.charge().is_some() {
            return (m, c);
        }
    }
    panic!("expected an enemy wind-up");
}

fn pp(d: &[u8]) -> u16 {
    (0..4).map(|i| u16::from(d[FOE + MOVES + 8 * i + 6])).sum()
}

fn battle(dodge: bool, hold: bool) -> (u16, u16, u16) {
    let (mut m, mut c) = charge();
    let rev = m.revision();
    let state = actors(floor(&m));
    let before = hero(floor(&m));
    let ally = state[1].1;
    let original = pp(floor(&m));
    let start = c.charge().unwrap();
    assert!(start.1 >= 30);
    assert_eq!(before[1], 27, "waiting cannot heal the leader");
    advance(&mut m, &mut c, 6, 0, BLANK);
    if hold {
        let expected = c.charge();
        step(&mut m, &mut c, 0, OPEN);
        advance(&mut m, &mut c, 260, 0, HOLD);
        assert_eq!(c.overlay().unwrap().display.mode, Mode::Open);
        assert_eq!(expected, c.charge());
        assert!(actors(floor(&m)) == state);
        step(&mut m, &mut c, 0, BLANK);
    }
    if dodge {
        let id = half(floor(&m), ENTITY + 0x26);
        let (x, y) = c.center(0, id).unwrap();
        advance(&mut m, &mut c, 5, 128, BLANK);
        assert_eq!(c.center(0, id), Some((x, y + 10)));
    }
    let mut released = None;
    let mut maximum = 0;
    for i in 1..=310 {
        step(&mut m, &mut c, 0, BLANK);
        if c.charge().is_none() {
            released.get_or_insert(i);
        } else {
            maximum += 1;
            assert_eq!(pp(floor(&m)), original);
        }
        let d = floor(&m);
        if pp(d) < original {
            let cost = original - pp(d);
            let final_hp = half(d, MON + 16);
            let partner_hp = half(d, MON + 16 + 0x240);
            println!(
                "dodge={dodge} hold={hold} remaining={maximum} release={released:?} impact_cost_at={i} leader_hp={final_hp} ally_hp={partner_hp}"
            );
            assert!(released.is_some() && maximum + usize::from(dodge) * 5 >= 22);
            assert_eq!(cost, 1);
            assert_eq!(m.revision(), rev);
            assert_eq!(
                hero(d)[0],
                before[0],
                "the dodge must stay in the same cell"
            );
            assert!(partner_hp >= ally);
            if dodge {
                assert!(u32::from(final_hp) >= before[1]);
            } else {
                assert!(u32::from(final_hp) < before[1]);
            }
            return (final_hp, partner_hp, cost);
        }
    }
    panic!("an eligible wind-up failed to resolve");
}

#[test]
#[ignore = "local C2SP cartridge and isolated native interruption"]
fn a_side_step_escapes_the_committed_direction() {
    let hit = battle(false, false);
    let safe = battle(true, false);
    let held = battle(true, true);
    assert!(safe.0 > hit.0);
    assert_eq!(held, safe);
}

#[test]
#[ignore = "local C2SP cartridge and isolated native interruption"]
fn switching_during_ai_action_does_not_grant_recovery() {
    let mut m = resumed();
    lane(&mut m);
    let mut c = Shortcuts::new(&m);
    c.set_realtime(true);
    let before = hero(floor(&m));
    for _ in 0..128 {
        step(&mut m, &mut c, 0, BLANK);
        if m.a.pending_turn.pending(&m.hw) {
            break;
        }
    }
    assert!(m.a.pending_turn.pending(&m.hw));
    c.set_realtime(false);
    // Also cover the classic DS reader with no shortcut wrapper at all.
    for _ in 0..100 {
        m.frame(0, None, false).unwrap();
    }
    assert!(!m.a.pending_turn.pending(&m.hw));
    assert!(m.hw.arm9_boundary.is_none());
    assert_eq!(hero(floor(&m)), before);
    let p = half(floor(&m), 0x780);
    advance(&mut m, &mut c, 64, 0, BLANK);
    assert_eq!(half(floor(&m), 0x780), p);
}

#[test]
#[ignore = "local C2SP cartridge and isolated native interruption"]
fn disarm_pending_move_on_mode_change() {
    let (mut m, mut c) = charge();
    let before = actors(floor(&m));
    let original = pp(floor(&m));
    let phase = half(floor(&m), 0x780);
    c.set_realtime(false);
    advance(&mut m, &mut c, 96, 0, BLANK);
    assert!(actors(floor(&m)) == before);
    assert_eq!(pp(floor(&m)), original);
    assert_eq!(half(floor(&m), 0x780), phase);
    c.set_realtime(true);
    advance(&mut m, &mut c, 30, 0, BLANK);
    assert!(c.charge().is_none());
    assert_eq!(pp(floor(&m)), original);
}
