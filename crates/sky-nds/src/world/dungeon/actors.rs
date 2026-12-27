//! Correlate existing monster animations with native hardware objects.
//! This module does not load sprite pixels or emit new objects.
use super::{
    Actor, CELLS, Dungeon, ENTITIES, ENTITY_SIZE, Fragment, HIDDEN, RAM_BASE, cell, half, point,
    word,
};

const TABLE: usize = 0x12b28;
const COUNT: usize = 20;
const MONSTERS: usize = 0x7f4;
const MONSTER_SIZE: usize = 0x240;

struct Candidate<'a> {
    actor: Actor,
    control: &'a [u8],
}

impl Dungeon<'_> {
    fn candidate(&self, slot: usize) -> Option<Candidate<'_>> {
        if !self.linear_objects {
            return None;
        }
        let data = self.scene.data;
        let entity = ENTITIES + ENTITY_SIZE * slot;
        let pointer = self.scene.address + entity as u32;
        let info = MONSTERS + MONSTER_SIZE * slot;
        if word(data, entity) != 1
            || word(data, TABLE + 4 * slot) != pointer
            || word(data, entity + 0xb4) != self.scene.address + info as u32
            || !(0..COUNT)
                .map(|i| word(data, TABLE + 0x50 + 4 * i))
                .take_while(|&p| p != 0)
                .any(|p| p == pointer)
        {
            return None;
        }
        let location = cell(point(data, entity + 4))?;
        // The entity's visibility flag alone is insufficient for monsters.
        if word(data, CELLS + 20 * location + 12) != pointer
            || self.slots[location] & HIDDEN != 0 || !self.scene.in_sight(location)
            || data[entity + 0x20] != 1 || data[entity + 0x22] == 2
            || data[info + 6] > 1 || half(data, info + 0x10) as i16 <= 0
            || data[info + 0xa9 + 0x46] != 0 // Invisible or transformed.
            || data[info + 0x170] != 0 // Hidden during U-turn.
            || (data[info + 0x172] != 0 && data[info + 0x174] != 0)
        // Pitfall.
        {
            return None;
        }
        let control = &data[entity + 0x2c..entity + 0xa8];
        let actor = Actor {
            id: half(data, entity + 0x26),
            kind: half(data, info + 4),
            x: word(data, entity + 12) as i32 >> 8,
            y: word(data, entity + 16) as i32 >> 8,
            direction: data[entity + 0xb0],
            height: word(data, entity + 0x1c) as i32 >> 8,
        };
        if actor.id == 0
            || !(1..2048).contains(&actor.kind)
            || actor.direction >= 8
            || half(control, 0x78) != u16::from(actor.direction)
            || !self.known(actor.x, actor.y - 1)
            || point(control, 0x1c) != (actor.x - self.origin.0, actor.y - self.origin.1)
        {
            return None;
        }
        Some(Candidate { actor, control })
    }

    /// World coordinates of eligible animations only. Visibility still requires native OAM.
    pub(crate) fn actors(&self) -> impl Iterator<Item = Actor> + '_ {
        (0..COUNT).filter_map(|n| Some(self.candidate(n)?.actor))
    }

    pub(crate) fn fragments(&self) -> impl Iterator<Item = Fragment> + '_ {
        (0..COUNT).filter_map(|n| self.candidate(n)?.fragment(self.ram))
    }
}

// Bounded reads of the existing RAM frame table. No follow-up to image data.
fn heap(ram: &[u8], address: u32, length: usize) -> Option<&[u8]> {
    if !(0x0209_0000..0x022d_cb80).contains(&address) || address & 1 != 0 {
        return None;
    }
    let start = (address - RAM_BASE) as usize;
    ram.get(..0x2d_cb80)?.get(start..start.checked_add(length)?)
}

impl Candidate<'_> {
    fn fragment(&self, ram: &[u8]) -> Option<Fragment> {
        let c = self.control;
        let table = word(c, 0x54);
        let index = usize::from(half(c, 0x3a));
        if table & 3 != 0 || index >= 1024 || half(c, 0x70) >= 96 {
            return None;
        }
        let entries = heap(ram, table, 4 * (index + 1))?;
        let frame = heap(ram, word(entries, 4 * index), 10)?;
        let a = half(frame, 4);
        let b = half(frame, 6);
        let tile = half(c, 0x32);
        let palette = c[0x41];
        // Restrict to one part, allocation zero, no palette displacement.
        if b & 0x0800 == 0
            || half(frame, 8) & 0xf3ff != 0
            || half(c, 0x60) != 0
            || half(c, 2) != 0x0231
            || half(c, 0x10) != 0xf3ff
            || half(c, 0x12) != 0xffff
            || half(c, 0x14) != 0xf3ff
            || word(c, 0x16) != 0
            || !matches!(half(c, 0x1a), 0x0800 | 0x0c00)
            || tile >= 1024
            || palette >= 32
        {
            return None;
        }
        let (sx, sy) = point(c, 0x1c);
        let (dx, dy) = point(c, 0x20);
        let x = sx + dx + i32::from(b & 511) - 256;
        let y = sy + dy + i32::from(frame[4] as i8);
        let mut attributes = [
            (a & 0xcc00) | (y as u16 & 255),
            (b & 0xf000) | (x as u16 & 511),
            (u16::from(palette & 15) << 12) | tile,
        ];
        for (i, attr) in attributes.iter_mut().enumerate() {
            *attr = (*attr & half(c, 0x10 + 2 * i)) | half(c, 0x16 + 2 * i);
        }
        // In the qualified C2SP controls bit 4 selects 8-bit OBJ color.
        if palette & 16 != 0 {
            attributes[0] |= 0x2000;
        }
        let [a, b, _] = attributes;
        if a & 0x0300 != 0 || (a & 255) != y as u16 & 255 || (b & 511) != x as u16 & 511 {
            return None;
        }
        // Cull before the hardware coordinate wrap. Negative corners can be visible.
        let size = usize::from(b >> 14);
        let (width, height) = match a >> 14 {
            0 => (8 << size, 8 << size),
            1 => [(16, 8), (32, 8), (32, 16), (64, 32)][size],
            2 => [(8, 16), (8, 32), (16, 32), (32, 64)][size],
            _ => return None,
        };
        if x >= 256 || y >= 192 || x + width <= 0 || y + height <= 0 {
            return None;
        }
        // Keep generation and appearance, and invalidate continuity on frame-table
        // or graphics allocation changes. Never key by native OAM order or position.
        let identity = (1_u64 << 63)
            | (u64::from(self.actor.id) << 46)
            | (u64::from(self.actor.kind) << 35)
            | (u64::from((table - RAM_BASE) / 4) << 15)
            | (u64::from(tile) << 5)
            | u64::from(palette);
        Some(Fragment {
            identity,
            attributes,
            x,
            y,
        })
    }
}
