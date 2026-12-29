//! Overnight settings for the menu. A camp can differ from the actual
//! resume point. Selection never requests a map change from the guest.

use super::{Interruption, chapter, half};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rest {
    Beach,
    Guild,
    Expedition,
    ExpeditionMountain,
    ExpeditionCamp,
    Future,
    FutureFalls,
    FutureRuins,
    FutureForest,
    SharpedoRefuge,
    Sharpedo,
    SharpedoNursery,
    HiddenLand,
    TemporalTower,
    SkyPeak,
    SpacialRift,
    DarkCrater,
}

pub(super) fn main_story(script: &[u8], page: &[u8], status: Interruption) -> bool {
    // The scenario selector and actor are independent of episode progress.
    // A special episode can also reuse the ordinary town or guild artwork.
    if script[186] != 0 || script[240] > 3 {
        return false;
    }
    let map = half(script, 52);
    if match status {
        Interruption::Normal => (104..=149).contains(&map),
        Interruption::Active | Interruption::Consumed => (123..=157).contains(&page[0x2c]),
        Interruption::Unknown => true,
    } {
        return false;
    }
    // A main-story save may coexist with a side story. Do not treat
    // nonzero SCENARIO_SIDE, or the unlocked/finished bits, as a mode.
    let (episode, min_progress) = match (script[190], script[191]) {
        (0, 0) => return true,
        (40, 0..=8) => (0, 1),
        (41, 0..=5) | (42, 0..=11) => (1, 3),
        (43, 0..=9) => (2, 3),
        (45, 0..=13) => (3, 5),
        (47, 0..=11) | (48, 0..=9) => (4, 6),
        _ => return false,
    };
    if script[176] < min_progress {
        return false;
    }
    let ordinary_pair = script[240..242] == [0, 2];
    let completed = script[398] & (1 << episode) != 0;
    let home = status == Interruption::Normal && matches!(map, 211 | 212 | 222 | 223);
    ordinary_pair || (home && completed && script[182] == u8::MAX)
}

pub(super) fn postgame(story: (u8, u8), balance: u8) -> bool {
    matches!(
        (story, balance),
        ((29, 1..=5), 5) | ((29, 5..=33 | 35..=98), 6) | ((29, 98), 7)
    )
}

pub(super) fn setting(script: &[u8], page: &[u8], status: Interruption) -> Option<Rest> {
    let story = (script[188], script[189]);
    let balance = script[176];
    let map = half(script, 52);
    let dungeon = match status {
        Interruption::Normal if (1..=470).contains(&map) => None,
        Interruption::Active if half(script, 98) == u16::from(page[0x2c]) => Some(page[0x2c]),
        _ => return None,
    };
    resolve(story, balance, map, dungeon)
}

fn resolve(story: (u8, u8), balance: u8, map: u16, dungeon: Option<u8>) -> Option<Rest> {
    use Rest::*;
    // The control page, not the previous ground map, owns the active floor.
    let ground = if dungeon.is_none() { Some(map) } else { None };
    let town = matches!(ground, Some(2..=5 | 195..=217 | 224..=227 | 324..=328));
    if let (29, phase) = story {
        return after_story(phase, balance, ground, dungeon);
    }
    if chapter(story).is_none() && story != (5, 0) {
        return None;
    }
    // At the expedition boundaries, the scene can already be in the
    // dorm before the next objective is assigned. A future flashback
    // cannot move the team back to the guild.
    if matches!(ground, Some(211 | 212))
        && matches!((story.0, balance), (3..=17, 0..=3) | (22..=26, 5))
    {
        return Some(Guild);
    }
    Some(match (story.0, story.1, balance) {
        (2, 2..=3, 0) if matches!(ground, Some(11..=13)) || matches!(dungeon, Some(1..=2)) => Beach,
        (3, 2.., 0) | (4, _, 0..=1) | (5..=8, _, 1) | (9, 0, 1) => Guild,

        // The team is announced before departure. The first save rock is
        // already accessible before the first expedition dungeon starts.
        (9, 1, 1..=2) if town => Guild,
        (9, 1..=3, 2) if ground == Some(23) || matches!(dungeon, Some(8 | 9)) => Expedition,
        (9, 4..=6, 2) if ground == Some(24) || matches!(dungeon, Some(10 | 11)) => {
            ExpeditionMountain
        }
        (10, 0, 2) if ground == Some(24) => ExpeditionMountain,
        (10, _, 2) if ground == Some(25) || matches!(dungeon, Some(12 | 13)) => ExpeditionCamp,
        (11, _, 2)
            if matches!(ground, Some(25..=28 | 229..=231)) || matches!(dungeon, Some(12..=16)) =>
        {
            ExpeditionCamp
        }
        (12, 0, 3) if matches!(ground, Some(25..=28 | 231)) => ExpeditionCamp,
        (12..=17, _, 3) => Guild,

        // During flashbacks even a present-day map can be visible in the
        // future. Only the story and an actual escape route qualify a bed.
        (18, 3..=4, 4) | (19, 0, 4) if ground == Some(45) || dungeon == Some(27) => Future,
        (19, 0..=1, 4) if ground == Some(46) || dungeon == Some(28) => FutureFalls,
        (19, 2..=4, 4) | (20, 0, 4)
            if matches!(ground, Some(47..=49 | 238)) || matches!(dungeon, Some(29..=31)) =>
        {
            FutureRuins
        }
        (20, 1..=4, 4)
            if matches!(ground, Some(50 | 51 | 239 | 240)) || matches!(dungeon, Some(32 | 33)) =>
        {
            FutureForest
        }
        (21, 1, 5) if ground == Some(11) => Beach,
        (21, 1..=2, 5) if matches!(ground, Some(52..=54 | 222 | 223)) || dungeon == Some(34) => {
            SharpedoRefuge
        }
        (22, 0, 5) if ground == Some(11) => Beach,
        // The letter at the bluff during the next chapter is a visit.
        (22, 1.., 5) | (23..=24, _, 5) => Guild,

        // Lapras can take the party back before the final ascent.
        (25..=26, _, 5) if town || ground == Some(11) => Guild,
        (25, 1.., 5) | (26, _, 5)
            if matches!(ground, Some(59..=66)) || matches!(dungeon, Some(38..=40)) =>
        {
            HiddenLand
        }
        (26, 2..=6, 5) if matches!(ground, Some(67..=73)) || matches!(dungeon, Some(41..=43)) => {
            TemporalTower
        }
        _ => return None,
    })
}

fn after_story(phase: u8, balance: u8, ground: Option<u16>, dungeon: Option<u8>) -> Option<Rest> {
    use Rest::*;
    // Graduation is announced well before the flag for moving house.
    if phase <= 5 && balance == 5 {
        return Some(Guild);
    }
    if !postgame((29, phase), balance) {
        return None;
    }
    Some(match phase {
        10..=98 if matches!(ground, Some(156..=167)) || matches!(dungeon, Some(111..=122)) => {
            SkyPeak
        }
        44..=51 => SharpedoNursery,
        81..=98 if matches!(ground, Some(96..=100)) || matches!(dungeon, Some(64..=66)) => {
            SpacialRift
        }
        88..=98 if matches!(ground, Some(101..=103)) || matches!(dungeon, Some(67..=69)) => {
            DarkCrater
        }
        _ => Sharpedo,
    })
}
