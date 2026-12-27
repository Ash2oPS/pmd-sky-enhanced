//! Isolate the highest-priority OBJ per pixel before any color arithmetic.
use super::memory::{Memory, OBJ, OBJ_EXT};
use super::{WIDTH, half, word};

pub(super) const SIZES: [[(i32, i32); 4]; 3] = [
    [(8, 8), (16, 16), (32, 32), (64, 64)],
    [(16, 8), (32, 8), (32, 16), (64, 32)],
    [(8, 16), (8, 32), (16, 32), (32, 64)],
];

pub(super) const SEMI: u8 = 17;

#[derive(Clone, Copy, Default)]
pub(super) struct Object {
    pub color: u16,
    pub priority: u8,
    pub alpha: u8,
    pub index: u8,
}

pub(super) struct Sprite {
    pub tile: usize,
    pub mode: usize,
    pub wide: bool,
    pub width: usize,
    pub palette: usize,
}

impl Sprite {
    pub(super) fn sample(
        &self,
        memory: &Memory,
        engine: usize,
        display: u32,
        x: usize,
        y: usize,
    ) -> u16 {
        let area = OBJ[engine];
        if self.mode == 3 {
            let at = if display & 64 != 0 {
                let step = if engine == 0 && display & (1 << 22) != 0 {
                    256
                } else {
                    128
                };
                self.tile * step + (y * self.width + x) * 2
            } else {
                let stride = if display & 32 != 0 { 256 } else { 128 };
                let mask = stride / 8 - 1;
                (self.tile & mask) * 16 + (self.tile & !mask) * 128 + (y * stride + x) * 2
            };
            return memory.half(area, at);
        }

        let bytes = if self.wide { 64 } else { 32 };
        let row = if display & 16 != 0 {
            let step = 32 << (display >> 20 & 3);
            self.tile * step + (y >> 3) * (self.width >> 3) * bytes
        } else {
            (self.tile & !usize::from(self.wide)) * 32 + (y >> 3) * 1024
        };
        let tile = row + (x >> 3) * bytes;
        let dot = (y & 7) * 8 + (x & 7);
        let index = if self.wide {
            memory.byte(area, tile + dot)
        } else {
            (memory.byte(area, tile + (dot >> 1)) >> ((dot & 1) * 4)) & 15
        } as usize;
        if index == 0 {
            return 0;
        }
        if self.wide && display & 0x8000_0000 != 0 {
            memory.half(OBJ_EXT[engine], self.palette * 512 + index * 2) | 0x8000
        } else {
            memory.color(
                engine,
                true,
                index + if self.wide { 0 } else { self.palette * 16 },
            )
        }
    }
}

pub(super) fn draw<const MIN_PRIORITY: u8>(
    memory: &Memory,
    engine: usize,
    line: usize,
    io: &[u8],
    pixels: &mut [Object; WIDTH],
    mask: &mut [bool; WIDTH],
) {
    let display = word(io, 0);
    let oam = &memory.oam[1024 * engine..];
    for entry in 0..128 {
        let at = entry * 8;
        let a = usize::from(half(oam, at));
        let affine = a & 256 != 0;
        if a & 768 == 512 || a >> 14 == 3 {
            continue;
        }
        let mode = (a >> 10) & 3;
        if mode == 2 && display & (1 << 15) == 0 {
            continue;
        }
        let b = usize::from(half(oam, at + 2));
        let (w, h) = SIZES[a >> 14][b >> 14];
        let double = affine && a & 512 != 0;
        let width = if double { w * 2 } else { w };
        let height = if double { h * 2 } else { h };
        let top = (a & 255) as i32;
        let dy = (line as i32 - top) & 255;
        if dy >= height {
            continue;
        }
        let left = ((b as i32 + 256) & 511) - 256;
        if left + width <= 0 {
            continue;
        }
        let c = usize::from(half(oam, at + 4));
        let priority = ((c >> 10) & 3) as u8;
        if priority < MIN_PRIORITY {
            continue;
        }
        let palette = c >> 12;
        let alpha = match mode {
            1 => SEMI,
            3 if palette == 0 || display & 96 == 96 => continue,
            3 => palette as u8 + 1,
            _ => 0,
        };
        let sprite = Sprite {
            tile: c & 1023,
            mode,
            wide: a & 8192 != 0,
            width: w as usize,
            palette,
        };
        let mosaic = if a & 4096 != 0 {
            i32::from(io[0x4d])
        } else {
            0
        };
        let mx = (mosaic & 15) + 1;
        let y = dy - (line as i32 % ((mosaic >> 4) + 1));
        if y < 0 {
            continue;
        }
        let matrix = ((b >> 9) & 31) * 32 + 6;
        let param = |i: usize| i32::from(half(oam, matrix + i * 8) as i16);
        let transform = if affine {
            let rel = y - height / 2;
            [
                param(0),
                param(1) * rel + w * 128,
                param(2),
                param(3) * rel + h * 128,
            ]
        } else {
            [0; 4]
        };
        for sx in left.max(0)..(left + width).min(WIDTH as i32) {
            let dest = &mut pixels[sx as usize];
            if mode != 2 && dest.color != 0 && dest.priority <= priority {
                continue;
            }
            let x = sx - sx % mx - left;
            if x < 0 {
                continue;
            }
            let (u, v) = if affine {
                let rel = x - width / 2;
                let tx = (transform[0] * rel + transform[1]) >> 8;
                let ty = (transform[2] * rel + transform[3]) >> 8;
                if tx < 0 || tx >= w || ty < 0 || ty >= h {
                    continue;
                }
                (tx, ty)
            } else {
                (
                    if b & 4096 == 0 { x } else { w - x - 1 },
                    if b & 8192 == 0 { y } else { h - y - 1 },
                )
            };
            let color = sprite.sample(memory, engine, display, u as usize, v as usize);
            if color & 0x8000 == 0 {
                continue;
            }
            if mode == 2 {
                mask[sx as usize] = true;
            } else {
                *dest = Object {
                    color,
                    priority,
                    alpha,
                    index: entry as u8,
                };
            }
        }
    }
}
