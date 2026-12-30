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
#[cfg_attr(test, derive(Debug, PartialEq, Eq))]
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
    #[inline]
    fn tile_row_base(&self, display: u32, y: usize) -> usize {
        let bits = if self.wide { 8 } else { 4 };
        let base = if display & 16 != 0 {
            let step = 32 << (display >> 20 & 3);
            self.tile * step + (y >> 3) * (self.width >> 3) * (8 * bits)
        } else {
            (self.tile & !usize::from(self.wide)) * 32 + (y >> 3) * 1024
        };
        base + (y & 7) * bits
    }

    #[inline]
    fn color(&self, memory: &Memory, engine: usize, display: u32, index: usize) -> u16 {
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
        let tile = self.tile_row_base(display, y) + (x >> 3) * bytes;
        let dot = x & 7;
        let index = if self.wide {
            memory.byte(area, tile + dot)
        } else {
            (memory.byte(area, tile + (dot >> 1)) >> ((dot & 1) * 4)) & 15
        } as usize;
        if index == 0 {
            return 0;
        }
        self.color(memory, engine, display, index)
    }
}

// Return the set of priorities that can contribute pixels on this line.
// A transparent row may leave an extra bit, never omit a visible sprite.
pub(super) fn draw<const MIN_PRIORITY: u8>(
    memory: &Memory,
    engine: usize,
    line: usize,
    io: &[u8],
    pixels: &mut [Object; WIDTH],
    mask: &mut [bool; WIDTH],
) -> u8 {
    let display = word(io, 0);
    let oam = memory.motion.for_draw(&memory.oam, engine);
    // Trim only the disabled suffix. A double-size affine OBJ has both bits
    // set and still draws. Matrix parameters may live beyond the last OBJ.
    let entries = oam.as_chunks::<8>().0;
    let Some(last) = entries.iter().rposition(|attr| attr[1] & 3 != 2) else {
        return 0;
    };
    let mut priorities = 0;
    for entry in 0..=last {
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
        priorities |= 1 << priority;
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
        // Ordinary indexed sprites advance by one texel. Fetch each tile row
        // once, including at a clipped edge, and skip fully transparent rows.
        if !affine && mode < 2 && mosaic == 0 {
            let v = if b & 8192 == 0 { dy } else { h - dy - 1 };
            let base = sprite.tile_row_base(display, v as usize);
            let bits = if sprite.wide { 8 } else { 4 };
            let flip = if b & 4096 == 0 { 0 } else { w as usize - 1 };
            let mut sx = left.max(0) as usize;
            let end = (left + w).min(WIDTH as i32) as usize;
            while sx < end {
                let x = (sx as i32 - left) as usize;
                let tile = base + ((x ^ flip) & !7) * bits;
                let packed = memory.tile_row(OBJ[engine], tile, sprite.wide);
                let next = (sx + 8 - (x & 7)).min(end);
                if packed != 0 {
                    for (i, dest) in pixels[sx..next].iter_mut().enumerate() {
                        if dest.color != 0 && dest.priority <= priority {
                            continue;
                        }
                        let shift = (((x + i) ^ flip) & 7) * bits;
                        let index = (packed >> shift) as usize & ((1 << bits) - 1);
                        if index != 0 {
                            *dest = Object {
                                color: sprite.color(memory, engine, display, index),
                                priority,
                                alpha,
                                index: entry as u8,
                            };
                        }
                    }
                }
                sx = next;
            }
            continue;
        }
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
    priorities
}

#[test]
fn packed_sprite_rows_match_scalar_pixels_and_owners() {
    let mut memory = Memory::new();
    // Load both extended palettes through LCDC before assigning the banks.
    for (bank, offset) in [(5, 0x90000), (8, 0xa0000)] {
        memory.assign(bank, 0x80);
        for i in 0..8192 {
            memory.store(true, 0x0680_0000 + offset + i, (i * 43 + i / 256) as u8);
        }
    }
    for (bank, control) in [(0, 0x82), (1, 0x8a), (3, 0x84), (5, 0x85), (8, 0x83)] {
        memory.assign(bank, control);
    }
    for i in 0..2048 {
        memory.store(true, 0x0500_0000 + i, (i * 37 + i / 512) as u8);
    }
    for engine in 0..2 {
        for i in 0..(0x40000 >> engine) {
            let data = if i / 32 % 5 == 1 {
                0
            } else {
                (i * 73 + i / 43) as u8
            };
            memory.store(true, 0x0640_0000 + (engine << 21) + i, data);
        }
    }
    for (i, attr) in memory.oam.as_chunks_mut::<8>().0.iter_mut().enumerate() {
        // Mixed flips, sizes, palettes, ties, wraps and clipped edges.
        let a = ((i * 73) & 255) | ((i & 1) << 10) | 4096 | ((i & 2) << 12) | ((i % 3) << 14);
        let b =
            ((i * 21 + 10) % 290 + 512 - 21) & 511 | (((i / 4) & 3) << 12) | (((i / 7) & 3) << 14);
        let c = ((i * 37) & 1023) | (((i / 3) & 3) << 10) | ((i & 15) << 12);
        for (pair, value) in attr.as_chunks_mut::<2>().0.iter_mut().zip([a, b, c]) {
            *pair = (value as u16).to_le_bytes();
        }
    }
    for engine in 0..2 {
        for display in [
            0_u32,
            16,
            0x0010_0010,
            0x8020_0010,
            0x8030_0010,
            0x8000_0000,
        ] {
            for line in (0..192).step_by(2) {
                let render =
                    |mosaic| {
                        let mut io = [0; 0x50];
                        io[..4].copy_from_slice(&display.to_le_bytes());
                        io[0x4d] = mosaic;
                        let mut pixels = [Object::default(); WIDTH];
                        let priorities =
                            draw::<0>(&memory, engine, line, &io, &mut pixels, &mut [false; WIDTH]);
                        assert!(pixels.iter().all(|obj| {
                            obj.color == 0 || priorities & (1 << obj.priority) != 0
                        }));
                        pixels
                    };
                // A vertical mosaic of two selects the scalar path without
                // changing either source coordinate on even scanlines.
                assert_eq!(
                    render(0),
                    render(0x10),
                    "engine {engine} display {display:x} line {line}"
                );
            }
        }
    }
}
