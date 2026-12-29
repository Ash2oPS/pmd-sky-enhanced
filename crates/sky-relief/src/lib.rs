//! Optional relief for presentation. Only sampled scenery crosses this boundary.
//! Positions and heights are in native pixels (24 per dungeon tile).

pub mod batch;
pub mod ground;
mod heights;
mod mesh;
#[cfg(test)]
mod oracle;
pub use mesh::{Face, Quad, Vertex};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cell {
    Wall,
    Floor,
    Secondary,
    Chasm,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Secondary {
    Water,
    Lava,
    Void,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wall {
    Raised,
    Recessed,
    Open,
    Shoal,
}

/// A presentation decision, independent of walkability. The caller must pass
/// the effective secondary material, including any override for this floor.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Surface {
    Wall,
    Floor,
    Water,
    Lava,
    Recess,
    Void,
    Shoal,
}

impl Surface {
    pub fn resolve(cell: Cell, wall: Option<Wall>, active: Option<Secondary>) -> Option<Self> {
        Some(match cell {
            Cell::Floor => Self::Floor,
            Cell::Chasm => Self::Void,
            Cell::Wall => match wall? {
                Wall::Raised => Self::Wall,
                Wall::Recessed => Self::Recess,
                Wall::Open => Self::Void,
                Wall::Shoal => Self::Shoal,
            },
            Cell::Secondary => match active? {
                Secondary::Water => Self::Water,
                Secondary::Lava => Self::Lava,
                Secondary::Void => Self::Void,
            },
        })
    }

    fn level(self, distance: u8) -> i16 {
        match self {
            Self::Wall => (4 * UNIT + i16::from(distance.saturating_sub(12)) * 7).min(24 * UNIT),
            Self::Floor => 0,
            Self::Water => -3 * UNIT,
            Self::Lava => -4 * UNIT,
            Self::Recess => -10 * UNIT,
            Self::Void => -28 * UNIT,
            Self::Shoal => 3 * UNIT,
        }
    }
}

/// Candidate floor ink must connect to the outside of its own surface. An
/// isolated highlight of the same colour must not become a hole in a cliff.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sample {
    pub surface: Surface,
    pub floor_ink: bool,
}

impl From<Surface> for Sample {
    fn from(surface: Surface) -> Self {
        Self {
            surface,
            floor_ink: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Dimensions,
    Incomplete,
    GeometryLimit,
}

/// The public margin covers the longest foreground ramp, its shoulder at
/// inside corners, and the half-tile colour test at the crop boundary.
pub const NORTH: usize = 72;
pub const SIDE: usize = 36;
pub const SOUTH: usize = 32;
const UNIT: i16 = 20;
const LIMIT: usize = 512;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub surface: Surface,
    height: i16,
    encoded_height: u8,
}

impl Point {
    pub fn elevation(self) -> f32 {
        f32::from(self.height) / f32::from(UNIT)
    }
}

/// Reusable scratch space. Updating the guest palette, camera or actors does
/// not invalidate geometry. Rebuild only for a change to public terrain.
#[derive(Default)]
pub struct Field {
    width: usize,
    height: usize,
    points: Vec<Point>,
    corners: Vec<f32>,
    relief: Vec<i16>,
}

impl Field {
    pub fn get(&self, x: usize, y: usize) -> Option<Point> {
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(self.points[y * self.width + x])
    }

    /// The input covers the crop and its optional margin on each side.
    /// No implicit padding and no previous geometry survive an invalid frame.
    pub fn rebuild(
        &mut self,
        data: &[Sample],
        width: usize,
        height: usize,
        margin: bool,
    ) -> Result<(), Error> {
        self.build(data, width, height, margin, false)
    }

    fn build(
        &mut self,
        data: &[Sample],
        width: usize,
        height: usize,
        margin: bool,
        grove: bool,
    ) -> Result<(), Error> {
        self.points.clear();
        self.width = 0;
        self.height = 0;
        if !(1..=LIMIT).contains(&width) || !(1..=LIMIT).contains(&height) {
            return Err(Error::Dimensions);
        }
        let (left, top) = if margin { (SIDE, NORTH) } else { (0, 0) };
        let stride = width + 2 * left;
        let rows = height + if margin { SOUTH } else { 0 };
        if data.len() != stride * (rows + top) {
            return Err(Error::Incomplete);
        }
        if grove {
            // A low continuous bank supports separate tree crowns. There
            // is no cliff profile or corner interpolation to solve here.
            self.relief.clear();
            self.relief.resize(stride, 2 * UNIT);
        } else {
            self.heights(data, stride, top, rows);
        }
        self.points.resize(
            width * height,
            Point {
                surface: Surface::Floor,
                height: 0,
                encoded_height: 32,
            },
        );
        for (y, out) in self.points.chunks_exact_mut(width).enumerate() {
            let at = (top + y) * stride + left;
            let col = if grove { left } else { y * stride + left };
            let line = &data[at..at + width];
            let heights = &self.relief[col..col + width];
            for (x, ((dst, &sample), &wall)) in out.iter_mut().zip(line).zip(heights).enumerate() {
                let floor = sample.floor_ink
                    && if margin {
                        border_inside(data, stride, at + x, sample.surface)
                    } else {
                        border(data, stride, x, y, sample.surface)
                    };
                let surface = if floor {
                    Surface::Floor
                } else {
                    sample.surface
                };
                let height = if surface == Surface::Wall {
                    wall
                } else {
                    surface.level(0)
                };
                *dst = Point {
                    surface,
                    height,
                    encoded_height: ((height + 32 * UNIT + UNIT / 2) / UNIT) as u8,
                };
            }
        }
        self.width = width;
        self.height = height;
        if grove {
            self.corners.clear();
            self.corners.resize((width + 1) * (height + 1), 2.);
        } else {
            self.join_corners();
        }
        Ok(())
    }

    // Each corner uses up to four incident walls. Sum vertical pairs
    // first so adjacent columns share their inputs without a serial sum.
    fn join_corners(&mut self) {
        let w = self.width;
        self.corners.resize((w + 1) * (self.height + 1), 0.);
        // Zero sentinels at 0 and w+1 supply the missing outside columns.
        let mut sums = [0i16; LIMIT + 2];
        let mut weights = [0i16; LIMIT + 2];
        for (y, out) in self.corners.chunks_exact_mut(w + 1).enumerate() {
            let top = y.saturating_sub(1) * w;
            let bottom = y.min(self.height - 1) * w;
            let a = &self.points[top..top + w];
            let b = &self.points[bottom..bottom + w];
            let sums = &mut sums[..w + 2];
            let weights = &mut weights[..w + 2];
            for x in 0..w {
                let p = a[x];
                let q = b[x];
                let u = i16::from(p.surface == Surface::Wall);
                let v = i16::from(q.surface == Surface::Wall);
                sums[x + 1] = p.height * u + q.height * v;
                weights[x + 1] = u + v;
            }
            for x in 0..=w {
                let numerator = sums[x] + sums[x + 1];
                let denominator = (weights[x] + weights[x + 1]) * UNIT;
                out[x] = f32::from(numerator) / f32::from(denominator.max(1));
            }
        }
    }
}

/// Maximum extent of a connected floor pattern inside a wall tile.
pub const REACH: usize = 12;

// Only for an interior crop. Every direction can advance the full length
// without crossing a row edge or leaving the validated input.
#[inline]
fn border_inside(data: &[Sample], stride: usize, at: usize, kind: Surface) -> bool {
    const { assert!(SIDE >= REACH && NORTH >= REACH && SOUTH >= REACH) }
    let s = stride as isize;
    for step in [-s, s, 1, -1, -s - 1, s - 1, -s + 1, s + 1] {
        let mut i = at;
        for _ in 0..REACH {
            i = i.wrapping_add_signed(step);
            let p = data[i];
            if p.surface != kind {
                return true;
            }
            if !p.floor_ink {
                break;
            }
        }
    }
    false
}

fn border(data: &[Sample], stride: usize, x: usize, y: usize, kind: Surface) -> bool {
    let rows = data.len() / stride;
    for (dx, dy) in [
        (0, -1),
        (0, 1),
        (1, 0),
        (-1, 0),
        (-1, -1),
        (-1, 1),
        (1, -1),
        (1, 1),
    ] {
        let (mut i, mut j) = (x, y);
        for _ in 0..REACH {
            i = i.wrapping_add_signed(dx);
            j = j.wrapping_add_signed(dy);
            if i >= stride || j >= rows {
                break;
            }
            let p = data[j * stride + i];
            if p.surface != kind {
                return true;
            }
            if !p.floor_ink {
                break;
            }
        }
    }
    false
}
