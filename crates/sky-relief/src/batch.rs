//! One self-contained, transient submission for the perspective 16:9 panel.
//! All offsets count 32-bit words. No host pointers occur in a submission.

use crate::{Error, Face, Field, Quad, Sample, Surface};
mod stairs;
#[cfg(test)]
mod tests;
pub use stairs::{Direction, Stairs};

// Guard the far lip at z = -28 and a 26 px sprint in either direction.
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
const TEXTURE: usize = STRIDE * 672;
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
    field: Field,
    faces: Vec<Quad>,
    cached: Vec<Sample>,
    data: Vec<u32>,
    count: usize,
    lava: bool,
}

impl Default for Batch {
    fn default() -> Self {
        let mut data = Vec::with_capacity(MAX_WORDS);
        data.resize(START, 0);
        Self {
            field: Field::default(),
            faces: Vec::with_capacity(8192),
            cached: Vec::new(),
            data,
            count: 0,
            lava: false,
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
        self.invalidate();
        if samples.is_empty() || cam.delta.0.unsigned_abs() > 26 || cam.delta.1.unsigned_abs() > 26
        {
            return Err(Error::Incomplete);
        }
        let base = START + self.count * QUAD;
        self.data.truncate(base);
        if self.cached != samples {
            self.cached.clear();
            self.field.rebuild(samples, WIDTH, HEIGHT, true)?;
            self.field.mesh(&mut self.faces, LIMIT - CARDS)?;
            self.data.truncate(START);
            for q in &self.faces {
                self.data.extend_from_slice(&encode(q));
            }
            self.count = self.faces.len();
            self.lava = self
                .faces
                .iter()
                .any(|q| q.face == Face::Cap(Surface::Lava));
            self.cached.extend_from_slice(samples);
        }
        self.data[HEADER + TINT * STRIDE + 1] = if self.lava { 255 } else { 0 };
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
        self.data[1..8].copy_from_slice(&[
            self.count as u32,
            0,
            cam.origin.0 as u32,
            cam.origin.1 as u32,
            cam.delta.0 as u32,
            cam.delta.1 as u32,
            (cam.step % 3_600_000) as u32 + 1,
        ]);
        Ok(())
    }

    /// Return the atlas coordinates of the top-left visible texel.
    pub fn card(&mut self, card: Card) -> Option<(usize, usize)> {
        self.push_card(card, false)
    }

    /// The caller has verified the off-panel texels in this submission.
    /// Two header words carry one bit per sprite, independent of terrain count.
    /// Native-only sprites keep their interpolated scanout clip.
    pub fn extended_card(&mut self, card: Card) -> Option<(usize, usize)> {
        self.push_card(card, true)
    }

    fn push_card(&mut self, card: Card, extended: bool) -> Option<(usize, usize)> {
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
            || !(1..=32).contains(&r.checked_sub(x)?)
            || !(1..=32).contains(&b.checked_sub(y)?)
            || card.lift.unsigned_abs() > 24
            || card.previous.0.abs_diff(ax) > 52
            || card.previous.1.abs_diff(ay) > 52
            || [x, y, r, b].iter().any(|a| a.unsigned_abs() > 64)
        {
            return None;
        }
        let u = 448 + 32 * (slot % 2);
        let v = 32 * (slot / 2);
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
