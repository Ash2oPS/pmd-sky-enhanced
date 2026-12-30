//! Recover the two native planes at the same instant, before any layout.
//! The normal scanout still owns every observable pixel.
use super::{HEIGHT, Transcript, Video, WIDTH, half, word};
use crate::video::{compositor, memory::BG, objects};
const AREA: usize = WIDTH * HEIGHT;
const HUD: usize = 8 * WIDTH;

mod floating;

// BG0 may contain both the opaque readout and a translucent visibility
// mask. Only the former may follow the host's readout anchor.
#[derive(Default)]
struct ReadoutMask {
    ink: [u64; HUD / 64],
    shaded: bool,
}

impl ReadoutMask {
    #[inline]
    fn contains(&self, i: usize, tag: u8) -> bool {
        i < HUD && tag == 1 && self.ink[i / 64] & (1 << (i % 64)) != 0
    }

    // A veil may cover the entire strip, or a separate suffix to the right
    // of the gauge. Refuse an edge through a glyph: the hidden shade there
    // is unknowable. Read the two guard rows even under a higher BG1 map.
    fn consistent_veil(&self, end: usize, gx: impl Fn(usize, usize) -> (u16, u8)) -> bool {
        for y in 0..10 {
            let mut seen = false;
            for x in 0..WIDTH {
                if self.contains(y * WIDTH + x, 1) {
                    continue;
                }
                let (color, alpha) = gx(x, y);
                if alpha == 16 && color & 0x7fff == 0 {
                    if !self.shaded && x <= end {
                        return false;
                    }
                    seen = true;
                } else if self.shaded || seen || alpha != 0 {
                    return false;
                }
            }
            if !seen {
                return false;
            }
        }
        true
    }
}

pub(super) struct Layers {
    pixels: Box<[u32]>,
    sources: Box<[u8]>,
    foreground: [bool; 256],
    pending: bool,
    journal: bool,
    ready: bool,
    hud_pending: bool,
    hud: Option<ReadoutMask>,
    numbers: floating::Numbers,
}

impl Layers {
    pub fn new() -> Self {
        Self {
            pixels: vec![0; AREA * 2].into_boxed_slice(),
            sources: vec![0; AREA].into_boxed_slice(),
            foreground: [false; 256],
            pending: false,
            journal: false,
            ready: false,
            hud_pending: false,
            hud: None,
            numbers: floating::Numbers::default(),
        }
    }
    pub fn clear(&mut self) {
        self.journal = false;
        self.pending = false;
        self.ready = false;
        self.hud_pending = false;
        self.hud = None;
        self.numbers.clear();
    }
    pub fn pair(&self) -> Option<(&[u32], &[u32])> {
        self.ready.then(|| self.pixels.split_at(AREA))
    }
    pub fn owners(&self) -> &[u8] {
        &self.sources
    }

    // Effects can extend outside an otherwise valid window. Retain the
    // lower planes even if verify() later rejects the *window* layout.
    // This does not change eligibility for the ordinary 2D renderer.
    pub(super) fn prepare_relief(&mut self, video: &Video, io: &[u8]) {
        if !self.pending {
            self.capture(video, io, HEIGHT);
        }
    }

    // The expanded ground view has already decoded the hardware tile maps
    // inside its native rectangle, before any sprite or lighting pass. In
    // this register profile BG2, BG3 and backdrop have distinct priorities.
    // Their colours and owners can therefore be recovered without a second
    // tile scan. A single-plane map may still have the BG2 display bit set.
    pub(super) fn prepare_ground(
        &mut self,
        video: &Video,
        io: &[u8],
        near: bool,
        colors: &[u32],
        priorities: &[u8],
        stride: usize,
    ) {
        if self.pending {
            return;
        }
        let empty_front = || {
            // The complete 512x256 map references a transparent tile zero.
            let blank = |at| video.memory.tile_row(BG[0], at, true) == 0;
            (0xe000..0xf000).step_by(8).all(blank) && (0x10000..0x10020).step_by(8).all(blank)
        };
        if !Self::eligible(io) || (!near && !empty_front()) {
            self.capture(video, io, HEIGHT);
            return;
        }
        for y in 0..HEIGHT {
            let base = y * stride;
            let priority = &priorities[base..base + WIDTH];
            let start = y * WIDTH;
            let under = &mut self.pixels[start..start + WIDTH];
            let tags = &mut self.sources[start..start + WIDTH];
            under.copy_from_slice(&colors[base..base + WIDTH]);
            let mut sprites = [objects::Object::default(); WIDTH];
            objects::draw::<2>(&video.memory, 0, y, io, &mut sprites, &mut [false; WIDTH]);
            for x in 0..WIDTH {
                let obj = sprites[x];
                if obj.color == 0 || obj.priority > priority[x] {
                    tags[x] = match priority[x] {
                        2 => 4,
                        3 => 8,
                        _ => 32,
                    };
                    continue;
                }
                // Every possible background is a second target here. Only
                // semi-transparent and bitmap sprites can blend over it.
                let color = if obj.alpha == 0 {
                    obj.color
                } else {
                    let a = if obj.alpha == objects::SEMI {
                        8
                    } else {
                        u16::from(obj.alpha)
                    };
                    compositor::blend(obj.color, native_color(under[x]), a, 16 - a)
                };
                tags[x] = 128 + obj.index;
                under[x] = compositor::output(color, 0);
            }
        }
    }

    fn eligible(io: &[u8]) -> bool {
        io.len() >= 0x306
            && half(io, 0x304) & 0x8007 == 7
            && word(io, 0) == 0xc021_1f18
            && word(io, 8) == 0x1b80_0001
            && word(io, 12) == 0x5e1b_5c12
            && word(io, 0x50) == 0x0808_3e41
            && word(io, 0x64) >> 31 == 0
            && half(io, 0x6c) == 0
    }

    pub fn prepare(&mut self, video: &Video, io: &[u8], windows: &Transcript) -> bool {
        self.clear();
        if !windows.complete(0)
            || !windows.windows().iter().any(|w| {
                w.engine == 0
                    && !w.top
                    && (w.menu.is_some()
                        || (w.kind == super::WindowKind::Alert && w.frame == [8, 128, 240, 56])
                        || (w.kind == super::WindowKind::AdvancedText
                            && w.box_type == -2
                            && w.focus.is_some()))
            })
            || !Self::eligible(io)
        {
            return false;
        }
        let cover = &mut self.pixels[AREA..];
        cover.fill(0);
        for w in windows.windows().iter().filter(|w| w.engine == 0) {
            let [x, y, width, height] = w.frame;
            if w.top
                || width <= 0
                || height <= 0
                || x < 0
                || y < 0
                || x + width > WIDTH as i32
                || y + height > HEIGHT as i32
            {
                return false;
            }
            for row in y..y + height {
                let start = row as usize * WIDTH + x as usize;
                cover[start..start + width as usize].fill(1);
            }
        }
        // GX and text take priorities 1 and 0, as do cursors. A menu object
        // can otherwise hide an actor before priority sorting even begins.
        self.foreground[1] = true;
        self.foreground[2] = true;
        for i in 0..128 {
            self.foreground[128 + i] = half(&video.memory.oam, 8 * i + 4) & 0xc00 < 0x800;
        }
        self.capture(video, io, HEIGHT);
        let mut front = windows.windows().iter().filter(|w| w.engine == 0);
        self.journal = front
            .next()
            .is_some_and(|w| w.kind == super::WindowKind::Alert && w.frame == [8, 128, 240, 56])
            && front.next().is_none();
        self.pending = true;
        true
    }

    pub fn has_log(&self) -> bool {
        self.journal
    }

    // The full underlay was sampled before the same scanout as the window.
    // Only undo translucency if reapplying the guest blend is exact.
    pub fn log_pixel(
        &self,
        video: &Video,
        i: usize,
        tag: u8,
        native: u32,
    ) -> Option<((u8, u32), u32)> {
        if !self.foreground[usize::from(tag)] || self.sources[i] == 0 {
            return None;
        }
        let under = self.underneath(i);
        let mut log = native;
        if tag == 1 {
            let (color, alpha) = video.raster.pixel(i % WIDTH, i / WIDTH);
            if (1..31).contains(&alpha) {
                log = unmixed(color, alpha, under.1, native).unwrap_or(native);
            }
        }
        Some((under, log))
    }

    fn capture(&mut self, video: &Video, io: &[u8], rows: usize) {
        let under = &mut self.pixels[..AREA];
        for y in 0..rows {
            let offset = y * WIDTH;
            let source = &mut self.sources[offset..offset + WIDTH];
            let line = compositor::compose::<2>(
                &video.memory,
                0,
                y,
                io,
                &video.transforms[0],
                None,
                compositor::Sources::only(source),
            );
            for (dst, pixel) in under[offset..offset + WIDTH].iter_mut().zip(line) {
                *dst = compositor::output(pixel, 0);
            }
        }
    }

    // Only the eight GX rows carry the floor, level and health. Reuse an
    // existing menu underlay or include the two guard rows for rising damage.
    pub fn prepare_hud(&mut self, video: &Video, io: &[u8]) {
        if Self::eligible(io) && half(io, 0x10) & 511 == 0 {
            self.numbers.prepare(video.raster.commands());
            if !self.pending {
                self.capture(video, io, 10);
            }
            self.hud_pending = true;
        }
    }

    pub fn hud(&self) -> bool {
        self.hud.is_some()
    }

    #[inline]
    pub fn hud_pixel(&self, index: usize, tag: u8) -> bool {
        self.hud
            .as_ref()
            .is_some_and(|mask| mask.contains(index, tag))
    }

    pub(super) fn floating(&self, index: usize) -> bool {
        self.numbers.owns(index)
    }

    pub fn underneath(&self, index: usize) -> (u8, u32) {
        if self
            .hud
            .as_ref()
            .is_some_and(|mask| mask.shaded && mask.contains(index, 1))
        {
            // GX still owns the dimmed pixel. It must not be compared to
            // unshaded BG3 or become a movable actor in the host atlas.
            return (1, dimmed(self.pixels[index]));
        }
        (self.sources[index], self.pixels[index])
    }

    fn validate_hud(
        &self,
        screen: &[u32],
        tags: &[u8],
        gx: impl Fn(usize, usize) -> (u16, u8),
    ) -> Option<ReadoutMask> {
        let mut mask = ReadoutMask::default();
        let mut row_mask = 0u8;
        let mut sections = 0u8;
        let mut veiled = false;
        let mut all_gx = true;
        let mut gauge = 0;
        let mut end = 0;
        for i in 0..HUD {
            let tag = tags[i];
            if self.sources[i] == 0 {
                return None;
            }
            if tag != 1 {
                all_gx = false;
                if tag != self.sources[i] || screen[i] != self.pixels[i] {
                    return None;
                }
                continue;
            }
            if self.numbers.owns(i) {
                continue;
            }
            let x = i % WIDTH;
            let (color, alpha) = gx(x, i / WIDTH);
            if alpha == 16 && color & 0x7fff == 0 && screen[i] == dimmed(self.pixels[i]) {
                veiled = true;
                continue;
            }
            if x < 8 || alpha != 31 || compositor::output(color, 0) != screen[i] {
                return None;
            }
            mask.ink[i / 64] |= 1 << (i % 64);
            row_mask |= 1 << (i / WIDTH);
            sections |= match x {
                8..=74 => 1,
                75..=143 => 2,
                _ => {
                    gauge += 1;
                    end = end.max(x + 1);
                    4
                }
            };
        }
        if row_mask != 255 || sections != 7 {
            return None;
        }
        if veiled {
            mask.shaded = all_gx;
            if gauge != 8 * (end - 144) || !mask.consistent_veil(end, gx) {
                return None;
            }
        } else if (HUD..10 * WIDTH).any(|i| tags[i] == 1 && !self.numbers.owns(i)) {
            return None;
        }
        Some(mask)
    }

    /// A projected window must not carry a flattened copy of its old
    /// background. Read straight GX color only where that source reproduces
    /// the actual scanline. Rows 0..8 in the right column belong to the HUD.
    pub fn window_texture(&self, video: &Video, atlas: &mut [u32], stride: usize) -> usize {
        let Some((scene, cover)) = self.pair() else {
            return 0;
        };
        let Some(tags) = video.owners.as_deref() else {
            return 0;
        };
        if !self.hud() || stride < 2 * WIDTH || cover[..8 * WIDTH].iter().any(|&p| p != 0) {
            return 0;
        }
        let mut transparent = 0;
        for y in 8..HEIGHT {
            let at = y * WIDTH;
            let row = &mut atlas[y * stride + WIDTH..y * stride + 2 * WIDTH];
            for (x, pixel) in row.iter_mut().enumerate() {
                let i = at + x;
                *pixel = cover[i];
                if *pixel == 0 || tags[i] != 1 {
                    continue;
                }
                let (color, alpha) = video.raster.pixel(x, y);
                if (1..31).contains(&alpha)
                    && let Some(rgba) = unmixed(color, alpha, scene[i], cover[i])
                {
                    *pixel = rgba;
                    transparent += 1;
                }
            }
        }
        transparent
    }

    pub fn finish(&mut self, video: &Video) {
        let menu = std::mem::take(&mut self.pending);
        let hud = std::mem::take(&mut self.hud_pending);
        if !menu && !hud {
            return;
        }
        let Some(tags) = video.owners.as_deref() else {
            return;
        };
        if hud {
            self.numbers.finish(video, tags, &self.pixels);
            self.hud = self.validate_hud(&video.panels[1], tags, |x, y| video.raster.pixel(x, y));
        }
        self.ready = menu && self.verify(&video.panels[1], tags);
        // Verification always uses the untouched scanout. A window cut can
        // only inherit a warning where its own body was already on top.
        if self.ready
            && let Some(lit) = video.warnings.output()
        {
            for (i, &tag) in tags.iter().enumerate() {
                if tag >= 128 && self.sources[i] == tag {
                    self.pixels[i] = lit[i];
                }
            }
        }
    }

    fn verify(&mut self, screen: &[u32], tags: &[u8]) -> bool {
        let (under, cover) = self.pixels.split_at_mut(AREA);
        let mut ink = 0;
        for i in 0..AREA {
            if tags[i] == 0 || self.sources[i] == 0 {
                return false;
            }
            if self
                .hud
                .as_ref()
                .is_some_and(|mask| mask.contains(i, tags[i]))
            {
                cover[i] = 0;
            } else if self.foreground[usize::from(tags[i])] {
                if cover[i] == 0 {
                    return false;
                }
                cover[i] = screen[i];
                ink += 1;
            } else {
                if tags[i] != self.sources[i] || screen[i] != under[i] {
                    return false;
                }
                cover[i] = 0;
            }
        }
        ink != 0 && ink < AREA
    }
}

pub(super) fn native_color(underneath: u32) -> u16 {
    let channel = |shift: u32| ((underneath >> shift) & 31) as u16;
    channel(19) | (channel(11) << 5) | (channel(3) << 10)
}

pub(super) fn dimmed(underneath: u32) -> u32 {
    compositor::output(
        crate::video::geometry::mix(0, native_color(underneath), 16),
        0,
    )
}

pub(super) fn unmixed(color: u16, alpha: u8, underneath: u32, native: u32) -> Option<u32> {
    let back = native_color(underneath);
    let shown = crate::video::geometry::mix(color, back, alpha);
    let weight = ((u32::from(alpha) + 1) * 255 + 16) / 32;
    (compositor::output(shown, 0) == native)
        .then(|| (weight << 24) | (compositor::output(color, 0) & 0x00ff_ffff))
}

#[cfg(test)]
mod tests;
