//! Small, bounded adjunct for a single verified image. This is never an
//! alternative source of native progress, and does not include guest RAM.
use super::{DUNGEON_BASE, GROUND_BASE, Member, Summary};
use crate::{
    boot::{half, word},
    machine::Machine,
};
#[cfg(test)]
mod tests;

/// Older EU normal files have no display annex. The first team is the main
/// story roster. Cross-check positions and identities with the assembly
/// before showing a portrait. Never use these records for a live floor.
pub(super) fn saved_party(bytes: &[u8]) -> Option<[Option<Member>; 4]> {
    const TEAM: usize = 0x83cf;
    const HEADER: usize = 81;
    const ROW: usize = 546;
    if word(bytes, 0x43c) != 3 {
        return None;
    }
    let bits = |base: usize, at: usize, width: usize| {
        let value = word(bytes, base + at / 8) >> (at % 8);
        value & ((1 << width) - 1)
    };
    let mut result = [const { None }; 4];
    let mut leaders = 0;
    for (out, i) in [1, 0, 2, 3].into_iter().enumerate() {
        let base = HEADER + i * ROW;
        if bits(TEAM, base, 1) == 0 {
            continue;
        }
        let permanent = bits(TEAM, base + 38, 16) as usize;
        let level = bits(TEAM, base + 5, 7) as u8;
        let kind = bits(TEAM, base + 70, 11) as u16;
        if permanent >= 555
            || permanent != bits(TEAM, 17 + i * 16, 16) as usize
            || bits(TEAM, base + 54, 16) as usize != i
            || !matches!(kind, 1..=599 | 601..=1154)
            || !(1..=100).contains(&level)
        {
            return None;
        }
        let assembled = permanent * super::ROSTER_BITS;
        if bits(super::ROSTER, assembled, 1) == 0
            || bits(super::ROSTER, assembled + 8, 11) != u32::from(kind)
        {
            return None;
        }
        let text: [u8; 10] = std::array::from_fn(|j| bits(TEAM, base + 466 + j * 8, 8) as u8);
        let same = text.iter().enumerate().all(|(j, &b)| {
            bits(super::ROSTER, assembled + super::NAME_OFFSET + j * 8, 8) == u32::from(b)
        });
        result[out] = Some(Member {
            kind,
            level,
            name: if same { super::name(&text) } else { None },
        });
        leaders += bits(TEAM, base + 4, 1);
    }
    (leaders == 1).then_some(result)
}

/// Read only the four slots on the active team. The first records in the
/// assembly are not necessarily the Pokémon selected for this excursion.
pub(crate) fn live_party(machine: &Machine) -> [Option<Member>; 4] {
    machine.party_table().and_then(roster).unwrap_or_default()
}

fn roster(table: &[u8]) -> Option<[Option<Member>; 4]> {
    const BASE: u32 = 0x022a_c720;
    let active = usize::from(*table.get(0x9877)?);
    let offset = 0x936c + active * 4 * 104;
    if active >= 3 || word(table, 0x984c) != BASE + offset as u32 {
        return None;
    }
    let rows = table.get(offset..offset + 416)?;
    Some([1, 0, 2, 3].map(|index| {
        let row = rows.get(104 * index..104 * index + 104)?;
        let kind = half(row, 12);
        let level = row[2];
        if row[0] & 1 == 0
            || row[1] > 1
            || half(row, 10) != index as u16
            || !(1..=100).contains(&level)
            || !matches!(kind, 1..=599 | 601..=1154)
        {
            return None;
        }
        Some(Member {
            kind,
            level,
            name: super::name(&row[94..104]),
        })
    }))
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SaveDetails {
    pub party: [Option<Member>; 4],
    pub dungeon: Option<u8>,
    pub floor: Option<i16>,
    pub ground: Option<(u16, u16)>,
    pub(crate) effects: Option<crate::families::Effects>,
}

impl SaveDetails {
    pub fn matches_image(&self, image: &sky_saves::SaveImage) -> bool {
        use super::{Interruption, PAGE, SCRIPT, half, read_auto};
        let bytes = image.raw();
        match (
            self.dungeon,
            self.floor,
            self.ground,
            read_auto(bytes).interruption,
        ) {
            (Some(d), Some(f), None, Interruption::Active) => {
                bytes[PAGE + 0x2c] == d && u16::from(bytes[PAGE + 0x2d]) == f.unsigned_abs()
            }
            (None, None, Some((map, place)), Interruption::Normal) => {
                half(bytes, SCRIPT + 48) == map && half(bytes, SCRIPT + 54) == place
            }
            (None, None, None, Interruption::Normal) => true,
            _ => false,
        }
    }

    pub fn encode(&self) -> Vec<u8> {
        // Version one remains byte-identical for all original saves.
        let mut bytes = vec![
            1 + u8::from(self.effects.is_some()),
            self.dungeon.unwrap_or(0),
        ];
        bytes.extend(self.floor.unwrap_or(0).to_le_bytes());
        let (map, place) = self.ground.unwrap_or_default();
        bytes.extend(map.to_le_bytes());
        bytes.extend(place.to_le_bytes());
        for cell in &self.party {
            let Some(m) = cell else {
                bytes.extend([0, 0]);
                continue;
            };
            let text = m.name.as_deref().unwrap_or("").as_bytes();
            if text.len() > 40 {
                return Vec::new();
            }
            bytes.extend(m.kind.to_le_bytes());
            bytes.push(m.level);
            bytes.push(text.len() as u8);
            bytes.extend(text);
        }
        if let Some(effects) = self.effects {
            bytes.push(effects.available);
            bytes.extend(effects.reductions);
        }
        bytes
    }

    pub fn decode(mut bytes: &[u8]) -> Option<Self> {
        let version @ (1 | 2) = *bytes.split_off_first()? else {
            return None;
        };
        let dungeon = *bytes.split_off_first()?;
        let floor = i16::from_le_bytes(bytes.split_off(..2)?.try_into().ok()?);
        let map = u16::from_le_bytes(bytes.split_off(..2)?.try_into().ok()?);
        let place = u16::from_le_bytes(bytes.split_off(..2)?.try_into().ok()?);
        if dungeon > 228 || floor.unsigned_abs() > 99 || (floor == 0) != (dungeon == 0) {
            return None;
        }
        let ground = match (map, place) {
            (0, 0) => None,
            (1..=470, 187..=309) if dungeon == 0 => Some((map, place)),
            _ => return None,
        };
        let mut party = [const { None }; 4];
        for entry in &mut party {
            let kind = u16::from_le_bytes(bytes.split_off(..2)?.try_into().ok()?);
            if kind == 0 {
                continue;
            }
            let level = *bytes.split_off_first()?;
            let len = *bytes.split_off_first()? as usize;
            if !matches!(kind, 1..=599 | 601..=1154) || !(1..=100).contains(&level) || len > 40 {
                return None;
            }
            let s = std::str::from_utf8(bytes.split_off(..len)?).ok()?;
            if s.chars().any(char::is_control) || s.chars().count() > 10 {
                return None;
            }
            *entry = Some(Member {
                kind,
                level,
                name: (!s.is_empty()).then(|| s.to_owned()),
            });
        }
        let effects = if version == 2 {
            let available = *bytes.split_off_first()?;
            let reductions: [u8; 20] = bytes.split_off(..20)?.try_into().ok()?;
            if dungeon == 0 || available > 15 || reductions.iter().any(|&v| v > 20) {
                return None;
            }
            Some(crate::families::Effects {
                available,
                reductions,
            })
        } else {
            None
        };
        bytes.is_empty().then_some(Self {
            party,
            dungeon: (dungeon != 0).then_some(dungeon),
            floor: (floor != 0).then_some(floor),
            ground,
            effects,
        })
    }

    pub fn apply(&self, summary: &mut Summary) {
        if self.party.iter().any(Option::is_some) {
            summary.party.clone_from(&self.party);
        }
        if let Some(dungeon) = self.dungeon {
            summary.location_message = Some(DUNGEON_BASE + usize::from(dungeon));
            summary.floor = self.floor;
        } else if let Some((map, place)) = self.ground {
            summary.map = Some(map);
            summary.location_message = Some(GROUND_BASE + usize::from(place));
        }
    }
}
