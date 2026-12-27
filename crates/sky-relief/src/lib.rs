//! Optional dungeon relief for presentation. Input is *published* terrain, never
//! actors, collision decisions, an unmasked map or a snapshot of guest memory.
//! Positions and heights are in native pixels (24 per dungeon tile).

pub mod batch;
mod mesh;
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
    previous: Vec<u8>,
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
        self.points.reserve(width * height);
        self.previous.clear();
        self.previous.resize(stride, NORTH as u8);
        self.relief.clear();
        self.relief.reserve(rows * stride);
        for (y, row) in data.chunks_exact(stride).enumerate() {
            for (d, s) in self.previous.iter_mut().zip(row) {
                *d = if s.surface == Surface::Wall {
                    d.saturating_add(1)
                } else {
                    0
                };
            }
            if y < top {
                continue;
            }
            // Only a preceding lane can be occluded at zero camera bearing.
            // A lateral path is not a height constraint on the adjacent wall.
            for &d in &self.previous {
                self.relief.push(if d == 0 {
                    i16::MAX
                } else {
                    Surface::Wall.level(d - 1)
                });
            }
        }
        // Bound the change between neighbouring wall columns. The reverse
        // sweep prevents a vertical fold where a new column starts at a bend.
        for line in self.relief.chunks_exact_mut(stride) {
            for x in 1..stride {
                if line[x] != i16::MAX {
                    line[x] = line[x].min(line[x - 1].saturating_add(26));
                }
            }
            for x in (0..stride - 1).rev() {
                if line[x] != i16::MAX {
                    line[x] = line[x].min(line[x + 1].saturating_add(26));
                }
            }
        }
        for i in (0..self.relief.len() - stride).rev() {
            if self.relief[i] != i16::MAX {
                self.relief[i] = self.relief[i].min(self.relief[i + stride].saturating_add(14));
            }
        }
        for y in top..height + top {
            let row = &data[y * stride..][..stride];
            for x in left..width + left {
                let s = row[x];
                let surface = if s.floor_ink && border(data, stride, x, y, s.surface) {
                    Surface::Floor
                } else {
                    s.surface
                };
                let height = if surface == Surface::Wall {
                    self.relief[(y - top) * stride + x]
                } else {
                    surface.level(0)
                };
                self.points.push(Point {
                    surface,
                    height,
                    encoded_height: ((height + 32 * UNIT + UNIT / 2) / UNIT) as u8,
                });
            }
        }
        self.width = width;
        self.height = height;
        self.join_corners();
        Ok(())
    }

    // Sum two vertical neighbours once, then slide one column to the right.
    // Faces and edges share the same four-way height, including the boundary.
    fn join_corners(&mut self) {
        self.corners.clear();
        self.corners.reserve((self.width + 1) * (self.height + 1));
        for y in 0..=self.height {
            let top = y.saturating_sub(1) * self.width;
            let bottom = y.min(self.height - 1) * self.width;
            let (mut prev, mut count) = (0, 0);
            for x in 0..=self.width {
                let (mut sum, mut n) = (0, 0);
                if x < self.width {
                    for p in [self.points[top + x], self.points[bottom + x]] {
                        if p.surface == Surface::Wall {
                            sum += p.height;
                            n += 1;
                        }
                    }
                }
                let h = f32::from(prev + sum) / f32::from(((count + n) * UNIT).max(1));
                self.corners.push(h);
                (prev, count) = (sum, n);
            }
        }
    }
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
        for _ in 0..12 {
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
