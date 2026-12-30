//! Correlate live monster animations with native objects. Only the separate
//! edge path may admit a clipped pose after checking its graphics allocation.
use super::{
    Actor, CELLS, Dungeon, ENTITIES, ENTITY_SIZE, Fragment, HIDDEN, RAM_BASE, cell, half, point,
    word,
};

#[path = "actors/edges.rs"]
mod edges;
pub(crate) use edges::motion;

const TABLE: usize = 0x12b28;
const COUNT: usize = 20;
const MONSTERS: usize = 0x7f4;
const MONSTER_SIZE: usize = 0x240;

struct Candidate<'a> {
    actor: Actor,
    control: &'a [u8],
    discovered: bool,
}

impl Dungeon<'_> {
    fn candidate(&self, slot: usize) -> Option<Candidate<'_>> {
        self.animation(slot).filter(|a| a.discovered)
    }

    fn animation(&self, slot: usize) -> Option<Candidate<'_>> {
        let logical = point(self.scene.data, super::CAMERA + 8);
        if self.scene.resetting && !self.scene.targeting() {
            return self.animation_at(slot, self.origin);
        }
        self.animation_at(slot, logical).or_else(|| {
            if self.origin != logical && self.scene.partner_dialogue() {
                self.animation_at(slot, self.origin)
            } else {
                None
            }
        })
    }

    // A verified party focus switch can still carry the displayed camera
    // in the control while the logical camera is one cell ahead.
    fn animation_at(&self, slot: usize, camera: (i32, i32)) -> Option<Candidate<'_>> {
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
            || !self.scene.in_sight(location)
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
        let held = self.scene.held_actor(entity);
        let offset = if held { 20 } else { 12 };
        let actor = Actor {
            id: half(data, entity + 0x26),
            kind: half(data, info + 4),
            x: word(data, entity + offset) as i32 >> 8,
            y: word(data, entity + offset + 4) as i32 >> 8,
            direction: data[entity + 0xb0 + usize::from(held)],
            height: word(data, entity + 0x1c) as i32 >> 8,
        };

        if actor.id == 0
            || !(1..2048).contains(&actor.kind)
            || actor.direction >= 8
            || half(control, 0x78) != u16::from(actor.direction)
            || point(control, 0x1c) != (actor.x - camera.0, actor.y - camera.1)
        {
            return None;
        }
        let discovered = self.slots[location] & HIDDEN == 0 && self.known(actor.x, actor.y - 1);
        Some(Candidate {
            actor,
            control,
            discovered,
        })
    }

    /// World coordinates of eligible animations only. Visibility still requires native OAM.
    pub(crate) fn actors(&self) -> impl Iterator<Item = Actor> + '_ {
        (0..COUNT).filter_map(|n| Some(self.candidate(n)?.actor))
    }

    // A warning names a spawn, never an entity slot. Reject a stale/recycled
    // record, ambiguous identity or a hidden actor even when OAM is unchanged.
    fn enemy_slot(&self, id: u16) -> Option<usize> {
        let data = self.scene.data;
        let mut matches = (0..COUNT).filter(|n| {
            let e = ENTITIES + n * ENTITY_SIZE;
            word(data, e) == 1 && half(data, e + 0x26) == id
        });
        let n = matches.next()?;
        let info = MONSTERS + MONSTER_SIZE * n;
        (id != 0 && matches.next().is_none() && data[info + 6] == 1 && data[info + 7] == 0)
            .then_some(n)
    }

    pub(crate) fn visible_enemy(&self, id: u16) -> bool {
        self.enemy_slot(id)
            .is_some_and(|n| self.candidate(n).is_some_and(|c| c.actor.height == 0))
    }

    // Paralysis can shake a body horizontally while the foot and shadow
    // remain still. The actual submitted OBJ must match the resident image.
    // Never use this exception for movement, sprite replacement or lighting.
    pub(crate) fn shaking_enemy(&self, id: u16, oam: &[u8]) -> Option<usize> {
        let n = self.enemy_slot(id)?;
        let info = MONSTERS + MONSTER_SIZE * n;
        if self.scene.data[info + 0xa9 + 0x16] != 4
            || self.pending_scroll()
            || self.scene.targeting()
            || self.origin != point(self.scene.data, super::CAMERA + 8)
        {
            return None;
        }
        let actor = [-2, 2].into_iter().find_map(|delta| {
            self.animation_at(n, (self.origin.0 + delta, self.origin.1))
                .filter(|a| a.discovered && a.actor.height == 0)
        })?;
        let c = actor.control;
        let image = half(c, 0x3c);
        let pose = actor.frame(self.ram, usize::from(image))?;
        let [a, b, tile] = pose.body.attributes;
        if !pose.intersects() || tile & 0xc00 != 0xc00 || a & 0x1f00 != 0 {
            return None;
        }
        let mut slots = oam
            .get(..1024)?
            .as_chunks::<8>()
            .0
            .iter()
            .enumerate()
            .filter(|(_, r)| half(*r, 0) & 0x300 != 0x200 && half(*r, 4) & 1023 == tile & 1023);
        let (i, row) = slots.next()?;
        let shown = half(row, 0);
        // The controller can already carry the new vertical bob when OAM
        // still displays the old allocation. Only admit the queued change.
        let bob = half(c, 0) & 0x800 != 0 && half(c, 0x3a) != image;
        (slots.next().is_none()
            && half(row, 4) == tile
            && half(row, 2) == b
            && shown & 0xff00 == a & 0xff00
            && (shown == a || (bob && (shown as u8).abs_diff(a as u8) <= 2)))
            .then_some(i)
    }

    // A hit can hide the disk or raise the body. The caller must still
    // match a unique, complete, on-panel OBJ and use only its owner pixels.
    // This evidence grants neither a replacement nor a projected shadow.
    pub(crate) fn native_team_body(&self, slot: usize) -> Option<(Fragment, bool)> {
        let (actor, leader) = self.team_candidate(slot)?;
        Some((actor.pose(self.ram)?.body, leader))
    }

    fn team_candidate(&self, slot: usize) -> Option<(Candidate<'_>, bool)> {
        if slot >= 4 || self.pending_scroll() || self.scene.targeting() {
            return None;
        }
        let actor = self.candidate(slot)?;
        let data = self.scene.data;
        let info = MONSTERS + MONSTER_SIZE * slot;
        if data[info + 6] != 0
            || data[info + 7] > 1
            || usize::from(half(data, info + 12)) != slot
            || half(data, info + 2) != actor.actor.kind
            || (0..COUNT).any(|j| {
                j != slot
                    && word(data, ENTITIES + j * ENTITY_SIZE) == 1
                    && half(data, ENTITIES + j * ENTITY_SIZE + 0x26) == actor.actor.id
            })
        {
            return None;
        }
        Some((actor, data[info + 7] == 1))
    }

    pub(crate) fn fragments(&self) -> impl Iterator<Item = Fragment> + '_ {
        (0..COUNT).filter_map(|n| {
            if self.pending_scroll() {
                return None; // The submitted pose must be recovered from live OAM.
            }
            let pose = self.candidate(n)?.pose(self.ram)?;
            pose.intersects().then_some(pose.body)
        })
    }
}

struct Pose<'a> {
    body: Fragment,
    frame: &'a [u8],
    width: i32,
    height: i32,
}

impl Pose<'_> {
    fn split(&self) -> bool {
        half(self.frame, 6) & 0x0800 == 0
    }

    // Test the signed position before the hardware coordinate wrap.
    fn intersects(&self) -> bool {
        self.body.x < 256
            && self.body.y < 192
            && self.body.x + self.width > 0
            && self.body.y + self.height > 0
    }
}

// Keep every RAM read inside the guest heap, including sparse picture runs.
fn heap(ram: &[u8], address: u32, length: usize) -> Option<&[u8]> {
    if !(0x0209_0000..0x022d_cb80).contains(&address) || address & 1 != 0 {
        return None;
    }
    let start = (address - RAM_BASE) as usize;
    ram.get(..0x2d_cb80)?.get(start..start.checked_add(length)?)
}

impl Candidate<'_> {
    fn pose<'a>(&self, ram: &'a [u8]) -> Option<Pose<'a>> {
        self.frame(ram, usize::from(half(self.control, 0x3a)))
    }

    fn frame<'a>(&self, ram: &'a [u8], index: usize) -> Option<Pose<'a>> {
        let p = self.first_part(ram, index)?;
        (!p.split()).then_some(p)
    }

    fn first_part<'a>(&self, ram: &'a [u8], index: usize) -> Option<Pose<'a>> {
        let c = self.control;
        let table = word(c, 0x54);
        if table & 3 != 0 || index >= 1024 || half(c, 0x70) >= 96 {
            return None;
        }
        let entries = heap(ram, table, 4 * (index + 1))?;
        let frame = heap(ram, word(entries, 4 * index), 10)?;
        let a = half(frame, 4);
        let b = half(frame, 6);
        let tile = half(c, 0x32);
        let palette = c[0x41];
        // The first part starts at allocation zero with no palette displacement.
        if half(frame, 8) & 0xf3ff != 0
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
        let size = usize::from(b >> 14);
        let (width, height) = match a >> 14 {
            0 => (8 << size, 8 << size),
            1 => [(16, 8), (32, 8), (32, 16), (64, 32)][size],
            2 => [(8, 16), (8, 32), (16, 32), (32, 64)][size],
            _ => return None,
        };
        // Keep generation and appearance, and invalidate continuity on frame-table
        // or graphics allocation changes. Never key by native OAM order or position.
        let identity = (1_u64 << 63)
            | (u64::from(self.actor.id) << 46)
            | (u64::from(self.actor.kind) << 35)
            | (u64::from((table - RAM_BASE) / 4) << 15)
            | (u64::from(tile) << 5)
            | u64::from(palette);
        Some(Pose {
            body: Fragment {
                identity,
                attributes,
                x,
                y,
            },
            frame,
            width,
            height,
        })
    }
}
