//! Light is accumulated at the native art scale. The optional projected
//! renderer reuses two spare bit ranges in the existing metadata plane.
//! The modern terrain pass uses these bits for distances instead of halos.
use super::{Atmosphere, DisplayList, Emitter, Pt, Style, U, occlusion};
use sky_relief::batch::{HEIGHT, LEFT, STRIDE, TINT, TOP, WIDTH};

impl Atmosphere {
    // The guest has already darkened pixels outside its visibility mask.
    // Match that value from the inside without ever brightening hidden ink.
    fn feather(&self, p: Pt, color: u32, native_floor: bool) -> u32 {
        let level = u32::from(self.grid.level(p));
        // A few native floor texels sit between the rounded-down guest
        // radius and the actual veil. They do not have a GX veil owner.
        if level == 255 || (level == 0 && !native_floor) {
            return color;
        }
        let channel = |s: u32| {
            let rgb = color >> s & 255;
            let dark = ((rgb >> 3) * 15) >> 5;
            let back = (dark << 3) | (dark >> 2);
            ((back * (255 - level) + rgb * level + 127) / 255) << s
        };
        color & 0xff000000 | channel(16) | channel(8) | channel(0)
    }

    pub(super) fn light(&mut self, src: Pt, gain: u8, channel: usize) {
        if gain == 0 || !self.grid.open(src) {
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
            burst: None,
        });
    }

    pub(super) fn glint(&mut self, p: Pt, ch: usize, energy: i32, r: i32) {
        if energy <= 0 || !self.grid.open(p) {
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
                if d >= limit || !occlusion::clear(&self.grid, p, Pt(i, j)) {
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
        self.project_terrain(atlas, false);
    }

    pub(in super::super) fn has_study(&self) -> bool {
        self.particles && self.style.is_some()
    }

    pub(in super::super) fn project_terrain(&self, atlas: &mut [u32], study: bool) {
        let Some(style) = self.style else { return };
        let swatch = STRIDE * TINT + 3;
        atlas[swatch..swatch + 3].copy_from_slice(&[
            0xff000000 | style.sky,
            style.color[0],
            style.color[1],
        ]);
        self.project_bursts(atlas);
        let veil = self.grid.has_veil();
        if study && !veil {
            return;
        }
        for j in 0..HEIGHT {
            let at = (HEIGHT + j) * STRIDE;
            let origin = self.camera.at(-(LEFT as i32), j as i32 - TOP as i32);
            if veil {
                for (i, p) in atlas[j * STRIDE..j * STRIDE + WIDTH].iter_mut().enumerate() {
                    *p = self.feather(origin.at(i as i32, 0), *p, false);
                }
            }
            if study {
                continue;
            }
            let src = self.row(origin, WIDTH);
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
        let veil = self.grid.has_veil();
        for j in 0..list.view.source_height() {
            let at = j * list.width;
            let dst = &mut list.pixels[at..at + width];
            let tags = &list.occupied[at..at + width];
            let origin = self.camera.at(-(u as i32), j as i32 - v as i32);
            let src = self.row(origin, width);
            for (i, ((p, &tag), &flux)) in dst.iter_mut().zip(tags).zip(src).enumerate() {
                if tag == 3 && *p >> 24 == 255 {
                    if veil {
                        let native = (u..u + 256).contains(&i) && (v..v + 192).contains(&j);
                        *p = self.feather(origin.at(i as i32, 0), *p, native);
                    }
                    *p = tone.apply(*p, flux);
                }
            }
        }
        self.paint_bursts(list);
        self.paint_bodies(list, style);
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
                // Preserve the material hue in bright pools. Only the
                // particle core receives a small neutral highlight.
                let k = k as u32;
                let direct = (k * 3 + 2) / 4;
                let highlight = k.saturating_sub(183) / 3;
                let part = |shift: u32| (((color >> shift) & 255) * direct + 127) / 255 + highlight;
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
    fn limit_light(&mut self) {
        if self.brightness & 31 == 0 {
            return;
        }
        let (low, high) = super::super::stage::channel_limits(self.brightness);
        let rows = self.view.source_height();
        let (world, rest) = self.pixels[..self.width * self.height].split_at_mut(self.width * rows);
        // The intermediate 192 rows hold the native HUD and window mask.
        // Their straight alpha and unmixed colours belong to the overlay.
        let actors = &mut rest[self.width * super::super::HEIGHT..];
        for p in world.iter_mut().chain(actors) {
            let [b, g, r, a] = p.to_le_bytes();
            if a != 0 {
                *p = u32::from_le_bytes([
                    b.clamp(low, high),
                    g.clamp(low, high),
                    r.clamp(low, high),
                    a,
                ]);
            }
        }
    }

    pub(in super::super) fn paint_atmosphere(&mut self) {
        if let Some(light) = self.ambience.take() {
            if let Some(style) = light.style {
                light.backdrop(self, style);
                self.limit_light();
            }
            self.ambience = Some(light);
        }
    }
}

#[test]
fn lighting_respects_master_fades_without_reapplying_them_to_native_ink() {
    let mut list = DisplayList::new();
    list.width = 3;
    list.view.margin = 1;
    list.height = list.view.source_height() + super::super::HEIGHT + 1;
    let sprite = list.width * (list.height - 1);
    for (master, expected) in [(0x8008, 0xa6828000), (0x4008, 0xa6ff807d), (0, 0xa6ff8000)] {
        list.brightness = master;
        list.pixels[..sprite + 3].fill(0xa6ff8000);
        list.pixels[1] = 0;
        list.limit_light();
        assert_eq!(list.pixels[0], expected);
        assert_eq!(list.pixels[1], 0);
        assert_eq!(list.pixels[6], 0xa6ff8000);
        assert_eq!(list.pixels[sprite], expected);
    }
}

#[test]
fn rounding_at_the_corridor_edge_never_leaves_a_bright_pinpoint() {
    use crate::world::dungeon::terrain::Sight;
    let mut a = Atmosphere::new(false);
    a.grid.sight = Some(Sight::corridor((0, 0)));
    let floor = 0xff5a4263;
    let dark = super::super::layers::dimmed(floor);
    // At this point BG3 still owns the pixel. Just beyond it the guest
    // has already dimmed the same ink. Both paths must agree exactly.
    assert_eq!(a.feather(Pt(81, 89), floor, true), dark);
    assert_eq!(a.feather(Pt(81, 89), dark, false), dark);
    for y in 0..192 {
        for x in 0..256 {
            let p = Pt(x, y);
            let level = a.grid.level(p);
            let out = a.feather(p, floor, true);
            if level == 0 {
                assert_eq!(out, dark);
            }
            if level == 255 {
                assert_eq!(out, floor);
            }
            if level < 8 {
                assert!((out & 255).abs_diff(dark & 255) <= 2);
            }
        }
    }
}

#[test]
fn bright_pool_retains_its_hue_and_floor_detail() {
    let style = super::style(super::Motif::Ember, 0xffffff, 0xff4000, 0x00ffff, 80, 320);
    let tone = Tone::new(style);
    let tile = 0xff808080;
    assert_eq!(tone.apply(tile, [0, 0]), tile);
    let [blue, green, red, alpha] = tone.apply(tile, [255, 0]).to_le_bytes();
    assert_eq!(alpha, 255);
    assert!(red > green && green > blue && blue < 160);
    let dark = tone.apply(0xff606060, [255, 0]).to_le_bytes();
    assert!(blue > dark[0] && green > dark[1] && red > dark[2]);
}
