//! C2SP clips stationary floor commands before the widened viewport ends.
//! A native submission binds a descriptor to one item on the current floor.
//! Neither its pixels nor the previous panel are kept (EXP-0072, EXP-0084).
use super::{Attr, DisplayList, Fragment, Memory, OBJ, OBJ_EXT, SIZES};
use crate::{
    video::{half, memory::BG},
    world::dungeon::Dungeon,
};
use sha2::{Digest, Sha256};

#[cfg(test)]
mod tests;

#[derive(Clone, Copy)]
struct Witness {
    id: u64,
    signature: [u8; 32],
    placed: Option<(u64, i32, i32)>,
}

#[derive(Default)]
pub(crate) struct ItemWitnesses {
    key: Option<(u64, u32)>,
    step: u64,
    slots: [Option<Witness>; 4],
}

fn signature(memory: &Memory, descriptor: u16, record: [u8; 6]) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(record);
    let graphics = usize::from(descriptor & 1023) * 128;
    let palette = usize::from(descriptor >> 12) * 512;
    for (space, base, bytes) in [(OBJ[0], graphics, 256), (OBJ_EXT[0], palette, 512)] {
        let mut block = [0; 64];
        for offset in (base..base + bytes).step_by(64) {
            for (j, chunk) in block.as_chunks_mut::<8>().0.iter_mut().enumerate() {
                *chunk = memory.tile_row(space, offset + 8 * j, true).to_le_bytes();
            }
            hash.update(block);
        }
    }
    hash.finalize().into()
}

impl ItemWitnesses {
    pub(super) fn begin(&mut self, map: &Dungeon<'_>, step: u64) {
        self.advance(
            map.item_source().map(|(base, _)| (map.identity(), base)),
            step,
        );
        // A pickup can happen even while the display list is incomplete or
        // faded. A reused slot must acquire its own new visible command.
        for entry in &mut self.slots {
            if entry.is_some_and(|seen| map.witnessed_item(seen.id).is_none()) {
                *entry = None;
            }
        }
    }

    fn advance(&mut self, key: Option<(u64, u32)>, step: u64) {
        if self.key != key || step <= self.step {
            self.slots.fill(None);
        }
        self.key = key;
        self.step = step;
    }

    pub(super) fn empty(&self) -> bool {
        self.slots.iter().all(Option::is_none)
    }

    pub(super) fn observe(
        &mut self,
        map: &Dungeon<'_>,
        memory: &Memory,
        item: Fragment,
        active: &[Attr],
    ) {
        if self.key.is_none()
            || map.sprinting()
            || map.item_source().is_none_or(|(_, grid)| grid)
            || !(0..=240).contains(&item.x)
            || !(0..=176).contains(&item.y)
        {
            return;
        }
        let c = item.attributes[2];
        let index = match c {
            0xbd12 => 0,
            0x1d28 => 1,
            0x3d1c => 2,
            0x6d32 => 3,
            _ => return,
        };
        if active.iter().filter(|a| a[2] & 1023 == c & 1023).count() != 1 {
            self.slots[index] = None;
            return;
        }
        let Some((check, record)) = map.witnessed_item(item.identity) else {
            return;
        };
        if check != item {
            return;
        }
        self.slots[index] = Some(Witness {
            id: item.identity,
            signature: signature(memory, c, record),
            placed: None,
        });
    }
}

// A targeting grid can cover the floor between the sprite and BG3. Its
// foreground may never be hidden. Only accept verified transparent tiles.
fn blank_grid(memory: &Memory, io: &[u8], item: Fragment) -> bool {
    let display = super::word(io, 0) as usize;
    let ctrl = usize::from(half(io, 12));
    let map = ((display >> 27) & 7) * 65536 + ((ctrl >> 8) & 31) * 2048;
    let chars = ((display >> 24) & 7) * 65536 + ((ctrl >> 2) & 15) * 16384;
    let sx = (item.x + i32::from(half(io, 0x18))).rem_euclid(512) as usize;
    let sy = (item.y + i32::from(half(io, 0x1a))).rem_euclid(256) as usize;
    if map + 4096 > 0x80000 || chars + 32 > 0x80000 {
        return false;
    }
    for y in sy / 8..=(sy + 15) / 8 {
        for x in sx / 8..=(sx + 15) / 8 {
            let at = map + ((x & 32) << 6) + (y & 31) * 64 + (x & 31) * 2;
            if memory.half(BG[0], at) != 0 {
                return false;
            }
        }
    }
    (0..4).all(|n| memory.tile_row(BG[0], chars + 8 * n, true) == 0)
}

// Reject shared texture spans and any possible visual overlap. A synthetic
// suffix slot has no evidence of order relative to a native sprite.
fn clear_of_commands(active: &[Attr], item: Fragment) -> bool {
    let start = i32::from(item.attributes[2] & 1023) * 128;
    active.iter().all(|&[a, b, c]| {
        let Some(dim) = SIZES.get(usize::from(a >> 14)) else {
            return false;
        };
        let (w, h) = dim[usize::from(b >> 14)];
        let base = i32::from(c & 1023) * 128;
        if a & 0xc00 == 0xc00
            || (base < start + 256 && start < base + w * h / if a & 8192 == 0 { 2 } else { 1 })
        {
            return false;
        }
        let scale = if a & 0x300 == 0x300 { 2 } else { 1 };
        let dx = (i32::from(b) - item.x + 256).rem_euclid(512) - 256;
        let dy = (i32::from(a) - item.y + 128).rem_euclid(256) - 128;
        dx >= 16 || dx + w * scale <= 0 || dy >= 16 || dy + h * scale <= 0
    })
}

// The native list can extend at least to x=286 and y=-32. Reserve a full
// 32-pixel guard on every side. A gap inside it never proves clipping.
fn clipped(x: i32, y: i32) -> bool {
    !(-32..288).contains(&x) || !(-32..224).contains(&y)
}

impl DisplayList {
    pub(super) fn extend_items(
        &mut self,
        map: &Dungeon<'_>,
        memory: &Memory,
        io: &[u8],
        active: &[Attr],
    ) {
        let Some((_, grid)) = map.item_source() else {
            return;
        };
        let mut cursor = (0, self.height);
        for index in 0..self.floor.slots.len() {
            let Some(seen) = self.floor.slots[index] else {
                continue;
            };
            let Some((item, record)) = map.witnessed_item(seen.id) else {
                self.floor.slots[index] = None;
                continue;
            };
            let (x, y) = (item.x, item.y);
            if !clipped(x, y) {
                if !map.pending_scroll() && !active.contains(&item.attributes) {
                    self.floor.slots[index] = None;
                }
                continue;
            }
            if map.pending_scroll()
                && (!self.matched
                    || !seen.placed.is_some_and(|(step, px, py)| {
                        step.checked_add(1) == Some(self.step) && (px, py) == (x, y)
                    }))
            {
                continue;
            }
            let (left, top) = self.view.native_offset();
            if x + 16 + left as i32 <= 0
                || x + left as i32 >= self.view.source_width() as i32
                || y + 16 + top as i32 <= 0
                || y + top as i32 >= self.view.source_height() as i32
            {
                continue;
            }
            if !clear_of_commands(active, item)
                || (grid && !blank_grid(memory, io, item))
                || self.current.iter().filter_map(|piece| piece.pose).any(|p| {
                    p.id == seen.id
                        || (x < p.x + p.w && p.x < x + 16 && y < p.y + p.h && p.y < y + 16)
                })
            {
                continue;
            }
            let Some(slot) = self
                .current
                .iter()
                .enumerate()
                .skip(active.len())
                .rfind(|(_, p)| p.pose.is_none())
                .map(|(i, _)| i)
            else {
                return;
            };
            let c = item.attributes[2];
            if signature(memory, c, record) != seen.signature {
                self.floor.slots[index] = None;
                continue;
            }
            let old = (cursor, self.height);
            if let Some(piece) = self.side_piece(map, memory, super::word(io, 0), item, &mut cursor)
                && piece.visible
            {
                self.current[slot] = piece;
                self.floor.slots[index] = Some(Witness {
                    placed: Some((self.step, x, y)),
                    ..seen
                });
            } else {
                (cursor, self.height) = old;
            }
        }
    }
}
