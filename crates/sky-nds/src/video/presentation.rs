//! Host-only view. Nothing here changes scanout, clocks, input or cartridge data.
//! The screen-space commands and their pixels are immutable until the next sample.
use super::{HEIGHT, Video, WIDTH, half, memory::BG, word};
use crate::world::{MapKey, Scene};
mod ambience;
mod fade;
mod layers;
mod layout;
mod map_layer;
mod readout;
mod relief;
pub(super) use relief::{motion_sources, warning_sources};
mod sprites;
pub(super) use sprites::lighting::Contact;
mod stage;
#[cfg(test)]
mod tests;
mod transcript;
pub use crate::world::dialogue_faces::Request as PortraitRequest;
use layout::Frame;
pub use layout::{Plane, Quad, Surface};
pub use readout::{Conditions, DECOR_LEN, MAP_HEIGHT, MAP_WIDTH, Member, Party, Readout};
pub use sprites::lighting::{Action, Drawing, DungeonArt};
use sprites::{Piece, Pose};
pub use transcript::{
    Focus, Glyph, Kind as WindowKind, Menu, Status as TextStatus, Transcript, Window,
};

const MAX_SIDE: usize = 1024;
const MAX_PIECES: usize = 128;
pub const MAX_QUADS: usize = 256;
pub const MAX_PIXELS: usize = MAX_SIDE * MAX_SIDE;
pub const ONE: u32 = 65536;
const MARGIN: i32 = 12;
const SPRINT_MARGIN: i32 = 26;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Kind {
    #[default]
    Original,
    Ground,
    Dungeon,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Stats {
    pub kind: Kind,
    pub total_side: usize,
    pub known_side: usize,
    pub mismatches: usize,
    pub tagged: usize,
    pub actors: usize,
    pub moving: usize,
    pub aligned: usize,
    pub extra_objects: usize,
    pub pending_scroll: bool,
    pub sprinting: bool,
    pub translucent: usize,
    pub ambient: usize,
    pub outlines: usize,
    pub shadows: usize,
    pub costumes: usize,
    pub map_pixels: usize,
}

#[derive(Clone, Copy)]
struct History {
    visible: Frame,
    key: MapKey,
    step: u64,
    pieces: [Option<Pose>; MAX_PIECES],
}

pub struct DisplayList {
    pixels: Vec<u32>,
    width: usize,
    height: usize,
    quads: Vec<Quad>,
    stats: Stats,
    view: Frame,
    history: Option<Box<History>>,
    current: Box<[Piece; MAX_PIECES]>,
    edges: sprites::Edges,
    floor: sprites::ItemWitnesses,
    light: Option<Box<sprites::lighting::Lighting>>,
    ambience: Option<Box<ambience::Atmosphere>>,
    readout: Readout,
    transcript: Transcript,
    relief: Option<Box<relief::Relief>>,
    observe_windows: bool,
    move_panel: bool,
    world_map: bool,
    story_insert: bool,
    role: Kind,
    layers: layers::Layers,
    lower_map: bool,
    map_layer: map_layer::MapLayer,
    occupied: Box<[u8]>,
    near: bool,
    matched: bool,
    active: bool,
    current_key: MapKey,
    step: u64,
    brightness: u16,
    delta: (i32, i32),
}

impl Default for DisplayList {
    fn default() -> Self {
        Self::new()
    }
}
impl DisplayList {
    /// Allocate once when enabling extended output. The reference renderer
    /// does not require these buffers.
    pub fn new() -> Self {
        Self {
            pixels: vec![0; MAX_PIXELS],
            width: 0,
            height: 0,
            quads: Vec::with_capacity(MAX_QUADS),
            stats: Stats::default(),
            view: Frame::default(),
            history: None,
            current: Box::new([Piece::default(); MAX_PIECES]),
            edges: sprites::Edges::default(),
            floor: Default::default(),
            light: None,
            ambience: None,
            readout: Readout::default(),
            transcript: Transcript::new(),
            relief: None,
            observe_windows: false,
            move_panel: false,
            world_map: false,
            story_insert: false,
            role: Kind::Original,
            layers: layers::Layers::new(),
            lower_map: false,
            map_layer: map_layer::MapLayer::new(),
            occupied: vec![0; MAX_SIDE * (384 + SPRINT_MARGIN as usize * 2)].into_boxed_slice(),
            near: false,
            matched: false,
            active: false,
            current_key: MapKey::Ground(0),
            step: 0,
            brightness: 0,
            delta: (0, 0),
        }
    }
    pub fn stats(&self) -> Stats {
        self.stats
    }
    pub fn readout(&self) -> &Readout {
        &self.readout
    }
    /// Window observation is independent of whether the current map can expand.
    pub fn observe_windows(&mut self, enabled: bool) {
        self.observe_windows = enabled;
        if !enabled {
            self.layers.clear();
            self.transcript.clear();
            self.world_map = false;
            self.role = Kind::Original;
        }
    }

    /// Ask for a movable passive log even when unrelated combat effects
    /// prevent a full split. Never move a decision or modify either LCD.
    pub fn move_panel(&mut self, visible: bool) {
        self.move_panel = visible;
    }
    /// True only when the complete upper panel is a recognized world map.
    /// The panel includes its own animated markers and must remain intact.
    pub fn world_map(&self) -> bool {
        self.world_map
    }
    /// The host has a second visible output and will show a qualified A
    /// minimap there. Single-output and reference renderers leave this off.
    pub fn lower_map(&mut self, visible: bool) {
        self.lower_map = visible;
    }
    fn map_on_other_surface(&self) -> bool {
        if !self.lower_map
            || !self.observe_windows
            || self.world_map
            || self.readout.map().is_none()
            || self.readout.party().is_none()
            || self.readout.team_rows().is_some()
            || self.transcript.face().is_none()
            || !self.transcript.complete(1)
        {
            return false;
        }
        // Require the same B role as the adaptive board. Never discard an
        // overlay if B has another job, including a second dialog or panel.
        let mut b = self.transcript.windows().iter().filter(|w| w.engine == 1);
        let Some(w) = b.next() else { return false };
        if b.next().is_some()
            || w.kind != WindowKind::Text
            || w.box_type != -3
            || w.frame != [8, 8, 240, 176]
            || w.content != [16, 16, 224, 160]
            || w.status != TextStatus::Exact
        {
            return false;
        }
        let title = "Commandes";
        self.transcript
            .glyphs(w)
            .iter()
            .take(title.len())
            .map(|g| g.unicode)
            .eq(title.chars())
    }
    /// A current screen assignment remains meaningful when exact extension
    /// is unavailable. It never grants access to stale quads or metadata.
    pub fn role(&self) -> Kind {
        self.role
    }
    /// Same-size opaque background and masked native windows, in that order.
    /// No partial split is returned. Both planes expire at the next frame.
    pub fn native_layers(&self) -> Option<(&[u32], &[u32])> {
        self.layers.pair()
    }
    /// Origin for the isolated dungeon readout on an adaptive host.
    /// Reference quads deliberately retain the original native coordinates.
    pub fn hud_anchor(&self) -> Option<(i32, i32)> {
        if self.stats.kind != Kind::Dungeon || !self.layers.hud() {
            return None;
        }
        let (w, h) = self.view.target.size();
        let s = self.view.scale;
        let y = ((h + 20) / 40).min(self.view.original()[1].max(0));
        Some(((w / 60).min(w - 248 * s), y))
    }

    pub fn transcript(&self) -> &Transcript {
        &self.transcript
    }
    pub fn atlas(&self) -> (&[u32], usize, usize) {
        (
            &self.pixels[..self.width * self.height],
            self.width,
            self.height,
        )
    }
    pub fn quads(&self) -> &[Quad] {
        &self.quads
    }
    pub fn original_rect(&self) -> [i32; 4] {
        self.view.original()
    }
    pub fn scale(&self) -> i32 {
        self.view.scale
    }
    pub fn discontinuity(&mut self) {
        if let Some(depth) = self.relief.as_mut() {
            depth.clear();
        }
        self.floor = Default::default();
        if let Some(h) = &mut self.history {
            h.step = u64::MAX;
        }
    }

    pub(crate) fn prepare(
        &mut self,
        video: &mut Video,
        ram: &[u8],
        io: &[u8],
        step: u64,
        target: Surface,
    ) {
        self.active = false;
        self.quads.clear();
        self.stats = Stats::default();
        self.map_layer.clear();
        self.readout.clear();
        self.width = 0;
        self.height = 0;
        self.view = Frame::default();
        video.record = false;
        self.world_map = false;
        self.layers.clear();
        if target.native_art {
            if self.observe_windows {
                self.transcript.sample_portraits(ram, io, &video.memory);
            }
            self.prepare_scene(video, ram, io, step, target);
            self.story_insert = false;
            self.role = self.stats.kind;
            return;
        }
        if self.observe_windows {
            self.transcript.sample(ram, io, &video.memory);
            self.world_map = self.transcript.complete(1)
                && self.transcript.windows().iter().all(|w| w.engine != 1)
                && crate::world::secondary::world_map(ram, io, &video.memory.oam, |at| {
                    video.memory.half(BG[1], at)
                });
            if self.layers.prepare(video, io, &self.transcript) {
                Self::tags(video);
            }
        }
        self.prepare_scene(video, ram, io, step, target);
        self.story_insert = !self.active
            && self.observe_windows
            && !self.world_map
            && self.transcript.windows().iter().all(|w| w.engine != 1)
            && crate::world::Ground::story_insert(ram, io);
        self.role = if self.active {
            self.stats.kind
        } else if self.observe_windows {
            use crate::world::role::{self, Role};
            match role::detect(ram, io, &video.memory.oam, |n, at| {
                video.memory.half(BG[n], at)
            }) {
                Some(Role::Ground) => Kind::Ground,
                Some(Role::Dungeon) => Kind::Dungeon,
                None => Kind::Original,
            }
        } else {
            Kind::Original
        };
    }
    fn prepare_scene(
        &mut self,
        video: &mut Video,
        ram: &[u8],
        io: &[u8],
        step: u64,
        target: Surface,
    ) {
        if !target.can_compose()
            || io.len() < 0x106e
            || (target.native_art && (!self.has_costumes() || half(io, 0x6c) & 31 != 0))
            || half(io, 0x304) & 0x8003 != 3
            || word(io, 0) & 0x0003_e887 != 0x0001_0800
            || word(io, 0x64) >> 31 != 0
        {
            return;
        }
        let previous = self.history.as_deref().and_then(|h| {
            let MapKey::Ground(id) = h.key else {
                return None;
            };
            (h.step.checked_add(1) == Some(step) && h.visible.target == target)
                .then_some((id, h.visible.camera))
        });
        let Some(mut scene) = Scene::read(ram, io, |at| video.memory.half(BG[0], at), previous)
        else {
            return;
        };
        if let Scene::Dungeon(room) = &mut scene {
            room.check_step_start(&video.memory.oam);
        }
        let Some(frame) = Frame::fit(&scene, target) else {
            return;
        };
        let key = scene.key();
        let kind = match key {
            MapKey::Dungeon(_) => Kind::Dungeon,
            MapKey::Ground(_) => Kind::Ground,
        };
        // Logo, quiz and multi-panel illustrations can also use ordinary
        // ground tiles. They have no live cast and must stay a pair.
        let actors = scene.actors();
        if kind == Kind::Ground && actors == 0 {
            return;
        }
        self.view = frame;
        self.step = step;
        self.current_key = key;
        self.brightness = half(io, 0x6c);
        self.near = scene.has_near();
        // A genuine refocus can exceed the interpolation margin without
        // changing floors or interrupting the secondary panel.
        let adjacent = self.history.as_deref().filter(|h| {
            h.key == key && h.step.checked_add(1) == Some(step) && h.visible.target == target
        });
        let continuous = adjacent.is_some() && self.brightness & 31 == 0;
        let old = adjacent.filter(|h| h.visible.compatible(&frame));
        self.matched = old.is_some() && self.brightness & 31 == 0;
        self.delta = old
            .filter(|_| self.matched)
            .map_or((0, 0), |h| (frame.x - h.visible.x, frame.y - h.visible.y));
        self.stats.kind = kind;
        self.stats.pending_scroll = matches!(&scene, Scene::Dungeon(d) if d.pending_scroll());
        self.stats.sprinting = matches!(&scene, Scene::Dungeon(d) if d.sprinting());
        self.stats.actors = actors;
        self.width = frame.source_width().max(512).next_multiple_of(32);
        self.height = frame.source_height() + HEIGHT;
        if self.width > MAX_SIDE || self.height > MAX_SIDE {
            self.abort();
            return;
        }
        let count = self.width * self.height;
        self.pixels[..count].fill(0);
        self.occupied[..self.width * frame.source_height()].fill(0);
        if !self.background(&scene, &video.memory, io) {
            self.abort();
            return;
        }
        self.prepare_light(&scene, &video.memory, io);
        if !target.native_art
            && let Some(light) = self.ambience.as_mut()
        {
            light.prepare(
                &scene,
                frame,
                self.relief.is_some(),
                step,
                &video.memory,
                io,
            );
        }
        if !self.prepare_sprites(&scene, &video.memory, io) {
            self.abort();
            return;
        }
        if target.native_art {
            // Keep the native HUD, window priority and minimap. Only verified
            // actors may use a different picture on the original LCD layout.
            Self::tags(video);
            self.active = true;
            return;
        }
        self.readout
            .sample(&scene, &video.memory, io, ram, continuous);
        if self.map_on_other_surface() || (self.relief.is_some() && kind == Kind::Dungeon) {
            self.map_layer.prepare(video, io, &self.readout);
        }
        if let Some(depth) = self.relief.as_mut() {
            let study = self
                .ambience
                .as_deref()
                .is_some_and(ambience::Atmosphere::has_study);
            depth.prepare(&scene, &video.memory, io, step, self.matched, study);
            if depth.pending && kind == Kind::Ground {
                let (x, y) = frame.native_offset();
                let offset = y * self.width + x;
                self.layers.prepare_ground(
                    video,
                    io,
                    self.near,
                    &self.pixels[offset..],
                    &self.occupied[offset..],
                    self.width,
                );
            } else if depth.pending {
                self.layers.prepare_relief(video, io);
            }
        }
        if self.observe_windows
            && (self.readout.party().is_some()
                || matches!(&scene,Scene::Dungeon(room) if room.changing_member()))
        {
            self.layers.prepare_hud(video, io);
        }
        Self::tags(video);
        self.active = true;
    }
    fn tags(video: &mut Video) {
        if video.record {
            return;
        }
        let tags = video
            .owners
            .get_or_insert_with(|| vec![0; WIDTH * HEIGHT].into_boxed_slice());
        tags.fill(0);
        video.record = true;
    }
    pub(crate) fn cancel(&mut self, video: &mut Video) {
        video.record = false;
        self.transcript.clear();
        self.layers.clear();
        self.world_map = false;
        self.role = Kind::Original;
        self.abort();
    }
    fn abort(&mut self) {
        self.active = false;
        self.readout.clear();
        self.stats.kind = Kind::Original;
        self.width = 0;
        self.height = 0;
        self.view = Frame::default();
        self.quads.clear();
        self.discontinuity();
    }
    pub(crate) fn finish(&mut self, video: &mut Video) {
        video.record = false;
        self.layers.finish(video);
        if !self.active {
            // A single-panel cutaway stays on the gameplay surface. This
            // grants no extension, depth, metadata or stale window pixels.
            if self.story_insert && video.screens().0.iter().all(|&p| p == 0xff00_0000) {
                self.role = Kind::Ground;
            }
            self.discontinuity();
            return;
        }
        let Some(owners) = video.owners.as_deref() else {
            self.abort();
            return;
        };
        let frame = self.view;
        let layers = self.layers.pair();
        let pixels = layers.map_or(video.screens().1, |(scene, _)| scene);
        let native_tags = owners;
        let native = video.screens().1;
        let owners = if layers.is_some() {
            self.layers.owners()
        } else {
            owners
        };
        let hud_ready = self.layers.hud();
        let move_log = self.move_panel
            && hud_ready
            && layers.is_none()
            && self.stats.kind == Kind::Dungeon
            && self.layers.has_log();
        let map_ready = layers.is_none() && self.map_layer.finish(video);
        let move_map = map_ready && self.map_on_other_surface();
        let s = frame.scale;
        let width = self.width;
        let hud_y = frame.source_height();
        let start = frame.native_offset();
        for y in 0..HEIGHT {
            let at = y * WIDTH;
            let base = (start.1 + y) * width + start.0;
            let hud = (hud_y + y) * width;
            if let Some((_, windows)) = layers {
                self.pixels[hud..hud + WIDTH].copy_from_slice(&windows[at..at + WIDTH]);
            }
            for x in 0..WIDTH {
                let index = at + x;
                let (owner, p) = if hud_ready && self.layers.hud_pixel(index, native_tags[index]) {
                    self.pixels[hud + WIDTH + x] = native[index];
                    self.layers.underneath(index)
                } else if move_log
                    && (128..184).contains(&y)
                    && (8..248).contains(&x)
                    && let Some((background, log)) =
                        self.layers
                            .log_pixel(video, index, native_tags[index], native[index])
                {
                    // Leaving an empty priority here would exclude the old
                    // window footprint from the floor lighting pass.
                    self.pixels[hud + x] = log;
                    background
                } else if move_map && let Some(pixel) = self.map_layer.pixel(index) {
                    self.stats.map_pixels += 1;
                    pixel
                } else {
                    (owners[index], pixels[index])
                };
                if owner == 0 {
                    self.abort();
                    return;
                }
                if owner == 8 || (owner == 4 && self.near) || owner == 32 {
                    if self.pixels[base + x] != p {
                        self.stats.mismatches += 1;
                        // The native scanline remains authoritative under a mid-line change.
                        self.pixels[base + x] = p;
                    }
                    continue;
                }
                if owner >= 128
                    && self.current[usize::from(owner - 128)].stamp(
                        &mut self.pixels,
                        width,
                        x as i32,
                        y as i32,
                        p,
                    )
                {
                    self.stats.tagged += 1;
                    continue;
                }
                self.occupied[base + x] = 0;
                // With a verified split, untracked scene objects belong to the
                // backdrop. Otherwise retain all unsupported pixels in place.
                if layers.is_some() || (hud_ready && y < 8) {
                    self.pixels[base + x] = p;
                } else {
                    self.pixels[hud + x] = p;
                }
            }
        }
        if self.stats.mismatches > WIDTH * 3 {
            self.abort();
            return;
        }
        if hud_ready && layers.is_some() {
            self.stats.translucent = self.layers.window_texture(
                video,
                &mut self.pixels[hud_y * width..(hud_y + HEIGHT) * width],
                width,
            );
        }
        self.verify_effects(video);
        if !frame.target.native_art {
            self.verify_lights(video);
        }
        if self.stats.kind == Kind::Dungeon
            && let Some(warnings) = video.warnings.exterior()
        {
            self.warn_exterior(warnings);
        }
        self.light_scene();
        let (sx, sy) = (frame.source_width() as i32, frame.source_height() as i32);
        let x = frame.left - frame.margin * s;
        let y = frame.top - frame.margin * s;
        let (dx, dy) = self.delta;
        self.quads.push(Quad {
            plane: Plane::World,
            data: [0, 0, sx, sy, x + dx * s, y + dy * s, x, y, sx * s, sy * s],
        });
        if !frame.target.native_art {
            if let Some(mut depth) = self.relief.take() {
                depth.finish(video, self, map_ready, move_map);
                self.relief = Some(depth);
            }
            self.paint_atmosphere();
        }
        self.commit_sprites();
        self.extend_ground_fade(video, native_tags);
        let [x, y, w, h] = frame.original();
        if hud_ready {
            let tx = x + 8 * s;
            self.quads.push(Quad {
                plane: Plane::Interface,
                data: [
                    WIDTH as i32 + 8,
                    hud_y as i32,
                    248,
                    8,
                    tx,
                    y,
                    tx,
                    y,
                    248 * s,
                    8 * s,
                ],
            });
        }
        self.quads.push(Quad {
            plane: Plane::Interface,
            data: [0, hud_y as i32, 256, 192, x, y, x, y, w, h],
        });
        self.active = false;
    }

    /// Integer, top-left reference for tests, screenshots and GPU validation.
    /// No client input is sampled here.
    pub fn draw(&self, target: Surface, phase: u32, dst: &mut [u32]) -> bool {
        if self.view.target != target
            || self.quads.is_empty()
            || phase > ONE
            || target.pixel_count() != dst.len()
        {
            return false;
        }
        dst.fill(0xff000000);
        let stride = target.width as usize;
        for q in &self.quads {
            let [u, v, w, h, _, _, _, _, dw, dh] = q.data;
            let (x, y) = q.position(phase);
            let scale = dw / w;
            let x0 = x.max(0);
            let x1 = (x + dw).min(target.width);
            if x1 <= x0 {
                continue;
            }
            for sy in y.max(0)..(y + dh).min(target.height) {
                let row = (v + (sy - y) / scale) as usize * self.width + u as usize;
                let start = sy as usize * stride;
                let mut sx = x0;
                while sx < x1 {
                    let ix = (sx - x) / scale;
                    let p = self.pixels[row + ix as usize];
                    let end = (x + (ix + 1) * scale).min(x1);
                    let a = p >> 24;
                    let span = &mut dst[start + sx as usize..start + end as usize];
                    if a == 255 {
                        span.fill(p);
                    } else if a != 0 {
                        for d in span {
                            let mix = |n: u32| {
                                ((((p >> n) & 255) * a + ((*d >> n) & 255) * (255 - a) + 127) / 255)
                                    << n
                            };
                            *d = 0xff000000 | mix(16) | mix(8) | mix(0);
                        }
                    }
                    sx = end;
                }
            }
            debug_assert_eq!(dh, h * scale);
        }
        true
    }
}
