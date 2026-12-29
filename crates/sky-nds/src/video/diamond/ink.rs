//! Straight-alpha regional painting. Coordinates and advances stay integral;
//! the small PP caption uses seven half-pixels per native font column.
use super::{Font, SUN, WIDTH};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Theme {
    Blue,
    Gray,
    Gold,
    Red,
}

// Each material has five stepped bevel bands, then a translucent fill.
const FRAME: [[u32; 6]; 4] = [
    [0x242aa6, 0x607fff, 0xe1fbff, 0x6aa6ff, 0x3341e0, 0xeb161b29],
    [0x30375b, 0x6779a3, 0xabbde0, 0x6779a3, 0x343d68, 0xeb161b29],
    [0x975813, 0xffa52b, 0xfff7a0, 0xec962a, 0x96591d, 0xeb313858],
    [0x822d2b, 0xed665a, 0xffe2d3, 0xff907c, 0xa84139, 0xeb522b37],
];

const CAP: [[u32; 5]; 4] = [
    [0x070f27, 0xe8f7ff, 0x9ab0dd, 0x3a508c, 0xfffefa],
    [0x09101a, 0x596377, 0x39405a, 0x2a3046, 0xaab4ca],
    [0x52320e, 0xfffaba, 0xffd74a, 0xd7821e, 0x31230a],
    [0x521825, 0xfff0e7, 0xf17b68, 0xb9373a, 0xfff8e4],
];

pub(super) struct Canvas<'a> {
    pixels: &'a mut [u32],
    font: &'a [[u16; 13]],
}

// Composite in premultiplied components and return straight ARGB for the host.
// Only used for nonzero source alpha.
fn over(src: u32, dst: u32) -> u32 {
    let a = src >> 24;
    let b = dst >> 24;
    let opacity = a + ((b * (256 - a)) >> 8);
    let channel = |shift: u32| {
        let top = (((src >> shift) & 255) * a + 127) / 255;
        let base = (((dst >> shift) & 255) * b + 127) / 255;
        ((top + ((base * (256 - a)) >> 8)) * 255 + opacity / 2) / opacity
    };
    (opacity << 24) | (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

impl<'a> Canvas<'a> {
    pub(super) fn new(pixels: &'a mut [u32], font: &'a Font) -> Self {
        Self {
            pixels,
            font: font.as_chunks::<13>().0,
        }
    }

    fn rect(&mut self, x: usize, y: usize, w: usize, h: usize, rgb: u32) {
        for line in y..y + h {
            let start = line * WIDTH + x;
            self.pixels[start..start + w].fill(0xff000000 | rgb);
        }
    }

    // The background under a plate is constant except where a bevel overlaps it.
    fn plate(
        &mut self,
        (x, y): (usize, usize),
        (w, h): (usize, usize),
        r: usize,
        argb: u32,
        bevel: usize,
    ) {
        let background = self.pixels[(y + h / 2) * WIDTH + x + w / 2];
        let fill = over(argb, background);
        for i in 0..h {
            let depth = i.min(h - i - 1);
            let cut = if depth < r / 3 {
                r
            } else if depth < r {
                r / 3
            } else {
                0
            };
            let start = (y + i) * WIDTH + x;
            let row = &mut self.pixels[start + cut..start + w - cut];
            if bevel == 0 {
                row.fill(fill);
                continue;
            }
            let edge = if depth < bevel { row.len() / 2 } else { bevel };
            let (left, rest) = row.split_at_mut(edge);
            let (center, right) = rest.split_at_mut(rest.len() - edge);
            center.fill(fill);
            for pixel in left.iter_mut().chain(right) {
                *pixel = if *pixel == background {
                    fill
                } else {
                    over(argb, *pixel)
                };
            }
        }
    }

    pub(super) fn frame(&mut self, (x, y): (usize, usize), (w, h): (usize, usize), theme: Theme) {
        self.plate((x - 2, y + 5), (w + 4, h + 1), 19, 0x5405091d, 0);
        let shades = FRAME[theme as usize];
        let bands = [(0, 18, 3), (3, 15, 3), (6, 12, 5), (10, 9, 3), (13, 7, 3)];
        for ((inset, radius, stroke), rgb) in bands.into_iter().zip(shades) {
            let (left, top) = (x + inset, y + inset);
            let (right, bottom) = (x + w - inset, y + h - inset);
            for edge in [left, right - stroke] {
                self.rect(edge, top + radius, stroke, bottom - top - 2 * radius, rgb);
            }
            for edge in [top, bottom - stroke] {
                self.rect(left + radius, edge, right - left - 2 * radius, stroke, rgb);
            }
            let step = radius / 3;
            for j in 0..3 {
                for a in [left + j * step, right - (j + 1) * step] {
                    for b in [
                        top + (2 - j) * step + stroke,
                        bottom - (3 - j) * step - stroke,
                    ] {
                        self.rect(a, b, step + 1, step + 1, rgb);
                    }
                }
            }
        }
        // The stepped corners reach at most 24 pixels in from the outer edge.
        self.plate((x + 15, y + 15), (w - 30, h - 30), 4, shades[5], 24 - 15);
    }

    pub(super) fn badge(&mut self, (x, y): (usize, usize), key: u8, theme: Theme) -> bool {
        let colors = CAP[theme as usize];
        for (r, cy, shade) in [
            (9usize, y + 4, 0),
            (8, y, 2),
            (8, y - 4, 1),
            (7, y, 2),
            (6, y, 3),
        ] {
            for row in 0..r {
                // Midpoint of a four-pixel scan line, rounded to the closest column.
                let dy = 2 * row + 1;
                let dx = (4 * r * r - dy * dy).isqrt().div_ceil(2) * 4;
                self.rect(x - dx, cy + row * 4, 2 * dx, 4, colors[shade]);
                self.rect(x - dx, cy - (row + 1) * 4, 2 * dx, 4, colors[shade]);
            }
        }
        let shadow = (theme != Theme::Gold).then_some(0x182343);
        // The digit 1 has a symmetric bearing. Other key labels omit a right column.
        let center = if key == b'1' { x } else { x + 2 };
        self.text(
            (center, y - 26),
            &[key],
            10,
            52,
            colors[4],
            Anchor::Middle(shadow),
        )
    }

    pub(super) fn trigger(&mut self, (x, y): (usize, usize), name: &[u8]) -> bool {
        self.plate((x - 52, y - 31), (104, 69), 12, 0xe607112a, 0);
        self.plate((x - 48, y - 31), (96, 60), 10, 0xfffff9bd, 0);
        self.plate((x - 44, y - 26), (88, 52), 7, 0xff000000 | SUN, 0);
        self.rect(x - 37, y + 20, 74, 6, 0xed9e2b);
        self.text((x + 2, y - 22), name, 8, 78, 0x352613, Anchor::Middle(None))
    }

    pub(super) fn label(
        &mut self,
        at: (usize, usize),
        text: &[u8],
        limit: usize,
        scale: usize,
        rgb: u32,
    ) -> bool {
        self.text(at, text, scale, limit, rgb, Anchor::Left)
    }

    fn text(
        &mut self,
        (x, y): (usize, usize),
        text: &[u8],
        scale: usize,
        limit: usize,
        rgb: u32,
        anchor: Anchor,
    ) -> bool {
        let mut advance = 0;
        for &c in text {
            if c < 32 {
                return false;
            }
            let glyph = &self.font[usize::from(c - 32)];
            if !(2..=12).contains(&glyph[0])
                || glyph[1..].iter().any(|&v| v >> glyph[0] != 0)
                || (c != b' ' && glyph[1..].iter().all(|&v| v == 0))
            {
                return false;
            }
            advance += usize::from(glyph[0]);
        }
        if advance == 0 || advance > limit {
            return false;
        }
        // Compress only the horizontal pen for long names, retaining every column.
        let width = (advance * scale).div_ceil(2).min(limit);
        let column = |i: usize| (i * width + advance / 2) / advance;
        let (left, shadow) = match anchor {
            Anchor::Left => (x, Some(0x070b18)),
            Anchor::Middle(shadow) => (x - width / 2, shadow),
        };
        for (dy, color) in [(1, shadow), (0, Some(rgb))] {
            let Some(color) = color else { continue };
            let mut cursor = 0;
            for &c in text {
                let glyph = &self.font[usize::from(c - 32)];
                for (j, &mask) in glyph[1..].iter().enumerate() {
                    let a = ((j + dy) * scale).div_ceil(2);
                    let b = ((j + dy + 1) * scale).div_ceil(2);
                    let mut row = mask;
                    while row != 0 {
                        let start = row.trailing_zeros();
                        let end = start + (row >> start).trailing_ones();
                        let lo = column(cursor + start as usize);
                        let hi = column(cursor + end as usize);
                        self.rect(left + lo, y + a, hi - lo, b - a, color);
                        row &= u16::MAX << end;
                    }
                }
                cursor += usize::from(glyph[0]);
            }
        }
        true
    }
}

enum Anchor {
    Left,
    Middle(Option<u32>),
}
