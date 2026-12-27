//! A pair of independently sculpted surfaces for painted maps. Vertices
//! stay pinned to the map, never to the crop or an animated palette phase.
//! The front mask is still sampled at native resolution in the fragment pass.

use crate::{
    Error,
    batch::{HEIGHT, LEFT, TOP, WIDTH},
};

pub(crate) mod landmarks;
mod objects;
pub use objects::Model;
/// Palette roles of the five summit paintings and their two arena versions.
pub fn summit_sky(id: u16, k: usize) -> bool {
    landmarks::masks::sky(id, k)
}
mod surface;
#[cfg(test)]
mod tests;

const STEP: usize = 4;
const MAX_SIDE: u16 = 62 * 24;
// A partial cell on either edge. The two layers fit even with a full front.
const _: () = assert!((WIDTH / STEP + 1) * (HEIGHT / STEP + 1) * 2 <= 32768 - 42);

/// One 4x4 patch of an active map. Terrain hints never determine whether
/// a character may move. Unknown collision is distinct from an open tile.
#[derive(Clone, Copy, Default)]
pub struct Patch {
    pub blocked: Option<bool>,
    pub coverage: u8,
    /// Opaque foreground above an empty background tile.
    pub reserved: bool,
}

#[derive(Clone, Copy, Default, Debug)]
struct Shape {
    // The true elevation and the upward shift of a painted texel as seen
    // on axis. Separate quantities preserve a facade's original proportions.
    height: f32,
    offset: f32,
}

#[derive(Clone, Copy, Default)]
struct Point {
    shape: [Shape; 2],
    packed: [u32; 2],
    front: bool,
}

/// Reused until a change of map or layout. No cartridge data, host handles,
/// guest addresses or textures are retained after reconstruction.
#[derive(Default)]
pub struct Landscape {
    size: (u16, u16),
    pub(crate) summit: Option<u16>,
    pub(crate) water: u8,
    has_front: bool,
    pitch: usize,
    points: Vec<Point>,
    hints: Vec<surface::Hint>,
    cluster: Vec<usize>,
}

impl Landscape {
    pub fn size(&self) -> (u16, u16) {
        self.size
    }

    // The battle and the cutscene sample the same map-space control
    // points. Only the battle has a single painting and material tags.
    pub(crate) fn arena(&mut self, theme: u16, size: (u16, u16)) {
        self.size = size;
        self.summit = None;
        self.water = 0;
        self.has_front = false;
        let pitch = usize::from(size.0) / STEP + 1;
        self.pitch = pitch;
        let n = pitch * (usize::from(size.1) / STEP + 1);
        self.points.clear();
        self.points.resize(n, Point::default());
        self.hints.clear();
        self.hints.resize(n, surface::Hint::default());
        self.sculpt_arena(theme);
        self.shadows();
    }

    fn sculpt_arena(&mut self, theme: u16) {
        for (i, p) in self.points.iter_mut().enumerate() {
            let x = (i % self.pitch * STEP) as f32;
            let y = (i / self.pitch * STEP) as f32;
            let height = landmarks::arenas::height(theme, x, y);
            p.shape = [Shape {
                height,
                offset: height * 0.06,
            }; 2];
        }
    }

    /// The callback supplies the four quadrants of each eight-pixel tile,
    /// left to right, then top to bottom. A failed read drops the whole key.
    pub fn rebuild(
        &mut self,
        id: u16,
        size: (u16, u16),
        mut tile: impl FnMut(usize, usize) -> Option<[Patch; 4]>,
    ) -> Result<(), Error> {
        self.size = (0, 0);
        self.summit = None;
        self.has_front = false;
        self.water = 0;
        let (w, h) = size;
        if !(256..=MAX_SIDE).contains(&w)
            || !(192..=MAX_SIDE).contains(&h)
            || w % 8 != 0
            || h % 8 != 0
        {
            return Err(Error::Dimensions);
        }
        let pitch = usize::from(w) / STEP + 1;
        let rows = usize::from(h) / STEP + 1;
        self.pitch = pitch;
        self.points.clear();
        self.points.resize(pitch * rows, Point::default());
        self.hints.clear();
        self.hints.resize(pitch * rows, surface::Hint::default());
        for ty in 0..usize::from(h / 8) {
            for tx in 0..usize::from(w / 8) {
                let samples = tile(tx, ty).ok_or(Error::Incomplete)?;
                let first = 2 * (tx + ty * pitch);
                for (i, sample) in samples.into_iter().enumerate() {
                    let k = first + i % 2 + i / 2 * pitch;
                    self.hints[k].patch = sample;
                    self.points[k].front = sample.coverage != 0;
                    self.has_front |= self.points[k].front;
                }
            }
        }
        self.size = size;
        self.summit = ((69..=73).contains(&id) && size == (552, 576)).then_some(id);
        if self.summit.is_some() {
            return Ok(());
        }
        // Only these verified surfaces have sky reflections. Blue fabric,
        // caves and painted sky must not be interpreted as water.
        self.water = match (id, size) {
            (11, (792, 384)) => 1,
            (12, (792, 384)) => 2,
            (2 | 324, (672, 504)) | (3 | 325, (552, 504)) => 3,
            _ => 0,
        };
        self.sculpt(id);
        self.shadows();
        Ok(())
    }

    // A strip spans one to four adjacent cells. Every pair of vertices is
    // stored bottom first, preserving the top-left to bottom-right diagonal.
    // The last pair repeats to fill unused vertices. No extra faces appear.
    pub(crate) fn emit(&self, output: &mut Vec<u32>, origin: (i32, i32)) -> Result<usize, Error> {
        let (x, y) = origin;
        let (w, h) = self.size;
        if !(0..=i32::from(w) - 256).contains(&x) || !(0..=i32::from(h) - 192).contains(&y) {
            return Err(Error::Incomplete);
        }
        let stride = self.pitch;
        let max_x = stride as i32 - 1;
        let max_y = i32::from(h) / STEP as i32;
        let x0 = x - LEFT as i32;
        let y0 = y - TOP as i32;
        let dx = x0.rem_euclid(STEP as i32);
        let dy = y0.rem_euclid(STEP as i32);
        let mut back = 0;
        for layer in 0..=usize::from(self.has_front) {
            let mut j = -dy;
            while j < HEIGHT as i32 {
                let row = (y0 + j) / STEP as i32;
                let top = row.clamp(0, max_y) as usize * stride;
                let bottom = (row + 1).clamp(0, max_y) as usize * stride;
                let mut i = -dx;
                while i < WIDTH as i32 {
                    let col = (x0 + i) / STEP as i32;
                    let a = col.clamp(0, max_x) as usize;
                    let b = (col + 1).clamp(0, max_x) as usize;
                    if layer == 1 && (!self.points[top + a].front || a == b || top == bottom) {
                        i += STEP as i32;
                        continue;
                    }
                    let mut strip = [0u32; 12];
                    strip[0] = (i + STEP as i32) as u32;
                    strip[2] = self.points[bottom + a].packed[layer];
                    strip[3] = self.points[top + a].packed[layer];
                    let mut end = 0;
                    for k in 1..=4 {
                        let c = (col + k as i32).clamp(0, max_x) as usize;
                        strip[2 + 2 * k] = self.points[bottom + c].packed[layer];
                        strip[3 + 2 * k] = self.points[top + c].packed[layer];
                        end = k;
                        i += STEP as i32;
                        if i >= WIDTH as i32
                            || (layer == 1 && (c == max_x as usize || !self.points[top + c].front))
                        {
                            break;
                        }
                    }
                    strip[1] = (j + STEP as i32) as u32 | ((end as u32) << 16);
                    output.extend_from_slice(&strip);
                    back += usize::from(layer == 0);
                }
                j += STEP as i32;
            }
        }
        Ok(back)
    }
}
