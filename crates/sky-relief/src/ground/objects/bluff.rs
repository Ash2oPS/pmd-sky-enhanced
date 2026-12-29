//! Both sea cliffs. Coordinates are in the day painting. The night home
//! has the same architecture with a longer expanse of sea to its west.
use super::{Map, Model, Paint};
use core::f32::consts::{PI, TAU};

mod crags;
mod foliage;
mod headland;
mod home;
#[cfg(test)]
mod tests;

type Point = [f32; 3];
type Tint = [i32; 2];

pub(super) fn supports(id: u16, size: (u16, u16)) -> bool {
    matches!(
        (id, size),
        (218..=221, (504, 384)) | (222, (528, 384)) | (223, (744, 384))
    )
}

fn offset(map: &Map<'_>) -> i32 {
    if map.id == 223 { 216 } else { 0 }
}

pub(super) fn build(m: &mut Model, map: &Map<'_>) {
    let mut scene = Scene {
        m,
        map,
        dx: offset(map),
    };
    crags::build(&mut scene);
    if map.id >= 222 {
        home::build(&mut scene)
    } else {
        headland::build(&mut scene)
    }
}

pub(super) fn floor(map: &Map<'_>, x: i32, y: i32) -> Option<u8> {
    let u = x - offset(map);
    let room = map.id >= 222;
    let left = if room { 145 } else { 149 };
    let (near, far) = crags::limits(room, u);
    if u < left || y < near || y >= far {
        // The floor is sampled at integer texels but the crest crosses
        // them diagonally. Retain the painted rim on both sides of it.
        if u >= left && y >= far && y < far + 5 {
            return None;
        }
        // Extend the distant sea behind the free-standing cliff edges.
        // Leave the original horizon alone outside their parallax margin.
        let (start, end) = if room { (44, 326) } else { (145, 311) };
        if u < start {
            return None;
        }
        if (u < end || !room && y < near) && !crags::water(room, map.ink(x, y)) {
            let back = map.back(x, y);
            return Some(if crags::water(room, back) {
                back
            } else {
                map.ink(8 + x % 36, y)
            });
        }
        return None;
    }
    if room {
        home::floor(u, y).map(|[a, b]| map.ink(a + offset(map), b))
    } else if u < 224 && y < near + 5 && crags::water(false, map.ink(x, y)) {
        // The last few pixels of the sandy path cut into the horizon.
        Some(map.ink(183 + (x & 3), 128 + (y & 3)))
    } else {
        headland::floor(u, y).map(|[a, b]| map.ink(a, b))
    }
}

struct Scene<'a, 'b> {
    m: &'a mut Model,
    map: &'a Map<'b>,
    dx: i32,
}

impl Scene<'_, '_> {
    fn ink(&self, [x, y]: Tint) -> u8 {
        self.map.ink(x + self.dx, y)
    }
    fn face(&mut self, mut points: [Point; 4], mut paint: Paint) {
        if self.dx != 0 {
            for p in &mut points {
                p[0] += self.dx as f32
            }
            if let Paint::Texture(uv) | Paint::Cutout(uv) = &mut paint {
                for p in uv {
                    p[0] += self.dx as f32
                }
            }
        }
        self.m.quad(points, paint);
    }
    fn quad(&mut self, q: [Point; 4], k: u8) {
        self.face(q, Paint::Ink(k))
    }
    fn tri(&mut self, [a, b, c]: [Point; 3], k: u8) {
        self.quad([a, b, c, c], k)
    }

    fn pole(&mut self, a: Point, b: Point, r: f32, s: f32, sides: usize, color: u8) {
        let [x, y, z] = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let h = x.hypot(y);
        let len = h.hypot(z);
        let (u, v) = if h > 0.001 {
            (
                [-y / h, x / h, 0.],
                [-z * x / (h * len), -z * y / (h * len), h / len],
            )
        } else {
            ([1., 0., 0.], [0., 1., 0.])
        };
        let ends = |i| {
            let (sn, cs) = (TAU * (i % sides) as f32 / sides as f32).sin_cos();
            let at = |p: Point, r| std::array::from_fn(|j| p[j] + r * (cs * u[j] + sn * v[j]));
            [at(a, r), at(b, s)]
        };
        let mut last = ends(0);
        for i in 1..=sides {
            let next = ends(i);
            self.quad([last[0], next[0], next[1], last[1]], color);
            last = next;
        }
    }

    fn slab(&mut self, [x, y, z]: Point, [w, d, h]: Point, ink: u8) {
        let rim = [
            [x - w, y - d, z],
            [x + w, y - d, z],
            [x + w, y + d, z],
            [x - w, y + d, z],
        ];
        let top = rim.map(|[a, b, c]| [a, b, c + h]);
        self.quad(top, ink);
        for i in 0..4 {
            let j = (i + 1) % 4;
            self.quad([rim[i], rim[j], top[j], top[i]], ink);
        }
    }

    fn disk(&mut self, [x, y, z]: Point, rx: f32, ry: f32, n: usize, k: u8) {
        let rim = |i| {
            let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
            [x + rx * c, y + ry * s, z]
        };
        // Pair opposite edges. A centre fan would double the work for
        // a planar lid and leave a cluster of tiny triangles in its middle.
        for i in 0..n / 2 - 1 {
            self.quad([rim(i), rim(i + 1), rim(n - 2 - i), rim(n - 1 - i)], k);
        }
        if !n.is_multiple_of(2) {
            self.tri([rim(n / 2 - 1), rim(n / 2), rim(n / 2 + 1)], k);
        }
    }

    fn rock(&mut self, [x, y, z]: Point, [rx, ry, h]: Point, palette: [u8; 4]) {
        let phase = x * 0.473 + y * 0.218;
        let edge = |i| {
            let angle = phase + TAU * (i % 7) as f32 / 7.;
            let (s, c) = angle.sin_cos();
            let r = 1. + 0.15 * (angle * 3.).sin();
            let a = r * rx * c;
            let b = r * ry * s;
            let cap = h * (0.78 + 0.12 * (angle * 2.).cos());
            [
                [x + a * 0.94, y + b * 0.94, z - 0.6],
                [x + a, y + b, z + cap * 0.43],
                [x + a * 0.58 + rx * 0.12, y + b * 0.62, z + cap],
            ]
        };
        let mut a = edge(0);
        for i in 1..=7 {
            let b = edge(i);
            self.quad([a[0], b[0], b[1], a[1]], palette[i % 2]);
            self.quad(
                [a[1], b[1], b[2], a[2]],
                palette[1 + usize::from(i % 3 != 0)],
            );
            let light = a[2][1] + b[2][1] < y * 2. - ry * 0.4;
            self.tri(
                [a[2], b[2], [x + rx * 0.19, y - ry * 0.12, z + h]],
                palette[2 + usize::from(light)],
            );
            a = b;
        }
    }
}

// For painted cliff faces, uv is the desired position in the frontal view.
// Move the point along the viewing direction before adding the local bevel.
fn project([u, v]: [f32; 2], z: f32) -> Point {
    [u - 0.098 * z, v + 0.729325 * z, z]
}
