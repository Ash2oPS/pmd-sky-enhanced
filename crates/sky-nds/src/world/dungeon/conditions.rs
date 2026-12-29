//! C2SP team impairments in native party order. See EXP-0060.
//! Never infer an effect from an icon, a stale timer or a low HP value.

use super::{Dungeon, half, party::Party, word};

#[cfg(test)]
#[path = "conditions/tests.rs"]
mod tests;

const INFO: usize = 0x7f4;
const RECORD: usize = 0x240;
const STATUS: usize = 0xa9;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Conditions {
    /// Supported adverse effects. Zero does not rule out other effects.
    pub active: u32,
    /// Subset of active corroborated by the game's cycling icon set.
    /// This does not imply the corresponding sprite is on this frame.
    pub icons: u32,
}

impl Dungeon<'_> {
    /// Ignore stale party data during HUD switches. Keep vacant slots in place.
    pub(crate) fn conditions(&self, party: &Party) -> [Option<Conditions>; 4] {
        if self.party().as_ref() != Some(party) {
            return [None; 4];
        }
        Conditions::rows(self.scene.data, party)
    }
}

impl Conditions {
    pub const POISON: u32 = 1;
    pub const BADLY_POISONED: u32 = 1 << 1;
    pub const BURN: u32 = 1 << 2;
    pub const PARALYSIS: u32 = 1 << 3;
    pub const SLEEP: u32 = 1 << 4;
    pub const NIGHTMARE: u32 = 1 << 5;
    pub const YAWNING: u32 = 1 << 6;
    pub const NAPPING: u32 = 1 << 7;
    pub const FROZEN: u32 = 1 << 8;
    pub const IMMOBILIZED: u32 = 1 << 9;
    pub const WRAPPED: u32 = 1 << 10;
    pub const PETRIFIED: u32 = 1 << 11;
    pub const CONSTRICTION: u32 = 1 << 12;
    pub const FLINCHED: u32 = 1 << 13;
    pub const CONFUSED: u32 = 1 << 14;
    pub const PAUSED: u32 = 1 << 15;
    pub const COWERING: u32 = 1 << 16;
    pub const TAUNTED: u32 = 1 << 17;
    pub const ENCORE: u32 = 1 << 18;
    pub const INFATUATED: u32 = 1 << 19;
    pub const CURSED: u32 = 1 << 20;
    pub const HEAL_BLOCK: u32 = 1 << 21;
    pub const EMBARGO: u32 = 1 << 22;
    pub const LEECH_SEED: u32 = 1 << 23;
    pub const WHIFFER: u32 = 1 << 24;
    pub const BLINDED: u32 = 1 << 25;
    pub const CROSS_EYED: u32 = 1 << 26;
    pub const DROPEYE: u32 = 1 << 27;
    pub const MUZZLED: u32 = 1 << 28;
    pub const TERRIFIED: u32 = 1 << 29;
    pub const PERISH_SONG: u32 = 1 << 30;
    pub const LOWERED_STAT: u32 = 1 << 31;

    fn rows(data: &[u8], party: &Party) -> [Option<Self>; 4] {
        std::array::from_fn(|index| {
            party.members[index]?;
            Self::decode(data.get(INFO + index * RECORD..)?)
        })
    }

    pub(super) fn decode(bytes: &[u8]) -> Option<Self> {
        let info = bytes.get(..RECORD)?;
        let state = &info[STATUS..];
        let flags = u64::from_le_bytes(info[0x218..0x220].try_into().ok()?);
        let mut result = Self::default();
        // Native icon IDs start at 1. Zero means no dedicated flag for this effect.
        let mut mark = |effect: u32, icon: u8| {
            result.active |= effect;
            if icon != 0 && flags & (1_u64 << (icon - 1)) != 0 {
                result.icons |= effect;
            }
        };

        // One selector per family. Several different families can coexist.
        match state[0x14] {
            0 | 2 => {} // Sleepless is not asleep.
            1 => mark(Self::SLEEP, 27),
            3 => mark(Self::NIGHTMARE, 27),
            4 => mark(Self::YAWNING, 0),
            5 => mark(Self::NAPPING, 27),
            _ => return None,
        }
        match state[0x16] {
            0 => {}
            1 => mark(Self::BURN, 2),
            2 => mark(Self::POISON, 3),
            3 => mark(Self::BADLY_POISONED, 4),
            4 => mark(Self::PARALYSIS, 0),
            _ => return None,
        }
        match state[0x1b] {
            0 | 3 | 5 => {} // Do not mistake the wrapping attacker for its target.
            1 => mark(Self::FROZEN, 33),
            2 => mark(Self::IMMOBILIZED, 0),
            4 => mark(Self::WRAPPED, 0),
            6 => mark(Self::PETRIFIED, 0),
            7 => mark(Self::CONSTRICTION, 0),
            _ => return None,
        }
        match state[0x27] {
            0 => {}
            1 => mark(Self::FLINCHED, 0),
            2 => mark(Self::CONFUSED, 5),
            3 => mark(Self::PAUSED, 0),
            4 => mark(Self::COWERING, 6),
            5 => mark(Self::TAUNTED, 7),
            6 => mark(Self::ENCORE, 8),
            7 => mark(Self::INFATUATED, 0),
            _ => return None,
        }
        match state[0x2f] {
            0 | 2..=4 => {} // Snatch and Gastro Acid share Embargo's flag.
            1 => mark(Self::CURSED, 15),
            5 => mark(Self::HEAL_BLOCK, 29),
            6 => mark(Self::EMBARGO, 16),
            _ => return None,
        }
        match state[0x37] {
            0 | 2 => {}
            1 => mark(Self::LEECH_SEED, 0),
            _ => return None,
        }
        match state[0x43] {
            0 | 1 | 3 | 4 => {}
            2 => mark(Self::WHIFFER, 18),
            _ => return None,
        }
        match state[0x48] {
            0 | 3 => {}
            1 => mark(Self::BLINDED, 21),
            2 => mark(Self::CROSS_EYED, 22),
            4 => mark(Self::DROPEYE, 0),
            _ => return None,
        }
        match state[0x4a] {
            0 => {}
            1 => mark(Self::MUZZLED, 24),
            _ => return None,
        }
        match state[0x5b] {
            0 => {}
            1 | 2 => mark(Self::TERRIFIED, 0),
            _ => return None,
        }
        // Perish Song stores a countdown instead of a separate selector.
        match state[0x5d] {
            0 => {}
            0xff => return None,
            _ => mark(Self::PERISH_SONG, 0),
        }
        if lowered(info)? {
            mark(Self::LOWERED_STAT, 28);
        }
        Some(result)
    }
}

// Stages and Q8 damage modifiers are independent. Never expose their values.
fn lowered(info: &[u8]) -> Option<bool> {
    let mut lowered = false;
    for i in 0..6 {
        let stage = half(info, 0x24 + 2 * i);
        if stage > 20 {
            return None;
        }
        lowered |= stage < 10;
    }
    for i in 0..4 {
        let multiplier = word(info, 0x34 + 4 * i) as i32;
        if multiplier <= 0 {
            return None;
        }
        lowered |= multiplier < 256;
    }
    Some(lowered)
}
