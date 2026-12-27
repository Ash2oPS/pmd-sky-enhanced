use super::{Error, Field, Point, Surface};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Vertex {
    pub position: [f32; 3],
    pub uv: [f32; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Cap(Surface),
    Edge {
        upper: Surface,
        lower: Surface,
        normal: [i8; 2],
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quad {
    pub face: Face,
    pub vertices: [Vertex; 4],
}

fn vertex(x: usize, y: usize, z: f32) -> Vertex {
    Vertex {
        position: [x as f32, y as f32, z],
        uv: [x as f32, y as f32],
    }
}

impl Field {
    fn at(&self, x: usize, y: usize) -> Point {
        self.points[y * self.width + x]
    }

    fn corner(&self, x: usize, y: usize) -> f32 {
        self.corners[y * (self.width + 1) + x]
    }

    /// Only merge horizontal spans. A long projected diagonal meets several
    /// shorter edges at slightly different subpixel coordinates after raster
    /// quantization, leaving pinholes even if all world vertices are coplanar.
    /// On failure no partial mesh can be submitted by the caller.
    pub fn mesh(&self, out: &mut Vec<Quad>, budget: usize) -> Result<(), Error> {
        out.clear();
        if self.points.is_empty() {
            return Err(Error::Incomplete);
        }
        if self.emit(out, budget).is_none() {
            out.clear();
            return Err(Error::GeometryLimit);
        }
        Ok(())
    }

    fn emit(&self, out: &mut Vec<Quad>, budget: usize) -> Option<()> {
        let mut push = |q| {
            if out.len() >= budget {
                return None;
            }
            out.push(q);
            Some(())
        };
        for y in 0..self.height {
            let mut x = 0;
            while x < self.width {
                let p = self.at(x, y);
                let height = |i, j| {
                    if p.surface == Surface::Wall {
                        self.corner(i, j)
                    } else {
                        p.elevation()
                    }
                };
                let start = height(x, y);
                let end = height(x, y + 1);
                let mut n = x + 1;
                while n < self.width
                    && self.at(n, y).surface == p.surface
                    && (p.surface != Surface::Wall
                        || (height(n, y) == start
                            && height(n, y + 1) == end
                            && height(n + 1, y) == start
                            && height(n + 1, y + 1) == end))
                {
                    n += 1;
                }
                push(Quad {
                    face: Face::Cap(p.surface),
                    vertices: [
                        vertex(x, y, start),
                        vertex(n, y, height(n, y)),
                        vertex(n, y + 1, height(n, y + 1)),
                        vertex(x, y + 1, end),
                    ],
                })?;
                x = n;
            }
            // Each interior transition belongs to the higher of its two
            // neighbours. A pool has a bank, never a floor across its mouth.
            for x in 0..self.width {
                let p = self.at(x, y);
                if x + 1 < self.width {
                    let r = self.at(x + 1, y);
                    if p.surface != r.surface {
                        push(self.edge([x + 1, y], [x + 1, y + 1], p, r, [1, 0]))?;
                    }
                }
                if y + 1 < self.height {
                    let b = self.at(x, y + 1);
                    if p.surface != b.surface {
                        push(self.edge([x + 1, y + 1], [x, y + 1], p, b, [0, 1]))?;
                    }
                }
            }
        }
        Some(())
    }

    fn edge(&self, a: [usize; 2], b: [usize; 2], p: Point, q: Point, n: [i8; 2]) -> Quad {
        let (hi, lo, normal) = if p.height > q.height {
            (p, q, n)
        } else {
            (q, p, [-n[0], -n[1]])
        };
        let make = |[x, y]: [usize; 2], upper: bool| {
            let z = if !upper {
                lo.elevation()
            } else if hi.surface == Surface::Wall {
                self.corner(x, y)
            } else {
                hi.elevation()
            };
            let mut v = vertex(x, y, z);
            // Sample the rock at the actual contact. The shader can fold a
            // short strip of the same material onto this edge.
            for i in 0..2 {
                v.uv[i] = (a[i] + b[i]) as f32 * 0.5 - f32::from(normal[i]) * 0.5;
            }
            v
        };
        Quad {
            face: Face::Edge {
                upper: hi.surface,
                lower: lo.surface,
                normal,
            },
            vertices: [make(a, false), make(b, false), make(b, true), make(a, true)],
        }
    }
}
