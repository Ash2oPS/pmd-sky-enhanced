//! Conservative point lights in dungeon space. One opaque tile cuts an
//! interval of each intersected scanline, including both touching corners.
//! At most 103 bits per row. No lighting operation iterates physical pixels.
use super::{CELL, Grid, Motif, Pt};

pub(super) const RAD: i32 = 52;
pub(super) const U: i32 = RAD - 1;
pub(super) const D: usize = (2 * U + 1) as usize;
pub(super) type Rows = [u128; D];

fn bits(lo: i32, hi: i32) -> u128 {
    let a = lo.max(-U);
    let b = hi.min(U);
    if b < a {
        0
    } else {
        ((1u128 << (b - a + 1)) - 1) << (a + U)
    }
}
pub(super) struct Tables {
    circle: Rows,
    shape: Option<Motif>,
    pub falloff: [[u8; D]; D],
}

impl Tables {
    pub fn new() -> Self {
        let mut t = Self {
            circle: [0; D],
            shape: None,
            falloff: [[0; D]; D],
        };
        for y in -U..=U {
            let j = (y + U) as usize;
            for x in -U..=U {
                let i = (x + U) as usize;
                let r = x * x + y * y;
                if r < RAD * RAD {
                    t.circle[j] |= 1 << i;
                }
            }
        }
        t
    }

    /// Rebuild one footprint only when the material changes. The envelope
    /// stays inside the same visibility disk, including the slanted shafts.
    pub fn focus(&mut self, motif: Motif) {
        use Motif::*;
        if self.shape == Some(motif) {
            return;
        }
        self.shape = Some(motif);
        for (j, row) in self.falloff.iter_mut().enumerate() {
            let y = (j as i32 - U) as f32;
            for (i, dst) in row.iter_mut().enumerate() {
                let x = (i as i32 - U) as f32;
                let r = x * x + y * y;
                let edge = (1. - r / (RAD * RAD) as f32).max(0.);
                // Hand-shaped lobes share one smooth cutoff and one lookup.
                let band = |d: f32, w: f32| 1. / (1. + d * d * w);
                let beam = x + 0.53 * y;
                let shape = match motif {
                    Wind | Pollen => {
                        let cross = if motif == Wind { 0.016 } else { 0.006 };
                        (0.808 * band(beam, cross)
                            + 0.22 * band(beam - 13., 0.060)
                            + 0.20 * band(beam + 8., 0.12)
                            + 0.15)
                            / (1. + r * 0.00035)
                    }
                    Tide | Surf => {
                        let across = if motif == Surf { y + 0.30 * x } else { y };
                        (0.594 + 0.39 * band(across, 0.015) + 0.20 * band(across + 8., 0.18))
                            / (1. + 0.00077 * (r + 3. * across * across))
                    }
                    Steam | Mist => {
                        let wisp = x + y * (if motif == Steam { 0.13 } else { -0.33 });
                        1. / (1. + 0.00057 * r + 0.0038 * wisp * wisp)
                    }
                    Dust => 1. / (1. + 0.00062 * r + 0.0040 * y * y),
                    Snow => 1. / (1. + 0.0013 * r + 0.0018 * beam * beam),
                    Ember => 1. / (1. + 0.00094 * r + 0.00175 * x * x),
                    Arc | Star | Time | Prism => {
                        let axis = if motif == Prism {
                            (x - y).abs().min((x + y).abs())
                        } else {
                            x.abs().min(y.abs())
                        };
                        (0.88 + 0.12 * band(axis, 0.52)) / (1. + 0.0015 * r)
                    }
                    Bloom | Shade | Mire => 1. / (1. + 0.00155 * r),
                };
                *dst = (255. * edge * edge * shape + 0.5) as u8;
            }
        }
    }
}
// Square coordinates relative to the source are doubled, pixel centers are odd.
// For y>0, clip the blocker to [0,2*y], then take the extremal slopes x/z.
// An edge meeting z=0 extends its projection to +/-infinity on its own side.
fn shadow_half(rows: &mut Rows, x0: i32, x1: i32, near: i32, far: i32, dir: i32) {
    if far <= 0 {
        return;
    }
    let a = near.max(0);
    for y in ((a + 1) / 2).max(1)..=U {
        let b = far.min(2 * y);
        let dl = if x0 < 0 { a } else { b };
        let dr = if x1 > 0 { a } else { b };
        let lo = if dl == 0 {
            -U
        } else {
            -(-x0 * y).div_euclid(dl)
        };
        let hi = if dr == 0 { U } else { (x1 * y).div_euclid(dr) };
        rows[(U + dir * y) as usize] &= !bits(lo, hi);
    }
}
fn remove_blocker(rows: &mut Rows, s: Pt, c: Pt) {
    let x0 = 2 * (c.0 * CELL - s.0) - 1;
    let y0 = 2 * (c.1 * CELL - s.1) - 1;
    let x1 = x0 + 2 * CELL;
    let y1 = y0 + 2 * CELL;
    let dist = Pt(x0.max(-x1).max(0), y0.max(-y1).max(0));
    if dist.len2() >= 4 * RAD * RAD {
        return;
    }
    if y0 < 0 && y1 > 0 {
        rows[U as usize] &= !if x0 > 0 {
            bits((x0 + 1) / 2, U)
        } else if x1 < 0 {
            bits(-U, x1.div_euclid(2))
        } else {
            u128::MAX
        };
    }
    shadow_half(rows, x0, x1, y0, y1, 1);
    shadow_half(rows, x0, x1, -y1, -y0, -1);
}
pub(super) fn by_rows(g: &Grid, src: Pt, t: &Tables) -> Rows {
    if !g.free(src.cell()) {
        return [0; D];
    }
    let mut out = t.circle;
    let lo = src.at(-U, -U).cell();
    let hi = src.at(U, U).cell();
    for y in lo.1..=hi.1 {
        for x in lo.0..=hi.0 {
            if !g.free(Pt(x, y)) {
                remove_blocker(&mut out, src, Pt(x, y));
            }
        }
    }
    out
}

#[inline]
pub(super) fn reaches(rows: &Rows, Pt(x, y): Pt) -> bool {
    x.unsigned_abs() <= U as u32
        && y.unsigned_abs() <= U as u32
        && rows[(y + U) as usize] & (1u128 << (x + U)) != 0
}
