//! Guest-time party reactions and transitions.
use super::*;

fn member(hp: u16, level: u8) -> Member {
    Member {
        kind: 1,
        leader: true,
        level,
        hp,
        max_hp: 100,
    }
}
#[test]
fn hit_then_critical_without_low_hp_flicker() {
    let mut r = Reaction::default();
    assert_eq!(r.update(1, member(30, 5), 0), Mood::Idle);
    for f in 2..26 {
        assert_eq!(r.update(f, member(24, 5), 0), Mood::Hurt);
    }
    for f in 26..32 {
        assert_eq!(r.update(f, member((f - 2) as u16, 5), 0), Mood::Frail);
    }
    assert_eq!(r.update(32, member(30, 5), 0), Mood::Idle);
}
#[test]
fn hit_does_not_consume_a_simultaneous_level_up() {
    let mut r = Reaction::default();
    r.update(1, member(90, 5), 0);
    assert_eq!(r.update(2, member(87, 6), 0), Mood::Hurt);
    for i in 26..98 {
        assert_eq!(r.update(i, member(87, 6), 0), Mood::Celebrate);
    }
    assert_eq!(r.update(98, member(87, 6), 0), Mood::Idle);
}
#[test]
fn status_reactions_respect_damage_and_cure() {
    for (flags, mood) in [
        (State::CONFUSED, Mood::Dizzy),
        (State::POISON, Mood::Dizzy),
        (State::PARALYSIS, Mood::Stunned),
        (State::NIGHTMARE, Mood::Asleep),
        (State::LOWERED_STAT, Mood::Sad),
        (State::BURN, Mood::Angry),
    ] {
        let mut r = Reaction::default();
        assert_eq!(r.update(0, member(90, 5), flags), mood);
        assert_eq!(r.update(1, member(40, 5), flags), Mood::Hurt);
        assert_eq!(r.update(25, member(40, 5), flags), mood);
        assert_eq!(r.update(26, member(85, 5), 0), Mood::Recover);
        assert_eq!(r.update(58, member(85, 5), 0), Mood::Idle);
    }
}
#[test]
fn no_false_events_on_floor_gaps_empty_slot_or_replacement() {
    let mut t = Team::default();
    let mut party = Party {
        floor: 1,
        members: [Some(member(90, 1)), None, None, None],
    };
    let mut check = |tick, p, expected| {
        let moods = t.sample(tick, p, [None; 4]);
        assert_eq!(moods[0].map(|(_, m)| m), expected);
        assert_eq!(moods[1..], [None; 3]);
    };
    check(1, party, Some(Mood::Idle));
    party.members[0] = Some(member(80, 1));
    check(3, party, Some(Mood::Idle));
    party.floor = 2;
    party.members[0] = Some(member(70, 2));
    check(4, party, Some(Mood::Idle));
    party.members[0] = None;
    check(5, party, None);
    party.members[0] = Some(member(50, 2));
    check(6, party, Some(Mood::Idle));
    party.members[0] = Some(Member {
        kind: 3,
        ..member(45, 2)
    });
    check(7, party, Some(Mood::Idle));
}
