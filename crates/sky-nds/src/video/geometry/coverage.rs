//! Pixel centers at n + 1/2. Top and left are included, bottom and right excluded.
use super::{Fragment, HEIGHT, Polygon, Shader, Vertex, WIDTH};

pub(super) fn draw(poly: &Polygon, shader: &Shader<'_>, pixels: &mut [Fragment]) {
    if !matches!(poly.count, 3 | 4) {
        return;
    }
    let v = &poly.vertices;
    // Keep integer edge products bounded even for corrupt projected coordinates.
    if v[..poly.count]
        .iter()
        .any(|p| p.w <= 0 || p.x.unsigned_abs() > 0x100000 || p.y.unsigned_abs() > 0x100000)
    {
        return;
    }
    let wire = (poly.attr >> 16) & 31 == 0;
    if poly.count == 4 && rectangle(v, shader, pixels, wire) {
        return;
    }
    triangle([v[0], v[1], v[2]], shader, pixels, wire);
    if poly.count == 4 {
        triangle([v[0], v[2], v[3]], shader, pixels, wire);
    }
}

#[inline]
fn limit(value: i32, bound: usize) -> usize {
    ((value + 7) >> 4).clamp(0, bound as i32) as usize
}

// Fast path for orthogonal rectangles with a uniform tint, depth and affine UVs.
fn rectangle(v: &[Vertex; 4], shader: &Shader<'_>, pixels: &mut [Fragment], wire: bool) -> bool {
    let a = v[0];
    if v[1..]
        .iter()
        .any(|b| (b.w, b.z, b.color) != (a.w, a.z, a.color))
    {
        return false;
    }
    let x0 = v.iter().map(|p| p.x).min().unwrap_or(0);
    let x1 = v.iter().map(|p| p.x).max().unwrap_or(0);
    let y0 = v.iter().map(|p| p.y).min().unwrap_or(0);
    let y1 = v.iter().map(|p| p.y).max().unwrap_or(0);
    if x0 == x1 || y0 == y1 {
        return false;
    }
    let mut corner = [Vertex::default(); 4];
    let mut seen = 0;
    for &p in v {
        if (p.x != x0 && p.x != x1) || (p.y != y0 && p.y != y1) {
            return false;
        }
        let key = usize::from(p.x == x1) + 2 * usize::from(p.y == y1);
        seen |= 1 << key;
        corner[key] = p;
    }
    if seen != 15 {
        return false;
    }
    let [tl, tr, bl, br] = corner;
    let affine =
        |a: i32, b: i32, c: i32, d: i32| i64::from(a) + i64::from(d) == i64::from(b) + i64::from(c);
    if !affine(tl.s, tr.s, bl.s, br.s) || !affine(tl.t, tr.t, bl.t, br.t) {
        return false;
    }
    let left = limit(x0, WIDTH);
    let top = limit(y0, HEIGHT);
    let right = limit(x1, WIDTH);
    let bottom = limit(y1, HEIGHT);
    if left >= right || top >= bottom {
        return true;
    }
    // Additional 16 fractional bits keep texture increments constant across a row.
    let increments = |origin: i32, x: i32, y: i32| {
        let dx = ((i64::from(x) - i64::from(origin)) << 16) / i64::from(x1 - x0);
        let dy = ((i64::from(y) - i64::from(origin)) << 16) / i64::from(y1 - y0);
        let start = (i64::from(origin) << 16)
            + dx * i64::from(left as i32 * 16 + 8 - x0)
            + dy * i64::from(top as i32 * 16 + 8 - y0);
        (start, 16 * dx, 16 * dy)
    };
    let (mut row_s, dsx, dsy) = increments(tl.s, tr.s, bl.s);
    let (mut row_t, dtx, dty) = increments(tl.t, tr.t, bl.t);
    let depth = tl.z.clamp(0, 0xffffff) as u32;
    for y in top..bottom {
        let (mut s, mut t) = (row_s, row_t);
        for x in left..right {
            if !wire || x == left || x + 1 == right || y == top || y + 1 == bottom {
                shader.write(
                    &mut pixels[y * WIDTH + x],
                    depth,
                    tl.color,
                    (s >> 16) as i32,
                    (t >> 16) as i32,
                );
            }
            s += dsx;
            t += dtx;
        }
        row_s += dsy;
        row_t += dty;
    }
    true
}

#[derive(Clone, Copy)]
struct Edge {
    x: i64,
    y: i64,
    origin: i64,
    min: i64,
}
impl Edge {
    fn new(a: Vertex, b: Vertex) -> Self {
        let dx = i64::from(b.x - a.x);
        let dy = i64::from(b.y - a.y);
        Self {
            x: -dy,
            y: dx,
            origin: dy * i64::from(a.x) - dx * i64::from(a.y),
            min: i64::from(!(dy < 0 || (dy == 0 && dx > 0))),
        }
    }
    fn at(self, x: i32, y: i32) -> i64 {
        self.origin + self.x * i64::from(x) + self.y * i64::from(y)
    }
}

fn triangle(mut v: [Vertex; 3], shader: &Shader<'_>, pixels: &mut [Fragment], wire: bool) {
    let area = Edge::new(v[0], v[1]).at(v[2].x, v[2].y);
    if area == 0 {
        return;
    }
    if area < 0 {
        v.swap(1, 2);
    }
    let [a, b, c] = v;
    let left = limit(a.x.min(b.x).min(c.x), WIDTH);
    let right = limit(a.x.max(b.x).max(c.x), WIDTH);
    let top = limit(a.y.min(b.y).min(c.y), HEIGHT);
    let bottom = limit(a.y.max(b.y).max(c.y), HEIGHT);
    if left >= right || top >= bottom {
        return;
    }
    let edges = [Edge::new(b, c), Edge::new(c, a), Edge::new(a, b)];
    let inv_area = 1.0 / area.abs() as f64;
    let inv_w = v.map(|p| 1.0 / f64::from(p.w));
    for y in top..bottom {
        let mut weights = edges.map(|e| e.at(left as i32 * 16 + 8, y as i32 * 16 + 8));
        for x in left..right {
            let w = weights;
            for k in 0..3 {
                weights[k] += edges[k].x * 16;
            }
            if (0..3).any(|k| w[k] < edges[k].min) {
                continue;
            }
            if wire && (0..3).all(|k| w[k] >= 16 * edges[k].x.abs().max(edges[k].y.abs())) {
                continue;
            }
            let [u, v, r] = w.map(|a| a as f64);
            let z = (u * f64::from(a.z) + v * f64::from(b.z) + r * f64::from(c.z)) * inv_area;
            let (u, v, r) = (u * inv_w[0], v * inv_w[1], r * inv_w[2]);
            let factor = 1.0 / (u + v + r);
            let interpolate = |x: i32, y: i32, z: i32| {
                (u * f64::from(x) + v * f64::from(y) + r * f64::from(z)) * factor
            };
            let s = interpolate(a.s, b.s, c.s).floor() as i32;
            let t = interpolate(a.t, b.t, c.t).floor() as i32;
            let channel = |shift: usize| {
                let part = |p: Vertex| i32::from((p.color >> shift) & 31);
                (interpolate(part(a), part(b), part(c)).round() as u16) << shift
            };
            let color = channel(0) | channel(5) | channel(10);
            shader.write(
                &mut pixels[y * WIDTH + x],
                z.round().clamp(0.0, 16777215.0) as u32,
                color,
                s,
                t,
            );
        }
    }
}
