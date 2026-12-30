//! Read-only display hints for an already validated European revision 0 image.
//! The caller verifies the slot identity, context, complete records and control
//! page before consulting this module. No guest session is ever started here.

use crate::boot::{half, word};
use crate::machine::Machine;
use crate::world::letters::Glyph;
use sky_saves::EEPROM_BYTES;

mod rest;
pub use rest::Rest;
mod details;
pub use details::SaveDetails;
pub(crate) use details::live_party;

#[cfg(test)]
mod tests;

const SCRIPT: usize = 0x38;
const ROSTER: usize = 0x464;
const ROSTER_BITS: usize = 362;
const NAME_OFFSET: usize = 282;
const TEAM: usize = 0x994e;
const TIME: usize = 0x9960;
const PAGE: usize = 0x1ea00;
const SPECIES_BASE: usize = 8736;
const GROUND_BASE: usize = 16256;
const DUNGEON_BASE: usize = 16566;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Interruption {
    Normal,
    Active,
    Consumed,
    #[default]
    Unknown,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Member {
    /// Internal MD record, not a national number.
    pub kind: u16,
    pub level: u8,
    pub name: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Evolution {
    starter: u16,
    current: Member,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub interruption: Interruption,
    pub team: Option<String>,
    pub members: [Option<Member>; 2],
    /// Display order. Keep the two story characters separate for the rest scene.
    pub party: [Option<Member>; 4],
    pub floor: Option<i16>,
    pub play_minutes: Option<u32>,
    pub chapter: Option<u16>,
    /// False also covers unknown, unreviewed and special-episode phases.
    pub postgame: bool,
    /// Optional host label for interface examples. Native records only
    /// populate `location_message`; no local strings are shipped here.
    pub location: Option<&'static str>,
    /// Validated place index in the local French message table, when known.
    pub location_message: Option<usize>,
    pub map: Option<u16>,
    /// Illustrative overnight setting. Never replaces the actual saved place.
    pub rest: Option<Rest>,
    pub special_episode: Option<bool>,
    /// An unverified roster discrepancy is never itself a display member.
    pub(crate) evolutions: [Option<Evolution>; 2],
}

fn interruption(raw: &[u8]) -> Interruption {
    classify(raw, false)
}

fn classify(raw: &[u8], automatic: bool) -> Interruption {
    if raw.len() != EEPROM_BYTES {
        return Interruption::Unknown;
    }
    let quick = &raw[0x19000..0x1e800];
    let page = &raw[PAGE..PAGE + 256];
    // This redundant marker supplements, never replaces, the caller's
    // cartridge context and native integrity checks.
    if raw[4..0x24] != page[4..0x24]
        || raw[4..0x30] != raw[0xc804..0xc830]
        || !page[4..17]
            .iter()
            .all(|b| b.is_ascii_uppercase() || *b == b'_')
        || page[17..0x24] != [0; 19]
    {
        return Interruption::Unknown;
    }
    let empty = matches!(quick[0], 0 | 255) && quick.iter().all(|&b| b == quick[0]);
    // On resume the game consumes a quicksave by rewriting only the
    // control page. Its old dungeon data and sums remain in place.
    let dungeon = (1..=228).contains(&page[0x2c]) && (1..=99).contains(&page[0x2d]);
    match (word(raw, 0x2c), page[0x28], empty, word(page, 0xfc)) {
        (1, 6, true, 0) if page[0x2c..].iter().all(|&b| b == 0) => Interruption::Normal,
        // After the next ordinary save at the guild, the old dungeon
        // block and floor survive. The new normal records, mode and
        // cleared resume data distinguish this from a consumed quicksave.
        (1, 6, false, 0) if dungeon && page[0x2e..].iter().all(|&b| b == 0) => Interruption::Normal,
        (2, 7, false, 0x7fff_ffff) if dungeon && page[0x2e..0xfc].iter().all(|&b| b == 0) => {
            Interruption::Active
        }
        // The isolated allocator has no previous occupant. Only an automatic
        // image may use zero padding, and both native floor records must agree.
        (2, 7, false, 0)
            if automatic
                && dungeon
                && word(page, 0x28) == 0x000f_1207
                && page[0x2e..].iter().all(|&b| b == 0)
                && quick[12..14] == page[0x2c..0x2e]
                && word(quick, quick.len() - 4) == 0x2106_1522 =>
        {
            Interruption::Active
        }
        (2, 8, false, 1)
            if dungeon && page[0xf0] == 3 && page[0x2e..0xf0].iter().all(|&b| b == 0) =>
        {
            Interruption::Consumed
        }
        _ => Interruption::Unknown,
    }
}

/// Only an independently validated normal record can branch.
#[must_use]
pub fn can_copy(raw: &[u8]) -> bool {
    interruption(raw) == Interruption::Normal
}

#[must_use]
pub fn read(raw: &[u8]) -> Summary {
    inspect(raw, interruption(raw))
}

/// Only a separately verified automatic record can have the neutral padding
/// of the isolated allocator. Standard saves retain the original strict gate.
#[must_use]
pub fn read_auto(raw: &[u8]) -> Summary {
    inspect(raw, classify(raw, true))
}

fn inspect(raw: &[u8], interruption: Interruption) -> Summary {
    if interruption == Interruption::Unknown {
        return Summary::default();
    }
    let script = &raw[SCRIPT..SCRIPT + 1024];
    let story = (script[188], script[189]);
    let mut result = Summary {
        interruption,
        ..Summary::default()
    };
    let page = &raw[PAGE..PAGE + 256];
    let main = rest::main_story(script, page, interruption);
    for i in 0..2 {
        let Some((starter, current)) = member(raw, script, i) else {
            continue;
        };
        if starter == current.kind {
            result.members[i] = Some(current);
        } else if main && story == (29, 98) && script[176] == 7 {
            result.evolutions[i] = Some(Evolution { starter, current });
        }
    }
    if result.members.iter().all(Option::is_none) && result.evolutions.iter().all(Option::is_none) {
        return result;
    }
    // The low six bits are sub-second data. The guest's displayed time is
    // independent of the host refresh rate and wall clock.
    let timer = word(raw, TIME);
    let seconds = timer >> 6;
    if seconds != 0 && timer != u32::MAX {
        result.play_minutes = Some(seconds / 60);
    }
    // Do not reveal the placeholder text before the team is established.
    if story >= (3, 1) {
        result.team = name(&raw[TEAM..TEAM + 10]);
    }
    // Leave the actual main/episode choice to the native menu.
    if main {
        result.chapter = chapter(story);
        result.postgame = rest::postgame(story, script[176]);
        result.rest = rest::setting(script, page, interruption);
        if matches!(result.chapter, Some(1 | 2)) {
            result.special_episode = Some(false);
        }
    }
    match interruption {
        Interruption::Normal => {
            if main {
                result.party = details::saved_party(raw).unwrap_or_default();
            }
            let map = half(script, 52);
            let place = half(script, 54);
            if (1..=470).contains(&map) && (187..=309).contains(&place) {
                result.map = Some(map);
                result.location_message = Some(GROUND_BASE + usize::from(place));
            }
        }
        Interruption::Active => {
            let dungeon = raw[PAGE + 0x2c];
            // The previous ground coordinates can still point to the
            // entrance. Never display them as the party's current location.
            if half(script, 98) == u16::from(dungeon) {
                result.location_message = Some(DUNGEON_BASE + usize::from(dungeon));
            }
        }
        Interruption::Consumed | Interruption::Unknown => {}
    }
    result
}

fn member(raw: &[u8], script: &[u8], index: usize) -> Option<(u16, Member)> {
    let bits = |offset: usize| {
        let bit = ROSTER_BITS * index + offset;
        word(raw, ROSTER + bit / 8) >> (bit % 8)
    };
    let level = ((bits(0) >> 1) & 127) as u8;
    let starter = half(script, 134 + 2 * index);
    let kind = (bits(8) & 0x7ff) as u16;
    if bits(0) & 1 == 0
        || !(1..=100).contains(&level)
        || !matches!(kind, 1..=599 | 601..=1154)
        || !matches!(starter, 1..=599 | 601..=1154)
    {
        return None;
    }
    let stored: [u8; 10] = std::array::from_fn(|i| bits(NAME_OFFSET + 8 * i) as u8);
    let nickname = &script[263 + 10 * index..273 + 10 * index];
    Some((
        starter,
        Member {
            kind,
            level,
            name: if stored == nickname {
                name(nickname)
            } else {
                None
            },
        },
    ))
}

/// HERO_FIRST_KIND and PARTNER_FIRST_KIND describe the original starters.
/// A later roster kind is visible only after verifying its lineage against
/// this cartridge's own MD records, including the gender-specific indices.
#[must_use]
pub fn members(machine: &Machine, summary: &Summary) -> [Option<Member>; 2] {
    let mut pair = summary.members.clone();
    for (out, candidate) in pair.iter_mut().zip(&summary.evolutions) {
        let Some(change) = candidate else { continue };
        if out.is_none()
            && summary.postgame
            && machine.art_identity(change.starter).is_some()
            && machine.art_identity(change.current.kind).is_some()
            && let Some(data) = machine.menu_file(b"BALANCE", b"monster.md")
            && lineage(data, change)
        {
            *out = Some(change.current.clone());
        }
    }
    pair
}

#[must_use]
pub fn party(machine: &Machine, summary: &Summary) -> [Option<Member>; 4] {
    if summary.party.iter().any(Option::is_some) {
        return summary.party.clone();
    }
    let [hero, partner] = members(machine, summary);
    [partner, hero, None, None]
}

fn lineage(data: &[u8], change: &Evolution) -> bool {
    if data.len() != 8 + 1155 * 68 || !data.starts_with(b"MD\0\0") || word(data, 4) != 1155 {
        return false;
    }
    let mut now = change.current.kind;
    for _ in 0..2 {
        let Some(row) = data[8..].as_chunks::<68>().0.get(usize::from(now)) else {
            return false;
        };
        let previous = half(row, 8);
        if !matches!(previous, 1..=599 | 601..=1154)
            || (previous > 600) != (now > 600)
            || previous == now
        {
            return false;
        }
        match half(row, 10) {
            1 if (1..=u16::from(change.current.level)).contains(&half(row, 12)) => {}
            2 | 3 if half(row, 12) != 0 => {}
            // The link-cable method carries its condition in the second field.
            5 if half(row, 12) == 0 && half(row, 14) == 1 => {}
            _ => return false,
        }
        if previous == change.starter {
            return true;
        }
        now = previous;
    }
    false
}

pub(crate) fn name(encoded: &[u8]) -> Option<String> {
    let length = encoded
        .iter()
        .position(|&b| b == 0)
        .unwrap_or(encoded.len());
    let mut bytes = encoded[..length].iter().copied();
    let mut value = String::new();
    while let Some(first) = bytes.next() {
        let code = if first == 0x81 {
            u16::from_be_bytes([first, bytes.next()?])
        } else {
            u16::from(first)
        };
        let c = Glyph {
            code,
            ..Glyph::default()
        }
        .character()?;
        if matches!(c, '[' | ']') {
            return None;
        }
        value.push(c);
    }
    (!value.trim().is_empty() && !value.chars().all(|c| c == '?')).then_some(value)
}

fn message(text: &[u8], index: usize) -> Option<String> {
    const COUNT: usize = 18_482;
    const TABLE: usize = 4 * (COUNT + 1);
    if index >= COUNT
        || text.len() < TABLE
        || word(text, 0) as usize != TABLE
        || word(text, 4 * COUNT) as usize != text.len()
    {
        return None;
    }
    let start = word(text, index * 4) as usize;
    let end = word(text, index * 4 + 4) as usize;
    if start < TABLE || !(2..=64).contains(&end.checked_sub(start)?) {
        return None;
    }
    let (&zero, plain) = text.get(start..end)?.split_last()?;
    if zero != 0 || plain.contains(&0) {
        return None;
    }
    name(plain)
}

/// Resolve only place labels from the caller-verified local edition.
#[must_use]
pub fn place(machine: &Machine, index: usize) -> Option<String> {
    if !(GROUND_BASE + 187..DUNGEON_BASE).contains(&index)
        && !(DUNGEON_BASE + 1..=DUNGEON_BASE + 228).contains(&index)
    {
        return None;
    }
    message(machine.menu_file(b"MESSAGE", b"text_f.str")?, index)
}

/// Use the same species/form key as the portrait, including gender aliases.
#[must_use]
pub fn species(machine: &Machine, kind: u16) -> Option<String> {
    let primary = machine.art_identity(kind)?.primary;
    message(
        machine.menu_file(b"MESSAGE", b"text_f.str")?,
        SPECIES_BASE + usize::from(primary),
    )
}

// Scenario indices split and merge across chapters. Restrict each interval
// to documented story phases. Debug values and the postgame have no number.
fn chapter(story: (u8, u8)) -> Option<u16> {
    Some(match story {
        (2, 2..=3) => 1,
        (3, 1..=7) | (4, 0) => 2,
        (4, 1..=7) => 3,
        (5, 1..=8) => 4,
        (6, 0..=6) | (7, 0) => 5,
        (7, 1..=6) | (8, 0..=9) | (9, 0..=1) => 6,
        (9, 2..=6) | (10, 0) => 7,
        (10, 1..=3) | (11, 0) => 8,
        (11, 1..=5) | (12, 0) => 9,
        (12, 1..=4) | (13, 0..=4) | (14, 0) => 10,
        (14, 1..=6) | (15, 1..=3) => 11,
        (15, 4) | (16, 0..=2) | (17, 0) => 12,
        (17, 1..=4) | (18, 0) => 13,
        (18, 1..=4) | (19, 0..=4) => 14,
        (20, 0..=4) | (21, 0) => 15,
        (21, 1..=2) | (22, 0) => 16,
        (22, 1..=3) | (23, 0..=3) => 17,
        (24, 0..=3) | (25, 0) => 18,
        (25, 1..=4) | (26, 0..=1) => 19,
        (26, 2..=6) | (27, 0) => 20,
        _ => return None,
    })
}
