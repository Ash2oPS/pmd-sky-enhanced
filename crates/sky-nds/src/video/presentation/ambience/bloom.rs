//! Two local envelopes at native pixel scale. A 96x96 plane fits ten
//! scanlines per packed row below the palette and to the left of the
//! shadow buckets. Only the active plane is refreshed or sampled.
use super::{
    Atmosphere, DisplayList, Emitter, Pt, occlusion,
    spectrum::{Light, Shape},
};
use sky_relief::batch::{HEIGHT, LEFT, STRIDE, TINT, TOP, WIDTH};

pub(super) const SIDE: usize = 96;
const HALF: i32 = SIDE as i32 / 2;
const HEADER: usize = TINT * STRIDE;
const FIRST: usize = TINT + 1;
const PITCH: usize = SIDE / 4;
const ROWS: usize = 10;

fn envelope(l: Light, x: i32, y: i32) -> u8 {
    use Shape::*;
    let d = x * x + y * y;
    let r = l.radius * l.radius;
    let extra = match l.shape {
        Spark => d / 4,
        Spray => y * y / 2 + (x + y).abs(),
        Wave => y * y,
        Plume => x * x / 2 + y.max(0).pow(2),
        Arc => x.abs().min(y.abs()).min(5) * d / 4,
        Crystal => (x.abs() - y.abs()).abs().min(7) * d / 6,
        Leaf => (2 * x + y).pow(2) / 5,
        Haze => (x - y).pow(2) / 9,
        Dust => 2 * y * y,
    };
    let q = ((d + extra) << 8) / r;
    if q >= 256 {
        return 0;
    }
    let edge = 256 - q;
    // A broad, soft reflection under a small bright core. No threshold
    // ring or additive white sheet over the unlit portions of the frame.
    let mut halo = edge * edge / (256 + 3 * q);
    let heart = (36 - d).max(0);
    halo += 2 * heart;
    if matches!(l.shape, Spray | Wave) {
        halo += (56 - (x * x + 2 * y * y - 97).abs()).max(0) * edge / 580;
    }
    ((i32::from(l.power) * halo + 128) >> 8).min(255) as u8
}

impl Atmosphere {
    pub(super) fn radiate(&mut self, slot: usize, pos: Pt, light: Light) {
        let visibility = occlusion::by_rows(&self.grid, pos, &self.tables);
        let rows = &mut self.bursts[slot * SIDE..][..SIDE];
        for (j, row) in rows.iter_mut().enumerate() {
            row.fill(0);
            let y = j as i32 - HALF;
            if y.abs() >= light.radius {
                continue;
            }
            for x in 1 - light.radius..light.radius {
                if occlusion::reaches(&visibility, Pt(x, y)) {
                    let level = u16::from(self.grid.level(pos.at(x, y)));
                    row[(x + HALF) as usize] =
                        ((u16::from(envelope(light, x, y)) * level + 127) / 255) as u8;
                }
            }
        }
        self.lamps.push(Emitter {
            pos,
            visibility,
            gain: light.power,
            burst: Some(slot),
        });
    }

    pub(super) fn project_bursts(&self, atlas: &mut [u32]) {
        for (i, b) in self.bounces.iter().enumerate() {
            if b.light.power == 0 {
                continue;
            }
            let Pt(x, y) = b
                .pos
                .delta(self.camera)
                .at(LEFT as i32 - HALF, TOP as i32 - HALF);
            if x + SIDE as i32 <= 0
                || y + SIDE as i32 <= 0
                || x >= WIDTH as i32
                || y >= HEIGHT as i32
            {
                continue;
            }
            atlas[HEADER + 5] |= 1 << (24 + i);
            atlas[HEADER + 6 + i] = (x + 128) as u32 | (((y + 128) as u32) << 16);
            atlas[HEADER + 8 + i] = b.light.color;
            for (j, row) in self.bursts[i * SIDE..][..SIDE].iter().enumerate() {
                let at = (FIRST + i * ROWS + j / ROWS) * STRIDE + (j % ROWS) * PITCH;
                for (p, &xs) in atlas[at..at + PITCH].iter_mut().zip(row.as_chunks::<4>().0) {
                    *p = u32::from_le_bytes(xs);
                }
            }
        }
    }

    pub(super) fn paint_bursts(&self, list: &mut DisplayList) {
        let (u, v) = list.view.native_offset();
        for (i, b) in self.bounces.iter().enumerate() {
            if b.light.power == 0 {
                continue;
            }
            let Pt(x, y) = b
                .pos
                .delta(self.camera)
                .at(u as i32 - HALF, v as i32 - HALF);
            let first = (-x).max(0);
            let last = (list.view.source_width() as i32 - x).min(SIDE as i32);
            if first >= last {
                continue;
            }
            for (j, row) in self.bursts[i * SIDE..][..SIDE].iter().enumerate() {
                let line = (y + j as i32) as usize;
                if line >= list.view.source_height() {
                    continue;
                }
                let at = line * list.width + (x + first) as usize;
                for (k, &power) in row[first as usize..last as usize].iter().enumerate() {
                    if power == 0 || list.occupied[at + k] != 3 {
                        continue;
                    }
                    let dst = &mut list.pixels[at + k];
                    if *dst >> 24 != 255 {
                        continue;
                    }
                    let color = |s: u32| {
                        let c = (*dst >> s) & 255;
                        let v = (b.light.color >> s) & 255;
                        let flux = (v * u32::from(power) * (128 + 3 * c / 4)) >> 16;
                        let room = 256 - c;
                        (c + flux * room / (room + flux)) << s
                    };
                    *dst = 0xff000000 | color(16) | color(8) | color(0);
                }
            }
        }
    }
}
