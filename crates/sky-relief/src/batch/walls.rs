//! Shape only the crests above the existing public wall. Every boundary
//! still follows the raster outline. A long top and the short edges below
//! it sample the same piecewise-linear curve, including at a tile joint.
use super::{CARDS, Camera, Face, Field, HEIGHT, LEFT, LIMIT, Quad, Surface, TOP, WIDTH, encode};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub(super) enum Finish {
    Rock = 1,
    Spire,
    Stratum,
    Dune,
    Crystal,
    Ice,
    Masonry,
    Timber,
    Leaves,
    Grass,
    Ember,
    Cloud,
}

pub(super) fn finish(theme: u16) -> Option<Finish> {
    use Finish::*;
    Some(match theme {
        1
        | 2
        | 6..=9
        | 14..=16
        | 28..=32
        | 39..=41
        | 49
        | 60
        | 63
        | 66
        | 69
        | 74
        | 92
        | 94
        | 95
        | 98
        | 102..=104
        | 106
        | 108
        | 110
        | 114
        | 124
        | 126
        | 127
        | 129
        | 132
        | 133
        | 140
        | 141 => Rock,
        3 | 4 | 12 | 13 | 53 | 107 | 119 | 136 => Spire,
        19..=21 | 61 | 130 | 131 => Stratum,
        17 | 18 | 52 | 85 => Dune,
        22..=25 | 64 | 80 | 86 | 109 | 121 | 122 | 139 => Crystal,
        51 | 79 | 82 | 83 | 88 | 111 | 137 | 138 | 143 => Ice,
        45..=47 | 50 | 67 | 68 | 71 | 73 | 76 | 81 | 89 | 101 | 120 | 134 | 135 => Masonry,
        65 | 70 | 72 | 77 => Timber,
        42..=44 | 62 | 75 | 78 | 84 | 87 | 90 | 91 | 142 => Leaves,
        93 | 96 | 97 | 100 => Grass,
        57 | 58 | 112 | 123 | 125 => Ember,
        54..=56 | 59 | 99 => Cloud,
        _ => return None,
    })
}

const STEP: usize = 8;
const COLS: usize = WIDTH / STEP + 2;
const ROWS: usize = HEIGHT / STEP + 2;

struct Grid {
    x: usize,
    y: usize,
    step: usize,
    // Reduction of the original wall height, from zero to one quarter.
    loss: [[f32; COLS]; ROWS],
}

fn shoulder(field: &Field, x: i32, y: i32) -> f32 {
    // One corner may be shared by four very different pieces of paint.
    // Quantise the shoulder by distance to their public edge.
    let open = |i: i32, j: i32| {
        let i = i.clamp(0, WIDTH as i32 - 1) as usize;
        let j = j.clamp(0, HEIGHT as i32 - 1) as usize;
        field.points[j * WIDTH + i].surface != Surface::Wall
    };
    for (d, a) in [(2, 1.), (6, 0.54), (11, 0.18)] {
        if open(x - d, y) || open(x + d - 1, y) || open(x, y - d) || open(x, y + d - 1) {
            return a;
        }
    }
    0.
}

impl Finish {
    // All coordinates are in the dungeon, never relative to the camera.
    // Modulation can only lower the original visibility ramp.
    fn drop(self, x: i32, y: i32, rim: f32) -> f32 {
        let phase =
            |v: i32, period: i32| (v.rem_euclid(period) as f32 * (2. / period as f32) - 1.).abs();
        let stagger = if y.rem_euclid(48) < 24 { 8 } else { 0 };
        let u = phase(x.wrapping_add(stagger), 24);
        let v = phase(y, 24);
        let round = (u * u + v * v).min(1.);
        let ridge = phase(x.wrapping_add(4), 24);
        let chip =
            ((x as u32).wrapping_mul(0x9e3779b9) ^ (y as u32).wrapping_mul(0x85ebca6b)) >> 24;
        let chip = chip as f32 / 255.;
        let d = match self {
            Self::Rock => 0.7 + 2.6 * round + 1.6 * rim + 1.1 * chip,
            Self::Spire => 0.3 + 2.8 * ridge + 2.0 * v + 0.9 * chip,
            Self::Stratum => 0.3 + 2.2 * rim + 1.4 * phase(y, 48) + 0.4 * chip,
            Self::Dune => 1.3 + 2.2 * phase(x.wrapping_add(y / 2), 64) + 2.4 * rim,
            Self::Crystal => 0.4 + 2.2 * u.max(v) + 1.8 * chip + 1.35 * rim,
            Self::Ice => 0.15 + 1.5 * round + 1.45 * rim + 0.45 * chip,
            Self::Masonry => 0.2 + 1.75 * rim,
            Self::Timber => 0.2 + 0.85 * ridge + 1.75 * rim,
            Self::Leaves => 0.3 + 3.1 * round + 1.4 * rim + 1.15 * chip,
            Self::Grass => 1.8 + 1.35 * round + 1.55 * rim + 1.25 * chip,
            Self::Ember => 0.6 + 1.7 * round + 1.5 * rim + 2.1 * chip,
            Self::Cloud => 0.6 + 2.8 * round + 2.05 * rim,
        };
        d * (1. / 24.)
    }
}

impl Grid {
    fn new(field: &Field, style: Finish, cam: Camera, step: usize) -> Self {
        let left = cam.origin.0.wrapping_sub(LEFT as i32);
        let top = cam.origin.1.wrapping_sub(TOP as i32);
        let dx = left.rem_euclid(step as i32) as usize;
        let dy = top.rem_euclid(STEP as i32) as usize;
        let mut g = Self {
            x: dx,
            y: dy,
            step,
            loss: [[0.; COLS]; ROWS],
        };
        for (j, row) in g.loss.iter_mut().enumerate() {
            let y = (j * STEP) as i32 - dy as i32;
            for (i, p) in row[..=(WIDTH + dx).div_ceil(step)].iter_mut().enumerate() {
                let x = (i * step) as i32 - dx as i32;
                *p = style.drop(
                    left.wrapping_add(x),
                    top.wrapping_add(y),
                    shoulder(field, x, y),
                );
            }
        }
        g
    }

    fn slope(&self, x: usize, y: usize) -> f32 {
        let i = (x + self.x) / self.step;
        let j = (y + self.y) / STEP;
        let a = ((x + self.x) % self.step) as f32 / self.step as f32;
        let b = ((y + self.y) % STEP) as f32 * (1. / STEP as f32);
        let row = |k: usize| {
            let p = &self.loss[k];
            p[i] + (p[i + 1] - p[i]) * a
        };
        let p = row(j);
        1. - (p + (row(j + 1) - p) * b)
    }
}

/// Split at most once per grid line and scanline. A very fragmented room
/// can use larger spans without discarding its material or the original mesh.
pub(super) fn emit(
    data: &mut Vec<u32>,
    field: &mut Field,
    faces: &[Quad],
    style: Finish,
    cam: Camera,
) {
    let label = (style as u8 as f32) * 64.;
    let spacing = [8usize, 12, 16, 24, 48]
        .into_iter()
        .find(|&n| faces.len() + HEIGHT * WIDTH.div_ceil(n) <= LIMIT - CARDS);
    let Some(step) = spacing else {
        for q in faces {
            data.extend_from_slice(&encode(q));
        }
        return;
    };
    let grid = Grid::new(field, style, cam, step);
    for q in faces {
        let mut packed = encode(q);
        match q.face {
            Face::Cap(Surface::Wall) => {
                let [x, y, a] = q.vertices[0].position;
                let [r, _, b] = q.vertices[2].position;
                let y = y as usize;
                let mut left = x as usize;
                let mut top = a * grid.slope(left, y);
                let mut base = q.vertices[3].position[2] * grid.slope(left, y + 1);
                // Across a merged span both horizontal edges have constant
                // original elevation. All other caps are one pixel wide.
                packed[11] = label.to_bits();
                while left < r as usize {
                    let right = (left + step - (left + grid.x) % step).min(r as usize);
                    let u = q.vertices[1].position[2] * grid.slope(right, y);
                    let v = b * grid.slope(right, y + 1);
                    packed[0] = (left as f32).to_bits();
                    packed[2] = (right as f32).to_bits();
                    packed[4..8].copy_from_slice(&[top, u, v, base].map(f32::to_bits));
                    data.extend_from_slice(&packed);
                    top = u;
                    base = v;
                    left = right;
                }
                continue;
            }
            Face::Edge {
                upper: Surface::Wall,
                ..
            } => {
                for i in [2, 3] {
                    let [x, y, z] = q.vertices[i].position;
                    packed[4 + i] = (z * grid.slope(x as usize, y as usize)).to_bits();
                }
                packed[11] = (label + f32::from_bits(packed[11])).to_bits();
            }
            _ => {}
        }
        data.extend_from_slice(&packed);
    }
    // Ground contact shadows follow the shaped surface, not the old box.
    for (y, row) in field
        .points
        .as_chunks_mut::<WIDTH>()
        .0
        .iter_mut()
        .enumerate()
    {
        let mut i = 0;
        while i < WIDTH {
            let end = (i + step - (i + grid.x) % step).min(WIDTH);
            let start = grid.slope(i, y);
            let slope = (grid.slope(end, y) - start) / (end - i) as f32;
            for (j, p) in row[i..end].iter_mut().enumerate() {
                if p.surface == Surface::Wall {
                    let h = f32::from(p.encoded_height - 32) * (start + j as f32 * slope);
                    p.encoded_height = 32 + (h + 0.5) as u8;
                }
            }
            i = end;
        }
    }
}
