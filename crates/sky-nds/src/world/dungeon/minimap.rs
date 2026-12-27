//! Verify the live BG1 minimap. No inference from actors, floor geometry or other screens.
use super::{Dungeon, RAM_BASE, half, word};

const OFFSET: usize = 0x1a264;
const COLUMNS: usize = 28;
const ROWS: usize = 16;
const BYTES: usize = COLUMNS * ROWS * 64;

pub(crate) struct Minimap<'a> {
    tiles: &'a [u8],
    focus: (usize, usize),
    objects_enabled: bool,
}

impl Minimap<'_> {
    /// Local 224 by 128 pixels. Use engine A extended BG palette slot 1, bank 1.
    /// An absent result includes transparent pixels and out-of-bounds requests.
    #[inline]
    pub(crate) fn index(&self, x: usize, y: usize) -> Option<u8> {
        if x >= 8 * COLUMNS || y >= 8 * ROWS {
            return None;
        }
        let tile = y / 8 * COLUMNS + x / 8;
        let color = self.tiles[64 * tile + 8 * (y & 7) + (x & 7)];
        (color != 0).then_some(color)
    }

    /// Local pixel center of the native blinking marker. Pass engine A OAM.
    /// Anchor to the actual OBJ at slot zero. Never fill a missing blink phase.
    pub(crate) fn leader(&self, oam: &[u8]) -> Option<(usize, usize)> {
        if !self.objects_enabled {
            return None;
        }
        let objects = oam.get(..1024)?;
        let (x, y) = self.focus;
        let a = half(objects, 0);
        let b = half(objects, 2);
        let c = half(objects, 4);
        if a != (0x2000 | (y as u16 + 6)) || b != x as u16 + 6 || c & 0xfc00 != 0 {
            return None;
        }
        if objects[8..]
            .as_chunks::<8>()
            .0
            .iter()
            .any(|obj| obj[..6] == objects[..6])
        {
            return None;
        }
        Some(self.focus)
    }
}

impl Dungeon<'_> {
    /// Cross-check all 448 map characters, including transparent cells. The BG
    /// callback reads little-endian halfwords at byte offsets in engine A.
    pub(crate) fn minimap(
        &self,
        io: &[u8],
        mut bg: impl FnMut(usize) -> u16,
    ) -> Option<Minimap<'_>> {
        let start = (self.scene.address - RAM_BASE) as usize + OFFSET;
        let map = self.ram.get(..0x2d_cb80)?.get(start..start + 0xe44c)?;
        let io = io.get(..0x18)?;
        let display = word(io, 0) as usize;
        let control = usize::from(half(io, 0xa));
        if map[0xe444..0xe449] != [1, 0, 0, 1, 0]
            || display & 0x4003_e287 != 0x4001_0200
            || control & 0xe0c3 != 0x0080
            || half(io, 0x14) & 255 != 0
            || half(io, 0x16) & 255 != 0
        {
            return None;
        }
        let screen = ((display >> 27) & 7) * 65536 + ((control >> 8) & 31) * 2048;
        let tiles = ((display >> 24) & 7) * 65536 + ((control >> 2) & 15) * 16384;
        let mut visible = false;
        for (n, tile) in map[..BYTES].as_chunks::<64>().0.iter().enumerate() {
            let tx = n % COLUMNS;
            let ty = n / COLUMNS;
            let attr = bg(screen + 64 * (ty + 1) + 2 * (tx + 1));
            if attr & 0xfc00 != 0x1000 {
                return None;
            }
            let source = tiles + 64 * usize::from(attr & 1023);
            if source + 64 > 0x80000 {
                return None;
            }
            for i in (0..64).step_by(2) {
                let v = half(tile, i);
                if v != bg(source + i) {
                    return None;
                }
                if v != 0 {
                    // A pair never straddles the native four-pixel cell grid.
                    let x = tx * 2 + i % 8 / 4;
                    let y = ty * 2 + i / 32 + 2;
                    if !self.known(x as i32 * 24, y as i32 * 24) {
                        return None;
                    }
                    visible = true;
                }
            }
        }
        let (cx, cy) = self.scene.focus;
        let x = usize::try_from(cx * 4 + 2).ok()?;
        let y = usize::try_from(cy * 4 - 6).ok()?;
        if !visible || x >= 8 * COLUMNS || y >= 8 * ROWS {
            return None;
        }
        Some(Minimap {
            tiles: &map[..BYTES],
            focus: (x, y),
            objects_enabled: self.linear_objects && display & 0x0030_1010 == 0x0020_1010,
        })
    }
}
