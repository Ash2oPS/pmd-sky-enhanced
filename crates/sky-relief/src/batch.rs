//! One self-contained, transient submission for the perspective 16:9 panel.
//! All offsets count 32-bit words. No host pointers occur in a submission.

use crate::{Error, Face, Field, Quad, Sample, Surface};
mod grove;
mod shore;
mod stairs;
#[cfg(test)]
mod tests;
mod walls;
pub use grove::tree_ground;
pub use stairs::{Direction, Stairs};

// Guard the far lip at z = -25 and a 26 px sprint in either direction.
// The optical axis is at (LEFT + 128, TOP + 92) in this crop.
pub const WIDTH: usize = 424;
pub const HEIGHT: usize = 320;
pub const LEFT: usize = (WIDTH - 256) / 2;
pub const TOP: usize = 80;
pub const STRIDE: usize = 512;
pub const HUD: usize = 2 * HEIGHT;
pub const TINT: usize = HUD + 9;
pub const CARDS: usize = 42;
const HEADER: usize = 16;
// Four distance samples per texel, separate from the minimap and lighting.
pub const ATLAS_ROWS: usize = 672 + (WIDTH * HEIGHT).div_ceil(4 * STRIDE);
const TEXTURE: usize = STRIDE * ATLAS_ROWS;
const START: usize = HEADER + TEXTURE;
const QUAD: usize = 12;
const LIMIT: usize = 32768;
pub const PANEL: usize = 256 * 192;
pub const MAX_WORDS: usize = START + LIMIT * QUAD + PANEL;

fn index(s: Surface) -> u8 {
    match s {
        Surface::Wall => 0,
        Surface::Floor => 1,
        Surface::Water => 2,
        Surface::Lava => 3,
        Surface::Void => 4,
        Surface::Recess => 5,
        Surface::Shoal => 6,
    }
}

fn encode(q: &Quad) -> [u32; QUAD] {
    let [a, b, c, d] = q.vertices;
    let [x, y, z] = a.position;
    let [w, h, _] = c.position;
    let material = match q.face {
        Face::Cap(s) => [-f32::from(index(s)), 0., 0., 0.],
        Face::Edge {
            upper,
            lower,
            normal,
        } => [
            1.,
            f32::from(normal[0]),
            f32::from(normal[1]),
            f32::from(index(upper) * 8 + index(lower)),
        ],
    };
    [
        x,
        y,
        w,
        h,
        z,
        b.position[2],
        c.position[2],
        d.position[2],
        material[0],
        material[1],
        material[2],
        material[3],
    ]
    .map(f32::to_bits)
}

/// Nominal native camera and motion between the previous and current frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Camera {
    pub origin: (i32, i32),
    pub delta: (i32, i32),
    pub step: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layer {
    Body,
    Shadow,
    Item,
    Effect,
}

#[derive(Clone, Copy, Debug)]
pub struct Card {
    pub layer: Layer,
    pub anchor: (i32, i32),
    pub previous: (i32, i32),
    /// Half-open screen rectangle relative to the foot.
    pub bounds: [i32; 4],
    /// Small vertical separation in sixths of a native pixel.
    pub lift: i32,
}

/// Keeps geometry while the visible contours are identical. Dynamic colours,
/// light masks, overlays and actor texels must still be supplied every frame.
pub struct Batch {
    shore: shore::Shore,
    field: Field,
    faces: Vec<Quad>,
    cached: Vec<Sample>,
    data: Vec<u32>,
    count: usize,
    stencil: Vec<u8>,
    layout: (u16, (i32, i32)),
    fixed: crate::ground::Landscape,
    painting: Option<u16>,
}

impl Default for Batch {
    fn default() -> Self {
        let mut data = Vec::with_capacity(MAX_WORDS);
        data.resize(START, 0);
        Self {
            shore: shore::Shore::default(),
            field: Field::default(),
            faces: Vec::with_capacity(8192),
            cached: Vec::new(),
            data,
            count: 0,
            stencil: Vec::new(),
            layout: (0, (0, 0)),
            fixed: crate::ground::Landscape::default(),
            painting: None,
        }
    }
}

impl Batch {
    pub fn atlas_mut(&mut self) -> &mut [u32] {
        &mut self.data[HEADER..START]
    }
    pub fn invalidate(&mut self) {
        self.data[..3].fill(0);
    }
    pub fn packet(&self) -> Option<&[u32]> {
        (self.data[0] != 0).then_some(&self.data)
    }
    /// Reset publication before any producer writes. Stale cards and old
    /// lighting must not survive even if the new scene is rejected.
    pub fn begin(&mut self) {
        self.data[..HEADER].fill(0);
        self.atlas_mut().fill(0);
    }

    /// Keep a validated map screen-aligned. Each of its four 224x128
    /// channels occupies one quadrant of the unused metadata alpha plane.
    pub fn map_pixel(&mut self, x: usize, y: usize, color: u32) -> Option<()> {
        if x >= 224 || y >= 128 || self.data[0] != 0 {
            return None;
        }
        self.data[8] = 1;
        let at = HEADER + (HEIGHT + y) * STRIDE + x;
        for (off, c) in [0, 224, 128 * STRIDE, 128 * STRIDE + 224]
            .into_iter()
            .zip(color.to_le_bytes())
        {
            self.data[at + off] = (self.data[at + off] & 0xffffff) | (u32::from(c) << 24);
        }
        Some(())
    }
    pub fn terrain(&mut self, samples: &[Sample], cam: Camera) -> Result<(), Error> {
        self.dungeon(0, samples, cam)
    }

    fn tiles(&mut self, samples: &[Sample], cam: Camera, theme: u16) -> Result<(), Error> {
        self.invalidate();
        if samples.is_empty() || cam.delta.0.unsigned_abs() > 26 || cam.delta.1.unsigned_abs() > 26
        {
            return Err(Error::Incomplete);
        }
        let trees = tree_ground(theme).is_some();
        let layout = (theme, if theme == 0 { (0, 0) } else { cam.origin });
        let dirty = trees && grove::changed(&mut self.stencil, &self.data);
        if dirty || self.layout != layout || self.cached != samples {
            self.cached.clear();
            self.field.build(samples, WIDTH, HEIGHT, true, trees)?;
            self.field.mesh(&mut self.faces, LIMIT - CARDS)?;
            self.data.truncate(START);
            if let Some(style) = walls::finish(theme) {
                walls::emit(&mut self.data, &mut self.field, &self.faces, style, cam);
            } else {
                for q in &self.faces {
                    self.data.extend_from_slice(&encode(q));
                }
            }
            if trees {
                grove::crowns(
                    &mut self.data,
                    theme,
                    cam,
                    samples,
                    &mut self.field,
                    &self.stencil,
                );
            }
            self.count = (self.data.len() - START) / QUAD;
            self.layout = layout;
            self.cached.extend_from_slice(samples);
        } else {
            self.data.truncate(START + self.count * QUAD);
        }
        let (colors, meta) = self.data[HEADER..START].split_at_mut(HEIGHT * STRIDE);
        for ((points, colors), meta) in self
            .field
            .points
            .as_chunks::<WIDTH>()
            .0
            .iter()
            .zip(colors.as_chunks_mut::<STRIDE>().0)
            .zip(meta.as_chunks_mut::<STRIDE>().0)
        {
            for ((p, c), m) in points.iter().zip(colors).zip(meta) {
                *c = (*c & 0xffffff) | (u32::from(p.encoded_height) << 24);
                *m = (*m & !0xff00) | (u32::from(index(p.surface)) << 8);
            }
        }
        self.camera(cam);
        Ok(())
    }

    /// One independent painted floor, followed by solid objects.
    pub fn objects(&mut self, model: &crate::ground::Model, cam: Camera) -> Result<(), Error> {
        self.invalidate();
        self.cached.clear();
        self.data.truncate(START);
        self.count = 0;
        if cam.delta.0.unsigned_abs() > 26 || cam.delta.1.unsigned_abs() > 26 {
            return Err(Error::Incomplete);
        }
        self.count = model.emit(&mut self.data, cam.origin)?;
        if self.count == 0 || self.count > LIMIT - CARDS {
            return Err(Error::GeometryLimit);
        }
        let (w, h) = model.size();
        self.data[12..16].copy_from_slice(&[5, 1, w.into(), h.into()]);
        self.data[HEADER + TINT * STRIDE + 2] = 255 | (u32::from(model.mode) << 8);
        self.camera(cam);
        Ok(())
    }

    /// Two separately textured ground surfaces share the capacity and the
    /// sprite/overlay format of the dungeon packet. Discard its terrain key:
    /// even a pixel-identical floor needs rebuilding on the way back.
    pub fn ground(&mut self, field: &crate::ground::Landscape, cam: Camera) -> Result<(), Error> {
        self.invalidate();
        self.cached.clear();
        self.data.truncate(START);
        self.count = 0;
        if cam.delta.0.unsigned_abs() > 26 || cam.delta.1.unsigned_abs() > 26 {
            return Err(Error::Incomplete);
        }
        if let Some(id) = field.summit {
            return self.monument(id, cam, None);
        }
        let back = field.emit(&mut self.data, cam.origin)?;
        self.count = (self.data.len() - START) / QUAD;
        if self.count > LIMIT - CARDS || back == 0 || back > self.count {
            return Err(Error::GeometryLimit);
        }
        let (w, h) = field.size();
        self.data[12..16].copy_from_slice(&[1, back as u32, w.into(), h.into()]);
        // The second half of a ground atlas is a full-colour foreground,
        // never the four alpha channels of the dungeon map.
        self.data[HEADER + TINT * STRIDE + 2] = 255 | (u32::from(field.water) << 8);
        self.camera(cam);
        Ok(())
    }

    /// The two fixed summit arenas share their painting with the field
    /// renderer. Preserve the dungeon readout, visibility and menu channels.
    pub fn dungeon(&mut self, theme: u16, samples: &[Sample], cam: Camera) -> Result<(), Error> {
        let pitch = WIDTH + 2 * crate::SIDE;
        if samples.len() != pitch * (HEIGHT + crate::NORTH + crate::SOUTH)
            || cam.delta.0.unsigned_abs() > 26
            || cam.delta.1.unsigned_abs() > 26
        {
            self.invalidate();
            return Err(Error::Incomplete);
        }
        match theme {
            0..170 => self.tiles(samples, cam, theme),
            179 => self.monument(72, cam, Some(samples)),
            183 => self.monument(73, cam, Some(samples)),
            _ => self.painted_room(theme, samples, cam),
        }?;
        let banks = self.shore.write(&mut self.data[HEADER..START]);
        self.data[HEADER + TINT * STRIDE + 1] = banks.tint();
        if banks.wet() {
            self.data[HEADER + TINT * STRIDE + 10] |= 1;
        }
        Ok(())
    }

    fn painted_room(&mut self, theme: u16, samples: &[Sample], cam: Camera) -> Result<(), Error> {
        let Some((w, h)) = crate::ground::landmarks::arenas::arena(theme) else {
            return self.tiles(samples, cam, theme);
        };
        if !(0..=i32::from(w) - 256).contains(&cam.origin.0)
            || !(0..=i32::from(h) - 192).contains(&cam.origin.1)
        {
            return self.tiles(samples, cam, theme);
        }
        self.invalidate();
        self.cached.clear();
        self.data.truncate(START);
        if self.painting != Some(theme) {
            self.fixed.arena(theme, (w, h));
            self.painting = Some(theme);
        }
        self.count = self.fixed.emit(&mut self.data, cam.origin)?;
        if matches!(theme, 170 | 174 | 177 | 182 | 189 | 191 | 195) {
            submerge(&mut self.data[START..], samples, theme);
        }
        let materials = &mut self.data[HEADER + HEIGHT * STRIDE..][..HEIGHT * STRIDE];
        let stride = WIDTH + 2 * crate::SIDE;
        for (dst, src) in materials
            .as_chunks_mut::<STRIDE>()
            .0
            .iter_mut()
            .zip(samples.chunks_exact(stride).skip(crate::NORTH))
        {
            for (dst, s) in dst[..WIDTH].iter_mut().zip(&src[crate::SIDE..]) {
                *dst = (*dst & !0xff00) | (u32::from(index(s.surface)) << 8);
            }
        }
        self.data[12..16].copy_from_slice(&[4, self.count as u32, w.into(), h.into()]);
        self.camera(cam);
        Ok(())
    }

    fn monument(&mut self, id: u16, cam: Camera, arena: Option<&[Sample]>) -> Result<(), Error> {
        self.invalidate();
        self.cached.clear();
        self.data.truncate(START);
        self.count = 0;
        if cam.delta.0.unsigned_abs() > 26
            || cam.delta.1.unsigned_abs() > 26
            || !(0..=552 - 256).contains(&cam.origin.0)
            || !(0..=576 - 192).contains(&cam.origin.1)
        {
            return Err(Error::Incomplete);
        }
        let atlas = &mut self.data[HEADER..START];
        crate::ground::landmarks::summit::prepare(atlas, id, cam.origin, arena);
        crate::ground::landmarks::summit::emit(&mut self.data, id, cam.origin);
        self.count = (self.data.len() - START) / QUAD;
        if self.count == 0 || self.count > LIMIT - CARDS {
            return Err(Error::GeometryLimit);
        }
        let ground = u32::from(arena.is_none());
        self.data[12..16].copy_from_slice(&[2 + ground, u32::from(id), 552, 576]);
        self.data[HEADER + TINT * STRIDE + 2] = 255 * ground;
        self.camera(cam);
        Ok(())
    }

    fn camera(&mut self, cam: Camera) {
        self.data[1..8].copy_from_slice(&[
            self.count as u32,
            0,
            cam.origin.0 as u32,
            cam.origin.1 as u32,
            cam.delta.0 as u32,
            cam.delta.1 as u32,
            (cam.step % 3_600_000) as u32 + 1,
        ]);
    }

    /// Return the atlas coordinates of the top-left visible texel.
    pub fn card(&mut self, card: Card) -> Option<(usize, usize)> {
        self.push_card(card, false, [false; 2])
    }

    /// The caller has verified the off-panel texels in this submission.
    /// Two header words carry one bit per sprite, independent of terrain count.
    /// Native-only sprites keep their interpolated scanout clip.
    pub fn extended_card(&mut self, card: Card) -> Option<(usize, usize)> {
        self.push_card(card, true, [false; 2])
    }

    /// Leave one texel on either side of a split axis for the lighting
    /// shader's neighbour reads. Return the first *visible* texel.
    pub fn bordered_card(&mut self, card: Card, split: [bool; 2]) -> Option<(usize, usize)> {
        self.push_card(card, true, split)
    }

    fn push_card(
        &mut self,
        card: Card,
        extended: bool,
        split: [bool; 2],
    ) -> Option<(usize, usize)> {
        let slot = self.data[2] as usize;
        if slot >= CARDS || self.data[1] == 0 || self.data[0] != 0 {
            return None;
        }
        let [x, y, r, b] = card.bounds;
        let (ax, ay) = card.anchor;
        let anchored = if extended {
            let on_axis = |p: i32, offset: usize, length: usize| {
                (-(offset as i32)..(length - offset) as i32).contains(&p)
            };
            on_axis(ax, LEFT, WIDTH) && on_axis(ay, TOP, HEIGHT)
        } else {
            (-32..288).contains(&ax) && (-32..224).contains(&ay)
        };
        if !anchored
            || !(1..=32 - 2 * i32::from(split[0])).contains(&r.checked_sub(x)?)
            || !(1..=32 - 2 * i32::from(split[1])).contains(&b.checked_sub(y)?)
            || card.lift.unsigned_abs() > 24
            || card.previous.0.abs_diff(ax) > 52
            || card.previous.1.abs_diff(ay) > 52
            || [x, y, r, b].iter().any(|a| a.unsigned_abs() > 64)
        {
            return None;
        }
        let u = 448 + 32 * (slot % 2) + usize::from(split[0]);
        let v = 32 * (slot / 2) + usize::from(split[1]);
        let role = match card.layer {
            Layer::Body => 2.,
            Layer::Shadow => 3.,
            Layer::Item => 4.,
            Layer::Effect => 5.,
        };
        self.data.extend_from_slice(
            &[
                (ax + LEFT as i32) as f32,
                (ay + TOP as i32) as f32,
                (card.previous.0 - ax) as f32,
                (card.previous.1 - ay) as f32,
                x as f32,
                y as f32,
                r as f32,
                b as f32,
                role,
                u as f32,
                v as f32,
                card.lift as f32 / 6.,
            ]
            .map(f32::to_bits),
        );
        if extended {
            self.data[10 + slot / 32] |= 1 << (slot % 32);
        }
        self.data[2] += 1;
        Some((u, v))
    }
    pub fn seal(&mut self) -> bool {
        self.finish(None)
    }

    /// A separate straight-alpha image follows the last instance. It uses
    /// the ordinary rectangle renderer, never the world depth buffer.
    pub fn finish(&mut self, overlay: Option<(&[u32], bool)>) -> bool {
        if self.data[0] != 0
            || self.data[1] == 0
            || self.data.len() != START + (self.data[1] as usize + self.data[2] as usize) * QUAD
        {
            return false;
        }
        self.data[9] = 0;
        if let Some((pixels, modal)) = overlay {
            if pixels.len() != PANEL {
                return false;
            }
            self.data.extend_from_slice(pixels);
            self.data[9] = 1 + u32::from(modal);
        }
        self.data[0] = 0x524c4631;
        true
    }
}

// The painted surface has one vertex every four pixels. Bound each step
// towards a basin to four units, even across a diagonal. The halo covers
// every neighbour that can affect the deepest basin at any scroll phase.
fn submerge(strips: &mut [u32], samples: &[Sample], theme: u16) {
    const PAD: usize = 6;
    const COLS: usize = WIDTH / 4 + 2 + 2 * PAD;
    const ROWS: usize = HEIGHT / 4 + 2 + 2 * PAD;
    const {
        assert!(crate::SIDE >= 4 * PAD + 6);
        assert!(crate::NORTH >= 4 * PAD + 6 && crate::SOUTH >= 4 * PAD + 6);
    }
    let pitch = WIDTH + 2 * crate::SIDE;
    let x0 = strips[0] as usize;
    let y0 = (strips[1] & 65535) as usize;
    let left = x0 + crate::SIDE - 4 * (PAD + 1);
    let top = y0 + crate::NORTH - 4 * (PAD + 1);
    // Each entry is an average of four surrounding materials in Q2 units.
    let mut depth = [[0u8; COLS]; ROWS];
    for (j, row) in depth.iter_mut().enumerate() {
        for (i, drop) in row.iter_mut().enumerate() {
            let center = (top + 4 * j) * pitch + left + 4 * i;
            for corner in [
                center - 2 * pitch - 2,
                center - 2 * pitch + 1,
                center + pitch - 2,
                center + pitch + 1,
            ] {
                *drop += match samples[corner].surface {
                    s @ (Surface::Water | Surface::Lava | Surface::Void) => {
                        (-s.level(0) / crate::UNIT) as u8
                    }
                    Surface::Recess => 5,
                    _ => 0,
                };
            }
        }
    }
    if theme != 195 {
        // Opposite sweeps give the same depth at shared strip vertices.
        for reverse in [false, true] {
            for j in 0..ROWS {
                let y = if reverse { ROWS - 1 - j } else { j };
                let prev = if reverse {
                    (y + 1).min(ROWS - 1)
                } else {
                    y.saturating_sub(1)
                };
                let mut side = u8::MAX;
                for i in 0..COLS {
                    let x = if reverse { COLS - 1 - i } else { i };
                    let row = &depth[prev];
                    let near = side
                        .min(row[x])
                        .min(row[x.saturating_sub(1)])
                        .min(row[(x + 1).min(COLS - 1)]);
                    side = depth[y][x].min(near + 16);
                    depth[y][x] = side;
                }
            }
        }
    }
    for band in strips.as_chunks_mut::<QUAD>().0 {
        let x = (band[0] as usize - x0) / 4 + PAD;
        let y = ((band[1] & 65535) as usize - y0) / 4 + PAD + 1;
        let n = (band[1] >> 16) as usize;
        for (i, p) in band[2..2 * n + 4].iter_mut().enumerate() {
            let drop = u32::from(depth[y - i % 2][x + i / 2]);
            if drop == 0 {
                continue;
            }
            if theme == 195 {
                // This dry recess keeps its original projected rise.
                *p -= drop * (8 + (2 << 13));
                continue;
            }
            // Count the authored cliff towards the target. Both Q5 fields
            // stay in range. Match the painting's ~6% projected displacement.
            let existing = (64u32 * 32).saturating_sub(*p & 8191);
            let dz = (drop * 8).saturating_sub(existing);
            *p -= dz + (((dz + 8) / 16) << 13);
        }
    }
}
