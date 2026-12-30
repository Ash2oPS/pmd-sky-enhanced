//! Separate the current native scanout into the terrain, upright sprites,
//! transient hit effects, and the final interactive window plane. No pixel or
//! cursor from a previous frame is used to cover a missing observation.
use super::{
    Batch, Card, Cast, HEIGHT, HUD, LEFT, Layer, Layers, MapLayer, Memory, STRIDE, Shadow, Stamp,
    TOP, Transcript, Video, terrain,
};
use crate::video::{half, presentation::layers};
use sky_relief::batch::PANEL;

mod coverage;

const MASK: u32 = 1;
const RGB: u32 = 0xff_ffff;
const ALPHA: u32 = 0xff00_0000;
// Reserved body opacity. The shader restores full coverage without adding
// light to a pixel that has already passed through the native veil.
const DIMMED: u32 = 0xfe00_0000;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Screen,
    Marker,
    Scene(Layer),
}

pub(super) struct Planes {
    // Owner in the high byte for scene pixels, straight opacity for windows.
    scene: Box<[u32]>,
    front: Box<[u32]>,
    glyphs: Box<[u32]>,
    bounds: Stamp,
    roles: [Role; 128],
    witnesses: [bool; 128],
    shaded: Box<[u64]>,
    modal: bool,
    ink: bool,
}

impl Default for Planes {
    fn default() -> Self {
        Self {
            scene: vec![0; PANEL].into_boxed_slice(),
            front: vec![0; PANEL].into_boxed_slice(),
            glyphs: vec![0; PANEL].into_boxed_slice(),
            bounds: Stamp::new(Layer::Effect, (0, 0), 0),
            roles: [Role::Screen; 128],
            witnesses: [false; 128],
            shaded: vec![0; PANEL / 64].into_boxed_slice(),
            modal: false,
            ink: false,
        }
    }
}

impl Planes {
    pub fn prepare(&mut self, memory: &Memory) {
        for (i, dst) in self.roles.iter_mut().enumerate() {
            let attr = half(&memory.oam, 8 * i + 4);
            *dst = match attr {
                0x01dd if i == 0 => Role::Marker,
                _ if attr & 0x0c00 < 0x0800 => Role::Screen,
                0x0dd0 | 0x0dd1 | 0x0dd4 | 0x0dd5 => Role::Scene(Layer::Shadow),
                _ if attr & 0x03ff >= 0x0200 || attr == 0x3da8 => Role::Scene(Layer::Effect),
                _ => Role::Scene(Layer::Body),
            };
        }
    }

    pub fn qualify(&mut self, display: &super::DisplayList, cast: &Cast) {
        self.witnesses = std::array::from_fn(|i| {
            display.current[i].impact()
                || cast[i].is_some_and(|s| s.layer == Layer::Body && !s.marker)
        });
        for (i, piece) in display.current.iter().enumerate() {
            if let Some(ink) = piece.relief_ink(display)
                && ink.layer == Layer::Body
            {
                self.witnesses[i] = true;
                if let Some(group) = ink.joined {
                    for part in group.strips.into_iter().flatten() {
                        self.witnesses[usize::from(part)] = true;
                    }
                }
            }
        }
    }

    fn through_veil(&mut self, i: usize, color: u16, under: (u8, u32), native: u32) -> bool {
        let (owner, pixel) = under;
        if color != 0x8000
            || owner < 128
            || !self.witnesses[usize::from(owner - 128)]
            || layers::dimmed(pixel) != native
        {
            return false;
        }
        self.shaded[i / 64] |= 1 << (i % 64);
        true
    }

    fn shaded(&self, i: usize) -> bool {
        self.shaded[i / 64] & (1 << (i % 64)) != 0
    }

    pub fn overlay(&self) -> Option<(&[u32], bool)> {
        self.ink.then_some((&self.front, self.modal))
    }

    fn windows(&mut self, transcript: &Transcript) {
        self.scene.fill(0);
        self.shaded.fill(0);
        self.front.fill(0);
        self.glyphs.fill(0);
        self.bounds = Stamp::new(Layer::Effect, (0, 0), 0);
        self.ink = false;
        self.modal = false;
        for window in transcript.windows().iter().filter(|w| w.engine == 0) {
            let [x, y, w, h] = window.frame;
            if x < 0 || y < 0 || w <= 0 || h <= 0 || x > 256 - w || y > 192 - h {
                continue;
            }
            for row in y..y + h {
                let start = (row * 256 + x) as usize;
                self.front[start..start + w as usize].fill(MASK);
            }
            self.modal |= window.kind != super::super::WindowKind::Alert;
        }
    }

    // Large GX plates can precede their transcript by one frame, e.g.
    // during the wipe that opens the menu. Small groups of glyphs outside
    // the boxes are positioned on the scene (damage or healing).
    fn opening(&self, video: &Video, owners: &[u8]) -> bool {
        let mut count = 0;
        for (i, &source) in owners.iter().enumerate().skip(8 * 256) {
            if source != 1 || self.front[i] != 0 {
                continue;
            }
            let (gx, a) = video.raster.pixel(i % 256, i / 256);
            if a != 16 || gx & 0x7fff != 0 {
                count += 1;
                if count > 512 {
                    return true;
                }
            }
        }
        false
    }

    #[allow(clippy::too_many_arguments)]
    pub fn split(
        &mut self,
        video: &Video,
        layers: &Layers,
        transcript: &Transcript,
        map: Option<&MapLayer>,
        moved: bool,
        batch: &mut Batch,
        cast: &mut Cast,
    ) -> Option<()> {
        self.windows(transcript);
        let owners = video.owners.as_deref()?;
        let native = video.screens().1;
        let opening = self.opening(video, owners);
        self.modal |= opening;
        for (i, &tag) in owners.iter().enumerate() {
            let (x, y) = (i % 256, i / 256);
            let at = (TOP + y) * STRIDE + LEFT + x;
            let in_window = self.front[i] == MASK;
            self.front[i] = 0;
            let mut pixel = (tag, native[i]);
            let role = tag.checked_sub(128).map(|k| self.roles[usize::from(k)]);
            let gx = tag == 1;
            let (color, alpha) = if gx { video.raster.pixel(x, y) } else { (0, 0) };
            let veil = gx && alpha == 16 && color & 0x7fff == 0;
            let on_map = (8..232).contains(&x) && (8..136).contains(&y);
            let floating = gx && layers.floating(i);
            if layers.hud_pixel(i, tag)
                || (gx && !floating && !veil && alpha == 31 && y < 8 && x >= 8 && !in_window)
            {
                batch.atlas_mut()[(HUD + y) * STRIDE + x] = native[i];
                pixel = layers.underneath(i);
            } else if let Some(base) = map.and_then(|m| m.pixel(i)) {
                if !moved {
                    batch.map_pixel(x - 8, y - 8, native[i])?;
                }
                pixel = base;
            } else if veil {
                // Require both an independently identified sprite and this
                // exact scanline composite. Never publish its undimmed ink.
                let under = layers.underneath(i);
                if !self.through_veil(i, color, under, video.panels[1][i]) {
                    self.scene[i] = MASK;
                    continue;
                }
                pixel = (under.0, native[i]);
            } else if on_map && !in_window && !opening && (tag == 2 || role == Some(Role::Marker)) {
                // Text and the map share a priority. Keep a partial map on
                // the main panel when its complete split is not available.
                batch.map_pixel(x - 8, y - 8, native[i])?;
                pixel = layers.underneath(i);
            } else if gx || tag == 2 || matches!(role, Some(Role::Screen | Role::Marker)) {
                pixel = layers.underneath(i);
                if gx && !in_window && !opening && (y >= 8 || floating) {
                    self.glyphs[i] = if floating && alpha < 31 {
                        layers::unmixed(color, alpha, pixel.1, native[i]).unwrap_or(native[i])
                    } else {
                        native[i]
                    };
                    self.bounds.add(x as i32, y as i32);
                } else {
                    self.front[i] = if gx && (1..31).contains(&alpha) {
                        layers::unmixed(color, alpha, pixel.1, native[i]).unwrap_or(native[i])
                    } else {
                        native[i]
                    };
                    self.ink = true;
                }
            }
            let (owner, c) = pixel;
            match owner {
                8 => {
                    let atlas = batch.atlas_mut();
                    if tag == 8
                        && atlas[at] != c
                        && !terrain::conservative_edge(atlas, at, c)
                        && atlas[at + HEIGHT * STRIDE] & 0xff0000 == 0
                    {
                        atlas[at] = c;
                    }
                }
                4 => {
                    // The move selection grid is attached to the floor.
                    let atlas = batch.atlas_mut();
                    atlas[at] = c;
                    atlas[at + HEIGHT * STRIDE] |= 0xff0000;
                }
                1 => (),
                128..=255 => {
                    let slot = usize::from(owner - 128);
                    let stamp = cast[slot].get_or_insert_with(|| {
                        let layer = match self.roles[slot] {
                            Role::Scene(layer) => layer,
                            _ => Layer::Effect,
                        };
                        Stamp {
                            marker: true,
                            ..Stamp::new(layer, (0, 0), u64::MAX)
                        }
                    });
                    stamp.add(x as i32, y as i32);
                    self.scene[i] = (u32::from(owner) << 24) | (c & RGB);
                }
                _ => {
                    // A localized unsupported owner is still a visible pixel.
                    if self.front[i] == 0 {
                        self.front[i] = native[i];
                        self.ink = true;
                    }
                }
            }
        }
        for a in cast
            .iter_mut()
            .flatten()
            .filter(|a| a.id == u64::MAX && a.visible())
        {
            let [x, y, r, b] = a.bounds;
            let foot = if a.layer == Layer::Body {
                b - 2
            } else {
                (y + b) / 2
            };
            a.anchor = ((x + r) / 2, foot);
        }
        Some(())
    }

    pub fn emit_glyphs(&mut self, batch: &mut Batch) {
        if !self.bounds.visible() {
            return;
        }
        let [left, top, right, bottom] = self.bounds.bounds;
        for y in (top..bottom).step_by(32) {
            for x in (left..right).step_by(32) {
                let mut s = Stamp::new(Layer::Effect, (x, y), 0);
                for j in y..bottom.min(y + 32) {
                    for k in x..right.min(x + 32) {
                        if self.glyphs[(j * 256 + k) as usize] != 0 {
                            s.add(k, j);
                        }
                    }
                }
                if s.visible() {
                    let [x0, y0, x1, y1] = s.bounds;
                    s.anchor = ((x0 + x1) / 2, (y0 + y1) / 2);
                    self.emit(batch, s, 0, s.anchor, Shadow::fixed((53, 29)));
                }
            }
        }
    }

    pub fn emit(
        &mut self,
        batch: &mut Batch,
        s: Stamp,
        owner: u8,
        previous: (i32, i32),
        shadow: Shadow,
    ) {
        let [x0, y0, x1, y1] = s.bounds;
        let (x, y) = s.anchor;
        let card = batch.card(Card {
            layer: s.layer,
            anchor: (x, y),
            previous,
            bounds: [x0 - x, y0 - y, x1 - x, y1 - y],
            lift: 0,
        });
        let atlas = batch.atlas_mut();
        for j in y0..y1 {
            for k in x0..x1 {
                let i = (j * 256 + k) as usize;
                let c = if owner == 0 {
                    if self.glyphs[i] == 0 {
                        continue;
                    }
                    self.glyphs[i]
                } else {
                    if self.scene[i] >> 24 != u32::from(owner) {
                        continue;
                    }
                    self.scene[i] | ALPHA
                };
                if let Some((u, v)) = card {
                    let shaded = s.layer == Layer::Body && self.shaded(i);
                    atlas[(v + (j - y0) as usize) * STRIDE + u + (k - x0) as usize] =
                        if shaded { (c & RGB) | DIMMED } else { c };
                    if !shaded && s.layer != Layer::Shadow && !s.marker && owner != 0 {
                        shadow.cast(atlas, k, j, y);
                    }
                } else if self.front[i] == 0 {
                    self.front[i] = c;
                    self.ink = true;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sky_relief::{
        NORTH, SIDE, SOUTH, Surface,
        batch::{Camera, WIDTH},
    };

    #[test]
    fn a_hit_can_share_the_terrain_with_a_live_window_and_then_disappear() {
        let mut batch = Batch::default();
        let mut planes = Planes::default();
        let samples = vec![Surface::Floor.into(); (WIDTH + 2 * SIDE) * (HEIGHT + NORTH + SOUTH)];
        let mut video = Video::new();
        let layers = Layers::new();
        let transcript = Transcript::new();
        let mut owners = vec![8; PANEL].into_boxed_slice();
        let hit = 84 * 256 + 136;
        let prompt = 144 * 256 + 48;
        for active in [true, false] {
            batch.begin();
            let mut cast = [None; 128];
            owners[hit] = if active { 1 } else { 8 };
            owners[prompt] = if active { 2 } else { 8 };
            video.owners = Some(owners);
            video.panels[1][hit] = 0xfff0a100;
            video.panels[1][prompt] = 0xff112244;
            planes
                .split(
                    &video,
                    &layers,
                    &transcript,
                    None,
                    false,
                    &mut batch,
                    &mut cast,
                )
                .unwrap();
            owners = video.owners.take().unwrap();
            batch.terrain(&samples, Camera::default()).unwrap();
            planes.emit_glyphs(&mut batch);
            assert!(batch.finish(planes.overlay()));
            let packet = batch.packet().unwrap();
            assert_eq!(packet[2], u32::from(active));
            assert_eq!(packet[9], u32::from(active));
            if active {
                assert_eq!(packet[packet.len() - PANEL + prompt], 0xff112244);
                assert_eq!(packet[16 + 448], 0xfff0a100);
            }
        }
    }

    #[test]
    fn a_large_unrecognized_effect_falls_back_locally() {
        let mut planes = Planes::default();
        let mut batch = Batch::default();
        let mut effect = Stamp::new(Layer::Effect, (80, 52), u64::MAX);
        effect.add(52, 50);
        effect.add(99, 55);
        planes.scene[50 * 256 + 52] = 0x80554433;
        planes.emit(
            &mut batch,
            effect,
            128,
            effect.anchor,
            Shadow::fixed((53, 29)),
        );
        let (plate, modal) = planes.overlay().unwrap();
        assert!(!modal);
        assert_eq!(plate[50 * 256 + 52], 0xff554433);
        assert_eq!(plate[50 * 256 + 53], 0);
    }
}
