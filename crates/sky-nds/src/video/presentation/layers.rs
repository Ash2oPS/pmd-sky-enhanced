//! Recover the two native planes at the same instant, before any layout.
//! The normal scanout still owns every observable pixel.
use super::{HEIGHT, Transcript, Video, WIDTH, half, word};
use crate::video::compositor;
const AREA: usize = WIDTH * HEIGHT;

pub(super) struct Layers {
    pixels: Box<[u32]>,
    sources: Box<[u8]>,
    foreground: [bool; 256],
    pending: bool,
    ready: bool,
    hud_pending: bool,
    hud_ready: bool,
}

impl Layers {
    pub fn new() -> Self {
        Self {
            pixels: vec![0; AREA * 2].into_boxed_slice(),
            sources: vec![0; AREA].into_boxed_slice(),
            foreground: [false; 256],
            pending: false,
            ready: false,
            hud_pending: false,
            hud_ready: false,
        }
    }
    pub fn clear(&mut self) {
        self.pending = false;
        self.ready = false;
        self.hud_pending = false;
        self.hud_ready = false;
    }
    pub fn pair(&self) -> Option<(&[u32], &[u32])> {
        self.ready.then(|| self.pixels.split_at(AREA))
    }
    pub fn owners(&self) -> &[u8] {
        &self.sources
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
        self.pending = true;
        true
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
                Some(source),
            );
            for (dst, pixel) in under[offset..offset + WIDTH].iter_mut().zip(line) {
                *dst = compositor::output(pixel, 0);
            }
        }
    }

    // Only the eight GX rows carry the floor, level and health. Reuse an
    // existing menu underlay or sample just these rows, including hidden OBJ.
    pub fn prepare_hud(&mut self, video: &Video, io: &[u8]) {
        if Self::eligible(io) {
            if !self.pending {
                self.capture(video, io, 8);
            }
            self.hud_pending = true;
        }
    }

    pub fn hud(&self) -> bool {
        self.hud_ready
    }

    pub fn underneath(&self, index: usize) -> (u8, u32) {
        (self.sources[index], self.pixels[index])
    }

    fn validate_hud(&self, screen: &[u32], tags: &[u8]) -> bool {
        if tags[8 * WIDTH..10 * WIDTH].contains(&1) {
            return false;
        }
        let mut row_mask = 0u8;
        let mut sections = 0u8;
        for i in 0..8 * WIDTH {
            let tag = tags[i];
            if self.sources[i] == 0 {
                return false;
            }
            if tag == 1 {
                let x = i % WIDTH;
                if x < 8 {
                    return false;
                }
                row_mask |= 1 << (i / WIDTH);
                sections |= match x {
                    8..=74 => 1,
                    75..=143 => 2,
                    _ => 4,
                };
            } else if tag != self.sources[i] || screen[i] != self.pixels[i] {
                return false;
            }
        }
        row_mask == 255 && sections == 7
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
        if !self.hud_ready || stride < 2 * WIDTH || cover[..8 * WIDTH].iter().any(|&p| p != 0) {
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
        self.hud_ready = hud && self.validate_hud(video.screens().1, tags);
        self.ready = menu && self.verify(video.screens().1, tags);
    }

    fn verify(&mut self, screen: &[u32], tags: &[u8]) -> bool {
        let (under, cover) = self.pixels.split_at_mut(AREA);
        let mut ink = 0;
        for i in 0..AREA {
            if tags[i] == 0 || self.sources[i] == 0 {
                return false;
            }
            if self.hud_ready && i < WIDTH * 8 && tags[i] == 1 {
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

fn unmixed(color: u16, alpha: u8, underneath: u32, native: u32) -> Option<u32> {
    let channel = |shift: u32| ((underneath >> shift) & 31) as u16;
    let back = channel(19) | (channel(11) << 5) | (channel(3) << 10);
    let shown = crate::video::geometry::mix(color, back, alpha);
    let weight = ((u32::from(alpha) + 1) * 255 + 16) / 32;
    (compositor::output(shown, 0) == native)
        .then(|| (weight << 24) | (compositor::output(color, 0) & 0x00ff_ffff))
}

#[cfg(test)]
mod tests;
