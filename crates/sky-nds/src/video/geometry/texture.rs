//! Address generation operates on mapped VRAM. A texture is not a host asset.
use super::super::memory::{Memory, TEX_PALETTE, TEXTURE};

pub(super) struct Texture {
    pub format: u8,
    base: usize,
    palette: usize,
    s: Axis,
    t: Axis,
    transparent_zero: bool,
}

struct Axis {
    size: usize,
    repeat: bool,
    flip: bool,
}

impl Axis {
    #[inline]
    fn address(&self, position: i32) -> usize {
        let v = position >> 4;
        if !self.repeat {
            return v.clamp(0, self.size as i32 - 1) as usize;
        }
        let at = (v as usize) & (self.size - 1);
        if self.flip && (v as usize) & self.size != 0 {
            self.size - 1 - at
        } else {
            at
        }
    }
}

impl Texture {
    pub fn new(param: u32, palette: u32, enabled: bool) -> Self {
        let format = if enabled {
            ((param >> 26) & 7) as u8
        } else {
            0
        };
        let axis = |index: usize| Axis {
            size: 8 << ((param >> (20 + index * 3)) & 7),
            repeat: param & (1 << (16 + index)) != 0,
            flip: param & (1 << (18 + index)) != 0,
        };
        Self {
            format,
            base: (param as usize & 0xffff) * 8,
            palette: (palette as usize & 0x1fff) * if format == 2 { 8 } else { 16 },
            s: axis(0),
            t: axis(1),
            transparent_zero: param & (1 << 29) != 0,
        }
    }

    #[inline]
    pub fn sample(&self, memory: &Memory, s: i32, t: i32) -> (u16, u8) {
        let x = self.s.address(s);
        let y = self.t.address(t);
        let at = y * self.s.size + x;
        let (index, alpha) = match self.format {
            0 => return (0x7fff, 31),
            1 => {
                let byte = memory.byte(TEXTURE, self.base + at);
                let a = byte >> 5;
                (byte & 31, (a << 2) | (a >> 1))
            }
            2..=4 => {
                let i = match self.format {
                    2 => (memory.byte(TEXTURE, self.base + (at >> 2)) >> ((at & 3) * 2)) & 3,
                    3 => (memory.byte(TEXTURE, self.base + (at >> 1)) >> ((at & 1) * 4)) & 15,
                    _ => memory.byte(TEXTURE, self.base + at),
                };
                (
                    i,
                    if i == 0 && self.transparent_zero {
                        0
                    } else {
                        31
                    },
                )
            }
            5 => return self.compressed(memory, x, y),
            6 => {
                let byte = memory.byte(TEXTURE, self.base + at);
                (byte & 7, byte >> 3)
            }
            _ => {
                let v = memory.half(TEXTURE, self.base + 2 * at);
                return (v & 0x7fff, if v >> 15 == 0 { 0 } else { 31 });
            }
        };
        (
            memory.half(TEX_PALETTE, self.palette + usize::from(index) * 2) & 0x7fff,
            alpha,
        )
    }

    fn compressed(&self, memory: &Memory, x: usize, y: usize) -> (u16, u8) {
        let block = self.base + (y >> 2) * self.s.size + (x >> 2) * 4;
        let index = (memory.byte(TEXTURE, block + (y & 3)) >> ((x & 3) * 2)) & 3;
        // The extra halfword is in the lower or upper half of texture slot 1.
        let descriptor = 0x20000 + ((block & 0x40000) >> 2) + ((block & 0x1ffff) >> 1);
        let info = memory.half(TEXTURE, descriptor);
        let mode = info >> 14;
        if mode < 2 && index == 3 {
            return (0, 0);
        }
        let base = self.palette + usize::from(info & 0x3fff) * 4;
        let color = |index: u8| memory.half(TEX_PALETTE, base + usize::from(index) * 2) & 0x7fff;
        let rgb = if mode & 1 == 0 || index < 2 {
            color(index)
        } else {
            let weight = if mode == 1 {
                4
            } else if index == 2 {
                5
            } else {
                3
            };
            let a = color(0);
            let b = color(1);
            let channel = |shift: usize| {
                let v = ((a >> shift) & 31) * weight + ((b >> shift) & 31) * (8 - weight);
                (v >> 3) << shift
            };
            channel(0) | channel(5) | channel(10)
        };
        (rgb, 31)
    }
}
