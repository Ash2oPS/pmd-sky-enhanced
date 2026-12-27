//! A host-only alternative for the proven A minimap and its blinking marker.
//! No framebuffer edit. No use of post-VBlank map data or object attributes.
use super::{MAP_HEIGHT, MAP_WIDTH, Readout, Video, WIDTH, half, word};
use crate::video::{background, compositor, geometry, objects};
#[cfg(test)]
#[path = "map_layer/tests.rs"]
mod tests;

const ORIGIN: usize = 8;
const AREA: usize = MAP_WIDTH * MAP_HEIGHT;
const RGB: u32 = 0x00ff_ffff;
const MARKER: u8 = 128;

#[derive(Clone, Copy)]
enum Phase {
    Idle,
    Prepared { marker: Option<(usize, usize)> },
    Visible,
}

pub(super) struct MapLayer {
    phase: Phase,
    // Expected native ARGB, with alpha 128 reserved for the proven OBJ.
    expected: Box<[u32]>,
    // Owner in the top byte. RGB555 before scanout, RGB888 after validation.
    alternate: Box<[u32]>,
    rows: [bool; MAP_HEIGHT],
}

impl MapLayer {
    pub fn new() -> Self {
        Self {
            phase: Phase::Idle,
            expected: vec![0; AREA].into_boxed_slice(),
            alternate: vec![0; AREA].into_boxed_slice(),
            rows: [false; MAP_HEIGHT],
        }
    }

    pub fn clear(&mut self) {
        self.phase = Phase::Idle;
    }

    pub fn prepare(&mut self, video: &Video, io: &[u8], readout: &Readout) -> bool {
        let Some(map) = readout.map() else {
            self.clear();
            return false;
        };
        self.stage(video, io, map, readout.marker())
    }

    fn stage(
        &mut self,
        video: &Video,
        io: &[u8],
        map: &[u32],
        marker: Option<(usize, usize)>,
    ) -> bool {
        self.clear();
        // BG1 (map) and BG0 (GX) alone precede priorities 2 and 3. No
        // windows, capture, master brightness or scroll of either front plane.
        if io.len() < 0x306
            || half(io, 0x304) & 0x8007 != 7
            || word(io, 0) != 0xc021_1f18
            || word(io, 8) != 0x1b80_0001
            || word(io, 12) != 0x5e1b_5c12
            || half(io, 0x10) & 511 != 0
            || word(io, 0x14) & 0x00ff_00ff != 0
            || word(io, 0x50) != 0x0808_3e41
            || word(io, 0x64) >> 31 != 0
            || half(io, 0x6c) != 0
            || map.len() != AREA
            || !map.iter().any(|&v| v != 0)
        {
            return false;
        }

        // A semitransparent OBJ would require its original, unblended color
        // under GX. A cursor could occlude an actor before priority sorting.
        let oam = &video.memory.oam[..1024];
        for i in usize::from(marker.is_some())..128 {
            let a = half(oam, 8 * i);
            if a & 0x300 == 0x200 || a >> 14 == 3 {
                continue;
            }
            if a & 0xc00 != 0 || half(oam, 8 * i + 4) & 0xc00 < 0x800 {
                return false;
            }
        }

        self.expected.copy_from_slice(map);
        if let Some((x, y)) = marker
            && !self.mark(video, io, x, y)
        {
            return false;
        }
        for (row, active) in self.rows.iter_mut().enumerate() {
            let range = row * MAP_WIDTH..(row + 1) * MAP_WIDTH;
            *active = self.expected[range.clone()].iter().any(|&v| v != 0);
            if *active {
                Self::underlying(video, io, row + ORIGIN, &mut self.alternate[range]);
            }
        }
        self.phase = Phase::Prepared { marker };
        true
    }

    // Narrow specialization of compose::<2> for the checked profile. Keep the
    // native samplers and object arbitration. No windows or effects are active
    // in the lower planes, so no second pixel stack is needed.
    fn underlying(video: &Video, io: &[u8], y: usize, out: &mut [u32]) {
        let memory = &video.memory;
        let mut sprites = [objects::Object::default(); WIDTH];
        objects::draw::<2>(memory, 0, y, io, &mut sprites, &mut [false; WIDTH]);
        let mut near = [0; WIDTH];
        let mut far = [0; WIDTH];
        background::draw(memory, 0, y, io, &video.transforms[0], 2, &mut near);
        background::draw(memory, 0, y, io, &video.transforms[0], 3, &mut far);
        let backdrop = memory.color(0, false, 0);
        for (dx, pixel) in out.iter_mut().enumerate() {
            let x = dx + ORIGIN;
            let sprite = sprites[x];
            // OBJ wins ties. Only opaque BG2 can cover a priority-3 object.
            let (owner, raw) =
                if sprite.color != 0 && (sprite.priority == 2 || near[x] & 0x8000 == 0) {
                    (128 + sprite.index, sprite.color)
                } else if near[x] & 0x8000 != 0 {
                    (4, near[x])
                } else if far[x] & 0x8000 != 0 {
                    (8, far[x])
                } else {
                    (32, backdrop)
                };
            *pixel = (u32::from(owner) << 24) | u32::from(raw);
        }
    }

    // Minimap::leader already checks uniqueness and the focus. Validate the
    // complete resident 8x8 sprite, including padding, without assuming its
    // tile number, palette indices or colors.
    fn mark(&mut self, video: &Video, io: &[u8], x: usize, y: usize) -> bool {
        if x >= MAP_WIDTH || y >= MAP_HEIGHT || x % 4 != 2 || y % 4 != 2 {
            return false;
        }
        let oam = &video.memory.oam;
        if half(oam, 0) != (0x2000 | (y as u16 + 6))
            || half(oam, 2) != x as u16 + 6
            || half(oam, 4) & 0xfc00 != 0
        {
            return false;
        }
        let sprite = objects::Sprite {
            tile: usize::from(half(oam, 4)),
            mode: 0,
            wide: true,
            width: 8,
            palette: 0,
        };
        let mut colors = [0; 2];
        for v in 0..8 {
            for u in 0..8 {
                let color = sprite.sample(&video.memory, 0, word(io, 0), u, v);
                let center = |p| p == 1 || p == 2;
                let ink = u < 4 && v < 4 && (center(u) || center(v));
                if !ink {
                    if color != 0 {
                        return false;
                    }
                    continue;
                }
                let index = usize::from(center(u) && center(v));
                if color == 0 || (colors[index] != 0 && colors[index] != color) {
                    return false;
                }
                colors[index] = color;
                let i = (y + v - 2) * MAP_WIDTH + x + u - 2;
                self.expected[i] = (u32::from(MARKER) << 24) | (compositor::output(color, 0) & RGB);
            }
        }
        colors[0] != colors[1]
    }

    pub fn finish(&mut self, video: &Video) -> bool {
        let Phase::Prepared { marker } = std::mem::replace(&mut self.phase, Phase::Idle) else {
            return false;
        };
        let Some(owners) = video.owners.as_deref() else {
            return false;
        };
        if let Some((x, y)) = marker {
            // At the right and bottom edges, part of the 8x8 padding lies
            // outside the map. Reject a late upload there as well.
            let start = (y + ORIGIN - 2) * WIDTH + x + ORIGIN - 2;
            let mut covered = 0;
            for row in 0..8 {
                let i = start + row * WIDTH;
                covered += owners[i..i + 8].iter().filter(|&&v| v == MARKER).count();
            }
            if covered != 12 {
                return false;
            }
        }
        let screen = video.screens().1;
        for (row, &active) in self.rows.iter().enumerate() {
            let y = ORIGIN + row;
            let start = y * WIDTH + ORIGIN;
            let tags = &owners[start..start + MAP_WIDTH];
            if !active {
                if tags.contains(&0)
                    || tags.contains(&2)
                    || (marker.is_some() && tags.contains(&MARKER))
                {
                    return false;
                }
                continue;
            }
            let range = row * MAP_WIDTH..(row + 1) * MAP_WIDTH;
            let expected = &self.expected[range.clone()];
            let alternate = &mut self.alternate[range];
            for (dx, &tag) in tags.iter().enumerate() {
                let native = screen[start + dx];
                let color = expected[dx];
                let base = alternate[dx];
                // Line zero produces the current GX raster after prepare().
                // BLDCNT 3e41 selects every possible second target below GX.
                let (gx, alpha) = video.raster.pixel(ORIGIN + dx, y);
                let (source, raw) = if alpha == 0 {
                    ((base >> 24) as u8, base as u16)
                } else {
                    (1, geometry::mix(gx, base as u16, alpha))
                };
                let replacement = compositor::output(raw, 0);
                if color == 0 {
                    // Every visible neighbor on an affected row must agree,
                    // including actor ownership, GX edges and translucent veils.
                    if source != tag || replacement != native {
                        return false;
                    }
                } else {
                    let owner = match (color >> 24) as u8 {
                        255 => 2,
                        MARKER if marker.is_some() => MARKER,
                        _ => return false,
                    };
                    if tag != owner || native != (color | 0xff00_0000) {
                        return false;
                    }
                    alternate[dx] = u32::from(source) << 24 | (replacement & RGB);
                }
            }
        }
        self.phase = Phase::Visible;
        true
    }

    /// Native linear index on A. A successful lookup changes the host view
    /// only. A hole, an invalidated sample or a different layer stays native.
    #[inline]
    pub fn pixel(&self, index: usize) -> Option<(u8, u32)> {
        if !matches!(self.phase, Phase::Visible) {
            return None;
        }
        let local = index.wrapping_sub(ORIGIN * WIDTH + ORIGIN);
        let x = local % WIDTH;
        let y = local / WIDTH;
        if x >= MAP_WIDTH || y >= MAP_HEIGHT {
            return None;
        }
        let i = y * MAP_WIDTH + x;
        if self.expected[i] == 0 {
            return None;
        }
        let dot = self.alternate[i];
        Some(((dot >> 24) as u8, dot | 0xff00_0000))
    }
}
