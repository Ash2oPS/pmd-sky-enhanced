use super::super::{
    background::Tiles,
    compositor,
    memory::{BG, Memory},
};
use super::{DisplayList, HEIGHT, Scene, WIDTH, half, word};

/// Palettes and scanout already include master brightness. Only constrain
/// newly generated light and shade to the same attainable channel range.
pub(super) fn channel_limits(master: u16) -> (u8, u8) {
    (
        compositor::output(0, master) as u8,
        compositor::output(0x7fff, master) as u8,
    )
}

#[inline]
pub(super) fn veil(color: u16) -> u16 {
    let dim = |channel: u16| ((channel & 31) * 15) >> 5;
    dim(color) | (dim(color >> 5) << 5) | (dim(color >> 10) << 10)
}

struct Plane<'a> {
    tiles: Tiles<'a>,
    base: usize,
    x: i32,
    y: i32,
    priority: u8,
}

impl<'a> Plane<'a> {
    fn new(index: usize, memory: &'a Memory, io: &[u8]) -> Self {
        let control = usize::from(half(io, 8 + index * 2));
        let display = word(io, 0) as usize;
        let tiles = Tiles {
            memory,
            engine: 0,
            wide: false,
            palette_slot: None,
            characters: ((control >> 2) & 15) * 16384 + ((display >> 24) & 7) * 65536,
        };
        let base = ((control >> 8) & 31) * 2048 + ((display >> 27) & 7) * 65536;
        Self {
            tiles,
            base,
            x: i32::from(half(io, 16 + index * 4)),
            y: i32::from(half(io, 18 + index * 4)),
            priority: (control & 3) as u8,
        }
    }

    /// The hardware map wraps. Only read its genuinely displayed portion.
    fn native(&self, x: i32, y: i32) -> u16 {
        let mx = ((self.x + x) & 511) as usize;
        let my = ((self.y + y) & 255) as usize;
        let at = self.base + (mx >> 8) * 2048 + (my >> 3) * 64 + ((mx >> 3) & 31) * 2;
        self.tiles.memory.half(BG[0], at)
    }
}

impl DisplayList {
    pub(super) fn background(&mut self, scene: &Scene<'_>, memory: &Memory, io: &[u8]) -> bool {
        let frame = self.view;
        let w = frame.source_width();
        let stride = self.width;
        let far = Plane::new(3, memory, io);
        let near = Plane::new(2, memory, io);
        if self.near && near.priority > far.priority {
            return false;
        }
        let backdrop = memory.color(0, false, 0);
        let dark = compositor::output(0, self.brightness);
        let start = frame.native_offset();
        let (x0, y0) = (frame.x - frame.margin, frame.y - frame.margin);
        let visible = frame.margin as usize;
        let height = frame.source_height();
        for row in 0..height {
            let wy = y0 + row as i32;
            let native_y = wy - frame.camera.1;
            let on_line = (0..HEIGHT as i32).contains(&native_y);
            let mut col = 0;
            while col < w {
                let wx = x0 + col as i32;
                let tx = (wx & 7) as usize;
                let ty = (wy & 7) as usize;
                let mut n = (8 - tx).min(w - col);
                let native = on_line && (start.0..start.0 + WIDTH).contains(&col);
                if on_line {
                    if col < start.0 {
                        n = n.min(start.0 - col);
                    }
                    if native {
                        n = n.min(start.0 + WIDTH - col);
                    }
                }
                let base = row * stride + col;
                let native_x = wx - frame.camera.0;
                let far_entry = if native {
                    Some((far.native(native_x, native_y), false))
                } else {
                    scene.entry(3, wx, wy)
                };
                let near_entry = if !self.near {
                    None
                } else if native {
                    Some(near.native(native_x, native_y))
                } else {
                    scene.entry(2, wx, wy).map(|p| p.0)
                };
                // A rounded room corner can cut through a tile. Split the
                // span at a light boundary, including the edge of a special.
                if !native
                    && matches!(scene, Scene::Dungeon(_))
                    && n > 1
                    && scene.entry(3, wx + n as i32 - 1, wy) != far_entry
                {
                    n = (1..n)
                        .find(|&i| scene.entry(3, wx + i as i32, wy) != far_entry)
                        .unwrap_or(n);
                }
                if !native && (visible..height - visible).contains(&row) {
                    let inside = (col + n).min(w - visible).saturating_sub(col.max(visible));
                    self.stats.total_side += inside;
                    if far_entry.is_some() && (!self.near || near_entry.is_some()) {
                        self.stats.known_side += inside;
                    }
                }
                if let Some((entry, shade)) = far_entry {
                    let mut back = [0u16; 8];
                    let mut front = [0u16; 8];
                    far.tiles.span(usize::from(entry), tx, ty, &mut back[..n]);
                    if let Some(e) = near_entry {
                        near.tiles.span(usize::from(e), tx, ty, &mut front[..n]);
                    }
                    for i in 0..n {
                        let (color, priority) = if front[i] & 0x8000 != 0 {
                            (front[i], near.priority)
                        } else if back[i] & 0x8000 != 0 {
                            (back[i], far.priority)
                        } else {
                            (backdrop, 4)
                        };
                        self.occupied[base + i] = priority;
                        self.pixels[base + i] = compositor::output(
                            if shade { veil(color) } else { color },
                            self.brightness,
                        );
                    }
                } else {
                    // Never repeat the last chunk or a page of the hardware ring buffer.
                    self.pixels[base..base + n].fill(dark);
                }
                col += n;
            }
        }
        true
    }
}
