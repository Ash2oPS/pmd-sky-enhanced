//! NTR geometry command front end. All external coordinates are fixed-point.

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) struct Vertex {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub w: i32,
    pub s: i32,
    pub t: i32,
    pub color: u16,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) struct Polygon {
    pub vertices: [Vertex; 4],
    pub count: usize,
    pub attr: u32,
    pub tex: u32,
    pub palette: u32,
}

const POLYGON_LIMIT: usize = 2048;

#[path = "gx/clip.rs"]
mod clip;
#[path = "gx/decode.rs"]
mod decode;
#[path = "gx/matrix.rs"]
mod matrix;
#[cfg(test)]
#[path = "gx/tests.rs"]
mod tests;

use clip::{Corner, List};
use matrix::{Matrices, ONE};

#[derive(Default)]
pub(super) struct Gx {
    decoder: decode::Decoder,
    scene: Scene,
}

impl Gx {
    pub fn write(&mut self, offset: usize, value: u32) {
        if offset == 0x600 && value & 0x8000 != 0 {
            self.scene.matrices.acknowledge();
        } else {
            self.decoder.write(offset, value, |opcode, words| {
                self.scene.execute(opcode, words)
            });
        }
    }

    /// Take a completed list once at VBlank. An empty swap clears the last frame.
    pub fn swap(&mut self) -> Option<&[Polygon]> {
        std::mem::take(&mut self.scene.pending).then_some(&self.scene.ready)
    }

    /// Aligned MMIO reads. The bus owns IRQ selection and interrupt delivery.
    pub fn read(&self, offset: usize) -> u32 {
        if offset & 3 != 0 {
            return 0;
        }
        let s = &self.scene;
        match offset {
            0x600 => 0x0600_0000 | s.matrices.status() | (u32::from(s.box_result) << 1),
            0x604 => s.current.polys.len() as u32 | ((s.current.vertices as u32) << 16),
            0x620..=0x62c => s.position_result[(offset - 0x620) / 4] as u32,
            0x630 => u32::from(s.vector_result[0]) | (u32::from(s.vector_result[1]) << 16),
            0x634 => u32::from(s.vector_result[2]),
            0x640..=0x67c => s.matrices.clip.0[(offset - 0x640) / 4] as u32,
            0x680..=0x6a0 => {
                let i = (offset - 0x680) / 4;
                s.matrices.vector.0[i + i / 3] as u32
            }
            _ => 0,
        }
    }
}

struct Scene {
    matrices: Matrices,
    viewport: u32,
    color: u16,
    raw_uv: [i32; 2],
    uv: [i32; 2],
    xyz: [i32; 3],
    attr: u32,
    next_attr: u32,
    texture: u32,
    palette: u32,
    primitive: Option<u32>,
    points: [Corner; 4],
    used: usize,
    odd: bool,
    shared: bool,
    current: List,
    ready: Vec<Polygon>,
    pending: bool,
    position_result: [i32; 4],
    vector_result: [u16; 3],
    box_result: bool,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            matrices: Matrices::default(),
            viewport: 0xbfff_0000,
            color: 0x7fff,
            raw_uv: [0; 2],
            uv: [0; 2],
            xyz: [0; 3],
            attr: 0,
            next_attr: 0,
            texture: 0,
            palette: 0,
            primitive: None,
            points: [Corner::default(); 4],
            used: 0,
            odd: false,
            shared: false,
            current: List::default(),
            ready: Vec::with_capacity(POLYGON_LIMIT),
            pending: false,
            position_result: [0; 4],
            vector_result: [0; 3],
            box_result: false,
        }
    }
}

fn pair(data: u32) -> [i32; 2] {
    [i32::from(data as i16), i32::from((data >> 16) as i16)]
}

fn triple(data: u32) -> [i32; 3] {
    std::array::from_fn(|i| ((data >> (i * 10) << 22) as i32) >> 22)
}

impl Scene {
    fn execute(&mut self, op: u8, words: &[u32]) {
        let data = words.first().copied().unwrap_or(0);
        match op {
            0x10..=0x1c => self.matrices.command(op, words),
            0x20 => self.color = data as u16 & 0x7fff,
            0x21 => {
                if self.texture >> 30 == 2 {
                    self.texture_from(triple(data).map(|v| v * 8));
                }
            }
            0x22 => {
                self.raw_uv = pair(data);
                self.uv = self.raw_uv;
                if self.texture >> 30 == 1 {
                    let [s, t] = self.raw_uv;
                    // In 12.4 units the two constant terms are both 1/16.
                    let uv = self.matrices.texture.apply([s, t, 1, 1]);
                    self.uv = [i32::from(uv[0] as i16), i32::from(uv[1] as i16)];
                }
            }
            0x23..=0x28 => {
                self.coordinates(op, words);
                self.vertex();
            }
            0x29 => self.next_attr = data,
            0x2a => self.texture = data,
            0x2b => self.palette = data & 0x1fff,
            0x30 if data & 0x8000 != 0 => self.color = data as u16 & 0x7fff,
            0x40 => {
                self.attr = self.next_attr;
                self.primitive = Some(data & 3);
                self.odd = false;
                self.shared = false;
                self.used = 0;
            }
            // END is a compatibility marker. It does not erase the strip history.
            0x41 => {}
            0x50 => {
                std::mem::swap(&mut self.current.polys, &mut self.ready);
                self.current.polys.clear();
                self.current.vertices = 0;
                self.primitive = None;
                self.pending = true;
            }
            0x60 => self.viewport = data,
            0x70 => self.box_test(words),
            0x71 => {
                self.coordinates(0x23, words);
                self.position_result = self.position(self.xyz);
            }
            0x72 => {
                let [x, y, z] = triple(data);
                let vector = self.matrices.vector.apply([x * 8, y * 8, z * 8, 0]);
                self.vector_result = std::array::from_fn(|i| ((vector[i] << 19) >> 19) as u16);
            }
            _ => {}
        }
    }

    fn texture_from(&mut self, [x, y, z]: [i32; 3]) {
        let transformed = self.matrices.texture.apply([x, y, z, 0]);
        self.uv =
            std::array::from_fn(|i| i32::from(((transformed[i] >> 8) + self.raw_uv[i]) as i16));
    }

    fn coordinates(&mut self, op: u8, words: &[u32]) {
        let [a, b] = pair(words[0]);
        let [x, y, z] = self.xyz;
        self.xyz = match op {
            0x23 => [a, b, i32::from(words[1] as i16)],
            0x24 => triple(words[0]).map(|v| v * 64),
            0x25 => [a, b, z],
            0x26 => [a, y, b],
            0x27 => [x, a, b],
            _ => {
                let delta = triple(words[0]);
                std::array::from_fn(|i| i32::from((self.xyz[i] + delta[i]) as i16))
            }
        };
    }

    fn position(&self, [x, y, z]: [i32; 3]) -> [i32; 4] {
        self.matrices.clip.apply([x, y, z, ONE])
    }

    fn vertex(&mut self) {
        let Some(kind) = self.primitive else {
            return;
        };
        if self.texture >> 30 == 3 {
            self.texture_from(self.xyz);
        }
        self.points[self.used] = Corner {
            pos: self.position(self.xyz),
            uv: self.uv,
            color: self.color,
        };
        self.used += 1;
        if self.used != 3 + (kind & 1) as usize {
            return;
        }
        let mut points = self.points;
        match kind {
            2 if self.odd => points.swap(0, 1),
            3 => points.swap(2, 3),
            _ => {}
        }
        let polygon = Polygon {
            attr: self.attr,
            tex: self.texture,
            palette: self.palette,
            ..Default::default()
        };
        let reusable = self
            .current
            .add(&points[..self.used], self.shared, self.viewport, polygon);
        if kind >= 2 {
            self.points[0] = self.points[self.used - 2];
            self.points[1] = self.points[self.used - 1];
            self.used = 2;
            self.odd = !self.odd;
            self.shared = reusable;
        } else {
            self.used = 0;
        }
    }

    fn box_test(&mut self, words: &[u32]) {
        let [x, y] = pair(words[0]);
        let [z, width] = pair(words[1]);
        let [height, depth] = pair(words[2]);
        let mut common = 0x7f;
        for i in 0..8 {
            let at = [
                x + if i & 1 != 0 { width } else { 0 },
                y + if i & 2 != 0 { height } else { 0 },
                z + if i & 4 != 0 { depth } else { 0 },
            ];
            let point = Corner {
                pos: self.position(at),
                ..Default::default()
            };
            common &= point.outcode();
        }
        self.box_result = common == 0;
    }
}
