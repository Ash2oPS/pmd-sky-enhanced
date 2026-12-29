//! Text, affine and bitmap background address generation.
use super::memory::{BG, BG_EXT, Memory};
use super::{WIDTH, half, word};

#[derive(Default)]
pub(super) struct Affine {
    pub reload: [bool; 2],
    register: [i32; 2],
    origin: [i32; 2],
    vertical: [i32; 2],
    last: Option<usize>,
}

fn signed28(v: i32) -> i32 {
    (v << 4) >> 4
}

impl Affine {
    pub fn advance(&mut self, io: &[u8], index: usize, line: usize) {
        let base = 0x20 + index * 16;
        for axis in 0..2 {
            let at = base + axis * 4;
            let position = signed28(word(io, at + 8) as i32);
            let delta = i32::from(half(io, at + 2) as i16);
            self.origin[axis] = signed28(match self.last {
                None => position + delta * line as i32,
                _ if line == 0 || self.reload[axis] || position != self.register[axis] => position,
                Some(prev) if prev + 1 == line => self.origin[axis] + self.vertical[axis],
                Some(prev) if prev == line => self.origin[axis],
                _ => position + delta * line as i32,
            });
            self.vertical[axis] = delta;
            self.register[axis] = position;
            self.reload[axis] = false;
        }
        self.last = Some(line);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Text,
    Affine,
    Tile16,
    Indexed,
    Direct,
    Large,
}

fn kind(mode: u32, bg: usize, control: usize) -> Option<Kind> {
    use Kind::*;
    Some(match (mode, bg) {
        (0..=5, 0..=1) | (0, _) | (1 | 3, 2) => Text,
        (1, 3) | (2, _) | (4, 2) => Affine,
        (3 | 4, 3) | (5, _) if control & 128 == 0 => Tile16,
        (3 | 4, 3) | (5, _) if control & 4 == 0 => Indexed,
        (3 | 4, 3) | (5, _) => Direct,
        (6, 2) => Large,
        _ => return None,
    })
}

pub(super) struct Tiles<'a> {
    pub memory: &'a Memory,
    pub engine: usize,
    pub characters: usize,
    pub palette_slot: Option<usize>,
    pub wide: bool,
}

impl Tiles<'_> {
    // Fetch a contiguous run in a single tile, with flips applied locally.
    #[inline]
    pub(super) fn span(&self, entry: usize, x: usize, y: usize, pixels: &mut [u16]) {
        let bits = if self.wide { 8 } else { 4 };
        let row = (y & 7) ^ if entry & 2048 != 0 { 7 } else { 0 };
        let address = self.characters + ((entry & 1023) * 8 + row) * bits;
        let packed = self.memory.tile_row(BG[self.engine], address, self.wide);
        if packed == 0 {
            pixels.fill(0);
            return;
        }
        // Most runs are whole tiles. Resolve the palette once, then let
        // the compiler unroll the eight fixed shifts and a possible flip.
        if pixels.len() == 8 {
            let palette = entry >> 12;
            let extended = self.palette_slot.map(|slot| slot * 8192 + palette * 512);
            if let Some(colors) = self.memory.background_palette(self.engine, extended) {
                let base = if self.wide { 0 } else { (palette * 16) as u8 };
                let mut row: [u16; 8] = std::array::from_fn(|i| {
                    let index = ((packed >> (i * bits)) & ((1 << bits) - 1)) as u8;
                    let color = u16::from_le_bytes(colors[usize::from(base | index)]);
                    if index == 0 { 0 } else { color | 0x8000 }
                });
                if entry & 1024 != 0 {
                    row.reverse();
                }
                pixels.copy_from_slice(&row);
                return;
            }
        }
        let flip = if entry & 1024 != 0 { 7 } else { 0 };
        for (i, pixel) in pixels.iter_mut().enumerate() {
            let position = ((x + i) ^ flip) * bits;
            let index = ((packed >> position) & ((1 << bits) - 1)) as u8;
            *pixel = self.color(entry >> 12, index);
        }
    }

    #[inline]
    fn sample(&self, entry: usize, x: usize, y: usize) -> u16 {
        let tile = entry & 1023;
        let x = (x & 7) ^ if entry & 1024 != 0 { 7 } else { 0 };
        let y = (y & 7) ^ if entry & 2048 != 0 { 7 } else { 0 };
        let index = tile * 64 + y * 8 + x;
        let value = if self.wide {
            self.memory.byte(BG[self.engine], self.characters + index)
        } else {
            let pair = self
                .memory
                .byte(BG[self.engine], self.characters + (index >> 1));
            (pair >> ((x & 1) * 4)) & 15
        };
        self.color(entry >> 12, value)
    }

    #[inline]
    fn color(&self, palette: usize, value: u8) -> u16 {
        if value == 0 {
            return 0;
        }
        let color = usize::from(value);
        if let Some(slot) = self.palette_slot {
            let address = slot * 8192 + palette * 512 + color * 2;
            self.memory.half(BG_EXT[self.engine], address) | 0x8000
        } else {
            self.memory.color(
                self.engine,
                false,
                color + if self.wide { 0 } else { palette * 16 },
            )
        }
    }
}

pub(super) fn draw(
    memory: &Memory,
    engine: usize,
    line: usize,
    io: &[u8],
    transforms: &[Affine; 2],
    bg: usize,
    pixels: &mut [u16; WIDTH],
) {
    let display = word(io, 0);
    let mode = display & 7;
    if (engine == 1 && mode == 6) || (engine == 0 && bg == 0 && display & 8 != 0) {
        return;
    }
    let control = usize::from(half(io, 8 + 2 * bg));
    let Some(kind) = kind(mode, bg, control) else {
        return;
    };
    let size = control >> 14;
    let mosaic = if control & 64 != 0 {
        io[0x4c] as usize
    } else {
        0
    };
    let mx = (mosaic & 15) + 1;
    let my = (mosaic >> 4) + 1;
    let high_base = |shift: usize| {
        if engine == 0 {
            ((display as usize >> shift) & 7) << 16
        } else {
            0
        }
    };
    let screen = (control >> 8) & 31;
    let map = screen * 2048 + high_base(27);
    let wide = control & 128 != 0 || kind != Kind::Text;
    let extended = wide && display & (1 << 30) != 0 && kind != Kind::Affine;
    let tiles = Tiles {
        memory,
        engine,
        characters: ((control >> 2) & 15) * 16384 + high_base(24),
        palette_slot: extended.then_some(if bg < 2 && control & 8192 != 0 {
            bg + 2
        } else {
            bg
        }),
        wide,
    };
    let area = BG[engine];
    if kind == Kind::Text {
        let scroll = 0x10 + 4 * bg;
        let sx = usize::from(half(io, scroll));
        let height_mask = if size & 2 != 0 { 511 } else { 255 };
        let width_mask = if size & 1 != 0 { 511 } else { 255 };
        let y = (line - line % my + usize::from(half(io, scroll + 2))) & height_mask;
        let row = map + ((y >> 8) * (1 + (size & 1))) * 2048 + ((y >> 3) & 31) * 64;
        let mut x = 0;
        while x < WIDTH {
            let source = (sx + x) & width_mask;
            let col = source >> 3;
            let entry = usize::from(memory.half(area, row + (col >> 5) * 2048 + (col & 31) * 2));
            if mx == 1 {
                let end = (x + 8 - (source & 7)).min(WIDTH);
                tiles.span(entry, source & 7, y, &mut pixels[x..end]);
                x = end;
            } else {
                let end = (x + mx).min(WIDTH);
                pixels[x..end].fill(tiles.sample(entry, source, y));
                x = end;
            }
        }
        return;
    }

    let (width, height) = match kind {
        Kind::Large => match size {
            0 => (512, 1024),
            1 => (1024, 512),
            _ => return,
        },
        Kind::Indexed | Kind::Direct => [(128, 128), (256, 256), (512, 256), (512, 512)][size],
        _ => (128usize << size, 128usize << size),
    };
    let wrap = control & 8192 != 0;
    let transform = &transforms[bg - 2];
    let x0 = transform.origin[0] - (line % my) as i32 * transform.vertical[0];
    let y0 = transform.origin[1] - (line % my) as i32 * transform.vertical[1];
    let matrix = 0x20 + (bg - 2) * 16;
    let dx = i32::from(half(io, matrix) as i16);
    let dy = i32::from(half(io, matrix + 4) as i16);
    let bitmap = if kind == Kind::Large {
        0
    } else {
        screen * 16384
    };
    for (column, pixel) in pixels.iter_mut().enumerate() {
        let step = (column - column % mx) as i32;
        let mut x = ((x0 + dx * step) >> 8) as usize;
        let mut y = ((y0 + dy * step) >> 8) as usize;
        if !wrap && (x >= width || y >= height) {
            continue;
        }
        x &= width - 1;
        y &= height - 1;
        *pixel = match kind {
            Kind::Affine | Kind::Tile16 => {
                let tile = (y >> 3) * (width >> 3) + (x >> 3);
                let entry = if kind == Kind::Affine {
                    usize::from(memory.byte(area, map + tile))
                } else {
                    usize::from(memory.half(area, map + 2 * tile))
                };
                tiles.sample(entry, x, y)
            }
            Kind::Indexed | Kind::Large => {
                let color = memory.byte(area, bitmap + y * width + x);
                if color == 0 {
                    0
                } else {
                    memory.color(engine, false, color as usize)
                }
            }
            Kind::Direct => memory.half(area, bitmap + (y * width + x) * 2),
            Kind::Text => unreachable!(),
        };
    }
}

#[test]
fn text_spans_match_individual_samples_across_palette_mappings() {
    let mut memory = Memory::new();
    for (bank, mapping) in [(0, 0x81), (2, 0x84), (4, 0x80), (5, 0x80), (7, 0x80)] {
        memory.assign(bank, mapping);
    }
    // Populate both engines and the last palette in slot one via LCDC.
    for i in 0..512 {
        for (base, salt) in [
            (0x0500_0000, 3),
            (0x0500_0400, 7),
            (0x0688_3e00, 13),
            (0x0689_3e00, 17),
            (0x0689_be00, 19),
        ] {
            memory.store(true, base + i, ((i + salt) * 31) as u8);
        }
    }
    for base in [0x0600_0000, 0x0620_0000] {
        for i in 0..64 {
            let byte = [0, 0xf0, 0x01, 0xff, 0xab, 0x12, 0x34, 0x56][i % 8];
            memory.store(true, base + i as u32, byte ^ (i / 8) as u8);
        }
    }
    // Unmapped, single driver, then two overlapping drivers on engine A.
    for (bank, mapping) in [(4, 0), (4, 0x84), (5, 0x84)] {
        memory.assign(bank, mapping);
        memory.assign(7, 0x82);
        for engine in 0..2 {
            for (wide, palette_slot) in [(false, None), (true, None), (true, Some(1))] {
                let tiles = Tiles {
                    memory: &memory,
                    engine,
                    characters: 0,
                    palette_slot,
                    wide,
                };
                for entry in [0xf000, 0xf400, 0xf800, 0xfc00, 0xf002] {
                    for x in 0..8 {
                        let mut pixels = [0x5555; 8];
                        tiles.span(entry, x, 0, &mut pixels[x..]);
                        for (i, &color) in pixels.iter().enumerate().skip(x) {
                            assert_eq!(color, tiles.sample(entry, i, 0));
                        }
                    }
                }
            }
        }
    }
}
