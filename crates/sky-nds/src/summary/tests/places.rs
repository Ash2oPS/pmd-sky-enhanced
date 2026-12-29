use super::*;
use Rest::*;

fn story(main: u8, phase: u8, balance: u8, map: u16) -> Vec<u8> {
    let mut raw = record();
    raw[SCRIPT + 188..SCRIPT + 190].copy_from_slice(&[main, phase]);
    raw[SCRIPT + 176] = balance;
    raw[SCRIPT + 52..SCRIPT + 54].copy_from_slice(&map.to_le_bytes());
    raw.copy_within(..0xb65c, 0xc800);
    raw
}

fn check(rows: &[(u8, u8, u8, u16, Option<Rest>)]) {
    for &(step, phase, flag, map, want) in rows {
        let raw = story(step, phase, flag, map);
        let summary = read(&raw);
        assert_eq!(
            summary.rest, want,
            "scenario {step}.{phase}, flag {flag}, map {map}"
        );
        if (1..=470).contains(&map) {
            assert_eq!(summary.map, Some(map));
        }
    }
}

#[test]
fn first_night_departure_base_camp_and_return_are_separate() {
    check(&[
        (1, 0, 0, 12, None),
        (2, 2, 0, 12, Some(Beach)),
        (2, 3, 0, 211, None),
        (3, 1, 0, 197, None),
        (3, 1, 0, 212, Some(Guild)),
        (3, 3, 0, 211, Some(Guild)),
        (4, 3, 0, 224, Some(Guild)),
        (5, 1, 1, 224, Some(Guild)),
        (8, 9, 1, 211, Some(Guild)),
        (9, 0, 1, 211, Some(Guild)),
        (9, 1, 2, 203, Some(Guild)),
        (9, 1, 2, 23, Some(Expedition)),
        (9, 2, 2, 23, Some(Expedition)),
        (9, 3, 2, 25, None),
        (9, 4, 2, 24, Some(ExpeditionMountain)),
        (9, 6, 2, 24, Some(ExpeditionMountain)),
        (10, 0, 2, 24, Some(ExpeditionMountain)),
        (10, 1, 2, 25, Some(ExpeditionCamp)),
        (10, 3, 2, 25, Some(ExpeditionCamp)),
        (11, 1, 2, 26, Some(ExpeditionCamp)),
        (11, 3, 2, 27, Some(ExpeditionCamp)),
        (12, 0, 3, 231, Some(ExpeditionCamp)),
        (12, 0, 3, 211, Some(Guild)),
        (12, 1, 3, 203, Some(Guild)),
        (17, 4, 3, 212, Some(Guild)),
        (17, 4, 3, 45, Some(Guild)),
    ]);
}

#[test]
fn future_flashbacks_do_not_advance_the_story_or_reveal_the_bluff() {
    check(&[
        (18, 0, 4, 377, None),
        (18, 1, 4, 233, None),
        (18, 2, 4, 233, None),
        (18, 3, 4, 45, Some(Future)),
        (18, 4, 4, 45, Some(Future)),
        (19, 1, 4, 46, Some(FutureFalls)),
        (19, 2, 4, 47, Some(FutureRuins)),
        (19, 3, 4, 48, Some(FutureRuins)),
        (20, 0, 4, 238, Some(FutureRuins)),
        (20, 2, 4, 50, Some(FutureForest)),
        (20, 4, 4, 51, Some(FutureForest)),
        (20, 4, 4, 11, None),
        (20, 4, 4, 211, None),
        (20, 4, 4, 325, None),
        (21, 0, 5, 377, None),
        (21, 1, 5, 11, Some(Beach)),
        (21, 1, 5, 218, None),
        (21, 1, 5, 223, Some(SharpedoRefuge)),
        (21, 2, 5, 52, Some(SharpedoRefuge)),
        (22, 0, 5, 11, Some(Beach)),
        (22, 1, 5, 197, Some(Guild)),
        (22, 2, 5, 212, Some(Guild)),
        (23, 3, 5, 222, Some(Guild)),
        (24, 2, 5, 56, Some(Guild)),
    ]);
}

#[test]
fn final_crossing_and_graduation_do_not_reveal_later_rooms() {
    check(&[
        (25, 0, 5, 59, None),
        (25, 1, 5, 199, Some(Guild)),
        (25, 1, 5, 59, Some(HiddenLand)),
        (25, 3, 5, 60, Some(HiddenLand)),
        (25, 4, 5, 11, Some(Guild)),
        (26, 1, 5, 66, Some(HiddenLand)),
        (26, 1, 5, 67, None),
        (26, 2, 5, 67, Some(TemporalTower)),
        (26, 5, 5, 68, Some(TemporalTower)),
        (26, 6, 5, 211, Some(Guild)),
        (27, 0, 5, 72, None),
        (29, 1, 5, 211, Some(Guild)),
        (29, 3, 5, 74, Some(Guild)),
        (29, 4, 5, 203, Some(Guild)),
        (29, 5, 5, 203, Some(Guild)),
        (29, 5, 6, 222, Some(Sharpedo)),
        (29, 6, 5, 222, None),
        (29, 6, 6, 222, Some(Sharpedo)),
        (29, 9, 6, 156, Some(Sharpedo)),
        (29, 10, 6, 156, Some(SkyPeak)),
        (29, 14, 6, 158, Some(SkyPeak)),
        (29, 17, 6, 222, Some(Sharpedo)),
        (29, 31, 6, 167, Some(SkyPeak)),
        (29, 34, 6, 222, None),
        (29, 43, 6, 222, Some(Sharpedo)),
        (29, 44, 6, 222, Some(SharpedoNursery)),
        (29, 51, 6, 223, Some(SharpedoNursery)),
        (29, 52, 6, 222, Some(Sharpedo)),
        (29, 72, 6, 211, Some(Sharpedo)),
        (29, 81, 6, 97, Some(SpacialRift)),
        (29, 84, 6, 98, Some(SpacialRift)),
        (29, 87, 6, 222, Some(Sharpedo)),
        (29, 90, 6, 102, Some(DarkCrater)),
        (29, 98, 7, 222, Some(Sharpedo)),
        (29, 99, 7, 222, None),
        (29, 98, 0, 222, None),
        (3, 3, 0, 65535, None),
    ]);
}

#[test]
fn interruption_identifies_the_actual_dungeon_and_preserves_a_known_camp() {
    for (step, phase, balance, dungeon, expected) in [
        (2, 2, 0, 1, Beach),
        (3, 3, 0, 3, Guild),
        (9, 2, 2, 8, Expedition),
        (9, 5, 2, 11, ExpeditionMountain),
        (10, 2, 2, 12, ExpeditionCamp),
        (11, 3, 2, 15, ExpeditionCamp),
        (18, 3, 4, 27, Future),
        (19, 1, 4, 28, FutureFalls),
        (19, 3, 4, 30, FutureRuins),
        (20, 4, 4, 33, FutureForest),
        (21, 2, 5, 34, SharpedoRefuge),
        (25, 3, 5, 39, HiddenLand),
        (26, 5, 5, 42, TemporalTower),
        (29, 14, 6, 112, SkyPeak),
        (29, 85, 6, 66, SpacialRift),
        (29, 90, 6, 68, DarkCrater),
        (29, 98, 7, 2, Sharpedo),
    ] {
        let mut raw = story(step, phase, balance, 211);
        raw[PAGE + 0x28] = 7;
        raw[PAGE + 0x2c..PAGE + 0x2e].copy_from_slice(&[dungeon, 1]);
        raw[SCRIPT + 98] = dungeon;
        put(&mut raw, PAGE + 0xfc, i32::MAX as u32);
        put(&mut raw, 0x2c, 2);
        raw[0x19004] = 1;
        raw.copy_within(..0xb65c, 0xc800);
        let summary = read(&raw);
        assert_eq!(summary.interruption, Interruption::Active);
        assert_eq!(summary.map, None);
        assert_eq!(summary.rest, Some(expected));
        raw[SCRIPT + 98] ^= 1;
        assert_eq!(read(&raw).rest, None);
    }
}

#[test]
fn unproven_secondary_roles_and_routes_do_not_borrow_the_main_pairs_beds() {
    for (index, value) in [(186, 1), (190, 1), (191, 3), (240, 4), (240, 7)] {
        let mut raw = story(29, 98, 7, 223);
        raw[SCRIPT + index] = value;
        let summary = read(&raw);
        assert!(!summary.postgame);
        assert!(summary.rest.is_none());
    }
}

#[test]
fn opening_or_finishing_an_episode_does_not_remove_the_main_teams_home() {
    for (id, side, last, actor) in [
        (0, 40, 8, 4),
        (1, 41, 5, 5),
        (1, 42, 11, 5),
        (2, 43, 9, 6),
        (3, 45, 13, 8),
        (4, 47, 11, 7),
        (4, 48, 9, 7),
    ] {
        let mut raw = story(29, 98, 7, 222);
        let script = &mut raw[SCRIPT..][..1024];
        script[240..242].copy_from_slice(&[0, 2]);
        script[182] = 255;
        script[396] = 1 << id;
        assert_eq!(read(&raw).rest, Some(Sharpedo));
        raw[SCRIPT + 397] = 1 << id;
        raw[SCRIPT + 190..SCRIPT + 192].copy_from_slice(&[side, last]);
        let in_progress = read(&raw);
        assert_eq!(in_progress.rest, Some(Sharpedo));
        assert!(in_progress.postgame);
        raw[SCRIPT + 398] = 1 << id;
        assert_eq!(read(&raw).rest, Some(Sharpedo));
        raw[SCRIPT + 241] = 0;
        assert_eq!(read(&raw).rest, Some(Sharpedo));
        raw[SCRIPT + 240] = actor;
        assert!(read(&raw).rest.is_none());
        raw[SCRIPT + 240] = 0;
        raw[SCRIPT + 186] = 53;
        assert!(read(&raw).rest.is_none());
    }
    let mut raw = story(8, 3, 1, 211);
    raw[SCRIPT + 241] = 2;
    raw[SCRIPT + 190] = 40;
    assert_eq!(read(&raw).rest, Some(Guild));
    raw[SCRIPT + 190] = 48;
    assert!(read(&raw).rest.is_none());
    raw[SCRIPT + 190] = 40;
    raw[SCRIPT + 52..SCRIPT + 54].copy_from_slice(&104u16.to_le_bytes());
    assert!(read(&raw).rest.is_none());
    raw[PAGE + 0x28] = 7;
    raw[PAGE + 0x2c..PAGE + 0x2e].copy_from_slice(&[123, 1]);
    raw[SCRIPT + 98] = 123;
    put(&mut raw, PAGE + 0xfc, i32::MAX as u32);
    put(&mut raw, 0x2c, 2);
    raw[0x19004] = 1;
    raw.copy_within(..0xb65c, 0xc800);
    assert!(read(&raw).rest.is_none());
}

#[test]
fn roster_disagreement_only_requests_verification_after_evolution_unlock() {
    let mut raw = story(29, 98, 6, 222);
    raw[SCRIPT + 134] = 26;
    assert!(read(&raw).evolutions[0].is_none());
    raw[SCRIPT + 176] = 7;
    let parsed = read(&raw);
    assert!(parsed.members[0].is_none());
    let candidate = parsed.evolutions[0].as_ref().unwrap();
    assert_eq!((candidate.starter, candidate.current.kind), (26, 27));
    for (field, value) in [(176, 6), (188, 28), (189, 97), (190, 1), (240, 4)] {
        let mut bad = raw.clone();
        bad[SCRIPT + field] = value;
        let other = read(&bad);
        assert!(other.members[0].is_none() && other.evolutions[0].is_none());
    }
}

#[test]
fn lineage_requires_bounded_same_form_links_and_a_possible_level() {
    let mut md = vec![0; 8 + 1155 * 68];
    md[..4].copy_from_slice(b"MD\0\0");
    put(&mut md, 4, 1155);
    let row = |data: &mut [u8], kind: usize, prev: u16, method: u16, value: u16| {
        let off = 8 + 68 * kind + 8;
        for (i, v) in [prev, method, value].into_iter().enumerate() {
            data[off + 2 * i..off + 2 * i + 2].copy_from_slice(&v.to_le_bytes());
        }
    };
    let mut change = Evolution {
        starter: 7,
        current: Member {
            kind: 3,
            level: 25,
            name: None,
        },
    };
    row(&mut md, 3, 7, 1, 25);
    assert!(lineage(&md, &change));
    change.current.level = 24;
    assert!(!lineage(&md, &change));
    row(&mut md, 3, 5, 3, 77);
    row(&mut md, 5, 7, 2, 100);
    assert!(lineage(&md, &change));
    assert!(!lineage(&md[..md.len() - 1], &change));
    for (parent, method, value) in [
        (0, 1, 10),
        (65535, 1, 12),
        (7, 1, 0),
        (7, 1, 25),
        (7, 0, 50),
        (7, 5, 0),
        (7, 5, 1),
        (7, 7, 10),
        (3, 2, 12),
        (607, 3, 12),
    ] {
        row(&mut md, 5, parent, method, value);
        assert!(!lineage(&md, &change));
    }
    row(&mut md, 5, 6, 2, 10);
    row(&mut md, 6, 7, 2, 10);
    assert!(!lineage(&md, &change));
}
