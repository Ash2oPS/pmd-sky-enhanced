//! Optional second publication. It shares the ordinary frame's visibility
//! decisions and never replaces or mutates its fallback atlas.
use super::{DisplayList, Scene, Transcript, Video, layers::Layers, map_layer::MapLayer};
use crate::video::memory::Memory;
use sky_relief::{
    Sample, Surface,
    batch::{Batch, Camera, Card, HEIGHT, HUD, LEFT, Layer, STRIDE, TOP, WIDTH},
};

mod cast;
mod planes;
mod terrain;
use cast::{Cast, Stamp};

pub(super) struct Relief {
    pub batch: Batch,
    samples: Vec<Sample>,
    cast: Cast,
    last: Cast,
    planes: planes::Planes,
    camera: Option<Camera>,
    pub(super) pending: bool,
    consecutive: bool,
}

impl Default for Relief {
    fn default() -> Self {
        Self {
            batch: Batch::default(),
            samples: vec![Surface::Floor.into(); terrain::SIZE],
            cast: [None; 128],
            last: [None; 128],
            planes: planes::Planes::default(),
            camera: None,
            pending: false,
            consecutive: false,
        }
    }
}

impl DisplayList {
    /// Called by the engine owner, outside scanout. No extra storage for a
    /// session that never enables the effect.
    pub fn observe_relief(&mut self, active: bool) {
        if active {
            self.relief.get_or_insert_with(Box::default);
        } else {
            self.relief = None;
        }
    }
    /// A packet is valid for this publication only. None selects normal 2D.
    pub fn relief(&self) -> Option<&[u32]> {
        self.relief.as_ref()?.batch.packet()
    }
}

impl Relief {
    pub(super) fn clear(&mut self) {
        self.pending = false;
        self.consecutive = false;
        self.batch.invalidate();
    }

    pub(super) fn prepare(
        &mut self,
        scene: &Scene<'_>,
        memory: &Memory,
        io: &[u8],
        step: u64,
        matched: bool,
    ) {
        self.pending = false;
        self.batch.invalidate();
        let Scene::Dungeon(map) = scene else {
            self.clear();
            return;
        };
        let Some(profile) = map.relief_profile(io) else {
            self.clear();
            return;
        };
        self.batch.begin();
        if terrain::raster(
            map,
            memory,
            &profile,
            &mut self.samples,
            self.batch.atlas_mut(),
        )
        .is_none()
        {
            self.clear();
            return;
        }
        let (x, y) = map.camera();
        let mut delta = (0, 0);
        if matched
            && self.consecutive
            && let Some(old) = self.camera
        {
            delta = (x - old.origin.0, y - old.origin.1);
            // A moves page can refocus another team member several tiles
            // away. Cut to the new origin, without interpolating off-mesh.
            if delta.0.abs() > 26 || delta.1.abs() > 26 {
                delta = (0, 0);
                self.last = [None; 128];
            }
        } else {
            self.last = [None; 128];
        }
        self.camera = Some(Camera {
            origin: (x, y),
            delta,
            step,
        });
        self.cast = cast::identify(map, memory);
        self.planes.prepare(memory);
        self.pending = true;
        self.consecutive = false;
    }

    pub(super) fn finish(
        &mut self,
        video: &Video,
        display: &DisplayList,
        map_ready: bool,
        moved: bool,
    ) {
        if self.pending && self.compose(video, display, map_ready, moved).is_some() {
            self.consecutive = self.batch.finish(self.planes.overlay());
            self.last = self.cast;
        } else {
            self.clear()
        }
        self.pending = false;
    }

    fn compose(
        &mut self,
        video: &Video,
        display: &DisplayList,
        map_ready: bool,
        moved: bool,
    ) -> Option<()> {
        let camera = self.camera?;
        self.planes.qualify(display);
        self.planes.split(
            video,
            &display.layers,
            &display.transcript,
            map_ready.then_some(&display.map_layer),
            moved,
            &mut self.batch,
            &mut self.cast,
        )?;
        self.batch.terrain(&self.samples, camera).ok()?;
        let coverage = self.planes.extend(display, &mut self.cast);
        cast::separate(&mut self.cast);
        // Every submitted sprite is cut from this frame. If something exceeds
        // the card budget it stays on the native overlay instead of disabling
        // the world. Matching and interpolation are optional per sprite.
        for layer in [Layer::Shadow, Layer::Item, Layer::Body, Layer::Effect] {
            for i in (0..128).rev() {
                let Some(s) = self.cast[i].filter(|s| s.layer == layer && s.visible()) else {
                    continue;
                };
                let (x, y) = s.anchor;
                let previous = previous_anchor(s, &self.last)
                    .unwrap_or((x + camera.delta.0, y + camera.delta.1));
                if let Some(ink) = coverage[i] {
                    ink.emit(&self.planes, display, &mut self.batch, s, previous)?;
                } else {
                    self.planes
                        .emit(&mut self.batch, s, (128 + i) as u8, previous);
                }
            }
        }
        self.planes.emit_glyphs(&mut self.batch);
        Some(())
    }
}

fn previous_anchor(s: Stamp, history: &Cast) -> Option<(i32, i32)> {
    if s.id == u64::MAX {
        return None;
    }
    let mut matches = history
        .iter()
        .flatten()
        .filter(|a| a.visible() && a.id == s.id && a.layer == s.layer);
    let p = matches.next()?.anchor;
    (matches.all(|q| q.anchor == p)
        && p.0.abs_diff(s.anchor.0) <= 52
        && p.1.abs_diff(s.anchor.1) <= 52)
        .then_some(p)
}

fn shade(atlas: &mut [u32], x: i32, y: i32, foot: i32) {
    let h = (foot - y).clamp(0, 40);
    let sx = LEFT as i32 + x + (53 * h + 50) / 100;
    let sy = TOP as i32 + foot + (29 * h + 50) / 100;
    for j in -3..=3 {
        for i in -3..=3 {
            if !(0..WIDTH as i32).contains(&(sx + i)) || !(0..HEIGHT as i32).contains(&(sy + j)) {
                continue;
            }
            let at = (HEIGHT + (sy + j) as usize) * STRIDE + (sx + i) as usize;
            let a = (1000 - 95 * (i * i + j * j)).max(0);
            let b = (240 * a * (1000 - 23 * h) / 1_000_000) as u32;
            atlas[at] = (atlas[at] & !255) | (atlas[at] & 255).max(b);
        }
    }
}
