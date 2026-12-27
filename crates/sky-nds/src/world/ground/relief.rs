//! Optional C2SP scenery hints. Collision affects presentation only.
use super::{Ground, MAP_POINTER, SCENE_BYTES, half, heap, word};

const STRIDE: usize = 256;
const ROWS: usize = 186;
const LEFT: usize = 5;
const TOP: usize = 4;
const ORIGIN: usize = TOP * STRIDE + LEFT;
const OUTSIDE: u8 = 0xff;

/// Borrowed, single collision plane. Entries use world tiles of 8 by 8 pixels.
#[derive(Clone, Copy)]
pub(crate) struct Collision<'a> {
    cells: &'a [u8],
    width: usize,
    height: usize,
}

impl<'a> Ground<'a> {
    /// Index in MAP_BG/bg_list.dat, shared by scenes using the same artwork.
    pub(crate) fn relief_id(&self) -> u16 {
        (self.identity >> 48) as u16
    }

    /// Missing or unverified collision must not invalidate the graphics.
    pub(crate) fn relief_collision(&self) -> Option<Collision<'a>> {
        let scene = heap(self.ram, word(self.ram, MAP_POINTER), SCENE_BYTES)?;
        Collision::read(self.ram, scene)
    }
}

impl<'a> Collision<'a> {
    fn read(ram: &'a [u8], scene: &[u8]) -> Option<Self> {
        // Ground::probe already checked the scene header and the active BG3
        // layout. In both observed allocations, the collision buffer ends
        // exactly where the BG3 layout starts. Double planes are unverified.
        let slot = match half(scene, 0x1e4) {
            1 => 0,
            2 => 1,
            _ => return None,
        };
        let width = usize::from(scene[0x1e0]);
        let height = usize::from(scene[0x1e1]);
        let base = word(scene, 0x2d8);
        if half(scene, 0x1e8) != 1
            || usize::from(half(scene, 0x2ce)) != ROWS
            || width == 0
            || height == 0
            || LEFT + width >= STRIDE
            || TOP + height >= ROWS
            || base.checked_add((STRIDE * ROWS) as u32)? != word(scene, 0x2e4 + 4 * slot)
        {
            return None;
        }
        let cells = heap(ram, base, STRIDE * ROWS)?;
        // Sample all four borders, including the end of the last row. Reject
        // a cleared buffer and an allocation still filled with padding.
        let last = ORIGIN + (height - 1) * STRIDE + width - 1;
        if cells[ORIGIN - STRIDE] != OUTSIDE
            || cells[ORIGIN - 1] != OUTSIDE
            || cells[last + 1] != OUTSIDE
            || cells[last + STRIDE] != OUTSIDE
            || cells[ORIGIN] == OUTSIDE
            || cells[last] == OUTSIDE
        {
            return None;
        }
        Some(Self {
            cells,
            width,
            height,
        })
    }

    /// Low bits also carry scene-specific annotations. They do not determine
    /// traversability. No information is inferred outside the playable grid.
    #[inline]
    pub(crate) fn solid(&self, tx: usize, ty: usize) -> Option<bool> {
        if tx >= self.width || ty >= self.height {
            return None;
        }
        let value = self.cells[ORIGIN + ty * STRIDE + tx];
        (value != OUTSIDE).then_some(value & 0x80 != 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: usize = 0x10_0000;
    const BASE: u32 = 0x0200_0000 + START as u32;

    fn fixture(count: u16) -> (Vec<u8>, [u8; SCENE_BYTES]) {
        let mut ram = vec![0; 0x40_0000];
        let mut scene = [0; SCENE_BYTES];
        scene[0x1e0..0x1e4].copy_from_slice(&[33, 24, 11, 8]);
        scene[0x1e4..0x1e6].copy_from_slice(&count.to_le_bytes());
        scene[0x1e8] = 1;
        scene[0x2ce] = ROWS as u8;
        scene[0x2d8..0x2dc].copy_from_slice(&BASE.to_le_bytes());
        let layout = 0x2e4 + 4 * usize::from(count - 1);
        let end = BASE + (STRIDE * ROWS) as u32;
        scene[layout..layout + 4].copy_from_slice(&end.to_le_bytes());
        let cells = &mut ram[START..START + STRIDE * ROWS];
        cells.fill(OUTSIDE);
        for y in 0..24 {
            let at = ORIGIN + y * STRIDE;
            cells[at..at + 33].fill(0);
        }
        cells[ORIGIN] = 0x91;
        cells[ORIGIN + STRIDE + 32] = 0x80;
        cells[ORIGIN + 4 * STRIDE + 7] = OUTSIDE;
        (ram, scene)
    }

    #[test]
    fn tile_origin_stride_and_annotations_are_independent_of_layer_count() {
        for count in [1, 2] {
            let (ram, scene) = fixture(count);
            let grid = Collision::read(&ram, &scene).unwrap();
            assert_eq!(grid.solid(0, 0), Some(true));
            assert_eq!(grid.solid(0, 1), Some(false));
            assert_eq!(grid.solid(32, 1), Some(true));
            assert_eq!(grid.solid(32, 23), Some(false));
            assert_eq!(grid.solid(7, 4), None);
            assert_eq!(grid.solid(33, 0), None);
            assert_eq!(grid.solid(0, 24), None);
            assert_eq!(grid.solid(usize::MAX, usize::MAX), None);
        }
    }

    #[test]
    fn reject_unsupported_planes_stale_allocations_and_invalid_extents() {
        let (mut ram, scene) = fixture(2);
        for (at, byte) in [
            (0x1e8, 0),
            (0x1e8, 2),
            (0x1e4, 3),
            (0x1e0, 255),
            (0x1e1, 182),
            (0x2ce, 0),
            (0x2d8, 1),
            (0x2db, 255),
            (0x2e8, 4),
        ] {
            let mut damaged = scene;
            damaged[at] = byte;
            assert!(Collision::read(&ram, &damaged).is_none());
        }
        assert!(Collision::read(&ram[..START], &scene).is_none());
        ram[START + ORIGIN - 1] = 0;
        assert!(Collision::read(&ram, &scene).is_none());
        ram[START..START + STRIDE * ROWS].fill(OUTSIDE);
        assert!(Collision::read(&ram, &scene).is_none());
    }
}
