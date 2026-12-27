//! Decorative room from generic C2SP tiles. This reader deliberately has no
//! world-cell, camera, entity, item or discovery inputs (EXP-0063).
use super::{Dungeon, GEN, PATTERNS, half, word};

#[cfg(test)]
#[path = "decor/tests.rs"]
mod tests;

const COLUMNS: usize = 18;
const ROWS: usize = 16;
const CELLS: usize = COLUMNS * ROWS;
const CAPACITY: usize = 27;
const BLOCK: usize = 24 * 24;
const DMA: usize = 0x12162;
const CHARACTERS: usize = 0x18000;
const TILE_COUNT: usize = 9 * CAPACITY;

/// 288 zero-based indices followed by at most 27 row-major ARGB blocks.
/// Unused blocks are zero. The caller owns the fixed-size transfer buffer.
pub(crate) const DECOR_LEN: usize = CELLS + CAPACITY * BLOCK;

const fn wall(x: i32, y: i32) -> bool {
    x <= 0 || x >= COLUMNS as i32 - 1 || y <= 0 || y >= ROWS as i32 - 1
}

// Build the synthetic rectangle once, at compile time. The direction bits
// start south and run through southeast, east, northeast, north, etc.
const fn layout() -> [u16; CELLS] {
    let directions = [
        (0, 1),
        (1, 1),
        (1, 0),
        (1, -1),
        (0, -1),
        (-1, -1),
        (-1, 0),
        (-1, 1),
    ];
    let mut result = [0; CELLS];
    let mut n = 0;
    while n < CELLS {
        let x = (n % COLUMNS) as i32;
        let y = (n / COLUMNS) as i32;
        let solid = wall(x, y);
        let mut mask = if solid { 0 } else { 512 };
        let mut k = 0;
        while k < 8 {
            let (dx, dy) = directions[k];
            if wall(x + dx, y + dy) == solid {
                mask |= 1 << k;
            }
            k += 1;
        }
        // Match the supplied mockup's unsigned shift after 32-bit wrapping.
        let seed = (x as u32 * 0x78999 + y as u32 * 0x8abc9 + 0x3999)
            .wrapping_mul(x as u32 + 1)
            .wrapping_mul(y as u32 + 3);
        result[n] = mask * 3 + ((seed >> 5) % 3) as u16;
        n += 1;
    }
    result
}

const LAYOUT: [u16; CELLS] = layout();

struct Plan {
    key: u64,
    grid: [u8; CELLS],
    tiles: [u16; TILE_COUNT],
    count: usize,
}

impl Plan {
    fn new(data: &[u8], io: &[u8]) -> Option<Self> {
        // Only regular floors, neutral master brightness and the qualified
        // four-bit A3 plane with its character bank at 0x18000.
        io.get(..0x6e)?;
        if word(io, 0) & 0x0703_0887 != 0x0001_0800
            || half(io, 0x0e) & 0xc0fc != 0x4018
            || half(io, 0x6c) != 0
            || *data.get(GEN + 0x16)? != 0
        {
            return None;
        }
        let theme = half(data, GEN + 0x10);
        let table = data.get(DMA..DMA + 3 * 768)?;
        let mut slots = [u8::MAX; 256];
        let mut plan = Self {
            key: 0,
            grid: [0; CELLS],
            tiles: [0; TILE_COUNT],
            count: 0,
        };
        let mut signature = 0x6d2b79f5_u32;
        for (index, &selection) in plan.grid.iter_mut().zip(&LAYOUT) {
            let id = table[usize::from(selection)];
            let slot = &mut slots[usize::from(id)];
            if *slot == u8::MAX {
                if id == 0 || plan.count == CAPACITY {
                    return None;
                }
                *slot = plan.count as u8;
                let start = PATTERNS + 18 * usize::from(id);
                for k in 0..9 {
                    let tile = half(data, start + 2 * k);
                    // The observed wall and floor banks never select
                    // transparent character zero or the upper overlay bank.
                    if !(1..512).contains(&(tile & 1023)) || !matches!(tile >> 12, 0 | 3 | 6) {
                        return None;
                    }
                    plan.tiles[9 * plan.count + k] = tile;
                    signature = signature.rotate_left(7).wrapping_add(u32::from(tile));
                }
                plan.count += 1;
            }
            *index = *slot;
            signature = signature.rotate_left(3).wrapping_add(u32::from(id));
        }
        if plan.count < 9 {
            return None;
        }
        plan.key = (1 << 48) | (u64::from(theme) << 32) | u64::from(signature);
        Some(plan)
    }

    fn paint(
        &self,
        mut row: impl FnMut(usize) -> u32,
        mut color: impl FnMut(usize) -> u16,
        output: &mut [u32],
    ) -> bool {
        if output.len() != DECOR_LEN {
            return false;
        }
        let mut packed = [[0u32; 8]; TILE_COUNT];
        let mut colors = [[0u32; 16]; 3];
        let tiles = &self.tiles[..self.count * 9];
        // Read and verify before publishing anything. The temporary packed
        // rows cost under 8 KiB and are only needed on a profile change.
        for (&tile, lines) in tiles.iter().zip(&mut packed) {
            let palette = usize::from(tile >> 12);
            let bank = &mut colors[palette / 3];
            if bank[1] == 0 {
                for (i, c) in bank.iter_mut().enumerate().skip(1) {
                    let rgb = u32::from(color(palette * 16 + i));
                    let value = ((rgb & 31) << 19) | ((rgb & 992) << 6) | ((rgb & 0x7c00) >> 7);
                    *c = 0xff000000 | value | ((value >> 5) & 0x070707);
                }
                if bank[2..].iter().all(|n| *n == bank[1]) {
                    return false;
                }
            }
            let start = CHARACTERS + usize::from(tile & 1023) * 32;
            let flip = if tile & 2048 == 0 { 0 } else { 7 };
            for (y, line) in lines.iter_mut().enumerate() {
                let pixels = row(start + 4 * (y ^ flip));
                // No index zero is drawn by the opaque room profiles.
                let pairs = pixels | (pixels >> 1);
                if (pairs | (pairs >> 2)) & 0x1111_1111 != 0x1111_1111 {
                    return false;
                }
                *line = pixels;
            }
        }
        let (grid, blocks) = output.split_at_mut(CELLS);
        for (dst, &id) in grid.iter_mut().zip(&self.grid) {
            *dst = u32::from(id);
        }
        blocks[self.count * BLOCK..].fill(0);
        for (n, &tile) in tiles.iter().enumerate() {
            let bank = &colors[usize::from(tile >> 12) / 3];
            let flip = if tile & 1024 == 0 { 0 } else { 7 };
            let origin = (n / 9) * BLOCK + (n % 9 / 3) * 8 * 24 + (n % 3) * 8;
            for (y, &line) in packed[n].iter().enumerate() {
                for x in 0..8 {
                    blocks[origin + y * 24 + x] = bank[((line >> ((x ^ flip) * 4)) & 15) as usize];
                }
            }
        }
        true
    }
}

impl Dungeon<'_> {
    /// Structural profile key for the observed static palettes. Invalidate
    /// on scene loss. Only remember a new key after a successful decor call.
    pub(crate) fn decor_key(&self, io: &[u8]) -> Option<u64> {
        self.terrain.as_ref()?;
        Some(Plan::new(self.scene.data, io)?.key)
    }

    /// The callbacks read one aligned little-endian 4bpp BG-A row at a byte
    /// address, and one regular BG-A palette entry at a color index.
    pub(crate) fn decor(
        &self,
        io: &[u8],
        row: impl FnMut(usize) -> u32,
        color: impl FnMut(usize) -> u16,
        output: &mut [u32],
    ) -> bool {
        self.terrain.is_some()
            && Plan::new(self.scene.data, io).is_some_and(|p| p.paint(row, color, output))
    }
}
