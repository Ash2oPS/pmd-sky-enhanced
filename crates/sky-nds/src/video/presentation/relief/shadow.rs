//! Moving shoulders and feet do not scroll with the world between ticks.
//! Cache their small ground projections in unused dungeon atlas space.
//! A 16-pixel bucket contains up to four intersecting masks. Stationary
//! bodies, overflow and unlit scenes retain the ordinary direct shadow.
use super::{HEIGHT, LEFT, Layer, STRIDE, Stamp, TOP, WIDTH};
use crate::video::presentation::ambience::offset;
use sky_relief::batch::TINT;

const COUNT: usize = TINT * STRIDE + 4; // spare high byte of key light
const MASK_X: usize = WIDTH;
const MASK_W: usize = 64;
const MASK_H: usize = 24;
const MAX: usize = 12;
const ORIGIN: usize = 300 * STRIDE + MASK_X;
const GRID: usize = 650 * STRIDE + 304;
const _: () = assert!(MASK_X + MASK_W / 4 <= 448 && MAX * MASK_H <= 300 && 300 + 2 < HEIGHT);
const _: () = assert!(304 + WIDTH.div_ceil(16) <= 448 && 650 + HEIGHT.div_ceil(16) <= 672);

#[derive(Clone, Copy)]
struct Mask {
    left: i32,
    top: i32,
    start: usize,
}

#[derive(Clone, Copy)]
pub(super) struct Shadow {
    slope: (i32, i32),
    mask: Option<Mask>,
}

impl Shadow {
    pub fn fixed(slope: (i32, i32)) -> Self {
        Self { slope, mask: None }
    }

    pub fn for_card(
        atlas: &mut [u32],
        stamp: Stamp,
        previous: (i32, i32),
        scroll: (i32, i32),
        slope: (i32, i32),
    ) -> Self {
        let (x, y) = stamp.anchor;
        let delta = (previous.0 - x - scroll.0, previous.1 - y - scroll.1);
        let mut brush = Self::fixed(slope);
        if matches!(stamp.layer, Layer::Body | Layer::Item)
            && !stamp.marker
            && delta != (0, 0)
            && delta.0.abs() <= 26
            && delta.1.abs() <= 26
            && atlas[COUNT - 1] != 0
        {
            brush.mask = Mask::reserve(atlas, stamp, slope, delta);
        }
        brush
    }

    #[inline]
    pub fn cast(&self, atlas: &mut [u32], x: i32, y: i32, foot: i32) {
        let h = (foot - y).clamp(0, 40);
        let sx = LEFT as i32 + x + offset(self.slope.0, h);
        let sy = TOP as i32 + foot + offset(self.slope.1, h);
        let brush = &BRUSH[h as usize];
        if let Some(mask) = self.mask {
            let tx = (sx - mask.left - 3) as usize;
            let ty = (sy - mask.top - 3) as usize;
            for (j, row) in brush.iter().enumerate() {
                let start = mask.start + (ty + j) * STRIDE;
                for (i, &power) in row.iter().enumerate() {
                    let k = tx + i;
                    let shift = 8 * (k & 3);
                    let dst = &mut atlas[start + k / 4];
                    let prev = (*dst >> shift) & 255;
                    *dst += u32::from(power).saturating_sub(prev) << shift;
                }
            }
        } else {
            for (j, row) in brush.iter().enumerate() {
                let v = (sy - 3 + j as i32) as usize;
                if v >= HEIGHT {
                    continue;
                }
                let start = (v + HEIGHT) * STRIDE;
                for (i, &power) in row.iter().enumerate() {
                    let u = (sx - 3 + i as i32) as usize;
                    if u >= WIDTH {
                        continue;
                    }
                    let dst = &mut atlas[start + u];
                    *dst = (*dst & !255) | (*dst & 255).max(u32::from(power));
                }
            }
        }
    }
}

impl Mask {
    fn reserve(
        atlas: &mut [u32],
        s: Stamp,
        slope: (i32, i32),
        (dx, dy): (i32, i32),
    ) -> Option<Self> {
        let id = (atlas[COUNT] >> 24) as usize;
        if id >= MAX {
            return None;
        }
        let [l, t, r, b] = s.bounds;
        let foot = s.anchor.1;
        let lo = (foot - b + 1).clamp(0, 40);
        let hi = (foot - t).clamp(0, 40);
        let span = |k| {
            let a = offset(k, lo);
            let b = offset(k, hi);
            (a.min(b), a.max(b))
        };
        let (a, b) = span(slope.0);
        let (c, d) = span(slope.1);
        let left = LEFT as i32 + l + a - 3;
        let right = LEFT as i32 + r + b + 3;
        let top = TOP as i32 + foot + c - 3;
        let bottom = TOP as i32 + foot + d + 4;
        if right - left > MASK_W as i32 || bottom - top > MASK_H as i32 || left < -128 || top < -128
        {
            return None;
        }
        let x0 = (left + dx.min(0)).max(0);
        let x1 = (right + dx.max(0)).min(WIDTH as i32);
        let y0 = (top + dy.min(0)).max(0);
        let y1 = (bottom + dy.max(0)).min(HEIGHT as i32);
        if x1 <= x0 || y1 <= y0 {
            return None;
        }
        let slots = || {
            (y0 / 16..=(y1 - 1) / 16).flat_map(move |j| {
                (x0 / 16..=(x1 - 1) / 16).map(move |i| GRID + j as usize * STRIDE + i as usize)
            })
        };
        if slots().any(|k| atlas[k] >> 24 != 0) {
            return None;
        }
        for k in slots() {
            atlas[k] = (atlas[k] << 8) | (id as u32 + 1);
        }
        atlas[COUNT] += 1 << 24;
        atlas[ORIGIN + id] = (left + 128) as u32 | (((top + 128) as u32) << 16);
        atlas[ORIGIN + STRIDE + id] = (dx + 128) as u32 | (((dy + 128) as u32) << 8);
        Some(Self {
            left,
            top,
            start: id * STRIDE * MASK_H + MASK_X,
        })
    }
}

// One seven-pixel penumbra per logical height, with the original integer
// rounding. No multiplications or division by a million in the inner loop.
const BRUSH: [[[u8; 7]; 7]; 41] = {
    let mut table = [[[0; 7]; 7]; 41];
    let mut h = 0;
    while h <= 40 {
        let mut j = 0;
        while j < 7 {
            let mut i = 0;
            while i < 7 {
                let x = i as i32 - 3;
                let y = j as i32 - 3;
                let a = 1000 - 95 * (x * x + y * y);
                if a > 0 {
                    table[h][j][i] = (240 * a * (1000 - 23 * h as i32) / 1_000_000) as u8;
                }
                i += 1;
            }
            j += 1;
        }
        h += 1;
    }
    table
};

#[cfg(test)]
mod tests {
    use super::*;
    fn body() -> Stamp {
        let mut s = Stamp::new(Layer::Body, (130, 96), 7);
        s.bounds = [114, 65, 146, 97];
        s
    }
    fn sample(atlas: &[u32], x: usize, y: usize, time: i32) -> u32 {
        let mut bits = atlas[GRID + x / 16 + y / 16 * STRIDE];
        let mut out = atlas[(HEIGHT + y) * STRIDE + x] & 255;
        while bits != 0 {
            let id = (bits & 255) as usize - 1;
            assert!(id < MAX);
            bits >>= 8;
            let pos = atlas[ORIGIN + id];
            let vel = atlas[ORIGIN + STRIDE + id];
            let coord = |p: usize, o: u32, d: u32| {
                let v = ((d & 255) as i32 - 128) * time;
                (p as i32 + 128 - (o & 65535) as i32 - v.div_euclid(2)) as usize
            };
            let u = coord(x, pos, vel);
            let v = coord(y, pos >> 16, vel >> 8);
            if u < MASK_W && v < MASK_H {
                let texel = atlas[(id * MASK_H + v) * STRIDE + MASK_X + u / 4];
                out = out.max((texel >> (8 * (u % 4))) & 255);
            }
        }
        out
    }

    #[test]
    fn exact_silhouette_stays_under_the_interpolated_body() {
        let s = body();
        for slope in [(-64, -42), (53, 29), (64, 42), (-60, 31), (0, -41)] {
            let mut atlas = vec![0; STRIDE * 672];
            atlas[COUNT - 1] = 1;
            let moving = Shadow::for_card(&mut atlas, s, (139, 90), (-3, -2), slope);
            assert!(moving.mask.is_some());
            let mut fixed = vec![0; STRIDE * 672];
            let reference = Shadow::fixed(slope);
            for (x, y) in [(114, 65), (145, 96), (134, 80), (131, 92), (136, 81)] {
                moving.cast(&mut atlas, x, y, 96);
                reference.cast(&mut fixed, x, y, 96);
            }
            for t in 0..=2 {
                for y in 140..210 {
                    for x in 150..285 {
                        let at = (HEIGHT + y + t * 2) * STRIDE + x - t * 6;
                        assert_eq!(sample(&atlas, x, y, t as i32), fixed[at] & 255);
                    }
                }
            }
        }
    }

    #[test]
    fn stationary_disabled_and_overlapping_slots_have_a_static_fallback() {
        let mut atlas = vec![0; STRIDE * 672];
        let s = body();
        let card = |a: &mut [u32], dx| Shadow::for_card(a, s, (dx, 96), (2, 0), (53, 29));
        assert!(card(&mut atlas, 134).mask.is_none());
        atlas[COUNT - 1] = 1;
        assert!(card(&mut atlas, 132).mask.is_none());
        for i in 0..4 {
            let shadow = card(&mut atlas, 134 + i);
            assert!(shadow.mask.is_some());
            shadow.cast(&mut atlas, 120 + i, 96, 96);
        }
        let fallback = card(&mut atlas, 140);
        assert!(fallback.mask.is_none());
        assert_eq!(atlas[COUNT] >> 24, 4);
        fallback.cast(&mut atlas, 122, 96, 96);
        assert_eq!(sample(&atlas, 122 + LEFT, 96 + TOP, 1), 240);
        assert_eq!(atlas[(HEIGHT + 96 + TOP) * STRIDE + LEFT + 122], 240);
        assert_eq!(atlas[(HEIGHT + 96 + TOP) * STRIDE + LEFT + 140], 0);
    }
}
