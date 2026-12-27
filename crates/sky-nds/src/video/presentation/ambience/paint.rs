//! Light is accumulated at the native art scale. The optional projected
//! renderer reuses two spare bit ranges in the existing metadata plane.
//! No extra surface, sampler, framebuffer, geometry or JNI transfer.
use super::{Atmosphere, DisplayList, Emitter, Pt, Style, U, occlusion};
use sky_relief::batch::{HEIGHT, LEFT, STRIDE, TINT, TOP, WIDTH};

impl Atmosphere {
    pub(super) fn light(&mut self, src: Pt, gain: u8, channel: usize) {
        if gain == 0 || !self.grid.free(src.cell()) {
            return;
        }
        let visibility = occlusion::by_rows(&self.grid, src, &self.tables);
        let Pt(left, top) = src.delta(self.crop.origin).at(-U, -U);
        let stride = self.crop.stride;
        let first = (-left).max(0);
        let end = (stride as i32 - left).min(2 * U + 1);
        if first >= end {
            return;
        }
        let crop = (1u128 << end) - (1u128 << first);
        for (i, &mask) in visibility.iter().enumerate() {
            let y = (top + i as i32) as usize;
            if y >= self.crop.height {
                continue;
            }
            let mut bits = mask & crop;
            while bits != 0 {
                let x = bits.trailing_zeros();
                let len = (bits >> x).trailing_ones() as usize;
                let start = y * stride + (left + x as i32) as usize;
                let weights = &self.tables.falloff[i][x as usize..][..len];
                for (dst, &power) in self.field[start..start + len].iter_mut().zip(weights) {
                    let add = ((u16::from(power) * u16::from(gain) + 128) >> 8) as u8;
                    dst[channel] = dst[channel].saturating_add(add);
                }
                bits &= !(((1u128 << len) - 1) << x);
            }
        }
        self.lamps.push(Emitter {
            pos: src,
            visibility,
            gain,
        });
    }

    pub(super) fn glint(&mut self, p: Pt, ch: usize, energy: i32, r: i32) {
        if energy <= 0 || !self.grid.free(p.cell()) {
            return;
        }
        let Pt(cx, cy) = p.delta(self.crop.origin);
        let limit = (r + 1) * (r + 1);
        for j in -r..=r {
            let y = (cy + j) as usize;
            if y >= self.crop.height {
                continue;
            }
            for i in -r..=r {
                let x = (cx + i) as usize;
                if x >= self.crop.stride {
                    continue;
                }
                let d = i * i + j * j;
                if d >= limit || !self.grid.free(p.at(i, j).cell()) {
                    continue;
                }
                if i != 0
                    && j != 0
                    && (!self.grid.free(p.at(i, 0).cell()) || !self.grid.free(p.at(0, j).cell()))
                {
                    continue;
                }
                let k = if d == 0 {
                    energy
                } else {
                    energy * (limit - d) * (limit - d) / (4 * limit * limit)
                };
                let dst = &mut self.field[y * self.crop.stride + x][ch];
                *dst = dst.saturating_add(k.min(255) as u8);
            }
        }
    }

    fn row(&self, p: Pt, width: usize) -> &[[u8; 2]] {
        let Pt(x, y) = p.delta(self.crop.origin);
        let i = y as usize * self.crop.stride + x as usize;
        &self.field[i..i + width]
    }

    pub(in super::super) fn project(&self, atlas: &mut [u32]) {
        let Some(style) = self.style else { return };
        let swatch = STRIDE * TINT + 3;
        atlas[swatch..swatch + 3].copy_from_slice(&[
            0xff000000 | style.sky,
            style.color[0],
            style.color[1],
        ]);
        self.project_bursts(atlas);
        for j in 0..HEIGHT {
            let at = (HEIGHT + j) * STRIDE;
            let src = self.row(self.camera.at(-(LEFT as i32), j as i32 - TOP as i32), WIDTH);
            for (dst, &[key, fill]) in atlas[at..at + WIDTH].iter_mut().zip(src) {
                // In little-endian RGBA, R is the shadow. G[0..3] is
                // the surface, B[7] the veil and A the overlaid map.
                // G[3..8] and B[0] carry key. B[1..7] carries fill.
                let a = (u32::from(key) + 2).min(255) >> 2;
                let b = (u32::from(fill) + 2).min(255) >> 2;
                *dst = (*dst & 0xff8007ff)
                    | if *dst & 0x800000 == 0 {
                        (a << 11) | (b << 17)
                    } else {
                        0
                    };
            }
        }
    }

    fn backdrop(&self, list: &mut DisplayList, style: Style) {
        let (u, v) = list.view.native_offset();
        let width = list.view.source_width();
        let tone = Tone::new(style);
        for j in 0..list.view.source_height() {
            let at = j * list.width;
            let dst = &mut list.pixels[at..at + width];
            let tags = &list.occupied[at..at + width];
            let src = self.row(self.camera.at(-(u as i32), j as i32 - v as i32), width);
            for ((p, &tag), &flux) in dst.iter_mut().zip(tags).zip(src) {
                if tag == 3 && *p >> 24 == 255 {
                    *p = tone.apply(*p, flux);
                }
            }
        }
        self.paint_bursts(list);
    }
}

// 8-bit tone curves and two small colour ramps. The work per pixel in
// the common, unlit spans is just the three channel lookups.
struct Tone {
    curves: [[u32; 256]; 3],
    ramps: [[u32; 256]; 2],
}
impl Tone {
    fn new(style: Style) -> Self {
        let mut curves = [[0; 256]; 3];
        let mut ramps = [[0; 256]; 2];
        for (c, curve) in curves.iter_mut().enumerate() {
            let shift = c * 8;
            let sky = (style.sky >> shift) & 255;
            for (k, v) in curve.iter_mut().enumerate() {
                let rgb = (sky * k as u32 + (255 - sky) * [36, 16, 14][c] + 127) / 255;
                *v = rgb << shift;
            }
        }
        for (ramp, color) in ramps.iter_mut().zip(style.color) {
            for (k, v) in ramp.iter_mut().enumerate() {
                let k = k as u32;
                let part = |shift: u32| {
                    ((((color >> shift) & 255) * k + 127) / 255 + k.saturating_sub(183) * 2)
                        .min(255)
                };
                *v = part(16) << 20 | part(8) << 10 | part(0);
            }
        }
        Self { curves, ramps }
    }

    #[inline]
    fn apply(&self, p: u32, [a, b]: [u8; 2]) -> u32 {
        let [blue, green, red, _] = p.to_le_bytes().map(usize::from);
        let base = self.curves[2][red] | self.curves[1][green] | self.curves[0][blue];
        if a | b == 0 {
            return 0xff000000 | base;
        }
        let light = self.ramps[0][a as usize] + self.ramps[1][b as usize];
        let add = |s: u32, k: u32| {
            let v = (((light >> k) & 1023) * (80 + ((p >> s) & 255))) >> 8;
            let start = (base >> s) & 255;
            let v = v + start;
            if v <= 204 {
                return v << s;
            }
            let knee = start.max(204);
            let d = v.saturating_sub(knee);
            (v.min(knee) + d * (255 - knee) / (d + 256 - knee)) << s
        };
        0xff000000 | add(16, 20) | add(8, 10) | add(0, 0)
    }
}

impl DisplayList {
    pub(in super::super) fn paint_atmosphere(&mut self) {
        if let Some(light) = self.ambience.take() {
            if let Some(style) = light.style {
                light.backdrop(self, style);
            }
            self.ambience = Some(light);
        }
    }
}
