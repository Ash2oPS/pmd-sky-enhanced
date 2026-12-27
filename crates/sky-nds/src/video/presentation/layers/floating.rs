//! An eight-pixel damage counter can rise through the two guard rows
//! and finish its fade in the readout itself. Identify the submitted quad,
//! then require the actual depth or translucent writer in that scanout.
use super::{Video, WIDTH, compositor, unmixed};
use crate::video::gx::Polygon;

const ROWS: usize = 10;
const DEPTH: u32 = 401_608;
const ID: u8 = 33;

impl Default for Numbers {
    fn default() -> Self {
        Self {
            rectangles: Vec::with_capacity(16),
            visible: [0; WORDS],
        }
    }
}

pub(super) struct Numbers {
    rectangles: Vec<Rect>,
    // At most ten rows are shared with the HUD and its guards.
    visible: [u64; WORDS],
}

const WORDS: usize = ROWS * WIDTH / 64;

struct Rect {
    x: usize,
    y: usize,
    alpha: u8,
}

fn number(p: &Polygon) -> Option<Rect> {
    let a = ((p.attr >> 16) & 31) as u8;
    if p.count != 4
        || p.tex != 0x2cc0_0000
        || p.palette != 6
        || p.attr & !0x001f_0000 != 0x2100_00c0
        || a == 0
    {
        return None;
    }
    let left = p.vertices.iter().map(|v| v.x).min()?;
    let top = p.vertices.iter().map(|v| v.y).min()?;
    if !(0..=(WIDTH as i32 - 8) * 16).contains(&left)
        || !(0..ROWS as i32 * 16).contains(&top)
        || (left | top) & 15 != 0
    {
        return None;
    }
    let mut corners = 0;
    for v in p.vertices {
        if v.z != DEPTH as i32 || v.w <= 0 || v.color != 0x7fff {
            return None;
        }
        let dx = v.x.checked_sub(left)?;
        let dy = v.y.checked_sub(top)?;
        if !matches!(dx, 0 | 128) || !matches!(dy, 0 | 128) {
            return None;
        }
        corners |= 1 << (dx / 128 + dy / 64);
    }
    (corners == 15).then_some(Rect {
        x: left as usize / 16,
        y: top as usize / 16,
        alpha: a,
    })
}

impl Numbers {
    pub fn clear(&mut self) {
        self.rectangles.clear();
        self.visible.fill(0);
    }
    pub fn prepare(&mut self, polygons: &[Polygon]) {
        self.clear();
        for p in polygons {
            if let Some(rect) = number(p) {
                if self.rectangles.len() >= 16 {
                    self.rectangles.clear();
                    break;
                }
                self.rectangles.push(rect);
            }
        }
    }
    pub fn owns(&self, i: usize) -> bool {
        i < ROWS * WIDTH && self.visible[i / 64] & (1 << (i % 64)) != 0
    }

    pub fn finish(&mut self, video: &Video, tags: &[u8], under: &[u32]) {
        for r in &self.rectangles {
            for y in r.y..(r.y + 8).min(ROWS) {
                for x in r.x..r.x + 8 {
                    let i = y * WIDTH + x;
                    if tags[i] != 1 {
                        continue;
                    }
                    let (color, alpha) = video.raster.pixel(x, y);
                    if alpha != r.alpha {
                        continue;
                    }
                    let (depth, writer) = video.raster.provenance(i);
                    let actual = video.screens().1[i];
                    let matched = if alpha == 31 {
                        depth == DEPTH && writer == 255 && actual == compositor::output(color, 0)
                    } else {
                        writer == ID
                            && depth > DEPTH
                            && unmixed(color, alpha, under[i], actual).is_some()
                    };
                    if matched {
                        self.visible[i / 64] |= 1 << (i % 64);
                    }
                }
            }
        }
    }
}
