//! Bake the cast shadows once in map space. The native palette, moving
//! actors and game time do not determine the size or shape of the shadow.
use super::{Face, Map, Point, number};

#[derive(Default)]
pub(super) struct Light {
    pitch: usize,
    rows: usize,
    sun: [f32; 2],
    z: Vec<u8>,
    shade: Vec<u8>,
}

impl Light {
    pub(super) fn row(&self, y: usize) -> &[u8] {
        &self.shade[(y / 2) * self.pitch..][..self.pitch]
    }

    pub(super) fn bake(&mut self, map: &Map<'_>, faces: &mut [Face]) {
        self.pitch = map.width as usize / 2;
        self.rows = map.height as usize / 2;
        self.sun = match map.id {
            11 | 12 => [-0.20, 0.92],
            201..=206 => [0.23, 0.20],
            224..=226 => [0.26, 0.34],
            _ => [0.37, 0.52],
        };
        let count = self.pitch * self.rows;
        self.z.clear();
        self.z.resize(count, 0);
        self.shade.resize(count, 0);
        for f in faces.iter() {
            // The walls use a separate interior light. Only the attached
            // props and the free-standing furniture cast on the floor.
            if (f.words[4] >> 24) & 15 == 7 {
                continue;
            }
            let p = f.points().map(|pos| self.project(pos));
            self.cover(map, f, &p, [0, 1, 2]);
            self.cover(map, f, &p, [0, 2, 3]);
        }
        // Per-corner visibility also shades the underside of an awning,
        // its posts, and the exposed breaks between neighbouring stones.
        for f in faces {
            if (f.words[4] >> 24) & 15 == 7 {
                continue;
            }
            for (i, p) in f.points().into_iter().enumerate() {
                let [x, y, z] = self.project(p);
                let mut covered = 0;
                for u in [(x - 0.8).floor() as i32, x as i32, (x + 0.8) as i32] {
                    for v in [(y - 0.8).floor() as i32, y as i32, (y + 0.8) as i32] {
                        if (0..self.pitch as i32).contains(&u)
                            && (0..self.rows as i32).contains(&v)
                            && f32::from(self.z[v as usize * self.pitch + u as usize]) > z + 5.0
                        {
                            covered += 1;
                        }
                    }
                }
                f.words[4 + i] |= ((covered * 15 + 4) / 9) << 28;
            }
        }
        // No face needs depth after the corner pass. Convert each sample
        // once and reuse it for the nine neighbouring filter taps.
        for sample in &mut self.z {
            let z = u16::from(*sample);
            let value = z.min(4) * 29 + z.min(25) * 5;
            // High timbers receive diffuse light from both windows.
            *sample = if matches!(map.id, 201..=206) {
                (value * (192 - z.saturating_sub(14).min(168)) / 192) as u8
            } else {
                value as u8
            };
        }
        let opacity = |i: usize| u16::from(self.z[i]);
        for y in 0..self.rows {
            let at = y * self.pitch;
            let above = at.saturating_sub(self.pitch);
            let below = (at + self.pitch).min(count - self.pitch);
            for x in 0..self.pitch {
                let left = x.saturating_sub(1);
                let right = (x + 1).min(self.pitch - 1);
                let line = |start: usize| {
                    opacity(start + left) + 2 * opacity(start + x) + opacity(start + right)
                };
                self.shade[at + x] = ((line(above) + 2 * line(at) + line(below) + 8) / 16) as u8;
            }
        }
        // The tall cliff casts a visibly softer shadow on the sand than
        // the debris at its foot. Reuse the depth scratch after baking.
        if matches!(map.id, 11 | 12 | 218..=226) {
            let passes = if matches!(map.id, 11 | 12) { 2 } else { 1 };
            for _ in 0..passes {
                for (src, dst) in self
                    .shade
                    .chunks_exact(self.pitch)
                    .zip(self.z.chunks_exact_mut(self.pitch))
                {
                    for (x, k) in dst.iter_mut().enumerate() {
                        let at = |n: usize| u16::from(src[n.min(self.pitch - 1)]);
                        *k = ((at(x.saturating_sub(2))
                            + 4 * at(x.saturating_sub(1))
                            + 6 * at(x)
                            + 4 * at(x + 1)
                            + at(x + 2)
                            + 8)
                            / 16) as u8;
                    }
                }
                for (y, dst) in self.shade.chunks_exact_mut(self.pitch).enumerate() {
                    for (x, k) in dst.iter_mut().enumerate() {
                        let at =
                            |n: usize| u16::from(self.z[n.min(self.rows - 1) * self.pitch + x]);
                        *k = ((at(y.saturating_sub(2))
                            + 4 * at(y.saturating_sub(1))
                            + 6 * at(y)
                            + 4 * at(y + 1)
                            + at(y + 2)
                            + 8)
                            / 16) as u8;
                    }
                }
            }
        }
    }

    fn project(&self, [x, y, z]: Point) -> Point {
        [(x + self.sun[0] * z) * 0.5, (y + self.sun[1] * z) * 0.5, z]
    }

    fn cover(&mut self, map: &Map<'_>, face: &Face, p: &[Point; 4], ids: [usize; 3]) {
        let [a, b, c] = ids.map(|i| p[i]);
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let ex = c[0] - a[0];
        let ey = c[1] - a[1];
        let area = dx * ey - dy * ex;
        if area.abs() < 0.001 {
            return;
        }
        let inv = area.recip();
        let bounds = |k: usize, n: usize| {
            let lo = a[k].min(b[k]).min(c[k]).max(0.) as usize;
            let hi = (a[k].max(b[k]).max(c[k]).ceil().max(0.) as usize).min(n);
            lo..hi
        };
        let cols = bounds(0, self.pitch);
        let mask = (face.words[4] >> 24) & 15 == 4;
        let uv = ids.map(|i| face.words[i + 8]);
        for y in bounds(1, self.rows) {
            let t = y as f32 + 0.5 - a[1];
            for x in cols.clone() {
                let s = x as f32 + 0.5 - a[0];
                let v = (s * ey - t * ex) * inv;
                let w = (t * dx - s * dy) * inv;
                let u = 1. - v - w;
                if u.min(v).min(w) < -0.0001 {
                    continue;
                }
                if mask {
                    let coord = |q: [f32; 3]| (u * q[0] + v * q[1] + w * q[2]).floor() as i32;
                    if map.front(coord(uv.map(number)), coord(uv.map(|n| number(n >> 16)))) == 0 {
                        continue;
                    }
                }
                let z = u * a[2] + v * b[2] + w * c[2];
                let at = &mut self.z[y * self.pitch + x];
                *at = (*at).max(z.round() as u8);
            }
        }
    }
}
