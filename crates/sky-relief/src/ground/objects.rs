//! Free-standing scenery. A room owns one flat receiver and independent
//! opaque or cut-out faces. Colours are slots in the active palette or
//! texels in the current painting. The original drawing stays available.
use super::{Error, HEIGHT, LEFT, TOP, WIDTH};
use crate::batch::{HUD, STRIDE};

mod bluff;
mod coast;
mod crossroads;
mod glade;
mod hall;
mod market;
mod market_floor;
mod market_green;
mod porch;
mod river;
mod shade;
#[cfg(test)]
mod tests;

type Point = [f32; 3];
type Uv = [f32; 2];
const PALETTE: usize = (HUD + 8) * STRIDE;
const KEEP: u32 = 256;
const CAPACITY: usize = 32768 - crate::batch::CARDS;
const SCALE: f32 = 32.;
const BIAS: f32 = 128.;

#[derive(Clone, Copy)]
enum Paint {
    Floor,
    Ink(u8),
    Detail(u8),
    Texture([Uv; 4]),
    Cutout([Uv; 4]),
    Stone(u8),
    Leaf(u8),
    Backing([Uv; 4]),
}

struct Map<'a> {
    id: u16,
    width: i32,
    height: i32,
    layers: &'a [[u8; 2]],
}

impl Map<'_> {
    fn at(&self, x: i32, y: i32) -> [u8; 2] {
        if (0..self.width).contains(&x) && (0..self.height).contains(&y) {
            self.layers[(x + y * self.width) as usize]
        } else {
            [0, 0]
        }
    }
    fn ink(&self, x: i32, y: i32) -> u8 {
        let [a, b] = self.at(x, y);
        if b == 0 { a } else { b }
    }
    fn front(&self, x: i32, y: i32) -> u8 {
        self.at(x, y)[1]
    }
    fn back(&self, x: i32, y: i32) -> u8 {
        self.at(x, y)[0]
    }
}

struct Face {
    words: [u32; 12],
    bounds: [i16; 4],
}

fn fixed(v: f32) -> u32 {
    ((v + BIAS) * SCALE).round().clamp(0., 65535.) as u32
}

fn pair([x, y]: Uv) -> u32 {
    fixed(x) | (fixed(y) << 16)
}
fn number(x: u32) -> f32 {
    (x & 65535) as f32 / SCALE - BIAS
}

impl Face {
    // Triangle strip B,C,A,D shares exactly the AC diagonal with the
    // shadow caster. The fourth vertex of a triangle simply repeats C.
    fn new(vertices: [Point; 4], paint: Paint) -> Self {
        let mut words = [0; 12];
        let (style, index) = match paint {
            Paint::Floor => (0u32, 0),
            Paint::Ink(k) => (1, k),
            Paint::Detail(k) => (2, k),
            Paint::Texture(_) => (3, 0),
            Paint::Cutout(_) => (4, 0),
            Paint::Stone(k) => (5, k),
            Paint::Leaf(k) => (6, k),
            Paint::Backing(_) => (7, 0),
        };
        let mut l = f32::MAX;
        let mut t = f32::MAX;
        let mut r = f32::MIN;
        let mut b = f32::MIN;
        for (i, [x, y, z]) in vertices.into_iter().enumerate() {
            let v = y - z * 0.729325;
            let u = x + z * 0.098;
            l = l.min(u);
            r = r.max(u);
            t = t.min(v);
            b = b.max(v);
            words[i] = pair([x, y]);
            words[4 + i] = fixed(z) | (u32::from(index) << 16) | (style << 24);
            if let Paint::Texture(points) | Paint::Cutout(points) | Paint::Backing(points) = paint {
                words[8 + i] = pair(points[i]);
            }
        }
        Self {
            words,
            bounds: [
                l.floor() as i16,
                t.floor() as i16,
                r.ceil() as i16,
                b.ceil() as i16,
            ],
        }
    }

    fn points(&self) -> [Point; 4] {
        core::array::from_fn(|i| {
            let p = self.words[i];
            [number(p), number(p >> 16), number(self.words[i + 4])]
        })
    }
}

/// All large buffers are retained and reused across room changes. Only the
/// prepared faces and cropped receiver are read between camera movements.
#[derive(Default)]
pub struct Model {
    faces: Vec<Face>,
    floor: Vec<u32>,
    repaint: Vec<[u16; 2]>,
    stone: Vec<u8>,
    shade: shade::Light,
    size: (u16, u16),
    background: u8,
    pub(crate) mode: u8,
}

impl Model {
    fn quad(&mut self, vertices: [Point; 4], paint: Paint) {
        self.faces.push(Face::new(vertices, paint));
    }

    fn tri(&mut self, [a, b, c]: [Point; 3], paint: Paint) {
        self.quad([a, b, c, c], paint);
    }

    fn crag(&mut self, vertices: [Point; 4], base: f32, height: f32, key: u8) {
        let mut face = Face::new(vertices, Paint::Stone(key));
        for (i, p) in vertices.iter().enumerate() {
            face.words[8 + i] = pair([(p[2] - base) / height * 64., base]);
        }
        self.faces.push(face);
    }

    pub fn supports(id: u16, size: (u16, u16)) -> bool {
        matches!(
            (id, size),
            (11 | 12, (792, 384))
                | (3 | 325, (552, 504))
                | (2 | 324, (672, 504))
                | (4 | 5 | 195..=200, (480, 408))
        ) || hall::supports(id, size)
            || bluff::supports(id, size)
            || crossroads::supports(id, size)
            || glade::supports(id, size)
    }

    pub fn clear(&mut self) {
        self.size = (0, 0);
        self.mode = 0;
        self.background = 0;
        self.faces.clear();
        self.floor.clear();
        self.repaint.clear();
        self.stone.clear();
    }

    pub fn build(&mut self, id: u16, size: (u16, u16), layers: &[[u8; 2]]) -> Result<(), Error> {
        self.clear();
        let width = i32::from(size.0);
        let height = i32::from(size.1);
        if !Self::supports(id, size) || layers.len() != (width * height) as usize {
            return Err(Error::Dimensions);
        }
        let map = Map {
            id,
            width,
            height,
            layers,
        };
        let paint: fn(&Map<'_>, i32, i32) -> Option<u8> = match id {
            11 | 12 => {
                self.mode = if id == 11 { 1 } else { 2 };
                coast::build(self, &map);
                coast::floor
            }
            2 | 3 | 324 | 325 => {
                self.mode = 3;
                market::build(self, &map);
                river::build(self, &map);
                market_green::build(self, &map);
                |m, x, y| {
                    river::floor(m, x, y)
                        .or_else(|| market_green::floor(m, x, y))
                        .or_else(|| market_floor::floor(m, x, y))
                }
            }
            4 | 5 | 195..=200 => {
                self.mode = 4;
                porch::build(self, &map);
                porch::floor
            }
            _ if hall::supports(id, size) => {
                self.mode = 5;
                self.background = map.back(0, 0);
                hall::build(self, &map);
                hall::floor
            }
            _ if bluff::supports(id, size) => {
                self.mode = 6;
                bluff::build(self, &map);
                bluff::floor
            }
            _ if crossroads::supports(id, size) => {
                self.mode = if id == 225 { 9 } else { 7 };
                crossroads::build(self, &map);
                crossroads::floor
            }
            _ if glade::supports(id, size) => {
                self.mode = 8;
                glade::build(self, &map);
                glade::floor
            }
            _ => return Err(Error::Dimensions),
        };
        let moving = match self.mode {
            3 => market::ROTOR_FACES,
            7 => crossroads::ROTOR_FACES,
            _ => 0,
        };
        if self.faces.is_empty() || self.faces.len() + moving >= CAPACITY {
            self.clear();
            return Err(Error::GeometryLimit);
        }
        self.size = size;
        self.shade.bake(&map, &mut self.faces);
        // Most of a row needs only live colour and the baked shadow. Bound
        // the palette lookups by the first and last repaired texel.
        self.floor.reserve(layers.len());
        self.repaint.reserve(height as usize);
        let interior = self.mode == 5;
        let mut visible = [u32::MAX; 256];
        if interior {
            for (k, mask) in visible.iter_mut().enumerate() {
                if hall::outside(id, self.background, k as u8) {
                    *mask = 0;
                }
            }
        }
        for (y, row) in layers.chunks_exact(width as usize).enumerate() {
            let shades = self.shade.row(y);
            let mut range = [size.0, 0];
            // The unbroken parts of a hall keep the live backing. A zero
            // alpha marks the void, including alternate empty palette banks.
            if interior && !hall::repairs(id, y) {
                self.floor
                    .extend(row.iter().enumerate().map(|(x, &[k, _])| {
                        let alpha = u32::from(shades[x / 2].saturating_add(1));
                        KEEP | ((alpha & visible[usize::from(k)]) << 24)
                    }));
                self.repaint.push(range);
                continue;
            }
            for (x, &[k, _]) in row.iter().enumerate() {
                let slot = paint(&map, x as i32, y as i32).map_or(KEEP, u32::from);
                if slot != KEEP {
                    range[0] = range[0].min(x as u16);
                    range[1] = x as u16 + 1;
                }
                let mut dim = u32::from(shades[x / 2]);
                if interior {
                    dim = (dim + 1).min(255);
                    if slot == KEEP {
                        dim &= visible[usize::from(k)];
                    }
                }
                self.floor.push(slot | (dim << 24));
            }
            self.repaint.push(range);
        }
        Ok(())
    }

    pub fn size(&self) -> (u16, u16) {
        self.size
    }

    /// Store the exact composite in the upper plane for live UVs. Its
    /// alpha now records the original foreground coverage. Repaint only
    /// the footprints removed from the lower plane. Alpha there is shade.
    pub fn project(
        &self,
        atlas: &mut [u32],
        origin: (i32, i32),
        colors: &[u32; 256],
    ) -> Result<(), Error> {
        let (w, h) = (self.size.0 as i32, self.size.1 as i32);
        if atlas.len() < (HUD + 26) * STRIDE
            || !(0..=w - 256).contains(&origin.0)
            || !(0..=h - 192).contains(&origin.1)
        {
            return Err(Error::Incomplete);
        }
        atlas[PALETTE..PALETTE + 256].copy_from_slice(colors);
        atlas[PALETTE + 256] = colors[self.background as usize];
        // The two maps overlap at the same bridge. The regular actor
        // shader samples this support at interpolated foot coordinates.
        if self.mode == 3 {
            let center = if w == 552 { 512 } else { 32 };
            atlas[crate::batch::TINT * STRIDE + 445] = center | (3 << 24);
        } else if self.mode == 7 {
            atlas[crate::batch::TINT * STRIDE + 445] = 4 << 24;
        } else if self.mode == 8 && h == 456 {
            atlas[crate::batch::TINT * STRIDE + 445] = 5 << 24;
        }
        for (j, swatch) in self.stone.as_chunks::<64>().0.iter().enumerate() {
            let at = (HUD + 10 + j) * STRIDE;
            atlas[at..at + 64].copy_from_slice(&swatch.map(|k| colors[usize::from(k)]));
        }
        let (base, front) = atlas.split_at_mut(HEIGHT * STRIDE);
        let (x0, y0) = (origin.0 - LEFT as i32, origin.1 - TOP as i32);
        let left = (-x0).max(0) as usize;
        let right = WIDTH.min((w - x0) as usize);
        for y in (-y0).max(0) as usize..HEIGHT.min((h - y0) as usize) {
            let at = y * STRIDE + left;
            let len = right - left;
            let x = (x0 + left as i32) as usize;
            let v = (y0 + y as i32) as usize;
            let i = v * w as usize + x;
            let src = &self.floor[i..i + len];
            let dst = &mut base[at..at + len];
            let source = &mut front[at..at + len];
            // Separate the sequential pass from the sparse, indexed reads.
            // Indoors the floor is BG3, including animated tiles behind BG2.
            for j in 0..len {
                let back = dst[j] & 0xffffff;
                let f = source[j];
                let composite = if f == 0 { back } else { f };
                source[j] = composite;
                let paint = if self.mode == 5 {
                    back
                } else {
                    composite & 0xffffff
                };
                dst[j] = paint | (src[j] & 0xff000000);
            }
            let [l, r] = self.repaint[v].map(usize::from);
            for j in l.saturating_sub(x)..r.saturating_sub(x).min(len) {
                let slot = src[j] & 0x1ff;
                if slot != KEEP {
                    dst[j] = (colors[(slot & 255) as usize] & 0xffffff) | (src[j] & 0xff000000);
                }
            }
        }
        Ok(())
    }

    pub(crate) fn emit(&self, output: &mut Vec<u32>, origin: (i32, i32)) -> Result<usize, Error> {
        let (w, h) = (self.size.0 as i32, self.size.1 as i32);
        if !(0..=w - 256).contains(&origin.0) || !(0..=h - 192).contains(&origin.1) {
            return Err(Error::Incomplete);
        }
        let x = origin.0 as i16 - LEFT as i16;
        let y = origin.1 as i16 - TOP as i16;
        let r = x + WIDTH as i16;
        let b = y + HEIGHT as i16;
        let z = match self.mode {
            5 => -14.,
            6 => -82.,
            _ => 0.,
        };
        let pad = if z < 0. { 32. } else { 0. };
        let (u, v, s, t) = (
            x as f32 - pad,
            y as f32 - pad,
            r as f32 + pad,
            b as f32 + pad,
        );
        let base = Face::new([[u, v, z], [s, v, z], [s, t, z], [u, t, z]], Paint::Floor);
        let start = output.len();
        output.extend_from_slice(&base.words);
        match self.mode {
            3 => market::rotors(output, origin, start, self.size),
            7 => crossroads::rotor(output, origin, start),
            _ => {}
        }
        for face in &self.faces {
            let [l, t, right, bottom] = face.bounds;
            if l < r + 6 && t < b + 6 && right > x - 6 && bottom > y - 6 {
                output.extend_from_slice(&face.words);
            }
        }
        Ok((output.len() - start) / 12)
    }
}
