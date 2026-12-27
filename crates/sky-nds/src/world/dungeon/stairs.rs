//! Only the staircase already drawn by the public dungeon plane can rise
//! above it. A floor flag or the direction of a dungeon is not sufficient.
use super::{CELLS, Dungeon, GEN, ORDINARY, cell, descriptor, half, point};
use sky_relief::batch::{Direction, Stairs};

impl Dungeon<'_> {
    pub(crate) fn stairs(&self) -> Option<Stairs> {
        let data = self.scene.data;
        let pos = point(data, GEN + 0x8c20);
        let index = cell(pos)?;
        let slot = self.slots[index];
        if half(data, CELLS + 20 * index + 2) != 3 {
            return None;
        }
        // Do not strip the HIDDEN or TERRAIN_ONLY bits. The two qualified
        // accessory slots are decimal 27 and 28, shared across tilesets.
        let direction = match usize::from(slot).checked_sub(ORDINARY)? {
            27 => Direction::Down,
            28 => Direction::Up,
            _ => return None,
        };
        let (x, y) = (pos.0 * 24, pos.1 * 24);
        // Verify all four extremes of the light mask and each of the
        // nine actual characters. A distant stair may still be in VRAM.
        for dy in [0, 8, 23] {
            for dx in [0, 8, 23] {
                let (u, v) = (x + dx, y + dy);
                let graphic = descriptor(data, slot, u as usize / 8, v as usize / 8);
                if self.extension(u, v)? != (graphic, false) {
                    return None;
                }
            }
        }
        Some(Stairs {
            origin: (x, y),
            direction,
        })
    }
}
