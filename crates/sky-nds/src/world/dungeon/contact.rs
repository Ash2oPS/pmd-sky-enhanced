//! Optional C2SP wall contacts. Geometry and eligibility only. See EXP-0062.
//! Never change the guest frame or infer an edge from a hidden cell.

use super::{CELLS, Dungeon, HEIGHT, ORDINARY, WIDTH, descriptor, half, word};

#[cfg(test)]
#[path = "contact/tests.rs"]
mod tests;

const NEUTRAL: usize = 0x12162 + 3 * (512 + 255);
const SIDE: i32 = 24;
type Colors = [u64; 512];
type Mask = [u32; 24];

#[derive(Clone, Copy)]
enum Side {
    South,
    East,
    North,
    West,
}

impl Side {
    const ALL: [Self; 4] = [Self::South, Self::East, Self::North, Self::West];

    fn step(self) -> (i32, i32) {
        match self {
            Self::South => (0, 1),
            Self::East => (1, 0),
            Self::North => (0, -1),
            Self::West => (-1, 0),
        }
    }

    // The local normal points from the wall into the adjacent floor cell.
    fn local(self, u: i32, v: i32) -> (i32, i32) {
        match self {
            Self::South => (u, v),
            Self::East => (v, u),
            Self::North => (u, 23 - v),
            Self::West => (23 - v, u),
        }
    }

    // Bit u denotes the u-th sample along the edge.
    fn scan(self, cell: &Mask, v: usize) -> u32 {
        match self {
            Self::South => cell[v],
            Self::North => cell[23 - v],
            Self::East | Self::West => {
                let x = if matches!(self, Self::East) {
                    v
                } else {
                    23 - v
                };
                let mut out = 0;
                for (u, row) in cell.iter().enumerate() {
                    out |= ((row >> x) & 1) << u;
                }
                out
            }
        }
    }

    fn trace(self, wall: &Mask, ground: &Mask, mut visit: impl FnMut(i32, i32, u8)) {
        // Compare three 16x8 bands. Similar material on both sides is ambiguous.
        let count = |mask, start| {
            (start..start + 8)
                .map(|v| (self.scan(mask, v) & 0x000f_fff0).count_ones())
                .sum::<u32>()
        };
        if count(wall, 8) > 32 || count(ground, 0) <= 64 || count(ground, 8) < 96 {
            return;
        }

        // A run must reach the seam but stop within the last eight wall pixels.
        // Each bit can start at most one contact along this normal.
        let mut starts = [0; 7];
        let last = self.scan(wall, 23);
        let mut run = last;
        for (i, start) in starts.iter_mut().enumerate() {
            let previous = self.scan(wall, 22 - i);
            *start = run & !previous;
            run &= previous;
        }
        if (last ^ run).count_ones() < 12 {
            return;
        }
        for (i, mut live) in starts.into_iter().enumerate() {
            for depth in 0..7 {
                if live == 0 {
                    break;
                }
                let v = 23 - i + depth;
                if v >= 24 {
                    live &= self.scan(ground, v - 24);
                }
                let mut hits = live;
                while hits != 0 {
                    let u = hits.trailing_zeros();
                    hits &= hits - 1;
                    let (x, y) = self.local(u as i32, v as i32);
                    visit(x, y, depth as u8);
                }
            }
        }
    }
}

struct Tiles<'a, R> {
    data: &'a [u8],
    base: usize,
    row: R,
    banks: [u16; 16],
}

impl<R: FnMut(usize) -> u32> Tiles<'_, R> {
    // All eight neighbors are floor in this DMA entry. The three variants
    // are material samples only, independent of undiscovered map topology.
    fn reference(&mut self, colors: &mut Colors, mut palette: impl FnMut(usize) -> u16) -> bool {
        let rgb: [usize; 256] = std::array::from_fn(|i| usize::from(palette(i) & 0x7fff));
        let mut distinct = 0;
        for &id in &self.data[NEUTRAL..NEUTRAL + 3] {
            if id == 0 || usize::from(id) >= ORDINARY {
                return false;
            }
            for n in 0..9 {
                let tile = usize::from(descriptor(self.data, u16::from(id), n, n / 3));
                let at = self.base + 32 * (tile & 1023);
                let bank = (tile >> 12) * 16;
                for y in 0..8 {
                    let mut row = (self.row)(at + 4 * y);
                    for _ in 0..8 {
                        let index = row as usize & 15;
                        if index == 0 {
                            return false;
                        }
                        let color = rgb[bank + index];
                        let mask = 1 << (color & 63);
                        let bits = &mut colors[color >> 6];
                        distinct += usize::from(*bits & mask == 0);
                        *bits |= mask;
                        row >>= 4;
                    }
                }
            }
        }
        if distinct < 2 {
            return false;
        }
        for (i, color) in rgb.into_iter().enumerate() {
            if i & 15 != 0 && colors[color >> 6] & (1 << (color & 63)) != 0 {
                self.banks[i >> 4] |= 1 << (i & 15);
            }
        }
        true
    }

    // Reduce a 3x3 text pattern to one bit per pixel. Any transparent
    // character makes this pair ineligible, even if its palette matches.
    fn mask(&mut self, id: u16) -> Option<Mask> {
        let mut out = [0; 24];
        for n in 0..9 {
            let tile = usize::from(descriptor(self.data, id, n, n / 3));
            let bank = self.banks[tile >> 12];
            let at = self.base + 32 * (tile & 1023);
            let flip = if tile & 2048 == 0 { 0 } else { 7 };
            for y in 0..8 {
                let mut row = (self.row)(at + 4 * y);
                let mut bits = 0_u8;
                for x in 0..8 {
                    if row & 15 == 0 {
                        return None;
                    }
                    bits |= (((bank >> (row & 15)) & 1) as u8) << x;
                    row >>= 4;
                }
                if tile & 1024 != 0 {
                    bits = bits.reverse_bits();
                }
                out[n / 3 * 8 + (y ^ flip)] |= u32::from(bits) << (n % 3 * 8);
            }
        }
        Some(out)
    }
}

impl Dungeon<'_> {
    /// Match an opaque, unmodified native ARGB pixel against the current floor.
    /// Always check layer ownership and lighting separately.
    #[inline]
    pub(crate) fn on_floor(colors: &Colors, argb: u32) -> bool {
        let expected = 0xff00_0000 | ((argb >> 5) & 0x0007_0707);
        if argb & 0xff07_0707 != expected {
            return false;
        }
        let rgb = (((argb >> 19) & 31) | ((argb >> 6) & 0x3e0) | ((argb << 7) & 0x7c00)) as usize;
        colors[rgb >> 6] & (1 << (rgb & 63)) != 0
    }

    fn ordinary(&self, x: i32, y: i32, kind: u16) -> Option<u16> {
        let n = y as usize * WIDTH + x as usize;
        let at = CELLS + 20 * n;
        let data = self.scene.data;
        let slot = self.slots[n];
        // Reject hidden/terrain-only flags, specials and nonstandard terrain.
        (slot != 0
            && usize::from(slot) < ORDINARY
            && half(data, at + 2) == 3
            && half(data, at) & !0x0c == kind
            && half(data, at + 4) == slot)
            .then_some(slot)
    }

    /// The clip is half-open and relative to the native engine A origin.
    /// The row callback reads a 32-bit little-endian word at an aligned A BG
    /// byte offset. Palette indices are 0..255. Both belong to this frame.
    /// Emit 0..6 from strongest to weakest. At corners keep the minimum depth.
    pub(crate) fn contacts(
        &self,
        io: &[u8],
        clip: [i32; 4],
        row: impl FnMut(usize) -> u32,
        palette: impl FnMut(usize) -> u16,
        colors: &mut Colors,
        mut emit: impl FnMut(i32, i32, u8),
    ) {
        colors.fill(0);
        let [left, top, right, bottom] = clip;
        if self.terrain.is_none() || io.len() < 0x6e || left >= right || top >= bottom {
            return;
        }
        let master = half(io, 0x6c);
        let control = usize::from(half(io, 0xe));
        let display = word(io, 0) as usize;
        let base = ((display >> 24) & 7) * 65536 + ((control >> 2) & 15) * 16384;
        if (matches!(master >> 14, 1 | 2) && master & 31 != 0)
            || display & 0x0003_0887 != 0x0001_0800
            || control & 0xc0c0 != 0x4000
            || base + 32768 > 0x80000
        {
            return;
        }
        let data = self.scene.data;
        let mut tiles = Tiles {
            data,
            base,
            row,
            banks: [0; 16],
        };
        if !tiles.reference(colors, palette) {
            colors.fill(0);
            return;
        }
        // A qualified targeting grid is a distinct layer. Keep the same
        // geometry and let the final owner and material checks mask its ink.
        let (cx, cy) = self.camera();
        let range = |a: i32, b: i32, origin: i32, limit: usize| {
            let start = a.saturating_add(origin).div_euclid(SIDE).max(1);
            let end = b
                .saturating_add(origin)
                .saturating_add(23)
                .div_euclid(SIDE)
                .min(limit as i32 - 1);
            start..end
        };
        let xs = range(left, right, cx, WIDTH);
        let ys = range(top, bottom, cy, HEIGHT);
        for y in ys.clone() {
            for x in xs.clone() {
                let Some(wall) = self.ordinary(x, y, 0) else {
                    continue;
                };
                let mut shape = None;
                for side in Side::ALL {
                    let (dx, dy) = side.step();
                    if !xs.contains(&(x + dx)) || !ys.contains(&(y + dy)) {
                        continue;
                    }
                    let Some(floor) = self.ordinary(x + dx, y + dy, 1) else {
                        continue;
                    };
                    let Some(wall_mask) = shape.get_or_insert_with(|| tiles.mask(wall)) else {
                        break;
                    };
                    let Some(floor_mask) = tiles.mask(floor) else {
                        continue;
                    };
                    side.trace(wall_mask, &floor_mask, |u, v, depth| {
                        let wx = x * SIDE + u;
                        let wy = y * SIDE + v;
                        let sx = wx - cx;
                        let sy = wy - cy;
                        if (left..right).contains(&sx)
                            && (top..bottom).contains(&sy)
                            && self.extension(wx, wy).is_some_and(|(_, dark)| !dark)
                        {
                            emit(sx, sy, depth);
                        }
                    });
                }
            }
        }
    }
}
