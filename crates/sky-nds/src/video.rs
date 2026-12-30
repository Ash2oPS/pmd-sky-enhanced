//! Scanline-based NTR video. No host graphics API or external assets.
//! The caller owns MMIO, bus width policy, DMA scheduling and the VBlank edge.
#![forbid(unsafe_code)]

#[path = "video/background.rs"]
mod background;
#[path = "video/compositor.rs"]
mod compositor;
pub mod diamond;
#[path = "video/geometry.rs"]
mod geometry;
#[path = "video/gx.rs"]
mod gx;
#[path = "video/memory.rs"]
mod memory;
#[cfg(test)]
#[path = "video/menu_layers.rs"]
mod menu_layers;
mod motion;
#[path = "video/objects.rs"]
mod objects;
pub mod presentation;
mod warnings;
pub(crate) use warnings::Warning;
#[cfg(test)]
#[path = "video/tests.rs"]
mod tests;

use background::Affine;
use memory::{LCDC, Memory};

const WIDTH: usize = 256;
const HEIGHT: usize = 192;
const WHITE: u16 = 0xffff;
const BLOCK: usize = 0x20000;

#[inline]
fn half(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

#[inline]
fn word(bytes: &[u8], at: usize) -> u32 {
    u32::from(half(bytes, at)) | (u32::from(half(bytes, at + 2)) << 16)
}

pub struct Video {
    memory: Memory,
    panels: [Box<[u32]>; 2],
    sub: SubLines,
    transforms: [[Affine; 2]; 2],
    gx: gx::Gx,
    raster: geometry::Raster,
    capture: bool,
    fifo: [u16; WIDTH],
    filled: usize,
    owners: Option<Box<[u8]>>,
    record: bool,
    warnings: warnings::Warnings,
    motion_contact: Option<Box<presentation::Contact>>,
}

// Engine B in text mode has no affine state, geometry, capture or owner
// tags. Its last output is still in the panel if routing, memory and the
// drawing registers for this specific line are unchanged.
struct SubLines {
    valid: [bool; HEIGHT],
    keys: Box<[[u8; 0x6e]]>,
}

impl SubLines {
    fn reuse(&mut self, line: usize, io: &[u8], power: u16, changed: bool) -> bool {
        if changed {
            self.valid.fill(false);
        }
        let display = word(io, 0);
        if power & 0x201 != 0x201 || display & 0x10087 != 0x10000 {
            self.valid[line] = false;
            return false;
        }
        // Keep the full register range through master brightness. Use the
        // unused status byte for routing. Never rely on a probabilistic hash.
        let mut key = *io.first_chunk::<0x6e>().unwrap();
        key[4] = (power >> 15) as u8;
        if self.valid[line] && self.keys[line] == key {
            return true;
        }
        self.valid[line] = true;
        self.keys[line] = key;
        false
    }
}

impl Default for Video {
    fn default() -> Self {
        Self::new()
    }
}

impl Video {
    pub fn new() -> Self {
        Self {
            memory: Memory::new(),
            panels: std::array::from_fn(|_| vec![0xffff_ffff; WIDTH * HEIGHT].into_boxed_slice()),
            sub: SubLines {
                valid: [false; HEIGHT],
                keys: vec![[0; 0x6e]; HEIGHT].into_boxed_slice(),
            },
            transforms: Default::default(),
            gx: Default::default(),
            raster: Default::default(),
            capture: false,
            fifo: [0; WIDTH],
            filled: 0,
            owners: None,
            record: false,
            warnings: warnings::Warnings::default(),
            motion_contact: None,
        }
    }

    pub fn read8(&self, nine: bool, addr: u32) -> u8 {
        self.memory.load(nine, addr)
    }

    // One byte lane of a bus transaction. ARM9 byte stores are filtered by the bus.
    pub fn write8(&mut self, nine: bool, addr: u32, value: u8) {
        self.memory.store(nine, addr, value);
    }

    pub fn set_bank(&mut self, index: usize, value: u8) {
        self.memory.assign(index, value);
    }

    pub fn vramstat(&self) -> u8 {
        self.memory.status()
    }

    pub fn gx_write(&mut self, offset: usize, value: u32) {
        self.gx.write(offset, value);
    }

    pub fn gx_read(&self, offset: usize) -> u32 {
        self.gx.read(offset)
    }

    /// Publish at VBlank. Textures may still be uploaded during this interval.
    pub fn gx_swap(&mut self, _regs: &[u8]) {
        if let Some(list) = self.gx.swap() {
            self.raster.latch(list);
        }
    }

    /// Inform the affine counters of a write, even when the value is unchanged.
    pub fn notify_io_write(&mut self, offset: usize) {
        let local = offset & 0xfff;
        if matches!(local, 0x28..=0x2f | 0x38..=0x3f) {
            self.transforms[(offset >> 12) & 1][(local >> 4) & 1].reload[(local >> 2) & 1] = true;
        }
    }

    /// Did the current visible frame latch a capture at line zero?
    pub fn capture_active(&self) -> bool {
        self.capture
    }

    /// Called once on entry to VBlank, even if host rendering was skipped.
    /// The bus clears DISPCAPCNT.31 only when the return value is true.
    pub fn end_visible(&mut self) -> bool {
        self.filled = 0;
        self.memory.motion.finish();
        self.warnings.finish(&self.panels[1]);
        std::mem::take(&mut self.capture)
    }

    /// Accept packed pixels in DMA order for the next visible line.
    /// The bus schedules the individual hardware bursts, this buffer batches a row.
    pub fn fifo_write(&mut self, value: u32) {
        if self.filled < WIDTH {
            self.fifo[self.filled] = value as u16;
            self.fifo[self.filled + 1] = (value >> 16) as u16;
            self.filled += 2;
        }
    }

    /// Physical top then bottom, 256 by 192 in 0xFFRRGGBB.
    pub fn screens(&self) -> (&[u32], &[u32]) {
        (
            &self.panels[0],
            self.warnings.output().unwrap_or(&self.panels[1]),
        )
    }

    /// Sample IO9 once at the visible line boundary. Never advance guest time.
    pub fn render_line(&mut self, line: usize, regs: &[u8]) {
        if line >= HEIGHT || regs.len() < 0x106e {
            return;
        }
        let power = half(regs, 0x304);
        let swap = usize::from(power >> 15);
        let cap = word(regs, 0x64);
        self.capture = (self.capture || line == 0) && cap >> 31 != 0;
        if self.capture || power & 0x8003 != 3 {
            self.memory.motion.clear();
        }
        if line == 0 && power & 4 != 0 {
            self.raster.render(&self.memory, regs);
        }
        if self.filled < WIDTH {
            self.fifo[self.filled..].fill(0);
        }
        for engine in 0..2 {
            let io = &regs[engine * 0x1000..];
            let display = word(io, 0);
            let mode = (display >> 16) & if engine == 0 { 3 } else { 1 };
            let on = power & (2 << (engine * 8)) != 0;
            let blank = display & 0x80 != 0;
            let capture = engine == 0 && self.capture;
            let mut graphics = [WHITE; WIDTH];
            for (index, affine) in self.transforms[engine].iter_mut().enumerate() {
                affine.advance(io, index, line);
            }
            if engine == 1
                && self
                    .sub
                    .reuse(line, io, power, self.memory.take_sub_change())
            {
                continue;
            }
            if on && !blank && (mode == 1 || capture) {
                let gx =
                    (engine == 0 && display & 8 != 0 && power & 4 != 0).then_some(&self.raster);
                graphics = compositor::compose::<0>(
                    &self.memory,
                    engine,
                    line,
                    io,
                    &self.transforms[engine],
                    gx,
                    compositor::Sources {
                        owners: if self.record && engine == 0 {
                            self.owners
                                .as_mut()
                                .map(|all| &mut all[line * WIDTH..(line + 1) * WIDTH])
                        } else {
                            None
                        },
                        warning: if engine == 0 {
                            self.warnings.line(line, regs, &self.memory.oam)
                        } else {
                            None
                        },
                    },
                );
            }

            let start = line * WIDTH;
            let out = &mut self.panels[engine ^ swap ^ 1][start..start + WIDTH];
            let block = ((display as usize >> 18) & 3) * BLOCK;
            let brightness = half(io, 0x6c);
            if power & 1 == 0 || blank || mode == 0 || (!on && mode == 1) {
                out.fill(0xffff_ffff);
            } else {
                for (x, pixel) in out.iter_mut().enumerate() {
                    let color = match mode {
                        1 => graphics[x],
                        2 => self.memory.half(LCDC, block + (start + x) * 2),
                        _ => self.fifo[x],
                    };
                    *pixel = compositor::output(color, brightness);
                }
            }
            if capture {
                self.capture_line(line, cap, display, &graphics, power & 4 != 0);
            }
        }
        self.filled = 0;
    }

    fn capture_line(
        &mut self,
        line: usize,
        cap: u32,
        display: u32,
        screen: &[u16; WIDTH],
        gx_on: bool,
    ) {
        let (width, height) =
            [(128, 128), (256, 64), (256, 128), (256, 192)][(cap as usize >> 20) & 3];
        if line >= height {
            return;
        }
        let write = ((cap as usize >> 16) & 3) * BLOCK;
        let dest = ((cap as usize >> 18) & 3) * 0x8000 + line * width * 2;
        let read = ((display as usize >> 18) & 3) * BLOCK;
        let source = if display >> 16 & 3 == 2 {
            0
        } else {
            ((cap as usize >> 26) & 3) * 0x8000
        };
        let a = (cap & 31).min(16) as u16;
        let b = ((cap >> 8) & 31).min(16) as u16;
        // All reads precede writes, including in-place feedback in LCDC mode.
        let mut captured = [0; WIDTH];
        for x in 0..width {
            let first = if cap & (1 << 24) == 0 {
                screen[x]
            } else if gx_on {
                self.raster.pixel(x, line).0
            } else {
                0
            };
            let second = if cap & (1 << 25) == 0 {
                let at = (source + (line * WIDTH + x) * 2) & (BLOCK - 1);
                self.memory.half(LCDC, read + at)
            } else {
                self.fifo[x] | 0x8000
            };
            captured[x] = match (cap >> 29) & 3 {
                0 => first,
                1 => second,
                _ => {
                    let eva = a * (first >> 15);
                    let evb = b * (second >> 15);
                    if eva + evb == 0 {
                        0
                    } else {
                        compositor::blend(first, second, eva, evb)
                    }
                }
            };
        }
        for (x, &color) in captured[..width].iter().enumerate() {
            self.memory
                .capture(write + ((dest + x * 2) & (BLOCK - 1)), color);
        }
    }
}
