//! Capture BG3 and the optional BG2 with the same resolved tile references
//! as the ordinary expanded view. A moving or cycling tile changes colour or
//! coverage immediately, without breathing new geometry into its neighbours.
use super::{HEIGHT, LEFT, Memory, STRIDE, Scene, TOP, WIDTH};
use crate::video::{compositor, half, memory::BG};
use sky_relief::ground::Model;
use sky_relief::ground::{Landscape, Patch};

#[derive(Default)]
pub(super) struct Scenery {
    land: Landscape,
    model: Model,
    indices: Vec<[u8; 2]>,
    key: Option<(u64, bool)>,
    tables: [Vec<u8>; 4],
}

impl Scenery {
    pub fn submit(
        &self,
        batch: &mut super::Batch,
        camera: super::Camera,
    ) -> Result<(), sky_relief::Error> {
        if self.model.size() == (0, 0) {
            batch.ground(&self.land, camera)
        } else {
            batch.objects(&self.model, camera)
        }
    }

    pub fn clear(&mut self) {
        self.key = None;
    }

    // Decode the complete drawing only when the room changes. Palette
    // values and animated tiles in the camera crop stay live every frame.
    fn materials(&mut self, scene: &Scene<'_>, memory: &Memory) -> Option<()> {
        let Scene::Ground(map) = scene else {
            return None;
        };
        let (w, h) = map.bounds();
        let width = w as usize;
        self.indices.resize(width * h as usize, [0; 2]);
        for y in (0..h as usize).step_by(8) {
            for x in (0..width).step_by(8) {
                for (slot, layer) in [3, 2].into_iter().enumerate() {
                    let tile = if layer == 2 && !scene.has_near() {
                        0
                    } else {
                        map.entry(layer, x as i32, y as i32)?
                    };
                    let empty = layer == 2 && tile & 1023 == 0;
                    let bank = (tile >> 8) as u8 & 0xf0;
                    for row in 0..8 {
                        let mut bits = if empty {
                            0
                        } else {
                            line(memory, layer, tile, y + row)
                        };
                        let at = (y + row) * width + x;
                        for cell in &mut self.indices[at..at + 8] {
                            let k = (bits & 15) as u8;
                            cell[slot] = if k == 0 { 0 } else { bank | k };
                            bits >>= 4;
                        }
                    }
                }
            }
        }
        Some(())
    }

    fn geometry(&mut self, scene: &Scene<'_>, memory: &Memory) -> Option<()> {
        let Scene::Ground(map) = scene else {
            return None;
        };
        let collision = map.relief_collision();
        let key = (map.identity(), collision.is_some());
        let tables = map.relief_tables();
        let near = scene.has_near();
        let (w, h) = map.bounds();
        if self.key != Some(key) || !tables.iter().zip(&self.tables).all(|(&a, b)| a == b) {
            self.key = None;
            let size = (w as u16, h as u16);
            let id = map.relief_id();
            self.model.clear();
            if Model::supports(id, size) {
                self.materials(scene, memory)?;
                if self.model.build(id, size, &self.indices).is_err() {
                    self.model.clear();
                }
            }
            if self.model.size() == (0, 0) {
                self.land
                    .rebuild(map.relief_id(), (w as u16, h as u16), |tx, ty| {
                        let x = tx as i32 * 8;
                        let y = ty as i32 * 8;
                        let back = map.entry(3, x, y)?;
                        let front = if near { map.entry(2, x, y)? } else { 0 };
                        let blocked = collision.and_then(|grid| grid.solid(tx, ty));
                        Some(patches(memory, back, front, blocked))
                    })
                    .ok()?;
            }
            for (dst, src) in self.tables.iter_mut().zip(tables) {
                dst.clear();
                dst.extend_from_slice(src);
            }
            self.key = Some(key);
        }
        Some(())
    }

    pub fn prepare(
        &mut self,
        scene: &Scene<'_>,
        memory: &Memory,
        io: &[u8],
        atlas: &mut [u32],
    ) -> Option<()> {
        self.geometry(scene, memory)?;
        let Scene::Ground(map) = scene else {
            return None;
        };
        let (w, h) = map.bounds();
        let brightness = half(io, 0x6c);
        super::terrain::write_fade(atlas, brightness);
        let mut palette: [u32; 256] = if brightness & 31 == 0 {
            std::array::from_fn(|i| compositor::output(memory.color(0, false, i), 0))
        } else {
            std::array::from_fn(|i| compositor::output(memory.color(0, false, i), brightness))
        };
        let backdrop = palette[0];
        for i in (0..256).step_by(16) {
            palette[i] = backdrop;
        }
        // The extra alpha bit marks the actual sky palette, including
        // antialiased edge tiles. A palette fade must not change its mask.
        if (69..=73).contains(&map.relief_id()) && (w, h) == (552, 576) {
            atlas[STRIDE * sky_relief::batch::TINT + 447] =
                palette[if map.relief_id() == 69 { 161 } else { 97 }];
            for (k, color) in palette.iter_mut().enumerate() {
                if sky_relief::ground::summit_sky(map.relief_id(), k) {
                    *color &= 0xfeff_ffff;
                }
            }
        }
        let (cx, cy) = map.camera();
        let (x0, y0) = (cx - LEFT as i32, cy - TOP as i32);
        let left = (-x0).max(0) as usize;
        let right = WIDTH.min((w - x0) as usize);
        let first = (-y0).max(0) as usize;
        let last = HEIGHT.min((h - y0) as usize);
        for layer in (map.layers()).rev() {
            if layer == 2 {
                for i in (0..256).step_by(16) {
                    palette[i] = 0;
                }
            }
            let start = if layer == 2 { HEIGHT } else { 0 };
            let mut j = first;
            while j < last {
                let wy = y0 + j as i32;
                let end = last.min(j + 8 - (wy as usize & 7));
                let mut i = left;
                while i < right {
                    let wx = x0 + i as i32;
                    let tile = map.entry(layer, wx, wy)?;
                    let tx = wx as usize & 7;
                    let len = (8 - tx).min(right - i);
                    if layer == 3 || tile & 1023 != 0 {
                        let ink = &palette.as_chunks::<16>().0[usize::from(tile >> 12)];
                        for row in j..end {
                            let bits = line(memory, layer, tile, (y0 + row as i32) as usize);
                            let at = (row + start) * STRIDE + i;
                            let dst = &mut atlas[at..at + len];
                            if let Some(full) = dst.first_chunk_mut::<8>() {
                                *full =
                                    std::array::from_fn(|k| ink[((bits >> (4 * k)) & 15) as usize]);
                            } else {
                                for (k, c) in dst.iter_mut().enumerate() {
                                    *c = ink[((bits >> (4 * (tx + k))) & 15) as usize];
                                }
                            }
                        }
                    }
                    i += len;
                }
                j = end;
            }
        }
        if self.model.size() != (0, 0) {
            for i in (0..256).step_by(16) {
                palette[i] = backdrop;
            }
            self.model.project(atlas, (cx, cy), &palette).ok()?;
        }
        Some(())
    }
}

#[inline]
fn line(memory: &Memory, bg: usize, tile: u16, y: usize) -> u32 {
    // The two C2SP character bases were checked by Ground::probe.
    let row = (y & 7) ^ if tile & 2048 != 0 { 7 } else { 0 };
    let at = bg * 0x8000 + usize::from(tile & 1023) * 32 + 4 * row;
    let bits = memory.tile_row(BG[0], at, false) as u32;
    if tile & 1024 == 0 {
        bits
    } else {
        let rev = bits.swap_bytes();
        ((rev & 0x0f0f_0f0f) << 4) | ((rev & 0xf0f0_f0f0) >> 4)
    }
}

fn patches(memory: &Memory, back: u16, front: u16, blocked: Option<bool>) -> [Patch; 4] {
    let mut patches = [Patch {
        blocked,
        ..Patch::default()
    }; 4];
    if front & 1023 == 0 {
        return patches;
    }
    let mut blanks = [0; 4];
    for y in 0..8 {
        let mut far = line(memory, 3, back, y);
        let mut near = line(memory, 2, front, y);
        for x in 0..8 {
            let at = y / 4 * 2 + x / 4;
            blanks[at] += u8::from(far & 15 == 0 && near & 15 != 0);
            patches[at].coverage += u8::from(near & 15 != 0);
            near >>= 4;
            far >>= 4;
        }
    }
    for (i, p) in patches.iter_mut().enumerate() {
        p.reserved = blanks[i] >= 4;
        // A non-null character can be transparent on just one BPA frame.
        // Leave the quad in place even during this phase.
        p.coverage = p.coverage.max(1);
    }
    patches
}
