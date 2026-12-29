//! Proximity to the walkable boundary and to exposed water, lava or chasms.
//! Two six-bit values replace the old halo channels on qualified relief frames.
//! All distances use centres of native texels, not positions on the display.
use sky_relief::batch::{HEIGHT, STRIDE, WIDTH};
use std::ops::Range;
mod scroll;
use scroll::Side;
#[cfg(test)]
mod tests;

const OFFSET: usize = HEIGHT * STRIDE;
const HIDDEN: u32 = 0x800000;
const TYPE: u32 = HIDDEN | 0x700;
const FLOOR_KIND: u32 = 1 << 8;
const EDGE_MASK: u32 = 63 << 11;
const WET_MASK: u32 = 63 << 17;
const MASK: u32 = EDGE_MASK | WET_MASK;

const BORDER: usize = 37;
const EDGE_RADIUS: usize = 28;
const MAX_SCROLL: usize = 4;
const GROUND: u8 = 1;
const OTHER: u8 = 2;
const BASIN: u8 = 4;
const MAX: u8 = BORDER as u8 + 1;
const FAR: i16 = MAX as i16 * MAX as i16;
const OUTPUT: usize = FAR as usize + 1;
const _: () = assert!(WIDTH >= HEIGHT && HEIGHT > 2 * BORDER + MAX_SCROLL);
type Line = [u8; WIDTH];

// Quantize 1 - smoothstep(0, 28, distance - 0.5). Q20 square roots
// round every representable squared distance to the same code as f64.
const EDGE: [u8; OUTPUT] = {
    let mut table = [0; OUTPUT];
    let mut k = 1;
    while k <= EDGE_RADIUS * EDGE_RADIUS + EDGE_RADIUS {
        let d = ((k as u64) << 40).isqrt() as f64 / 1048576.;
        let t = (d - 0.5) / EDGE_RADIUS as f64;
        table[k] = (63. * (1. - t * t * (3. - 2. * t)) + 0.5) as u8;
        k += 1;
    }
    table[0] = 63;
    table
};
// Round distance / 0.6 to nearest. 38 pixels and beyond all give 63.
const WET: [u8; OUTPUT] = {
    let mut table = [63; OUTPUT];
    let mut k = 0;
    while k < OUTPUT {
        table[k] = ((k as u32 * 100) / 9).isqrt().div_ceil(2) as u8;
        k += 1;
    }
    table
};

fn encode<const KIND: u8>(d: usize) -> u32 {
    if KIND == BASIN {
        (WET[d] as u32) << 17
    } else {
        (EDGE[d] as u32) << 11
    }
}
fn target<const KIND: u8>(w: u32) -> bool {
    let t = w & TYPE;
    match KIND {
        GROUND => t == FLOOR_KIND,
        OTHER => t != FLOOR_KIND && t & HIDDEN == 0,
        _ => matches!(t >> 8, 2 | 3 | 4 | 6),
    }
}

// Minimize dy² + dx² along the other axis in bounded, contiguous scans.
// Both margins hold infinity. Intermediate sums fit a signed 16-bit lane.
fn envelope<const R: usize, const W: usize>(dist: &[u8; W]) -> [i16; W] {
    let mut pad = [FAR; WIDTH + 2 * BORDER];
    for i in 0..W {
        pad[R + i] = i16::from(dist[i]).pow(2);
    }
    let mut best = [0; W];
    best.copy_from_slice(&pad[R..R + W]);
    for dx in 1..=R {
        let d2 = (dx * dx) as i16;
        for x in 0..W {
            best[x] = best[x].min(pad[R + x - dx].min(pad[R + x + dx]) + d2);
        }
    }
    best
}

pub(in super::super) struct Reach {
    cache: Box<[u32]>,
    scratch: Box<[Line]>,
}
impl Default for Reach {
    fn default() -> Self {
        Self {
            cache: vec![HIDDEN; HEIGHT * WIDTH].into_boxed_slice(),
            scratch: vec![[0; WIDTH]; HEIGHT].into_boxed_slice(),
        }
    }
}
impl Reach {
    // Palette cycles, HUD changes and actor motion do not alter the key.
    pub(in super::super) fn write(&mut self, atlas: &mut [u32], delta: (i32, i32)) {
        let meta = &mut atlas[OFFSET..OFFSET * 2];
        if self.reuse(meta, delta) {
            if delta == (0, 0) {
                return;
            }
        } else {
            self.cold(meta.as_chunks_mut::<STRIDE>().0);
        }
        for (c, m) in self
            .cache
            .as_chunks_mut::<WIDTH>()
            .0
            .iter_mut()
            .zip(meta.as_chunks::<STRIDE>().0)
        {
            c.copy_from_slice(&m[..WIDTH]);
        }
    }
    fn reuse(&mut self, meta: &mut [u32], (dx, dy): (i32, i32)) -> bool {
        // A walk, diagonal or short dash only changes a few outer lines.
        // For larger jumps, bound the work with one full transform.
        if dx.unsigned_abs().saturating_add(dy.unsigned_abs()) > MAX_SCROLL as u32 {
            return false;
        }
        let h = HEIGHT - dy.unsigned_abs() as usize;
        let n = WIDTH - dx.unsigned_abs() as usize;
        let i0 = (-dy).max(0) as usize * STRIDE + (-dx).max(0) as usize;
        let j0 = dy.max(0) as usize * WIDTH + dx.max(0) as usize;
        // Always compare the complete overlap. The camera delta is a hint,
        // never a guarantee that the terrain or veil is unchanged.
        let mut first = HEIGHT;
        let mut last = 0;
        for y in 0..h {
            let c = &self.cache[j0 + y * WIDTH..][..n];
            let t = &mut meta[i0 + y * STRIDE..][..n];
            let mut changed = 0;
            for x in 0..n {
                changed |= (c[x] ^ t[x]) & TYPE;
                if dx == 0 && dy == 0 {
                    t[x] = (t[x] & !MASK) | (c[x] & MASK);
                }
            }
            if changed != 0 {
                let row = i0 / STRIDE + y;
                first = first.min(row);
                last = row + 1;
                // The stationary fast path never rewrites the cache.
                if (dx, dy) == (0, 0) || last - first > HEIGHT / 8 {
                    return false;
                }
            }
        }
        if dx != 0 || dy != 0 {
            Side::adjust::<false>(&mut self.cache, (-dx, -dy), &mut self.scratch);
            for y in 0..h {
                let c = &self.cache[j0 + y * WIDTH..][..n];
                let t = &mut meta[i0 + y * STRIDE..][..n];
                for x in 0..n {
                    t[x] = (t[x] & !MASK) | (c[x] & MASK);
                }
            }
            Side::adjust::<true>(meta, (dx, dy), &mut self.scratch);
            if first < last {
                self.repair(meta.as_chunks_mut::<STRIDE>().0, first, last);
            }
        }
        true
    }
    // A clipped brush can change a few overlapping texels as the camera
    // moves. Repair the whole affected band, including any border update
    // it could have influenced. A second radius supplies all target sites
    // without modifying the still-valid rows beyond the repair.
    fn repair(&mut self, meta: &mut [[u32; STRIDE]], first: usize, last: usize) {
        let reach = BORDER + MAX_SCROLL;
        let lo = first.saturating_sub(reach);
        let hi = (last + reach).min(HEIGHT);
        for row in &mut meta[lo..hi] {
            for w in &mut row[..WIDTH] {
                *w &= !MASK;
            }
        }
        let start = lo.saturating_sub(BORDER);
        let end = (hi + BORDER).min(HEIGHT);
        self.bands::<WIDTH>(&mut meta[start..end], 0, lo - start..hi - start);
    }

    // Expanding visibility invalidates right away. Ignore masked margins
    // when rebuilding: they are neither light sources nor destinations.
    fn cold(&mut self, meta: &mut [[u32; STRIDE]]) {
        let (mut x0, mut x1, mut y0, mut y1) = (WIDTH, 0, HEIGHT, 0);
        for (y, line) in meta.iter_mut().enumerate() {
            let row = &mut line[..WIDTH];
            for w in &mut *row {
                *w &= !MASK;
            }
            if let Some(first) = row.iter().position(|w| w & HIDDEN == 0) {
                y0 = y0.min(y);
                y1 = y + 1;
                x0 = x0.min(first);
                x1 = x1.max(WIDTH - row.iter().rev().take_while(|w| *w & HIDDEN != 0).count());
            }
        }
        if x0 >= x1 {
            return;
        }
        let field = &mut meta[y0..y1];
        let rows = 0..field.len();
        // Keep contiguous inner loops even in a narrow corridor.
        match x1 - x0 {
            0..=112 => self.bands::<112>(field, x0, rows),
            113..=224 => self.bands::<224>(field, x0, rows),
            _ => self.bands::<WIDTH>(field, 0, rows),
        }
    }
    fn bands<const W: usize>(&mut self, meta: &mut [[u32; STRIDE]], x0: usize, rows: Range<usize>) {
        let x0 = x0.min(WIDTH - W);
        self.pass::<GROUND, EDGE_RADIUS, W>(meta, x0, &rows);
        self.pass::<OTHER, EDGE_RADIUS, W>(meta, x0, &rows);
        self.pass::<BASIN, BORDER, W>(meta, x0, &rows);
    }
    // Exact squared Euclidean distance separates into a vertical scan
    // and a bounded horizontal minimum, as in sky_relief::batch::shore.
    fn pass<const ROLE: u8, const R: usize, const W: usize>(
        &mut self,
        meta: &mut [[u32; STRIDE]],
        x0: usize,
        rows: &Range<usize>,
    ) {
        let max = R as u8 + 1;
        let mut up = [max; W];
        for (prev, line) in self.scratch.iter_mut().zip(meta.iter()) {
            let row = &line[x0..x0 + W];
            for x in 0..W {
                up[x] = if target::<ROLE>(row[x]) {
                    0
                } else {
                    (up[x] + 1).min(max)
                };
            }
            prev[..W].copy_from_slice(&up);
        }

        let mut down = [max; W];
        for y in (0..meta.len()).rev() {
            let mut maxv = 0;
            let mut minv = max;
            let row = &self.scratch[y];
            for x in 0..W {
                let d = row[x].min(down[x] + 1);
                down[x] = d;
                maxv = maxv.max(d);
                minv = minv.min(d);
            }
            if maxv == 0 || !rows.contains(&y) {
                continue;
            }
            let out = &mut meta[y][x0..x0 + W];
            if minv == max {
                if ROLE == BASIN {
                    for v in out {
                        *v |= if *v & HIDDEN == 0 { WET_MASK } else { 0 };
                    }
                }
                continue;
            }
            let best = envelope::<R, W>(&down);
            for (v, d) in out.iter_mut().zip(best) {
                if d != 0 && *v & HIDDEN == 0 {
                    *v |= encode::<ROLE>(d as usize);
                }
            }
        }
    }
}
