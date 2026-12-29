//! A room can scroll into view before the discovery flags catch up with BG3.
//! Nine matching descriptors are necessary but never authorize a draw alone.
use super::{Batch, Camera, LEFT, STRIDE, TOP, Video};
use crate::video::{background::Tiles, compositor};
use sky_relief::batch::Stairs;

pub(super) struct Candidate {
    pub stairs: Stairs,
    pub entries: [u16; 9],
    pub brightness: u16,
}

impl Candidate {
    pub fn submit(self, camera: Camera, video: &Video, batch: &mut Batch) {
        let Some(owners) = video.owners.as_deref() else {
            return;
        };
        let tiles = Tiles {
            memory: &video.memory,
            engine: 0,
            characters: 0x18000,
            palette_slot: None,
            wide: false,
        };
        let x = self.stairs.origin.0 - camera.origin.0;
        let y = self.stairs.origin.1 - camera.origin.1;
        let mut paint = [[0; 24]; 24];
        for (j, row) in paint.iter_mut().enumerate() {
            for (i, dst) in row.as_chunks_mut::<8>().0.iter_mut().enumerate() {
                let mut span = [0; 8];
                tiles.span(usize::from(self.entries[j / 8 * 3 + i]), 0, j, &mut span);
                if span.contains(&0) {
                    return;
                }
                *dst = span.map(|p| compositor::output(p, self.brightness));
            }
        }
        if !visible(&paint, x, y, owners, video.screens().1) || !batch.staircase(self.stairs) {
            return;
        }
        // Fill only the confirmed flight's texels. Keep its encoded height
        // and preserve the original visibility, map and targeting planes.
        let atlas = batch.atlas_mut();
        let u = (LEFT as i32 + x) as usize;
        let v = (TOP as i32 + y) as usize;
        for (j, row) in paint.iter().enumerate() {
            let at = (v + j) * STRIDE + u;
            for (dst, &ink) in atlas[at..at + 24].iter_mut().zip(row) {
                *dst = (*dst & 0xff00_0000) | (ink & 0xff_ffff);
            }
        }
    }
}

fn visible(paint: &[[u32; 24]; 24], x: i32, y: i32, owners: &[u8], native: &[u32]) -> bool {
    // At least one full character band across all five treads. A blank
    // frame, one masked column or any conflicting BG3 ink rejects the draw.
    let mut run = 0;
    let mut seen = false;
    let mut range = (u32::MAX, 0);
    if !(0..=256 - 24).contains(&x) {
        return false;
    }
    for (j, row) in paint.iter().enumerate() {
        let v = (y + j as i32) as usize;
        if v >= 192 {
            continue;
        }
        let at = v * 256 + x as usize;
        let mut complete = true;
        for (i, &color) in row.iter().enumerate() {
            if owners[at + i] != 8 {
                complete = false;
            } else if native[at + i] != color {
                return false;
            } else {
                range.0 = range.0.min(color);
                range.1 = range.1.max(color);
            }
        }
        run = if complete { run + 1 } else { 0 };
        seen |= run >= 8;
    }
    seen && range.0 < range.1
}

#[test]
fn a_matching_map_under_a_window_or_a_veil_is_not_enough() {
    let paint = [std::array::from_fn(|i| 0xff00_0000 | i as u32); 24];
    let mut native = vec![0; 256 * 192];
    let mut owners = vec![1; native.len()];
    for row in 8..20 {
        let at = 256 * row + 68;
        native[at..at + 24].copy_from_slice(&paint[row + 4]);
    }
    assert!(!visible(&paint, 68, -4, &owners, &native));
    owners[8 * 256..].fill(8);
    assert!(visible(&paint, 68, -4, &owners, &native));
    native[19 * 256 + 76] ^= 1;
    assert!(!visible(&paint, 68, -4, &owners, &native));
    owners[15 * 256..].fill(1);
    assert!(!visible(&paint, 68, -4, &owners, &native));
}
