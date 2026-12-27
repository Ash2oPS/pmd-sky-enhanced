//! Standing vegetation from the painted tree motifs. Trunks straddling a
//! tile boundary are a single stem. The gaps between crowns stay at ground
//! level instead of becoming a vertical green cliff.
use super::{
    CARDS, Camera, Field, HEADER, HEIGHT, LEFT, LIMIT, QUAD, START, STRIDE, Sample, Surface, TOP,
    WIDTH,
};
use crate::{NORTH, SIDE};

const SHARED: u8 = 4;
const LEAVES: u8 = 1;
const WOOD: u8 = 2;
const FRUIT: u8 = 3;

/// A swatch from the active palette beneath the raised foliage.
pub fn tree_ground(theme: u16) -> Option<usize> {
    match theme {
        5 | 10 | 11 => Some(107),
        37 | 38 | 117 => Some(102),
        115 => Some(101),
        48 => Some(109),
        105 | 116 => Some(108),
        33..=36 | 128 => Some(106),
        _ => None,
    }
}

fn material(theme: u16, k: u8) -> u8 {
    match (theme, k) {
        (5, 53 | 54 | 101 | 102) => WOOD,
        (5, 61..=63 | 109..=111) => FRUIT,
        (5, 55..=60 | 103..=106 | 108) => LEAVES,
        (10 | 11 | 105 | 116, 62 | 63 | 110 | 111) => WOOD,
        (10, 53..=61 | 101..=106)
        | (11, 54..=61 | 102..=105)
        | (105 | 116, 54..=61 | 102..=107 | 109) => LEAVES,
        (33..=36 | 128, 61..=63 | 109..=111) => WOOD,
        (33..=36, 53..=60 | 101..=102) | (33 | 35, 108) | (128, 53..=60 | 107..=108) => LEAVES,
        (37 | 38, 56..=58 | 73..=75)
        | (48, 54..=58 | 70..=74 | 102..=106)
        | (115, 56..=59 | 73..=76 | 104..=107)
        | (117, 59..=61 | 107..=109) => WOOD,
        (37 | 38, 49..=55 | 65..=69 | 97..=99 | 113..=119)
        | (48, 59..=63 | 75..=79)
        | (115, 49..=55 | 65..=69 | 97..=100 | 102..=103)
        | (117, 53..=57 | 101 | 103..=106) => LEAVES,
        (37 | 38, 70..=72 | 107..=109 | 123..=125)
        | (48, 67..=69 | 97..=100)
        | (115, 70..=72)
        | (117, 62..=63 | 110..=111) => FRUIT,
        (5, 107)
        | (10, 107..=109)
        | (11, 106..=109)
        | (105 | 116, 108)
        | (33..=36, 103..=108)
        | (128, 101..=106)
        | (37 | 38, 100..=103)
        | (48, 107..=111)
        | (115, 101)
        | (117, 102) => SHARED,
        _ => 0,
    }
}

/// Compare the public texture slots, not the colours of an animated palette.
/// Darkness hides even a previously visible branch.
pub(super) fn changed(stencil: &mut Vec<u8>, data: &[u32]) -> bool {
    let mut dirty = stencil.len() != WIDTH * HEIGHT;
    stencil.resize(WIDTH * HEIGHT, 0);
    for (out, src) in stencil
        .as_chunks_mut::<WIDTH>()
        .0
        .iter_mut()
        .zip(data[HEADER + HEIGHT * STRIDE..].as_chunks::<STRIDE>().0)
    {
        for (old, &meta) in out.iter_mut().zip(src) {
            let ink = if meta & 0xff0000 != 0 {
                0
            } else {
                (meta >> 8) as u8
            };
            dirty |= *old != ink;
            *old = ink;
        }
    }
    dirty
}

#[derive(Clone, Copy, Default)]
struct Stem {
    x: f32,
    front: bool,
    weight: u8,
}

impl Stem {
    fn height(self, x: f32, y: f32, conifer: bool) -> f32 {
        if self.weight == 0 {
            return 2.;
        }
        let u = (x - self.x).abs() / 13.5;
        let v = (y - 10.) / 13.;
        let dome = (1. - u * u - v * v).max(0.);
        let side = (1. - u * u).max(0.);
        let peak = if conifer {
            9. * (1. - u).max(0.) * (1. - y / 24.)
        } else {
            5.4 * dome
        };
        let crown = (17.5 - 0.39 * y + peak + 3. * side) * (0.55 + 0.45 * side);
        let foot = ((24. - y) / 9.).clamp(0., 1.);
        let limit = if self.front { 0.56 } else { 1. };
        2. + crown * limit * foot
    }
}

const CAPACITY: usize = WIDTH / 12 + 5;
type Row = [Stem; CAPACITY];

/// Reconnaissance is restricted to public pixels in this strip. Each stem
/// owns a half-cell, including the six pixels on either side of a seam.
fn row(
    stencil: &[u8],
    theme: u16,
    field: &mut Field,
    samples: &[Sample],
    x0: i32,
    top: i32,
) -> Row {
    let mut stems = [Stem::default(); CAPACITY];
    let mut count = [0u16; CAPACITY];
    let mut sum = [0i32; CAPACITY];
    let pitch = WIDTH + 2 * SIDE;
    let mut line = [0u8; WIDTH];
    let root = if matches!(theme, 37 | 38 | 115 | 117) {
        14
    } else {
        18
    };
    for y in top.max(0)..(top + 24).min(HEIGHT as i32) {
        let first = y as usize * WIDTH;
        let points = &mut field.points[first..][..WIDTH];
        let inks = &stencil[first..][..WIDTH];
        // Several greens are shared with the plain centre tile. Close only
        // short gaps bounded on both sides by the actual painted outline.
        let mut last = None;
        for (x, p) in points.iter().enumerate() {
            let role = if p.surface == Surface::Wall {
                material(theme, inks[x])
            } else {
                0
            };
            line[x] = if role == SHARED { 0 } else { role };
            if role == SHARED {
                continue;
            }
            if role == 0 {
                last = None;
                continue;
            }
            if let Some(i) = last
                && x - i <= 5
            {
                line[i..x].fill(LEAVES);
            }
            last = Some(x + 1);
        }
        for (x, p) in points.iter_mut().enumerate() {
            if p.surface != Surface::Wall {
                continue;
            }
            let role = line[x];
            let col = ((x as i32 + 6 - x0) / 12) as usize;
            if role != 0 {
                stems[col].weight = 1;
                if role == WOOD && y - top >= root && theme != 48 {
                    count[col] += 1;
                    sum[col] += x as i32;
                }
            }
            // Two high bits mark the original silhouette. The lower six
            // retain the same signed height range used by the contact pass.
            let z = match role {
                0 => 2,
                WOOD => 6,
                _ => 15,
            };
            p.encoded_height = (role << 6) + 32 + z;
        }
    }
    for (i, s) in stems.iter_mut().enumerate() {
        let center = x0 + i as i32 * 12;
        let px = center.clamp(0, WIDTH as i32 - 1) as usize;
        let above = (top + NORTH as i32 - 3) as usize;
        s.front = samples[above * pitch + px + SIDE].surface != Surface::Wall;
        s.x = if count[i] >= 3 {
            s.weight = 2;
            sum[i] as f32 / f32::from(count[i]) + 0.5
        } else {
            center as f32
        };
    }
    // A row of crowns can continue over a tile joint without exposing
    // either trunk. Keep its silhouette continuous around known stems.
    for i in 1..CAPACITY - 1 {
        if stems[i].weight == 1
            && ((i % 2 == 0 && !matches!(theme, 48 | 115))
                || stems[i - 1].weight == 2
                || stems[i + 1].weight == 2)
        {
            stems[i].weight = 0;
        }
    }
    stems
}

fn contour(row: &Row, x0: i32, x: i32, dy: i32, conifer: bool) -> f32 {
    let k = ((x - x0) / 12) as usize;
    let mut z = 2.0f32;
    for s in &row[k.saturating_sub(1)..=k + 1] {
        z = z.max(s.height(x as f32, dy as f32, conifer));
    }
    z
}

pub(super) fn crowns(
    data: &mut Vec<u32>,
    theme: u16,
    cam: Camera,
    samples: &[Sample],
    field: &mut Field,
    stencil: &[u8],
) {
    let x0 = -cam.origin.0.wrapping_sub(LEFT as i32).rem_euclid(24);
    let y0 = -cam.origin.1.wrapping_sub(TOP as i32).rem_euclid(24);
    let available = LIMIT - CARDS - (data.len() - START) / QUAD;
    let Some(step) = [4usize, 6, 8, 12, 24]
        .into_iter()
        .find(|&s| (WIDTH.div_ceil(s) + 1) * (HEIGHT.div_ceil(s) + 1) <= available)
    else {
        // Keep the entire painted bank and the ordinary terrain in an
        // unusually fragmented view. Never publish half a tree.
        return;
    };
    let pine = matches!(theme, 33..=36);
    let step = step as i32;
    let mut y = y0;
    while y < HEIGHT as i32 {
        let line = row(stencil, theme, field, samples, x0, y);
        if line.iter().any(|s| s.weight != 0) {
            let mut x = x0;
            while x + step <= 0 {
                x += step;
            }
            while x < WIDTH as i32 {
                let left = x.max(0);
                let right = (x + step).min(WIDTH as i32);
                let mut a = [
                    contour(&line, x0, left, 0, pine),
                    contour(&line, x0, right, 0, pine),
                ];
                for v in (0..24).step_by(step as usize) {
                    let b = [
                        contour(&line, x0, left, v + step, pine),
                        contour(&line, x0, right, v + step, pine),
                    ];
                    if y + v + step > 0
                        && y + v < HEIGHT as i32
                        && a[0].max(a[1]).max(b[0]).max(b[1]) > 2.
                    {
                        let stamp = [
                            left as f32,
                            (y + v) as f32,
                            right as f32,
                            (y + v + step) as f32,
                            a[0],
                            a[1],
                            b[1],
                            b[0],
                            -7.,
                            0.,
                            0.,
                            0.,
                        ];
                        data.extend_from_slice(&stamp.map(f32::to_bits));
                    }
                    a = b;
                }
                x += step;
            }
        }
        y += 24;
    }
}
