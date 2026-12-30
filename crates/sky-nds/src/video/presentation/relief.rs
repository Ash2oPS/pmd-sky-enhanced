//! Optional second publication. It shares the ordinary frame's visibility
//! decisions and never replaces or mutates its fallback atlas.
use super::ambience::{climate, reach::Reach, sun};
use super::{DisplayList, Scene, Transcript, Video, layers::Layers, map_layer::MapLayer};
use crate::video::memory::Memory;
use sky_relief::{
    Sample, Surface,
    batch::{Batch, Camera, Card, HEIGHT, HUD, LEFT, Layer, STRIDE, TOP, WIDTH},
};

mod cast;
mod ground_cast;
mod planes;
mod scenery;
mod shadow;
mod stairs;
pub(super) mod terrain;
use cast::{Cast, Stamp};
use shadow::Shadow;

// Reuse the same evidence for the two LCDs, the wide view and relief.
// The pointer above a body has the same id but is not part of its pose.
pub(in crate::video) fn warning_sources(
    map: &crate::world::dungeon::Dungeon<'_>,
    memory: &Memory,
) -> [u16; 128] {
    cast::identify(map, memory).map(|entry| {
        entry
            .filter(|s| s.layer == Layer::Body && !s.marker && s.id >> 62 == 2)
            .map_or(0, |s| (s.id >> 46) as u16)
    })
}

pub(in crate::video) fn motion_sources(
    map: &crate::world::dungeon::Dungeon<'_>,
    memory: &Memory,
    contact: &mut super::Contact,
) -> crate::video::motion::Sources {
    let byte = |at| memory.byte(crate::video::memory::OBJ[0], at);
    let mut sources = cast::identify_with(map, memory, |body, disk| {
        if matches!(disk.attributes[2], 0x0dd4 | 0x0dd5)
            && let Some(foot) = map.footing(body, disk, None, byte)
            && foot.leader
        {
            contact.record(memory, body, disk, foot);
        }
    })
    .map(|entry| {
        entry
            .filter(|s| matches!(s.layer, Layer::Body | Layer::Shadow) && s.id >> 63 == 1)
            .map(|s| ((s.id >> 46) as u16, s.anchor))
    });
    // A spell may replace the ordinary body with up to five consecutive
    // fragments. Translate its entire verified allocation as one pose.
    let attrs =
        std::array::from_fn(|i| std::array::from_fn(|n| super::half(&memory.oam, 8 * i + n * 2)));
    // At attack start, OAM may still contain the last walking pose.
    // Require unchanged resident texels and a proven handoff to the strike.
    if let Some((body, disk, foot)) = contact.unchanged(memory)
        && let Some((b, s)) = map.queued_attack(body, disk, foot, &attrs)
        && sources[b].is_none()
        && sources[s].is_none()
    {
        let identity = Some(((foot.id >> 46) as u16, (foot.x, foot.y)));
        sources[b] = identity;
        sources[s] = identity;
    }
    for member in 0..4 {
        if let Some(strike) = map.strike(member, &attrs, byte) {
            let foot = strike.foot;
            let identity = Some(((foot.id >> 46) as u16, (foot.x, foot.y)));
            sources[strike.body..strike.body + strike.count].fill(identity);
            sources[strike.disk] = identity;
        }
    }
    sources
}

pub(super) struct Relief {
    pub batch: Batch,
    samples: Vec<Sample>,
    reach: Reach,
    cast: Cast,
    last: Cast,
    planes: planes::Planes,
    scenery: scenery::Scenery,
    actors: ground_cast::GroundCast,
    ground: bool,
    theme: u16,
    stairs: Option<sky_relief::batch::Stairs>,
    candidate: Option<stairs::Candidate>,
    camera: Option<Camera>,
    pub(super) pending: bool,
    consecutive: bool,
}

impl Default for Relief {
    fn default() -> Self {
        Self {
            batch: Batch::default(),
            samples: vec![Surface::Floor.into(); terrain::SIZE],
            reach: Reach::default(),
            cast: [None; 128],
            last: [None; 128],
            planes: planes::Planes::default(),
            scenery: scenery::Scenery::default(),
            actors: ground_cast::GroundCast::default(),
            ground: false,
            theme: 0,
            stairs: None,
            candidate: None,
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
        if self.ground {
            self.actors.clear();
            self.scenery.clear();
            self.ground = false;
        }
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
        study: bool,
    ) {
        self.pending = false;
        self.batch.invalidate();
        if self.ground != matches!(scene, Scene::Ground(_)) {
            self.clear();
        }
        let Scene::Dungeon(map) = scene else {
            let origin = scene.camera();
            let previous = self.camera.filter(|_| matched && self.consecutive);
            let delta = previous
                .map(|p| (origin.0 - p.origin.0, origin.1 - p.origin.1))
                .filter(|(dx, dy)| dx.abs() <= 26 && dy.abs() <= 26);
            self.ground = true;
            self.camera = Some(Camera {
                origin,
                delta: delta.unwrap_or_default(),
                step,
            });
            self.consecutive = false;
            self.batch.begin();
            if self
                .scenery
                .prepare(scene, memory, io, self.batch.atlas_mut())
                .is_none()
            {
                self.clear();
                return;
            }
            self.actors.prepare(scene, memory, delta.is_some());
            self.pending = true;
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
        self.theme = profile.theme;
        if study {
            climate::write(map, self.batch.atlas_mut());
        }
        self.stairs = map.stairs();
        self.candidate = map
            .stair_candidate()
            .map(|(stairs, entries)| stairs::Candidate {
                stairs,
                entries,
                brightness: profile.brightness,
            });
        self.cast = cast::identify(map, memory);
        for (i, stamp) in self.cast.iter_mut().enumerate() {
            if let Some(s) = stamp {
                let (dx, dy) = memory.motion.offset(i);
                s.anchor.0 += dx;
                s.anchor.1 += dy;
            }
        }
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
        if self.pending && self.ground {
            if let Some(camera) = self.camera
                && self.scenery.submit(&mut self.batch, camera).is_ok()
                && self
                    .actors
                    .compose(video, display, camera, &mut self.batch)
                    .is_some()
                && self.batch.finish(self.actors.overlay())
            {
                self.consecutive = true;
            } else {
                self.clear();
            }
        } else if self.pending && self.compose(video, display, map_ready, moved).is_some() {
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
        self.planes.qualify(display, &self.cast);
        self.planes.split(
            video,
            &display.layers,
            &display.transcript,
            map_ready.then_some(&display.map_layer),
            moved,
            &mut self.batch,
            &mut self.cast,
        )?;
        self.batch.dungeon(self.theme, &self.samples, camera).ok()?;
        if let Some(stairs) = self.stairs {
            self.batch.staircase(stairs);
        } else if let Some(candidate) = self.candidate.take() {
            candidate.submit(camera, video, &mut self.batch);
        }
        let atlas = self.batch.atlas_mut();
        let bearing = if let Some(lights) = &display.ambience
            && lights.has_study()
            && atlas[sun::INDEX] != 0
        {
            lights.project_terrain(atlas, true);
            self.reach.write(atlas, camera.delta);
            Some(sun::project(atlas))
        } else {
            atlas[sun::INDEX] = 0;
            if let Some(lights) = &display.ambience {
                lights.project(atlas);
            }
            None
        };
        let coverage = self.planes.extend(display, &mut self.cast);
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
                let slope = display.relief_shadow(x, y, bearing);
                let shadow =
                    Shadow::for_card(self.batch.atlas_mut(), s, previous, camera.delta, slope);
                if let Some(ink) = coverage[i] {
                    ink.emit(&self.planes, display, &mut self.batch, s, previous, shadow)?;
                } else {
                    self.planes
                        .emit(&mut self.batch, s, (128 + i) as u8, previous, shadow);
                }
            }
        }
        self.planes.emit_glyphs(&mut self.batch);
        Some(())
    }
}

fn previous_anchor(s: Stamp, history: &[Option<Stamp>]) -> Option<(i32, i32)> {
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
