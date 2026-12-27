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
}

impl Layers {
    pub fn new() -> Self {
        Self {
            pixels: vec![0; AREA * 2].into_boxed_slice(),
            sources: vec![0; AREA].into_boxed_slice(),
            foreground: [false; 256],
            pending: false,
            ready: false,
        }
    }
    pub fn clear(&mut self) {
        self.pending = false;
        self.ready = false;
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
            || !windows
                .windows()
                .iter()
                .any(|w| w.engine == 0 && !w.top && w.menu.is_some())
            || !Self::eligible(io)
        {
            return false;
        }
        let (under, cover) = self.pixels.split_at_mut(AREA);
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
        for y in 0..HEIGHT {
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
        self.pending = true;
        true
    }

    pub fn finish(&mut self, video: &Video) {
        if !std::mem::take(&mut self.pending) {
            return;
        }
        let Some(tags) = video.owners.as_deref() else {
            return;
        };
        self.ready = self.verify(video.screens().1, tags);
    }

    fn verify(&mut self, screen: &[u32], tags: &[u8]) -> bool {
        let (under, cover) = self.pixels.split_at_mut(AREA);
        let mut ink = 0;
        for i in 0..AREA {
            if tags[i] == 0 || self.sources[i] == 0 {
                return false;
            }
            if self.foreground[usize::from(tags[i])] {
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

#[cfg(test)]
mod tests;
