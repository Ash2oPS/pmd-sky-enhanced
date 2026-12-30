use super::super::*;
use crate::families::abilities::scene_fixture;

const BASE: usize = 0x120000;
const HERO: u32 = MAIN + BASE as u32 + 0x12dcc;
const FOE: u32 = HERO + 4 * 184;
const RECORD: usize = BASE + 0x7f4 + 4 * 0x240;
const SKILL: usize = BASE + 0x7f4 + 0x124;
const SP: usize = 0x3c0000;

fn fixture() -> Memory {
    let mut m = scene_fixture();
    for (pc, marker) in [
        (RESUME_FLOOR, 0xe92d_4070),
        (BEGIN_ACTION, 0xe1d5_24ba),
        (RANGE_END, 0xe8bd_80f8),
        (TARGETS, 0xe92d_4ff8),
        (DIRECT, 0xe1a0_0009),
        (SHADOW, 0xe1a0_0009),
        (SPECIAL_DROP, 0xe1a0_0009),
        (ACCURACY_DROP, 0xe1a0_0009),
        (DIRECT_END, 0xe1a0_a000),
        (SHADOW_END, 0xe1a0_a000),
        (CHANCE, 0xe92d_4070),
        (DARK_DROP_END, 0xe1a0_0004),
    ] {
        m.store::<4>((pc - MAIN) as usize, marker);
    }
    for i in 0..5 {
        m.store::<4>((FIRST_CASE - MAIN + 4 * i) as usize, 0xea00_09e5 - i);
    }
    m.store::<4>(BASE + 0xc4, HERO);
    m.store::<2>(RECORD + 0x2c, 10);
    m
}

fn frame(m: &mut Memory, id: u16) -> [u32; 16] {
    m.store::<2>(SKILL + 4, u32::from(id));
    let mut r = [0; 16];
    r[4] = FOE;
    r[6] = u32::from(id);
    r[8] = MAIN + SKILL as u32;
    r[9] = HERO;
    r[13] = MAIN + SP as u32;
    r[15] = FIRST_CASE + 4 * u32::from(id - FIRST);
    r
}

fn move_target(m: &mut Memory, dx: u32, dy: u32) {
    let position = (7 + dx) + ((8 + dy) << 16);
    m.store::<4>((FOE - MAIN) as usize + 4, position);
    let loc = (56 * (8 + dy) + 7 + dx) as usize;
    m.store::<4>(BASE + 0x40e0 + loc * 20 + 12, FOE);
}

#[test]
fn suspension_distinguishes_unused_decoys_and_external_accuracy_drops() {
    use crate::families::Session;
    let mut m = fixture();
    let mut game = Session::default();
    let mut r = frame(&mut m, 417);
    r[15] = BEGIN_ACTION;
    game.dispatch(&mut m, &mut r);
    // Two members, only the leader has attacked. Another source has
    // lowered this enemy's accuracy before the first Explonuit.
    m.store::<2>(RECORD + 0x2c, 9);
    let mut r = frame(&mut m, 417);
    r[6] = HERO;
    r[15] = BEGIN_ACTION;
    game.dispatch(&mut m, &mut r);
    r[15] = 0x0232_317c;
    m.store::<2>(SKILL + 4, 154);
    game.dispatch(&mut m, &mut r);
    let first = game.effects(&m).unwrap();
    assert_eq!(first.available, 2);
    assert_eq!(first.reductions, [0; 20]);
    game.actions.penalties[4] = Some((25, 9));
    let second = game.effects(&m).unwrap();
    assert_eq!(second.reductions[4], 10);
    for (stored, want) in [(first, ACCURACY_DROP), (second, DIRECT)] {
        let mut game = Session {
            pending: Some((0x101, stored)),
            ..Default::default()
        };
        let mut r = frame(&mut m, 417);
        r[14] = 0x022e_0090;
        r[15] = RESUME_FLOOR;
        game.dispatch(&mut m, &mut r);
        r[6] = HERO;
        r[15] = BEGIN_ACTION;
        game.dispatch(&mut m, &mut r);
        assert!(game.pending.is_none());
        assert_eq!(game.effects(&m), Some(stored));
        let mut r = frame(&mut m, 417);
        game.dispatch(&mut m, &mut r);
        assert_eq!(r[15], want);
    }
}

#[test]
fn malformed_last_signature_cancels_the_entire_table() {
    use crate::families::signatures::{MOVES, apply};
    let mut defs = vec![[0u8; 26]; 559];
    for (i, row) in defs.iter_mut().enumerate() {
        row[22..24].copy_from_slice(&(i as u16).to_le_bytes());
    }
    for (i, spec) in MOVES.iter().enumerate() {
        defs[usize::from(spec.reference)][4] = [0x52, 0x40, 0x52, 0x40, 0x20][i];
        defs[usize::from(FIRST) + i][2..6].copy_from_slice(&[0, 2, 115, 0]);
    }
    defs[usize::from(LAST)][2] = 3;
    let original = defs.clone();
    assert!(apply(defs.as_flattened_mut()).is_err());
    assert!(defs == original);
    defs[usize::from(LAST)][2] = 0;
    apply(defs.as_flattened_mut()).unwrap();
    for (i, row) in defs.iter().enumerate() {
        if (FIRST..=LAST).contains(&(i as u16)) {
            let spec = &MOVES[i - usize::from(FIRST)];
            assert_eq!(half(row, 22) as usize, i);
            assert_eq!(
                (row[2], row[3], row[8], row[13]),
                (spec.kind, u8::from(spec.special), spec.pp, spec.hits)
            );
        } else {
            assert_eq!(row, &original[i]);
        }
    }
}

#[test]
fn native_hit_handlers_only_receive_the_correct_move_and_target() {
    let mut m = fixture();
    let mut actions = Actions::default();
    for (id, handler, range) in [
        (413, DIRECT, 4),
        (414, SPECIAL_DROP, 2),
        (415, DIRECT, 4),
        (416, DIRECT, 2),
        (417, ACCURACY_DROP, 1),
    ] {
        for (x, y, ok) in [
            (range, 0, true),
            (range, range, true),
            (range + 1, 0, false),
            (2, 1, false),
        ] {
            move_target(&mut m, x, y);
            let mut r = frame(&mut m, id);
            let mut want = r;
            if ok {
                want[15] = handler;
            }
            actions.dispatch(&mut m, &mut r);
            assert_eq!(r, want);
            assert_eq!(m.load::<1>(SKILL + 6), 19);
        }
        let mut r = frame(&mut m, id);
        r[4] = HERO + 184;
        let initial = r;
        actions.dispatch(&mut m, &mut r);
        assert_eq!(r, initial);
    }
}

#[test]
fn a_second_projectile_cannot_follow_a_reused_slot_or_cross_an_ally() {
    let mut m = fixture();
    let mut actions = Actions::default();
    let mut r = frame(&mut m, 415);
    r[15] = TARGETS;
    let at = SP + 0x38;
    let address = MAIN + at as u32;
    r[0] = address;
    r[1] = HERO;
    r[2] = r[8];
    m.store::<4>(at, FOE);
    actions.dispatch(&mut m, &mut r);
    assert_eq!(r[0], address);
    m.store::<2>((FOE - MAIN) as usize + 0x26, 99);
    actions.dispatch(&mut m, &mut r);
    assert_eq!(r[0], address + 4);
    assert_eq!(m.load::<4>(at), FOE);
    r[15] = BEGIN_ACTION;
    actions.dispatch(&mut m, &mut r);
    r[15] = TARGETS;
    r[0] = address;
    actions.dispatch(&mut m, &mut r);
    assert_eq!(r[0], address);
    actions.dispatch(&mut m, &mut r);
    assert_eq!(r[0], address);
    actions.dispatch(&mut m, &mut r);
    assert_eq!(r[0], address + 4);
    r[0] = address;
    r[15] = BEGIN_ACTION;
    actions.dispatch(&mut m, &mut r);
    r[15] = TARGETS;
    m.store::<4>(at, HERO + 184);
    actions.dispatch(&mut m, &mut r);
    assert_eq!(r[0], address + 4);
    assert_eq!(m.load::<4>(at), HERO + 184);
}

#[test]
fn shadow_requires_damage_and_never_renews_a_hold_or_traps_a_boss() {
    let mut m = fixture();
    let mut actions = Actions::default();
    for (status, boss, hp, expected) in [
        (0, 0, 50, false),
        (0, 0, 0, false),
        (2, 0, 44, false),
        (0, 1, 44, false),
        (0, 0, 44, true),
    ] {
        m.store::<2>(RECORD + 16, 50);
        m.store::<1>(RECORD + 0xc4, status);
        m.store::<1>(RECORD + 0x100, boss);
        let mut r = frame(&mut m, 413);
        actions.dispatch(&mut m, &mut r);
        m.store::<2>(RECORD + 16, hp);
        r[15] = DIRECT_END;
        r[0] = 1;
        actions.dispatch(&mut m, &mut r);
        assert_eq!(r[15] == SHADOW, expected);
        if expected {
            m.store::<1>(RECORD + 0xc4, 2);
            m.store::<1>(RECORD + 0xcc, 8);
            r[15] = SHADOW_END;
            actions.dispatch(&mut m, &mut r);
            assert_eq!(m.load::<1>(RECORD + 0xcc), 2);
            assert_eq!(m.load::<1>(RECORD + 0xc4), 2);
        }
    }
}

#[test]
fn accuracy_drop_is_per_target_and_requires_recovery_before_reapplication() {
    let mut m = fixture();
    let mut actions = Actions::default();
    let mut r = frame(&mut m, 417);
    actions.dispatch(&mut m, &mut r);
    assert_eq!(r[15], ACCURACY_DROP);
    m.store::<2>(RECORD + 0x2c, 9);
    r[5] = FOE;
    r[15] = DARK_DROP_END;
    actions.dispatch(&mut m, &mut r);
    for (level, expected) in [(9, DIRECT), (7, DIRECT), (10, ACCURACY_DROP)] {
        m.store::<2>(RECORD + 0x2c, level);
        let mut r = frame(&mut m, 417);
        actions.dispatch(&mut m, &mut r);
        assert_eq!(r[15], expected);
    }
}

#[test]
fn escorts_and_neutral_merchants_are_never_opponents() {
    let mut m = fixture();
    let mut actions = Actions::default();
    for (escort, shopkeeper, ok) in [
        (0, 0, true),
        (1, 0, false),
        (0, 1, false),
        (0, 2, false),
        (0, 3, true),
    ] {
        m.store::<1>(RECORD + 8, escort);
        m.store::<1>(RECORD + 9, shopkeeper);
        let mut r = frame(&mut m, 417);
        actions.dispatch(&mut m, &mut r);
        assert_eq!(r[15] == ACCURACY_DROP, ok);
    }
}

#[test]
fn an_interrupted_floor_does_not_refresh_an_active_penalty() {
    let mut m = fixture();
    let mut actions = Actions::default();
    m.store::<2>(RECORD + 0x2c, 9);
    let mut r = frame(&mut m, 417);
    r[14] = 0x022e_0090;
    r[15] = RESUME_FLOOR;
    actions.dispatch(&mut m, &mut r);
    r[15] = BEGIN_ACTION;
    actions.dispatch(&mut m, &mut r);
    r[15] = LAST_CASE;
    actions.dispatch(&mut m, &mut r);
    assert_eq!(r[15], DIRECT);
    r[15] = NEW_FLOOR;
    actions.dispatch(&mut m, &mut r);
    r[15] = LAST_CASE;
    actions.dispatch(&mut m, &mut r);
    assert_eq!(r[15], ACCURACY_DROP);
}

#[test]
fn secondary_chances_apply_to_the_confirmed_guest_roll_only() {
    let mut m = fixture();
    let mut actions = Actions::default();
    for (id, caller, base, expected) in [
        (414, FIRE_ROLL_END, 50, 0),
        (417, DARK_ROLL_END, 0, 30),
        (417, FIRE_ROLL_END, 50, 50),
        (414, DARK_ROLL_END, 0, 0),
        (415, DARK_ROLL_END, 0, 0),
        (414, FIRE_ROLL_END, 49, 49),
    ] {
        let mut r = frame(&mut m, id);
        r[0] = HERO;
        r[1] = FOE;
        r[2] = base;
        r[5] = FOE;
        r[6] = HERO;
        r[14] = caller;
        r[15] = CHANCE;
        let mut want = r;
        want[2] = expected;
        actions.dispatch(&mut m, &mut r);
        assert_eq!(r, want);
    }
}

#[test]
fn presentation_aliases_cannot_change_the_actual_move_or_other_effects() {
    let mut m = fixture();
    let mut actions = Actions::default();
    for (id, visual) in [
        (412, 412),
        (413, 127),
        (414, 262),
        (415, 310),
        (416, 28),
        (417, 436),
        (418, 418),
        (543, 543),
    ] {
        m.store::<2>(SKILL + 4, id);
        let mut r = [0; 16];
        r[0] = id;
        r[15] = ANIMATION;
        actions.dispatch(&mut m, &mut r);
        assert_eq!(r[0], visual);
        assert_eq!(m.load::<2>(SKILL + 4), id);
        r[0] = 10;
        r[6] = MAIN + SKILL as u32;
        r[7] = HERO;
        r[15] = RANGE_END;
        actions.dispatch(&mut m, &mut r);
        assert_eq!(r[0], if matches!(id, 413 | 415) { 4 } else { 10 });
    }
}

#[test]
fn wrong_overlay_or_mismatched_definition_leaves_the_dispatch_untouched() {
    let mut m = fixture();
    let mut actions = Actions::default();
    for at in [
        0x354138,
        0xafad4,
        0x32f2a4,
        0x326578,
        (FIRST_CASE - MAIN) as usize,
        (DIRECT - MAIN) as usize,
        SKILL + 4,
        (FOE - MAIN) as usize + 0xb4,
    ] {
        let mut r = frame(&mut m, 413);
        m.bytes[at] ^= 1;
        let before = r;
        actions.dispatch(&mut m, &mut r);
        assert_eq!(r, before);
        m.bytes[at] ^= 1;
    }
}
