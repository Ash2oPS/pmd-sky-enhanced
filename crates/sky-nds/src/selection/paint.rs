//! Integer-pixel rendering only on input or a changed surface. Neither the
//! font nor the scenery is distributed with the player.
use super::{
    HEIGHT,
    art::{Font, Image},
};

pub(super) const WHITE: u32 = 0xffffff;
pub(super) const PAPER: u32 = 0x212121;
pub(super) const SUN: u32 = 0xffd64a;
pub(super) const ICE: u32 = 0x00e7e7;
pub(super) const MUTED: u32 = 0xb9c9e2;
pub(super) const SELECTED: u32 = 0x323d64;
pub(super) const DANGER: u32 = 0xff9986;
pub(super) const GOOD: u32 = 0x8cf594;
pub(super) const DIVIDER: u32 = 0x505361;
const BLUE: [u32; 9] = [
    0x2929c6, 0x3131ff, 0x4252ff, 0x526bff, 0x638cff, 0x73a5ff, 0x7bb5ff, 0xa5d6ff, 0xe7ffff,
];
const AMBER: [u32; 9] = [
    0x8a361d, 0xb44b12, 0xcd5e32, 0xdf7f4b, 0xee8c5c, 0xfca068, 0xffbf83, 0xffdebe, 0xfffbe7,
];

pub(super) struct Canvas<'a> {
    pixels: &'a mut [u32],
    stride: usize,
    origin: usize,
    width: usize,
    font: &'a [[u16; 13]],
}

#[derive(Clone, Copy, PartialEq)]
enum Align {
    Left,
    Center,
    Right,
}

impl<'a> Canvas<'a> {
    pub fn new(pixels: &'a mut [u32], width: usize, font: &'a Font) -> Self {
        Self {
            pixels,
            stride: width,
            origin: 0,
            width,
            font: font.as_chunks::<13>().0,
        }
    }

    pub fn centered(&mut self, width: usize) -> Canvas<'_> {
        Canvas {
            pixels: self.pixels,
            stride: self.stride,
            origin: (self.stride - width) / 2,
            width,
            font: self.font,
        }
    }

    pub fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        let start = x.max(0);
        let end = (x + w).min(self.width as i32);
        if start >= end {
            return;
        }
        for row in y.max(0)..(y + h).min(HEIGHT as i32) {
            let at = self.origin + row as usize * self.stride;
            self.pixels[at + start as usize..at + end as usize].fill(color | 0xff000000);
        }
    }

    pub fn backdrop(&mut self, image: &Image, scale: i32, x: i32, y: i32, limit: usize) {
        self.backdrop_rows(image, scale, x, y, 0..limit);
    }

    pub fn backdrop_rows(
        &mut self,
        image: &Image,
        scale: i32,
        x: i32,
        y: i32,
        rows: std::ops::Range<usize>,
    ) {
        let s = scale as usize;
        let height = rows.end.min(HEIGHT);
        let start = rows.start.min(height) as i32;
        for (row, src) in image.pixels.chunks_exact(image.width).enumerate() {
            let first = (row as i32 * scale + y).clamp(start, height as i32) as usize;
            let end = ((row + 1) as i32 * scale + y).clamp(start, height as i32) as usize;
            if first == end {
                continue;
            }
            let at = self.origin + first * self.stride;
            let line = &mut self.pixels[at..at + self.width];
            // The narrow exposed strip on the left mirrors the same sky.
            let mut dx = 0;
            while dx < line.len() {
                let u = dx as i32 - x;
                let col = if u < 0 { (-u - 1) as usize } else { u as usize };
                let Some(&pixel) = src.get(col / s) else {
                    break;
                };
                let count = if u < 0 { 1 + col % s } else { s - col % s };
                let stop = (dx + count).min(line.len());
                if pixel != 0 {
                    line[dx..stop].fill(pixel);
                }
                dx = stop;
            }
            for i in first + 1..end {
                self.pixels
                    .copy_within(at..at + self.width, self.origin + i * self.stride);
            }
        }
    }

    pub fn tile(&mut self) {
        for y in 0..HEIGHT.min(24) {
            let start = y * self.stride + self.origin;
            for x in 0..self.width {
                let (u, v) = (x / 3, y / 3);
                let bright = (u ^ v) & 4 == 0;
                let corner = u & 3 == 0 || v & 3 == 0;
                self.pixels[start + x] = match (bright, corner) {
                    (true, true) => 0xff948439,
                    (true, false) => 0xff7b6b31,
                    (false, true) => 0xff4a3918,
                    (false, false) => 0xff635229,
                }
            }
        }
        for y in 24..HEIGHT {
            let at = (y % 24) * self.stride + self.origin;
            self.pixels
                .copy_within(at..at + self.width, y * self.stride + self.origin);
        }
    }

    pub fn darken(&mut self) {
        for pixel in self.pixels.iter_mut() {
            let [_, r, g, b] = pixel.to_be_bytes();
            let dim = |channel: u8| ((u32::from(channel) * 108) >> 8) as u8;
            *pixel = u32::from_be_bytes([255, 2 + dim(r), 5 + dim(g), 16 + dim(b)]);
        }
    }

    pub fn panel(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.frame([x, y, w, h], false, 4)
    }
    pub fn frame(&mut self, [x, y, w, h]: [i32; 4], warn: bool, s: i32) {
        let edge = 8 * s;
        let (y, h) = (y - 2 * s, h + 4 * s);
        // The last texel of each bevel is the same paper as the centre.
        // Start under the rim so no scenery can peek through the seams.
        let inset = edge - s;
        self.fill(x + inset, y + inset, w - 2 * inset, h - 2 * inset, PAPER);
        let palette = if warn { AMBER } else { BLUE };
        let coord = |p: i32, start: i32, size: i32| match p {
            0..=7 => (start + s * p, s),
            8 => (start + edge, size - 2 * edge),
            _ => (start + size - s * (17 - p), s),
        };
        for j in 2i32..=14 {
            let v = j.min(16 - j);
            let cut = match v {
                2 => 4,
                3 => 2,
                4 | 5 => 1,
                _ => 0,
            };
            let (top, height) = coord(j, y, h);
            for i in cut..=16 - cut {
                let u = i.min(16 - i);
                let tone = if u == 8 {
                    match v {
                        2 if j < 8 => 4,
                        2 => 3,
                        3 if j > 8 => 7,
                        3 | 4 => 8,
                        5 => 2,
                        6 => 0,
                        _ => continue,
                    }
                } else if v == 8 {
                    match u {
                        0 if i < 8 => 3,
                        0 => 0,
                        1 => 7,
                        2..=4 => 8,
                        5 if i < 8 => 1,
                        5 => 3,
                        6 => 0,
                        _ => continue,
                    }
                } else {
                    let d = u + v;
                    (d - 4).min(14 - d + u.min(v) / 2).min(7)
                        - i32::from(u <= 1 && i > 8)
                        - i32::from(v <= 2 && j > 8)
                };
                let (left, width) = coord(i, x, w);
                self.fill(left, top, width, height, palette[tone.clamp(0, 8) as usize]);
            }
        }
    }

    pub fn rule(&mut self, x: i32, y: i32, w: i32) {
        self.fill(x, y, w, 4, 0x101117);
        self.fill(x, y + 4, w, 3, DIVIDER);
    }

    pub fn cursor(&mut self, x: i32, cy: i32) {
        for shadow in [true, false] {
            for i in 0..6 {
                let half = (11 - 2 * i) * 3;
                let color = if shadow {
                    0x0c0d13
                } else if i < 2 {
                    0xffffa6
                } else {
                    SUN
                };
                self.fill(
                    x + 6 * i,
                    cy - half + 6 * i32::from(shadow),
                    6,
                    half * 2,
                    color,
                )
            }
        }
    }

    pub fn arrow(&mut self, x: i32, y: i32, d: i32) {
        for offset in [5, 0] {
            for i in 0..5 {
                self.fill(
                    x - 5 * (5 - i),
                    y + d * (i * 5 - 10) + offset,
                    (10 - i * 2) * 5,
                    5,
                    if offset == 0 { SUN } else { 0x080808 },
                );
            }
        }
    }

    pub fn key(&mut self, key: &str, cx: i32, cy: i32, s: i32) {
        for y in -7i32..=7 {
            for x in -7i32..=7 {
                let p = x * x + y * y;
                if p > 48 && x * x + (y - 1) * (y - 1) > 48 {
                    continue;
                }
                let light = (27200 - 172 * ((x + 2).pow(2) + (y + 3).pow(2)) + 50) / 100;
                let c = if p > 48 {
                    0x424653
                } else if p > 42 {
                    0x788096
                } else {
                    light.clamp(157, 255) as u32 * 0x010101
                };
                self.fill(cx + x * s - s / 2, cy + y * s - s / 2, s, s, c);
            }
        }
        self.center(key, cx, cy, s, 0x151826, 80);
    }

    pub fn portrait(
        &mut self,
        face: Option<&[u32; 1600]>,
        x: i32,
        cy: i32,
        scale: i32,
        selected: bool,
    ) {
        let size = 40 * scale;
        let top = cy - size / 2;
        self.fill(x - 6, top - 6, size + 12, size + 12, 0x080d19);
        self.fill(
            x - 3,
            top - 3,
            size + 6,
            size + 6,
            if selected { 0xaabde8 } else { 0x686f8c },
        );
        self.fill(x, top, size, size, 0x191e2a);
        let Some(face) = face else {
            self.center("?", x + size / 2, cy, 7, MUTED, size - 10);
            return;
        };
        for (n, row) in face.as_chunks::<40>().0.iter().enumerate() {
            for (p, &pixel) in row.iter().enumerate() {
                if pixel >> 24 != 0 {
                    self.fill(
                        x + p as i32 * scale,
                        top + n as i32 * scale,
                        scale,
                        scale,
                        pixel,
                    );
                }
            }
        }
    }

    fn glyph(&self, c: char) -> &'a [u16; 13] {
        let code = match c {
            'œ' => 0x9c,
            'Œ' => 0x8c,
            'Ÿ' => 0x9f,
            '’' | '‘' => 39,
            '\u{a0}' | '\u{202f}' => 32,
            ' '..='~' | '¡'..='ÿ' => c as usize,
            _ => 63,
        };
        &self.font[code - 32]
    }
    pub fn units(&self, t: &str) -> i32 {
        t.chars().map(|ch| i32::from(self.glyph(ch)[0])).sum()
    }
    pub fn left(&mut self, t: &str, x: i32, cy: i32, s: i32, c: u32, w: i32) {
        self.text(t, [x, cy], s, c, w, Align::Left)
    }
    pub fn center(&mut self, t: &str, x: i32, cy: i32, s: i32, c: u32, w: i32) {
        self.text(t, [x, cy], s, c, w, Align::Center)
    }
    pub fn right(&mut self, t: &str, x: i32, cy: i32, s: i32, c: u32, w: i32) {
        self.text(t, [x, cy], s, c, w, Align::Right)
    }

    // Align ink, not the glyph cell. Keep a legible minimum, with a second
    // line available on the detail page for the original, unshortened name.
    fn text(
        &mut self,
        text: &str,
        [x, cy]: [i32; 2],
        mut scale: i32,
        c: u32,
        width: i32,
        align: Align,
    ) {
        let trimmed;
        let mut t = text;
        let mut units = self.units(t);
        while scale > 4 && units * scale > width {
            scale -= 1
        }
        if units * scale > width {
            let dots = self.units("...");
            while let Some(ch) = t.chars().next_back()
                && (units + dots) * scale > width
            {
                units -= i32::from(self.glyph(ch)[0]);
                t = &t[..t.len() - ch.len_utf8()];
            }
            trimmed = format!("{}...", t.trim_end());
            t = &trimmed;
        }
        let (mut l, mut r, mut top, mut bottom) = (i32::MAX, 0, 12, 0);
        let mut cursor = 0;
        for ch in t.chars() {
            let g = self.glyph(ch);
            for (j, &bits) in g[1..].iter().enumerate() {
                if bits == 0 {
                    continue;
                }
                l = l.min(cursor + bits.trailing_zeros() as i32);
                r = r.max(cursor + 16 - bits.leading_zeros() as i32);
                top = top.min(j as i32);
                bottom = bottom.max(j as i32 + 1);
            }
            cursor += i32::from(g[0]);
        }
        if l >= r {
            return;
        }
        let origin = x - match align {
            Align::Left => l * scale,
            Align::Right => r * scale,
            Align::Center => (l + r) * scale / 2,
        };
        let y = cy - (top + bottom) * scale / 2;
        self.line(t, origin, y, scale, c);
    }

    /// Fixed cell origin, used by the options sheet shared with the host.
    pub(super) fn line(&mut self, t: &str, origin: i32, y: i32, scale: i32, c: u32) {
        for shadow in [true, false] {
            let color = if shadow { 0x080808 } else { c };
            let mut left = origin;
            for ch in t.chars() {
                let g = self.glyph(ch);
                for (j, &mask) in g[1..].iter().enumerate() {
                    let mut bits = mask;
                    while bits != 0 {
                        let k = bits.trailing_zeros();
                        let run = (bits >> k).trailing_ones();
                        self.fill(
                            left + k as i32 * scale,
                            y + (j as i32 + i32::from(shadow)) * scale,
                            run as i32 * scale,
                            scale,
                            color,
                        );
                        bits &= !((1u16 << (k + run)) - 1);
                    }
                }
                left += i32::from(g[0]) * scale;
            }
        }
    }
}
