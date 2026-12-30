//! Additional entries in C2SP's native BALANCE/mappa_s.bin. The cartridge
//! loader owns the output. Saved row IDs remain stable across updates.
use crate::boot::{half, invalid, word};
use std::io;

pub(super) mod indices;

#[cfg(test)]
mod tests;

const GROUPS: usize = 100;
const LISTS: usize = 981;
const TRAPS: usize = 106;
const ITEMS: usize = 217;
const ROW: usize = 8;
const GROWTH: usize = 28 * ROW;
type Wave = &'static [(u16, u16)];

// Floor numbers are one-based within the group, not within the displayed
// dungeon. Never include group 3 floor 10 or group 27 floor 14 (bosses).
// The engine checks each species' story threshold before choosing a roster.
fn additions(group: usize, floor: usize) -> Wave {
    match (group, floor) {
        (3, 4..=5) => &[(546, 8)],
        (3, 6..=9) => &[(546, 9)],
        (4, 5) => &[(543, 10)],
        (4, 6..=8) => &[(543, 11)],
        (5, 6..=9) => &[(537, 12)],
        (8, 1..=5) => &[(540, 13)],
        (10, 6..=9) => &[(550, 15)],
        (10, 10..=11) => &[(550, 16)],
        // The forest naturally mixes low-level recruits with high-level foes.
        (27, 1..=2) => &[(537, 11), (546, 14)],
        (27, 3..=5) => &[(543, 13), (540, 14)],
        (27, 6..=8) => &[(550, 16)],
        (27, 9) => &[(538, 39), (541, 39), (544, 39)],
        (27, 10) => &[(547, 40), (548, 40)],
        (27, 11..=12) => &[(539, 41), (542, 41), (545, 41)],
        (27, 13) => &[(549, 42), (551, 42)],
        _ => &[],
    }
}

struct Map {
    groups: usize,
    layouts: usize,
    lists: usize,
    traps: usize,
    items: usize,
    header: usize,
    reloc: usize,
}

impl Map {
    fn read(data: &[u8]) -> Option<Self> {
        if !(64..=512 * 1024).contains(&data.len())
            || !data.starts_with(b"SIR0")
            || word(data, 12) != 0
        {
            return None;
        }
        let header = word(data, 4) as usize;
        let reloc = word(data, 8) as usize;
        let info = data.get(header..reloc)?;
        if !header.is_multiple_of(16) || info.len() != 32 || info[20..] != [0xaa; 12] {
            return None;
        }
        let map = Self {
            groups: word(info, 0) as usize,
            layouts: word(info, 4) as usize,
            items: word(info, 8) as usize,
            lists: word(info, 12) as usize,
            traps: word(info, 16) as usize,
            header,
            reloc,
        };
        if map.groups <= 16
            || !map.groups.is_multiple_of(4)
            || data.get(map.groups..map.layouts)?.len() != GROUPS * 4
            || data.get(map.layouts..map.lists)?.len() < 32
            || data.get(map.lists..map.traps)?.len() != LISTS * 4 + TRAPS * 50
            || data.get(map.traps..map.items)?.len() < TRAPS * 4
            || data.get(map.items..header)?.len() != ITEMS * 4 + 8
            || data[header - 8..header] != [0xaa; 8]
            || data[reloc..] != map.relocations(0)
        {
            return None;
        }
        // These two blocks are moved whole, never decoded or regenerated.
        // Refuse references into another block rather than redirecting them.
        for i in 0..TRAPS {
            if word(data, map.traps + i * 4) as usize != map.lists + LISTS * 4 + i * 50 {
                return None;
            }
        }
        if word(data, map.items) as usize != map.traps + TRAPS * 4 {
            return None;
        }
        for i in 0..ITEMS {
            let list = rows(data, map.items, i, ITEMS)?;
            if list.is_empty() || !list.len().is_multiple_of(2) {
                return None;
            }
        }
        Some(map)
    }

    // Positions of pointer words, in file order. The encounter rows contain
    // no pointers. All sites starting at the list directory move together.
    fn sites(&self) -> impl Iterator<Item = usize> {
        [4, 8]
            .into_iter()
            .chain((self.groups..self.layouts).step_by(4))
            .chain((self.lists..self.lists + LISTS * 4).step_by(4))
            .chain((self.traps..self.traps + TRAPS * 4).step_by(4))
            .chain((self.items..self.items + ITEMS * 4).step_by(4))
            .chain((self.header..self.header + 20).step_by(4))
    }

    fn relocations(&self, growth: usize) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut last = 0;
        for at in self.sites() {
            let site = if at < self.lists { at } else { at + growth };
            let delta = site - last;
            if delta >= 1 << 14 {
                bytes.push(128 | (delta >> 14) as u8);
            }
            if delta >= 1 << 7 {
                bytes.push(128 | (delta >> 7) as u8);
            }
            bytes.push((delta & 127) as u8);
            last = site;
        }
        bytes.push(0);
        bytes.resize(bytes.len().next_multiple_of(16), 0xaa);
        bytes
    }

    fn waves(&self, data: &[u8], first_list: usize) -> Option<Vec<Option<Wave>>> {
        let layouts = data.get(self.layouts..first_list)?;
        if !layouts.len().is_multiple_of(32) || word(data, self.groups) != 16 {
            return None;
        }
        let mut selected = vec![None; LISTS];
        let mut changed = 0;
        for group in 0..GROUPS {
            let records = rows(data, self.groups, group, GROUPS)?;
            let (floors, tail) = records.as_chunks::<18>();
            if !tail.is_empty() || *floors.first()? != [0; 18] {
                return None;
            }
            for (floor, row) in floors.iter().enumerate().skip(1) {
                let wave = additions(group, floor);
                let id = usize::from(half(row, 2));
                let prior = selected.get_mut(id)?;
                // Every floor using a shared list must agree, including floors
                // outside these six groups and floors with no change at all.
                if prior.replace(wave).is_some_and(|other| other != wave) {
                    return None;
                }
                if !wave.is_empty() {
                    let start = 32 * usize::from(half(row, 0));
                    let profile = layouts.get(start..start + 32)?;
                    if profile[6] == 0 || usize::from(profile[17]) != floor || profile[18] != 0 {
                        return None;
                    }
                    changed += 1;
                }
            }
        }
        (changed == 38).then_some(selected)
    }

    fn build(&self, data: &[u8]) -> Option<Vec<u8>> {
        let first = word(data, self.lists) as usize;
        let waves = self.waves(data, first)?;
        let mut out = Vec::with_capacity(data.len() + GROWTH);
        out.extend_from_slice(data.get(..first)?);
        let mut offsets = Vec::with_capacity(LISTS);
        for (i, wave) in waves.into_iter().enumerate() {
            let list = rows(data, self.lists, i, LISTS)?;
            offsets.push(out.len());
            if !list.len().is_multiple_of(ROW) || !list.ends_with(&[0; ROW]) {
                return None;
            }
            let body = &list[..list.len() - ROW];
            if body.as_chunks::<ROW>().0.iter().any(|r| {
                let id = half(r, 6);
                id == 0 || (537..=551).contains(&(id % 600))
            }) {
                return None;
            }
            if let Some(extra) = wave.filter(|s| !s.is_empty()) {
                extend(&mut out, body, extra)?;
                out.extend_from_slice(&[0; ROW]);
            } else {
                out.extend_from_slice(list);
            }
        }
        // The 28 additions fit the original image's final sector for this file.
        let growth = out.len().checked_sub(self.lists)?;
        if growth != GROWTH {
            return None;
        }
        out.extend_from_slice(&data[self.lists..self.reloc]);
        for at in self.sites() {
            let target = word(data, at) as usize;
            let site = if at < self.lists { at } else { at + growth };
            let adjusted = if (self.lists..self.lists + LISTS * 4).contains(&at) {
                offsets[(at - self.lists) / 4]
            } else if (self.lists..=self.reloc).contains(&target) {
                target + growth
            } else if (16..first).contains(&target) {
                target
            } else {
                return None;
            };
            out[site..site + 4].copy_from_slice(&(adjusted as u32).to_le_bytes());
        }
        out.extend_from_slice(&self.relocations(growth));
        Some(out)
    }
}

// Both directories immediately follow the last record they describe.
fn rows(data: &[u8], table: usize, i: usize, count: usize) -> Option<&[u8]> {
    let start = word(data, table + i * 4) as usize;
    let end = if i + 1 == count {
        table
    } else {
        word(data, table + (i + 1) * 4) as usize
    };
    data.get(..table)?.get(start..end)
}

fn extend(out: &mut Vec<u8>, list: &[u8], extra: Wave) -> Option<()> {
    let (entries, tail) = list.as_chunks::<ROW>();
    // The guest has a temporary buffer for 64 candidate indices before
    // reducing the roster to 14 and adding the two special records.
    if !tail.is_empty() || entries.len() + extra.len() > 64 {
        return None;
    }
    let mut spans = Vec::with_capacity(entries.len());
    let mut prior = 0;
    let mut specials = 0;
    for (i, row) in entries.iter().enumerate() {
        let id = half(row, 6);
        let weight = half(row, 2);
        if half(row, 4) != weight
            || half(row, 0) & 511 != 0
            || !(1..=100).contains(&(half(row, 0) >> 9))
        {
            return None;
        }
        if matches!(id, 383 | 553) {
            let bit = if id == 383 { 1 } else { 2 };
            if weight != 0 || specials & bit != 0 {
                return None;
            }
            specials |= bit;
            continue;
        }
        if !(1..=536).contains(&id) || weight <= prior || weight > 10_000 {
            return None;
        }
        spans.push((i * ROW, prior, weight - prior));
        prior = weight;
    }
    if prior != 10_000 || specials != 3 {
        return None;
    }
    // Split only broad intervals, allowing a unit for cumulative rounding.
    // If story progression excludes a newcomer, the next old threshold
    // recovers its entire interval. No existing row or level is rewritten.
    let widest = spans.iter().map(|s| s.2).max()?;
    spans.retain(|s| s.2 >= 2 && s.2 + 1 >= widest);
    if spans.len() < extra.len() {
        return None;
    }
    let mut cursor = 0;
    for (i, &(id, level)) in extra.iter().enumerate() {
        let (at, low, width) = spans[(2 * i + 1) * spans.len() / (2 * extra.len())];
        let mid = low + width / 2;
        out.extend_from_slice(&list[cursor..at]);
        for value in [level << 9, mid, mid, id] {
            out.extend_from_slice(&value.to_le_bytes());
        }
        cursor = at;
    }
    out.extend_from_slice(&list[cursor..]);
    Some(())
}

pub(super) fn apply(data: &[u8]) -> io::Result<Vec<u8>> {
    Map::read(data)
        .and_then(|map| map.build(data))
        .ok_or_else(|| invalid("invalid C2SP encounter table"))
}
