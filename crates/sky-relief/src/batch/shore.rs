//! Distance in native pixels, measured from texel centre to texel centre.
//! Keep a separate plane so the minimap, actor shadows and lighting can coexist.
use super::{HEIGHT, STRIDE, WIDTH};

const START: usize = 672 * STRIDE;
const WORDS: usize = WIDTH * HEIGHT / 4;
const WATER: u8 = 1;
const LAVA: u8 = 2;
const VEILED: u8 = 4;
const VOID: u8 = 8;
const RADIUS: usize = 12;
const FAR: u8 = RADIUS as u8 + 1;
const LIMIT: u8 = FAR * FAR;
const _: () = assert!(WIDTH.is_multiple_of(4) && START + WORDS <= super::ATLAS_ROWS * STRIDE);

// Round 20 * sqrt(d²) exactly. No contribution beyond 12.75 texels.
const SCALED: [u8; 256] = {
    let mut table = [255; 256];
    let mut i = 0;
    while i < 162 {
        table[i] = (1600 * i as u32).isqrt().div_ceil(2) as u8;
        i += 1;
    }
    table
};

type Row = [u8; WIDTH];

#[derive(Clone, Copy)]
pub(super) struct Banks(u8);

impl Banks {
    pub(super) fn wet(self) -> bool {
        self.0 & (WATER | LAVA) != 0
    }

    pub(super) fn tint(self) -> u32 {
        (u32::from(self.0 & LAVA != 0) * 0xff) | (u32::from(self.0 & VOID != 0) * 0xff00)
    }
}

pub(super) struct Shore {
    kinds: Box<[Row]>,
    vertical: Box<[Row]>,
    distance: Box<[Row]>,
}

impl Default for Shore {
    fn default() -> Self {
        Self {
            kinds: vec![[0; WIDTH]; HEIGHT].into_boxed_slice(),
            vertical: vec![[0; WIDTH]; HEIGHT].into_boxed_slice(),
            distance: vec![[255; WIDTH]; HEIGHT].into_boxed_slice(),
        }
    }
}

impl Shore {
    /// Only changes to the liquid silhouettes or exposed lava invalidate
    /// the cache. Neither movement of the minimap nor palette cycles do.
    pub(super) fn write(&mut self, atlas: &mut [u32]) -> Banks {
        let mut changed = 0;
        let mut present = 0;
        let meta = &atlas[HEIGHT * STRIDE..2 * HEIGHT * STRIDE];
        for (row, input) in self.kinds.iter_mut().zip(meta.as_chunks::<STRIDE>().0) {
            for (dst, &word) in row.iter_mut().zip(input) {
                let surface = (word >> 8) & 7;
                present |= u8::from(surface == 4) * VOID;
                let kind = match surface {
                    2 => WATER,
                    3 if word & 0x800000 != 0 => LAVA | VEILED,
                    3 => LAVA,
                    _ => 0,
                };
                changed |= *dst ^ kind;
                present |= kind;
                *dst = kind;
            }
        }
        if !Banks(present).wet() {
            return Banks(present);
        }
        if changed != 0 {
            self.distance.fill([255; WIDTH]);
            if present & WATER != 0 {
                self.transform::<WATER, true>();
            }
            if present & LAVA != 0 {
                self.transform::<LAVA, true>();
                self.transform::<LAVA, false>();
            }
        }
        let out = &mut atlas[START..START + WORDS];
        for (word, &xs) in out
            .iter_mut()
            .zip(self.distance.as_flattened().as_chunks::<4>().0)
        {
            *word = u32::from_le_bytes(xs);
        }
        Banks(present)
    }

    // Inside a liquid, every other kind is a boundary. On land only lava
    // can cast a glow, and that pass must leave water's foam distance intact.
    fn transform<const LIQUID: u8, const INSIDE: bool>(&mut self) {
        let mut up = [FAR; WIDTH];
        for (kinds, vertical) in self.kinds.iter().zip(&mut self.vertical) {
            for x in 0..WIDTH {
                // A moving veil cannot create a fake shore. Only exposed
                // lava can cast light outside its own silhouette.
                let role = if INSIDE { kinds[x] & !VEILED } else { kinds[x] };
                up[x] = if (role == LIQUID) == INSIDE {
                    (up[x] + 1).min(FAR)
                } else {
                    0
                };
            }
            *vertical = up;
        }

        let mut down = [FAR; WIDTH];
        let mut padded = [LIMIT; WIDTH + 2 * RADIUS];
        for y in (0..HEIGHT).rev() {
            let mut min = FAR;
            let mut max = 0;
            for x in 0..WIDTH {
                let d = self.vertical[y][x].min(down[x] + 1);
                down[x] = d;
                min = min.min(d);
                max = max.max(d);
                padded[RADIUS + x] = d * d;
            }
            if min == FAR || max == 0 {
                continue;
            }

            // Squared Euclidean distances are separable. The two margins
            // hold infinity so neither end can see the opposite map edge.
            let mut best = [0; WIDTH];
            best.copy_from_slice(&padded[RADIUS..RADIUS + WIDTH]);
            for dx in 1..=RADIUS {
                let dx2 = (dx * dx) as u8;
                for x in 0..WIDTH {
                    let a = padded[RADIUS + x - dx];
                    let b = padded[RADIUS + x + dx];
                    best[x] = best[x].min(a.min(b).saturating_add(dx2));
                }
            }
            let kind = if INSIDE { LIQUID } else { 0 };
            for ((dst, &role), d) in self.distance[y].iter_mut().zip(&self.kinds[y]).zip(best) {
                if role & !VEILED == kind {
                    *dst = SCALED[usize::from(d)];
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: usize, y: usize) -> usize {
        (HEIGHT + y) * STRIDE + x
    }

    fn level(atlas: &[u32], x: usize, y: usize) -> u8 {
        atlas[START + (WIDTH * y + x) / 4].to_le_bytes()[x % 4]
    }

    fn reference(atlas: &[u32], x: usize, y: usize) -> u8 {
        let role = |i, j| (atlas[at(i, j)] >> 8) & 7;
        let source = role(x, y);
        let mut best = usize::MAX;
        for j in y.saturating_sub(13)..=(y + 13).min(HEIGHT - 1) {
            for i in x.saturating_sub(13)..=(x + 13).min(WIDTH - 1) {
                let other = role(i, j);
                if match source {
                    2 | 3 => source != other,
                    _ => other == 3 && atlas[at(i, j)] & 0x800000 == 0,
                } {
                    best = best.min(x.abs_diff(i).pow(2) + y.abs_diff(j).pow(2));
                }
            }
        }
        (20. * (best as f64).sqrt()).round() as u8
    }

    #[test]
    fn irregular_banks_and_touching_liquids_match_a_brute_force_search() {
        let mut shore = Shore::default();
        let mut atlas = vec![0xc757_f954; super::super::ATLAS_ROWS * STRIDE];
        for (x0, y0) in [(0, 0), (111, 53), (WIDTH - 60, HEIGHT - 60)] {
            for y in 0..60 {
                for x in 0..60 {
                    let kind = match (x, y) {
                        (0..=17, _) | (20, 13..=35) => 2,
                        (18..=49, 0..=17) | (45, 50) => 3,
                        _ if x + y > 95 => 2,
                        _ => 4,
                    };
                    let word = &mut atlas[at(x0 + x, y0 + y)];
                    *word = (*word & !0x700) | (kind << 8);
                }
            }
        }
        let old = atlas.clone();
        assert!(shore.write(&mut atlas).wet());
        assert_eq!(&atlas[..START], &old[..START]);
        assert_eq!(&atlas[START + WORDS..], &old[START + WORDS..]);
        for (x0, y0) in [(0, 0), (111, 53), (WIDTH - 60, HEIGHT - 60)] {
            for y in y0..y0 + 60 {
                for x in x0..x0 + 60 {
                    assert_eq!(level(&atlas, x, y), reference(&atlas, x, y), "{x},{y}");
                }
            }
        }
    }

    #[test]
    fn reuse_tracks_only_materials_without_wrapping_or_stale_light() {
        let mut shore = Shore::default();
        let mut atlas = vec![0; super::super::ATLAS_ROWS * STRIDE];
        atlas[at(WIDTH, 0)] = 0x300;
        assert!(!shore.write(&mut atlas).wet());
        assert!(atlas[START..].iter().all(|&x| x == 0));
        atlas[at(0, 0)] = 0x300;
        assert!(shore.write(&mut atlas).wet());
        assert_eq!(level(&atlas, 0, 0), 20);
        assert_eq!(level(&atlas, 1, 1), 28);
        assert_eq!(level(&atlas, 12, 4), 253);
        assert_eq!(level(&atlas, 12, 5), 255);
        assert_eq!(level(&atlas, WIDTH - 1, 0), 255);
        assert_eq!(level(&atlas, 0, HEIGHT - 1), 255);
        let expected = atlas[START..].to_vec();
        atlas[START..].fill(0);
        atlas[at(0, 0)] ^= 0xff7f_f8ff;
        assert!(shore.write(&mut atlas).wet());
        assert_eq!(&atlas[START..], &expected);
        atlas[at(0, 0)] |= 0x800000;
        assert!(shore.write(&mut atlas).wet());
        assert_eq!(level(&atlas, 0, 0), 20);
        assert_eq!(level(&atlas, 1, 0), 255);
        atlas[at(0, 0)] = 0x200;
        assert!(shore.write(&mut atlas).wet());
        assert_eq!(level(&atlas, 0, 0), 20);
        assert_eq!(level(&atlas, 1, 0), 255);
        atlas[at(0, 0)] = 0;
        let dry = atlas.clone();
        assert!(!shore.write(&mut atlas).wet());
        assert_eq!(atlas, dry);
        atlas.fill(0x200);
        assert!(shore.write(&mut atlas).wet());
        assert!(atlas[START..START + WORDS].iter().all(|&x| x == u32::MAX));
    }
}
