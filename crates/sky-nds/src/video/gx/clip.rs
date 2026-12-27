//! Homogeneous clipping before the perspective divide. A convex quad gains
//! at most one corner per clipping plane. Reject malformed, non-convex overflow.

use super::{POLYGON_LIMIT, Polygon, Vertex};

const VERTEX_LIMIT: usize = 6144;
const MAX_CORNERS: usize = 12;
const FAR: u8 = 1 << 5;

#[derive(Clone, Copy, Default)]
pub(super) struct Corner {
    pub pos: [i32; 4],
    pub uv: [i32; 2],
    pub color: u16,
}

impl Corner {
    #[inline]
    fn distance(self, plane: usize) -> i64 {
        let w = i64::from(self.pos[3]);
        if plane == 6 {
            return w - 1;
        }
        let axis = i64::from(self.pos[plane / 2]);
        if plane & 1 == 0 { w + axis } else { w - axis }
    }

    pub fn outcode(self) -> u8 {
        let [x, y, z, w] = self.pos.map(i64::from);
        u8::from(x < -w)
            | (u8::from(x > w) << 1)
            | (u8::from(y < -w) << 2)
            | (u8::from(y > w) << 3)
            | (u8::from(z < -w) << 4)
            | (u8::from(z > w) << 5)
            | (u8::from(w <= 0) << 6)
    }

    fn crossing(self, other: Self, a: i64, b: i64) -> Self {
        // Only strictly opposite signs reach this interpolation. Wide products
        // cover the entire range of guest-supplied signed clip coordinates.
        let interpolate = |x: i32, y: i32| {
            let weighted = i128::from(y) * i128::from(a) - i128::from(x) * i128::from(b);
            (weighted / i128::from(a - b)) as i32
        };
        let mut color = 0;
        for shift in [0, 5, 10] {
            let channel = |rgb: u16| i32::from((rgb >> shift) & 31_u16);
            color |= (interpolate(channel(self.color), channel(other.color)) as u16) << shift;
        }
        Self {
            pos: std::array::from_fn(|i| interpolate(self.pos[i], other.pos[i])),
            uv: std::array::from_fn(|i| interpolate(self.uv[i], other.uv[i])),
            color,
        }
    }

    fn project(self, viewport: u32) -> Vertex {
        let [left, bottom, right, top] = viewport.to_le_bytes();
        let width = i64::from(right.wrapping_sub(left)) + 1;
        let height = i64::from(top.wrapping_sub(bottom)) + 1;
        let [x, y, z, w] = self.pos.map(i64::from);
        let x = i64::from(left) * 16 + (x + w) * width * 8 / w;
        let y = (191 - i64::from(top)) * 16 + (w - y) * height * 8 / w;
        let depth = ((z + w) * 0x80_0000 / w).clamp(0, 0xff_ffff);
        Vertex {
            x: x as i32,
            y: y as i32,
            z: depth as i32,
            w: w as i32,
            s: self.uv[0],
            t: self.uv[1],
            color: self.color,
        }
    }
}

pub(super) struct List {
    pub polys: Vec<Polygon>,
    pub vertices: usize,
}

impl Default for List {
    fn default() -> Self {
        Self {
            polys: Vec::with_capacity(POLYGON_LIMIT),
            vertices: 0,
        }
    }
}

impl List {
    /// Returns true if an unclipped strip can reuse the last two corners.
    pub fn add(
        &mut self,
        input: &[Corner],
        shared: bool,
        viewport: u32,
        mut poly: Polygon,
    ) -> bool {
        let mut any = 0;
        let mut all = 0x7f;
        for point in input {
            let outside = point.outcode();
            any |= outside;
            all &= outside;
        }
        if all != 0 || (any & FAR != 0 && poly.attr & (1 << 12) == 0) {
            return false;
        }
        if any == 0 {
            poly.count = input.len();
            for (dest, point) in poly.vertices.iter_mut().zip(input) {
                *dest = point.project(viewport);
            }
            let cost = input.len() - if shared { 2 } else { 0 };
            if self.polys.len() == POLYGON_LIMIT
                || self.vertices + cost > VERTEX_LIMIT
                || !visible(&poly.vertices[..input.len()], poly.attr)
            {
                return false;
            }
            self.vertices += cost;
            self.polys.push(poly);
            true
        } else {
            self.add_clipped(input, any, viewport, poly);
            false
        }
    }

    fn add_clipped(&mut self, input: &[Corner], planes: u8, viewport: u32, mut poly: Polygon) {
        let mut a = [Corner::default(); MAX_CORNERS];
        let mut b = a;
        let mut len = input.len();
        a[..len].copy_from_slice(input);
        for plane in 0..7 {
            if planes & (1 << plane) == 0 {
                continue;
            }
            let mut last = a[len - 1];
            let mut distance = last.distance(plane);
            let mut used = 0;
            for &point in &a[..len] {
                let next = point.distance(plane);
                if (next < 0 && distance > 0) || (next > 0 && distance < 0) {
                    if used == MAX_CORNERS {
                        return;
                    }
                    b[used] = last.crossing(point, distance, next);
                    used += 1;
                }
                if next >= 0 {
                    if used == MAX_CORNERS {
                        return;
                    }
                    b[used] = point;
                    used += 1;
                }
                last = point;
                distance = next;
            }
            if used < 3 {
                return;
            }
            len = used;
            std::mem::swap(&mut a, &mut b);
        }
        let cost = if len <= 4 { 1 } else { len - 2 };
        if self.polys.len() + cost > POLYGON_LIMIT || self.vertices + len > VERTEX_LIMIT {
            return;
        }
        let mut vertices = [Vertex::default(); MAX_CORNERS];
        for (dest, point) in vertices.iter_mut().zip(&a[..len]) {
            if point.pos[3] <= 0 {
                return;
            }
            *dest = point.project(viewport);
        }
        if !visible(&vertices[..len], poly.attr) {
            return;
        }
        self.vertices += len;
        if len <= 4 {
            poly.count = len;
            poly.vertices[..len].copy_from_slice(&vertices[..len]);
            self.polys.push(poly);
        } else {
            poly.count = 3;
            poly.vertices[0] = vertices[0];
            for i in 1..len - 1 {
                poly.vertices[1] = vertices[i];
                poly.vertices[2] = vertices[i + 1];
                self.polys.push(poly);
            }
        }
    }
}

fn visible(vertices: &[Vertex], attr: u32) -> bool {
    if attr & 0xc0 == 0xc0 {
        return true;
    }
    let mut previous = vertices[vertices.len() - 1];
    let mut area = 0_i64;
    for &vertex in vertices {
        area += i64::from(previous.x) * i64::from(vertex.y)
            - i64::from(previous.y) * i64::from(vertex.x);
        previous = vertex;
    }
    // Screen Y runs downward. A front face has a negative signed area.
    area == 0 || (area < 0 && attr & 0x80 != 0) || (area > 0 && attr & 0x40 != 0)
}
