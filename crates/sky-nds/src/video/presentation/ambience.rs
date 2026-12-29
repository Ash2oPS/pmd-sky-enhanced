//! Dungeon lighting is a presentation pass on confirmed tiles. Positions
//! and phases depend only on public floor identity and the simulation step.
//! Geometry, camera, ROM and the native reference buffer are never written.
use super::sprites::flash;
use super::{DisplayList, Frame, MAX_SIDE, SPRINT_MARGIN, Scene};
use crate::world::dungeon::emission::Source;
use occlusion::{Rows, Tables, U};
use sky_relief::batch::{HEIGHT, LEFT, TOP, WIDTH};
mod bloom;
mod body;
mod bounce;
mod catalog;
pub(super) mod climate;
mod contours;
mod motion;
mod occlusion;
mod paint;
pub(super) mod reach;
mod spectrum;
pub(super) mod sun;
#[cfg(test)]
mod tests;

const CELL: i32 = 24;
const COLS: usize = 56;
const LINES: usize = 32;
const SITE: usize = 5;
const ACROSS: usize = COLS.div_ceil(SITE);
const DOWN: usize = LINES.div_ceil(SITE);
const MAX_EMITTERS: usize = 2 * ACROSS * DOWN + 2;
// Frame::fit centers dungeon views even at the edge of a floor. The
// native and relief crops are concentric and both fit the sprite mask.
const BUFFER: usize = MAX_SIDE * (384 + SPRINT_MARGIN as usize * 2);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Motif {
    Surf,
    Tide,
    Mist,
    Bloom,
    Wind,
    Pollen,
    Dust,
    Steam,
    Ember,
    Arc,
    Prism,
    Shade,
    Star,
    Time,
    Snow,
    Mire,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Style {
    motif: Motif,
    sky: u32,
    color: [u32; 2],
    power: u8,
    cycle: u16,
}

const fn style(motif: Motif, sky: u32, key: u32, fill: u32, power: u8, cycle: u16) -> Style {
    Style {
        motif,
        sky,
        color: [key, fill],
        power,
        cycle,
    }
}

#[derive(Default, Debug, Copy, Clone, Eq, PartialEq)]
struct Pt(i32, i32);
impl Pt {
    fn at(self, x: i32, y: i32) -> Self {
        Self(self.0 + x, self.1 + y)
    }
    fn delta(self, b: Self) -> Self {
        Self(self.0 - b.0, self.1 - b.1)
    }
    fn cell(self) -> Self {
        Self(self.0.div_euclid(CELL), self.1.div_euclid(CELL))
    }
    fn len2(self) -> i32 {
        self.0 * self.0 + self.1 * self.1
    }
}

struct Grid {
    tiles: [[u8; COLS]; LINES],
    sight: Option<crate::world::dungeon::terrain::Sight>,
    opening: Option<(crate::world::dungeon::terrain::Sight, u8)>,
    edges: Box<[[u32; 24]]>,
    candidates: Box<[[u32; 24]]>,
}
impl Default for Grid {
    fn default() -> Self {
        Self {
            tiles: [[0; COLS]; LINES],
            sight: None,
            opening: None,
            edges: vec![[0; 24]; COLS * LINES].into_boxed_slice(),
            candidates: vec![[0; 24]; COLS * LINES].into_boxed_slice(),
        }
    }
}

impl Grid {
    fn at(&self, Pt(x, y): Pt) -> u8 {
        if (x as u32) < COLS as u32 && (y as u32) < LINES as u32 {
            self.tiles[y as usize][x as usize]
        } else {
            0
        }
    }
    fn free(&self, c: Pt) -> bool {
        self.at(c) != 0
    }
}

#[derive(Clone, Copy, Default)]
struct Crop {
    origin: Pt,
    stride: usize,
    height: usize,
}
impl Crop {
    fn fit(frame: Frame, relief: bool) -> Self {
        let (u, v) = frame.native_offset();
        let (w, h) = (frame.source_width(), frame.source_height());
        let (l, t, r, b) = if relief {
            (
                u.max(LEFT),
                v.max(TOP),
                (w - u).max(WIDTH - LEFT),
                (h - v).max(HEIGHT - TOP),
            )
        } else {
            (u, v, w - u, h - v)
        };
        Self {
            origin: Pt(frame.camera.0 - l as i32, frame.camera.1 - t as i32),
            stride: l + r,
            height: t + b,
        }
    }

    fn near(&self, pos: Pt) -> bool {
        let Pt(x, y) = pos.delta(self.origin);
        x >= -U && y >= -U && x < self.stride as i32 + U && y < self.height as i32 + U
    }
}

struct Emitter {
    pos: Pt,
    visibility: Rows,
    gain: u8,
    burst: Option<usize>,
}

pub(super) struct Atmosphere {
    tables: Tables,
    grid: Grid,
    style: Option<Style>,
    pub(super) flash: Option<flash::Witness>,
    pub(super) sources: [Option<Source>; 4],
    bounces: [bounce::Bounce; 2],
    bursts: Box<[[u8; bloom::SIDE]]>,
    exposure: u8,
    camera: Pt,
    crop: Crop,
    field: Box<[[u8; 2]]>,
    lamps: Vec<Emitter>,
    // Local cell index + 1 in each site, zero when undiscovered.
    anchors: [[u8; ACROSS]; DOWN],
    secondary: [[u8; ACROSS]; DOWN],
    particles: bool,
    last: Option<(u64, u64)>,
}

impl Atmosphere {
    pub(super) fn new(particles: bool) -> Self {
        Self {
            tables: Tables::new(),
            grid: Grid::default(),
            style: None,
            flash: None,
            sources: [None; 4],
            bounces: Default::default(),
            bursts: vec![[0; bloom::SIDE]; bloom::SIDE * 2].into_boxed_slice(),
            exposure: 16,
            camera: Pt::default(),
            crop: Crop::default(),
            field: vec![[0; 2]; BUFFER].into_boxed_slice(),
            lamps: Vec::with_capacity(MAX_EMITTERS),
            anchors: [[0; ACROSS]; DOWN],
            secondary: [[0; ACROSS]; DOWN],
            particles,
            last: None,
        }
    }

    pub(super) fn prepare(
        &mut self,
        scene: &Scene<'_>,
        frame: Frame,
        relief: bool,
        step: u64,
        memory: &crate::video::memory::Memory,
        io: &[u8],
    ) {
        self.style = None;
        self.flash = None;
        self.sources = [None; 4];
        self.lamps.clear();
        let previous = self.last.take();
        let Scene::Dungeon(room) = scene else { return };
        // Explicitly discard the low 24 bits (spawn and stairs).
        let place = room.identity() >> 24;
        let section = (place >> 24) as u8;
        let floor = (place >> 32) as u8;
        let Some(mut style) = catalog::select(section, (place >> 8) as u16, place as u8) else {
            return;
        };
        let fade = (super::half(io, 0x6c) & 31).min(16) as u32;
        if floor == 0 || fade == 16 {
            return;
        }
        let crop = Crop::fit(frame, relief);
        if crop.stride * crop.height > self.field.len() {
            return;
        }
        let elapsed = previous
            .filter(|&(key, _)| key == place)
            .and_then(|(_, n)| step.checked_sub(n))
            .filter(|&n| n <= 1);
        if elapsed.is_none() {
            self.anchors = [[0; ACROSS]; DOWN];
            self.secondary = [[0; ACROSS]; DOWN];
        }
        for b in &mut self.bounces {
            b.decay(elapsed);
        }
        let full = room.full_skylight();
        self.grid.update_sight(room.sight(), elapsed);
        for (y, row) in self.grid.tiles.iter_mut().enumerate() {
            for (x, tile) in row.iter_mut().enumerate() {
                *tile = match room.light_tile((x as i32) * CELL, (y as i32) * CELL) {
                    None => 0,
                    Some(liquid) => {
                        let age = elapsed.map_or(16, |n| ((*tile & 31) + n as u8).clamp(1, 16));
                        age | (u8::from(liquid) << 7)
                    }
                };
            }
        }
        self.grid.contours(room, memory, io, crop);
        // Keep the game's own darkness and fade curve authoritative.
        if !full {
            style.sky = 0xffffff;
        }
        self.exposure = 16 - fade as u8;
        if fade != 0 {
            let channel =
                |s: u32| ((((style.sky >> s) & 255) * (16 - fade) + 255 * fade + 8) >> 4) << s;
            style.sky = channel(16) | channel(8) | channel(0);
            style.power = (u32::from(style.power) * (16 - fade) / 16) as u8;
        }
        self.last = Some((place, step));
        self.camera = Pt(frame.camera.0, frame.camera.1);
        self.begin(style, crop, (place ^ (place >> 32)) as u32, step);
    }

    fn begin(&mut self, style: Style, crop: Crop, seed: u32, step: u64) {
        self.crop = crop;
        self.style = Some(style);
        self.tables.focus(style.motif);
        self.lamps.clear();
        self.field[..crop.stride * crop.height].fill([0; 2]);
        self.populate(style, seed, step);
        if self.grid.has_veil() {
            for (j, row) in self.field[..crop.stride * crop.height]
                .chunks_exact_mut(crop.stride)
                .enumerate()
            {
                for (i, flux) in row.iter_mut().enumerate() {
                    if *flux == [0, 0] {
                        continue;
                    }
                    let level = u16::from(self.grid.level(crop.origin.at(i as i32, j as i32)));
                    *flux = flux.map(|v| ((u16::from(v) * level + 127) / 255) as u8);
                }
            }
        }
    }

    /// The ground projection follows the sum of incoming visible flux.
    /// No nearest-light switch when two small sources cross.
    fn cast(&self, x: i32, y: i32, default: Pt) -> Pt {
        self.project_shadow(x, y, default, false)
    }

    fn project_shadow(&self, x: i32, y: i32, default: Pt, daylight: bool) -> Pt {
        let p = self.camera.at(x, y);
        let mut sum = 0.;
        let mut dir = [0.; 2];
        for lamp in &self.lamps {
            if daylight && lamp.burst.is_none() {
                continue;
            }
            let d = p.delta(lamp.pos);
            if !occlusion::reaches(&lamp.visibility, d) {
                continue;
            }
            let weight = if let Some(slot) = lamp.burst {
                let half = bloom::SIDE as i32 / 2;
                let (x, y) = ((d.0 + half) as usize, (d.1 + half) as usize);
                if x >= bloom::SIDE || y >= bloom::SIDE {
                    continue;
                }
                f32::from(self.bursts[slot * bloom::SIDE + y][x])
            } else {
                f32::from(self.tables.falloff[(d.1 + U) as usize][(d.0 + U) as usize])
                    * f32::from(lamp.gain)
                    * f32::from(self.grid.level(p))
                    / (255. * 255.)
            };
            let k = weight / ((d.len2() + 64) as f32).sqrt();
            sum += weight;
            dir[0] += k * d.0 as f32;
            dir[1] += k * d.1 as f32;
        }
        if sum < 1. {
            return default;
        }
        let mix = (sum / 80.).min(1.);
        let component =
            |base: i32, f: f32| ((1. - mix) * base as f32 + mix * f / sum).round() as i32;
        Pt(
            component(default.0, dir[0] * 64.),
            component(default.1, dir[1] * 42.),
        )
    }
}

/// Round symmetrically before fitting or indexing a signed shadow.
#[inline]
pub(super) fn offset(percent: i32, height: i32) -> i32 {
    (height * percent + 50 * percent.signum()) / 100
}

impl DisplayList {
    /// Local skylight and moving lights are optional. Disabling them also
    /// releases the logical-resolution light field. No native scanout changes.
    pub fn dungeon_atmosphere(&mut self, enabled: bool, particles: bool) {
        if enabled {
            self.ambience
                .get_or_insert_with(|| Box::new(Atmosphere::new(particles)))
                .particles = particles;
        } else {
            self.ambience = None
        }
    }

    pub(super) fn shadow_vector(&self, x: i32, y: i32, base: (i32, i32)) -> (i32, i32) {
        let Some(lights) = self.ambience.as_ref().filter(|l| l.style.is_some()) else {
            return base;
        };
        let Pt(dx, dy) = lights.cast(x, y, Pt(base.0, base.1));
        (dx, dy)
    }

    pub(super) fn relief_shadow(&self, x: i32, y: i32, bearing: Option<(i32, i32)>) -> (i32, i32) {
        let Some((dx, dy)) = bearing else {
            return self.shadow_vector(x, y, (53, 29));
        };
        let Some(lights) = self.ambience.as_ref() else {
            return (dx, dy);
        };
        if lights.bounces.iter().all(|b| b.light.power == 0) {
            return (dx, dy);
        }
        let Pt(sx, sy) = lights.project_shadow(x, y, Pt(dx, dy), true);
        (sx, sy)
    }

    pub(super) fn verify_lights(&mut self, video: &super::Video) {
        if let Some(mut light) = self.ambience.take() {
            let burst = light.flash.and_then(|candidate| {
                flash::scan(candidate, video).map(|g| spectrum::Ink::observed(candidate, g))
            });
            light.impacts(self, burst);
            light.flash = None;
            self.ambience = Some(light);
        }
    }
}
