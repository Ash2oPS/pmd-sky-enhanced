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
        let w = self.width;
        for y in 0..self.height {
            let at = y * w;
            let col = y * (w + 1);
            let row = &self.points[at..at + w];
            // Repeating the final row emits no edge beyond the viewport.
            let below = if y + 1 < self.height {
                &self.points[at + w..at + 2 * w]
            } else {
                row
            };
            let upper = &self.corners[col..col + w + 1];
            let lower = &self.corners[col + w + 1..col + 2 * (w + 1)];
            let mut x = 0;
            while x < w {
                let p = row[x];
                let mut n = x + 1;
                let [z0, z1, z2, z3] = if p.surface == Surface::Wall {
                    let top = upper[x];
                    let bottom = lower[x];
                    // Once the first column is flat across x, every appended
                    // column need only prove its two new corners.
                    if upper[n] == top && lower[n] == bottom {
                        while n < w
                            && row[n].surface == Surface::Wall
                            && upper[n + 1] == top
                            && lower[n + 1] == bottom
                        {
                            n += 1;
                        }
                    }
                    [top, upper[n], lower[n], bottom]
                } else {
                    while n < w && row[n].surface == p.surface {
                        n += 1;
                    }
                    [p.elevation(); 4]
                };
                push(Quad {
                    face: Face::Cap(p.surface),
                    vertices: [
                        vertex(x, y, z0),
                        vertex(n, y, z1),
                        vertex(n, y + 1, z2),
                        vertex(x, y + 1, z3),
                    ],
                })?;
                x = n;
            }
            // Keep the original edge order, right then down at each pixel.
            for x in 0..w {
                let p = row[x];
                if x + 1 < w && p.surface != row[x + 1].surface {
                    push(self.edge([x + 1, y], [x + 1, y + 1], p, row[x + 1], [1, 0]))?;
                }
                if p.surface != below[x].surface {
                    push(self.edge([x + 1, y + 1], [x, y + 1], p, below[x], [0, 1]))?;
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
