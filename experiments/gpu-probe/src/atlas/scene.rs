//! Arithmetic fixtures and a software reference. No guest data or graphics API.
use std::ops::Range;

pub const WIDTHS: [u32; 2] = [1920, 1240];
pub const HEIGHT: u32 = 1080;
pub const TILE: u32 = 40;
pub const ROWS: u32 = HEIGHT / TILE;
pub const STRIDE: u32 = 16;
pub const TEX_WIDTH: u32 = 128;
pub const TEX_HEIGHT: u32 = 64;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Case {
    Packed,
    Rows,
    Switch,
    Single,
    Replace,
    Patch,
    Fresh,
}

impl Case {
    pub fn same_image(self) -> bool {
        !matches!(self, Self::Single | Self::Replace)
    }

    pub fn split(self) -> bool {
        matches!(self, Self::Rows | Self::Switch)
    }

    pub fn bytes(self, width: u32) -> Range<usize> {
        let row = (width / TILE * STRIDE) as usize;
        let plane = row * ROWS as usize;
        if self == Self::Patch {
            plane..plane + row
        } else {
            0..2 * plane
        }
    }
}

// One atlas, 32 distinct 16x16 entries. Page changes on every instance row.
fn texel(tile: u32, x: u32, y: u32) -> [u8; 4] {
    [
        (47 * tile + 5 * x + 13 * y) as u8,
        (23 * tile + 19 * x + 7 * y + 31) as u8,
        (11 * tile + 3 * x + 29 * y + 67) as u8,
        [0, 64, 128, 192, 255, 170, 85, 127][((tile + x + 3 * y) % 8) as usize],
    ]
}

pub fn atlas(page: Option<u32>) -> Vec<u8> {
    let mut bytes = Vec::with_capacity((TEX_WIDTH * TEX_HEIGHT * 4) as usize);
    for y in 0..TEX_HEIGHT {
        for x in 0..TEX_WIDTH {
            let tile = x / 16 + (y / 16) * 8;
            let rgba = if page.is_some_and(|p| p != tile / 16) {
                [255, 0, 255, 255] // Force wrong-page reads to be observable.
            } else {
                texel(tile, x % 16, y % 16)
            };
            bytes.extend_from_slice(&rgba);
        }
    }
    bytes
}

pub fn instances(width: u32, phase: u32) -> Vec<u8> {
    let cols = width / TILE;
    let mut bytes = Vec::with_capacity(Case::Packed.bytes(width).len());
    for line in 0..2 * ROWS {
        let y = line % ROWS;
        let delta = if line == ROWS { phase * 7 } else { 0 };
        for x in 0..cols {
            let slot = (5 * x + 3 * y + cols + 11 * (line / ROWS) + delta) % 16;
            let tile = slot + 16 * (line % 2);
            for word in [x, y, tile, cols] {
                bytes.extend_from_slice(&word.to_le_bytes());
            }
        }
    }
    bytes
}

#[derive(Copy, Clone, Debug)]
pub struct Pixel {
    pub rgba: [u8; 4],
    pub tolerance: u8,
}

impl Pixel {
    pub fn difference(self, actual: &[u8; 4]) -> Option<u8> {
        let error = (0..3)
            .map(|i| self.rgba[i].abs_diff(actual[i]))
            .max()
            .unwrap();
        (error <= self.tolerance && actual[3] == self.rgba[3]).then_some(error)
    }

    // Straight alpha over an opaque target. Round once per output component.
    fn over(&mut self, src: [u8; 4]) {
        let a = u32::from(src[3]);
        if a == 0 {
            return;
        }
        for (dst, input) in self.rgba[..3].iter_mut().zip(src) {
            *dst = ((u32::from(input) * a + u32::from(*dst) * (255 - a) + 127) / 255) as u8;
        }
        self.tolerance = if a == 255 { 0 } else { self.tolerance + 1 };
    }
}

// Derive tile, samples and order from pixel coordinates, without reading the
// uploaded instance or texture bytes. Only the arithmetic color fixture is shared.
pub fn reference(case: Case, width: u32, x: u32, y: u32, phase: u32) -> Pixel {
    let sample = |p| ((p % TILE) * 2 + 1) * 8 / TILE;
    let base = (5 * (x / TILE) + 3 * (y / TILE) + width / TILE) % 16;
    let page = (y / TILE) % 2;
    let first = base + 16 * page;
    let change = if y < TILE { 7 * phase } else { 0 };
    let last = (base + 11 + change) % 16 + 16 * (1 - page);
    let front = texel(last, sample(x), sample(y));
    if case == Case::Replace {
        return Pixel {
            rgba: front,
            tolerance: 0,
        };
    }
    let mut pixel = Pixel {
        rgba: [0, 0, 0, 255],
        tolerance: 0,
    };
    if case != Case::Single {
        pixel.over(texel(first, sample(x), sample(y)));
    }
    pixel.over(front);
    pixel
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_patch_rebuilds_every_changed_instance_for_each_surface() {
        for width in WIDTHS {
            let mut first = instances(width, 0);
            let second = instances(width, 1);
            let patch = Case::Patch.bytes(width);
            assert_eq!(first.len(), patch.len() * 54);
            assert_ne!(first, second);
            first[patch.clone()].copy_from_slice(&second[patch]);
            assert_eq!(first, second);
        }
    }

    #[test]
    fn alpha_order_rounding_and_reset_are_observable() {
        let mut pixel = Pixel {
            rgba: [0, 0, 0, 255],
            tolerance: 0,
        };
        pixel.over([255, 0, 0, 128]);
        pixel.over([0, 0, 255, 128]);
        assert_eq!(pixel.rgba, [64, 0, 128, 255]);
        assert_eq!(pixel.difference(&[66, 0, 128, 255]), Some(2));
        for wrong in [[128, 0, 64, 255], [67, 0, 128, 255], [64, 0, 128, 254]] {
            assert_eq!(pixel.difference(&wrong), None);
        }
        pixel.over([9, 8, 7, 0]);
        assert_eq!(pixel.rgba, [64, 0, 128, 255]);
        pixel.over([8, 7, 6, 255]);
        assert_eq!(pixel.tolerance, 0);
        assert_eq!(pixel.rgba, [8, 7, 6, 255]);
    }

    #[test]
    fn each_sampled_row_can_detect_a_stale_upload() {
        for width in WIDTHS {
            for y in 0..TILE {
                assert!((0..width).any(|x| {
                    let before = reference(Case::Packed, width, x, y, 0);
                    let after = reference(Case::Packed, width, x, y, 1);
                    (0..3).any(|i| before.rgba[i].abs_diff(after.rgba[i]) > 4)
                }));
            }
        }
    }
}
