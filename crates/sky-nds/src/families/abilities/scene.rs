//! Resolve only the guest's current actor and the already chosen target.
use super::*;
const SCENE: usize = 0x354138;
const ENTITY: usize = 0x12dcc;
const INFO: usize = 0x7f4;
const SIZE: usize = 0x240;
const TABLE: usize = 0x12b28;
const MOVES: usize = 0xaffb0;

pub fn mapped(mem: &Memory, address: u32, bytes: usize) -> Option<usize> {
    let end = address.checked_add(u32::try_from(bytes.checked_sub(1)?).ok()?)?;
    let start = mem.offset::<true>(address, false, false)?;
    (mem.offset::<true>(end, false, false)? == start + bytes - 1).then_some(start)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Id {
    pub slot: usize,
    pub serial: u16,
}

pub struct Actor<'a> {
    pub pointer: u32,
    pub id: Id,
    pub team: bool,
    pub x: u16,
    pub y: u16,
    pub info: &'a [u8],
}

impl Actor<'_> {
    pub fn adjacent(&self, other: &Self) -> bool {
        self.x.abs_diff(other.x).max(self.y.abs_diff(other.y)) == 1
    }
    pub fn in_line(&self, other: &Self, max: u16) -> bool {
        let dx = self.x.abs_diff(other.x);
        let dy = self.y.abs_diff(other.y);
        (1..=max).contains(&dx.max(dy)) && (dx == 0 || dy == 0 || dx == dy)
    }
    // Escorts are allies despite not occupying a party slot. A neutral
    // shopkeeper does not take a side until its own role changes.
    fn allied(&self) -> Option<bool> {
        match self.info[9] {
            0 => Some(self.team || self.info[8] != 0),
            2 => Some(true),
            3 => Some(false),
            _ => None,
        }
    }
    pub fn opposes(&self, other: &Self) -> bool {
        matches!((self.allied(), other.allied()), (Some(a), Some(b)) if a != b)
    }
    pub fn ordinary(&self) -> bool {
        !self.team && self.info[8] == 0 && self.info[9] == 0 && self.info[0x100] == 0
    }
    pub fn has(&self, ability: u8) -> bool {
        // Gastro Acid suppresses both live ability slots.
        self.info[0xd8] != 4 && self.info[0x60..0x62].contains(&ability)
    }
    pub fn illusion(&self) -> bool {
        self.team && matches!(half(self.info, 2), 550 | 551 | 1150 | 1151) && self.has(ILLUSION)
    }
    pub fn claws(&self) -> bool {
        matches!(half(self.info, 2), 549 | 1149) && self.has(CLAWS)
    }
}

pub struct Dungeon<'a> {
    pub mem: &'a Memory,
    pub address: u32,
    pub data: &'a [u8],
}

impl<'a> Dungeon<'a> {
    pub fn read(mem: &'a Memory) -> Option<Self> {
        let scene = Self::snapshot(mem)?;
        (scene.data[6..9] == [0; 3]).then_some(scene)
    }

    // The confirmed interruption sets the exit flags before the first
    // save page. Permit a final read here, never a combat action.
    pub fn snapshot(mem: &'a Memory) -> Option<Self> {
        let address = word(&mem.bytes, SCENE);
        let base = address.checked_sub(MAIN)? as usize;
        if word(&mem.bytes, SCENE + 4) != address
            || word(&mem.bytes, 0xafad4) != 14
            || !base.is_multiple_of(4)
            || word(&mem.bytes, 0x32f2a4) != 0xe92d_4ff8
            || word(&mem.bytes, 0x326578) != 0xe350_001f
            || !(0x90000..=0x2dcb80 - 0x1a264).contains(&base)
        {
            return None;
        }
        let data = &mem.bytes[base..base + 0x1a264];
        if !(1..=99).contains(&data[0x749]) || half(data, 0x780) >= 24 {
            return None;
        }
        Some(Self { mem, address, data })
    }
    pub fn key(&self) -> (u32, u16) {
        (self.address, half(self.data, 0x748))
    }
    pub fn boss(&self) -> bool {
        (1..=80).contains(&self.data[0x40da])
    }
    pub fn actor(&self, pointer: u32) -> Option<Actor<'a>> {
        let start = pointer.checked_sub(self.address + ENTITY as u32)? as usize;
        let slot = start / 184;
        if !start.is_multiple_of(184) || slot >= 20 {
            return None;
        }
        let entity = &self.data[ENTITY + start..][..184];
        let serial = half(entity, 0x26);
        let x = half(entity, 4);
        let y = half(entity, 6);
        let offset = INFO + slot * SIZE;
        let info = &self.data[offset..offset + SIZE];
        let team = info[6] == 0;
        if word(entity, 0) != 1
            || serial == 0
            || word(self.data, TABLE + slot * 4) != pointer
            || word(entity, 0xb4) != self.address + offset as u32
            || x >= 56
            || y >= 32
            || word(
                self.data,
                0x40e0 + (usize::from(y) * 56 + usize::from(x)) * 20 + 12,
            ) != pointer
            || info[6] > 1
            || info[7] > 1
            || !(1..=999).contains(&half(info, 16))
            || (team && (slot >= 4 || usize::from(half(info, 12)) != slot))
        {
            return None;
        }
        Some(Actor {
            pointer,
            id: Id { slot, serial },
            team,
            x,
            y,
            info,
        })
    }
    pub fn user(&self) -> Option<Actor<'a>> {
        self.actor(word(self.data, 0xc4))
    }
    pub fn at(&self, slot: usize) -> Option<Actor<'a>> {
        (slot < 20).then_some(())?;
        self.actor(word(self.data, TABLE + 4 * slot))
            .filter(|a| a.id.slot == slot)
    }
    pub(super) fn member_serial(&self, slot: usize) -> u16 {
        if slot >= 4 {
            return 0;
        }
        self.at(slot).filter(|a| a.team).map_or(0, |a| a.id.serial)
    }
    pub fn move_id(&self, pointer: u32) -> Option<u16> {
        let at = mapped(self.mem, pointer, 8)?;
        let id = half(&self.mem.bytes, at + 4);
        (1..559).contains(&id).then_some(id)
    }
    pub fn attack(&self, pointer: u32) -> Option<(u16, u8)> {
        let id = self.move_id(pointer)?;
        let start = word(&self.mem.bytes, MOVES);
        if !start.is_multiple_of(4) || !(0x0209_0000..=0x022d_cb80 - 559 * 26).contains(&start) {
            return None;
        }
        let at = (start - MAIN) as usize + usize::from(id) * 26;
        let row = &self.mem.bytes[at..at + 26];
        // Byte four is the move's target and range. Byte six is for AI planning.
        (half(row, 22) == id && matches!(row[4] & 15, 0 | 2 | 4 | 5)).then_some((id, row[4] >> 4))
    }
}
