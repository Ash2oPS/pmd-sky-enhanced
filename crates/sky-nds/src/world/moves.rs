//! Read-only C2SP leader actions. No opponent or target data enters this view.
//! Timely acceptance of a shortcut is a separate input decision.
#![forbid(unsafe_code)]

use super::{
    CAMERA, ENTITIES, ENTITY_SIZE, RAM_BASE, Scene, conditions::Conditions, half, point, word,
};
use crate::world::portrait::nitro;

#[cfg(test)]
#[path = "moves/tests.rs"]
mod tests;
#[cfg(test)]
pub(crate) use tests::fixture;

const COUNT: usize = 559;
const SPEC: usize = 26;
const NAME: usize = 20;
const FIRST_NAME: usize = 8175;
const MOVES_PTR: usize = 0x0a_ffb0;
const LANGUAGE: usize = 0x0b_05a8;
const INFO: usize = 0x7f4;
const STRIDE: usize = 0x240;
const MOVES: usize = 0x124;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Empty,
    Ready,
    Exhausted,
    Sealed,
    Linked,
    Unavailable,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Slot {
    pub id: u16,
    pub name: [u8; NAME],
    pub pp: u8,
    pub max_pp: u8,
    pub set: bool,
    pub status: Status,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Leader {
    pub actor: u8,
    pub id: u16,
    pub floor: u16,
    pub tile: (i32, i32),
    /// Feet in the native 256 × 192 viewport.
    pub origin: (i32, i32),
    /// Native order, from south through east in eighth turns.
    pub direction: u8,
    pub slots: [Slot; 4],
}

#[derive(Clone, Copy, Default)]
struct Entry {
    name: [u8; NAME],
    pp: u8,
    category: u8,
    vocal: bool,
    usable_when_taunted: bool,
}

pub struct Catalog(Box<[Entry]>);

impl Catalog {
    /// Called once on the verified French cartridge, never from a draw loop.
    pub fn new(rom: &[u8]) -> Option<Self> {
        let moves = nitro::file(rom, b"BALANCE", b"waza_p.bin")?;
        let labels = nitro::file(rom, b"MESSAGE", b"text_f.str")?;
        Self::tables(moves, labels)
    }

    fn tables(moves: &[u8], labels: &[u8]) -> Option<Self> {
        let footer = word(moves.get(..8)?, 4) as usize;
        let index = labels.get(..(18_482 + 1) * 4)?;
        if !moves.starts_with(b"SIR0") || word(index, 0) as usize != index.len() {
            return None;
        }
        let offsets = moves.get(footer..)?.get(..8)?;
        let first = word(offsets, 0) as usize;
        let end = word(offsets, 4) as usize;
        let table = moves.get(..footer)?.get(first..end)?;
        // The second SIR0 pointer follows the records and their alignment padding.
        if first < 16
            || !first.is_multiple_of(4)
            || table.len() > (COUNT * SPEC).next_multiple_of(16)
        {
            return None;
        }
        let table = table.get(..COUNT * SPEC)?;
        let mut entries = vec![Entry::default(); COUNT].into_boxed_slice();
        for (i, row) in table.as_chunks::<SPEC>().0.iter().enumerate().skip(1) {
            let at = (FIRST_NAME + i) * 4;
            let start = word(index, at) as usize;
            let stop = word(index, at + 4) as usize;
            let (last, name) = labels.get(start..stop)?.split_last()?;
            if start < index.len()
                || *last != 0
                || !(1..=NAME).contains(&name.len())
                || name.contains(&0)
            {
                return None;
            }
            // Reserved rows can alias a different id or carry a formatting directive.
            if usize::from(half(row, 22)) != i
                || row[3] > 2
                || !(1..=99).contains(&row[8])
                || row[18] > 1
                || row[20] > 1
                || name.iter().any(|&c| c < 32 || matches!(c, b'[' | b'$'))
            {
                continue;
            }
            let entry = &mut entries[i];
            entry.name[..name.len()].copy_from_slice(name);
            entry.pp = row[8];
            entry.category = row[3];
            entry.vocal = row[18] != 0;
            entry.usable_when_taunted = row[20] != 0;
        }
        Some(Self(entries))
    }

    pub fn read(&self, ram: &[u8]) -> Option<Leader> {
        let scene = Scene::read(ram)?;
        let data = scene.data;
        if ram[LANGUAGE] != 1 || data[CAMERA + 0x2f] != 1 {
            return None;
        }
        let party = scene.team(false)?;
        let actor = party
            .members
            .iter()
            .position(|m| m.is_some_and(|m| m.leader))?;
        let e = ENTITIES + actor * ENTITY_SIZE;
        let info = &data[INFO + actor * STRIDE..][..STRIDE];
        let direction = info[0x4c];
        let id = half(data, e + 0x26);
        let camera = point(data, CAMERA + 8);
        let origin = point(data, e + 0x48);
        let feet = (
            word(data, e + 12) as i32 >> 8,
            word(data, e + 16) as i32 >> 8,
        );
        if id == 0
            || word(data, CAMERA + 16) != scene.address + e as u32
            || point(data, e + 4) != scene.focus
            || direction >= 8
            || direction != data[e + 0xb0]
            || half(data, e + 0xa4) != u16::from(direction)
            || origin != (feet.0 - camera.0, feet.1 - camera.1)
            || !(0..256).contains(&origin.0)
            || !(0..192).contains(&origin.1)
        {
            return None;
        }
        let ptr = word(ram, MOVES_PTR);
        if ptr < 0x0209_0000 || !ptr.is_multiple_of(4) {
            return None;
        }
        let live = ram[..0x2d_cb00]
            .get((ptr - RAM_BASE) as usize..)?
            .get(..COUNT * SPEC)?;
        let conditions = Conditions::decode(info)?;
        let slots = self.read_slots(&info[MOVES..MOVES + 32], live, conditions.active)?;
        Some(Leader {
            actor: actor as u8,
            id,
            floor: party.floor,
            tile: scene.focus,
            origin,
            direction,
            slots,
        })
    }

    fn read_slots(&self, bytes: &[u8], live: &[u8], effects: u32) -> Option<[Slot; 4]> {
        let moves = bytes.get(..32)?.as_chunks::<8>().0;
        let mut slots = [Slot::default(); 4];
        let mut favorite = false;
        for (i, q) in moves.iter().enumerate() {
            if q[0] & 1 == 0 {
                continue;
            }
            let id = half(q, 4);
            let entry = self.0.get(usize::from(id))?;
            let spec = live.as_chunks::<SPEC>().0.get(usize::from(id))?;
            let set = q[0] & 8 != 0;
            if (favorite && set)
                || entry.pp == 0
                || half(spec, 22) != id
                || spec[3] != entry.category
                || spec[8] != entry.pp
                || spec[18] != u8::from(entry.vocal)
                || spec[20] != u8::from(entry.usable_when_taunted)
            {
                return None;
            }
            favorite |= set;
            // Multitalent and an exclusive item each increase the maximum.
            let max_pp = (entry.pp + 5 * (q[3] & 1) + (q[3] & 2)).min(99);
            let pp = q[6];
            let linked = q[0] & 2 != 0 || moves.get(i + 1).is_some_and(|next| next[0] & 3 == 3);
            let status = if linked {
                Status::Linked
            } else if q[2] & 1 != 0 {
                Status::Sealed
            } else if pp == 0 {
                Status::Exhausted
            } else if pp > max_pp
                || q[0] & 0xe0 != 0
                || q[1] != 0
                // Bit 1 can remain set after the native favorite is changed.
                || q[2] & !3 != 0
                || q[3] & !3 != 0
                || forbidden(effects, entry, q[0])
            {
                Status::Unavailable
            } else {
                Status::Ready
            };
            slots[i] = Slot {
                id,
                name: entry.name,
                pp,
                max_pp,
                set,
                status,
            };
        }
        Some(slots)
    }
}

fn forbidden(effects: u32, entry: &Entry, flags: u8) -> bool {
    use Conditions as C;
    const BLOCKED: u32 = C::SLEEP
        | C::NIGHTMARE
        | C::NAPPING
        | C::FROZEN
        | C::PARALYSIS
        | C::WRAPPED
        | C::PETRIFIED
        | C::CONSTRICTION
        | C::FLINCHED
        | C::PAUSED
        | C::COWERING
        | C::INFATUATED
        | C::TERRIFIED;
    effects & BLOCKED != 0
        // The native usability field has exceptions to status vs. damaging moves.
        || (effects & C::TAUNTED != 0 && !entry.usable_when_taunted)
        || (effects & C::MUZZLED != 0 && entry.vocal)
        || (effects & C::ENCORE != 0 && flags & 0x10 == 0)
}

/// Confirm an ordinary damaging attack selected by the native AI. The
/// effective target is distinct from the range used for the AI's search.
pub(crate) fn heavy_attack(
    ram: &[u8],
    info: &[u8],
    slot: u8,
    threshold: u16,
) -> Option<(u16, u8, u8)> {
    let index = usize::from(slot);
    let list = info.get(MOVES..MOVES + 32)?.as_chunks::<8>().0;
    let q = list.get(index)?;
    if q[0] & 0xe3 != 1
        || q[1] != 0
        || q[2] & !2 != 0
        || q[3] & !3 != 0
        || list.get(index + 1).is_some_and(|next| next[0] & 3 == 3)
        || q[6] == 0
        || info.get(0x154) != Some(&0)
    {
        return None;
    }
    let id = half(q, 4);
    let ptr = word(ram.get(..MOVES_PTR + 4)?, MOVES_PTR);
    if !(1..COUNT).contains(&usize::from(id)) || ptr < 0x0209_0000 || !ptr.is_multiple_of(4) {
        return None;
    }
    let at = (ptr - RAM_BASE) as usize + SPEC * usize::from(id);
    let row = ram.get(..0x2d_cb00)?.get(at..at + SPEC)?;
    let shape = row[4] >> 4;
    let power = half(row, 0);
    // Exclude self-targets, technical moves and native two-stage moves.
    // Area and multistrike attacks get a warning even at low base power.
    if half(row, 22) != id
        || row[3] > 1
        || !(1..=99).contains(&row[8])
        || !matches!(row[4] & 15, 0 | 2 | 5)
        || !matches!(shape, 0..=6 | 8 | 9)
        || (power < threshold && row[13] <= 1 && !matches!(shape, 1..=3 | 5 | 6))
    {
        return None;
    }
    let effects = Conditions::decode(info)?.active;
    let spec = Entry {
        vocal: row[18] != 0,
        usable_when_taunted: row[20] != 0,
        ..Entry::default()
    };
    (!forbidden(effects, &spec, q[0]) && effects & Conditions::CONFUSED == 0)
        .then_some((id, q[6], shape))
}
