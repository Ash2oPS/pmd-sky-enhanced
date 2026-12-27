//! An old OAM entry can identify a graphic, never a current position.
//! A witness only applies while the same known item is still in place.
use super::super::{CELL_COUNT, WIDTH};
use super::{CAMERA, COUNT, Dungeon, ENTITIES, ENTITY_SIZE, Fragment, RECORDS, half, word};

impl Dungeon<'_> {
    /// Limit retention to the naturally lit, ordinary floor used in EXP-0072.
    /// The caller also checks the map identity and clears on discontinuities.
    pub(crate) fn item_source(&self) -> Option<(u32, bool)> {
        let d = self.scene.data;
        (self.linear_objects
            && self.terrain.is_some()
            && self.scene.lit
            && word(d, CAMERA + 0x14) == 0
            && word(d, CAMERA + 0x18) == 0
            && word(d, CAMERA + 0x1c) == 0
            && d[CAMERA + 0x2d] == 0
            && d[CAMERA + 0x21] == 0
            && d[CAMERA + 0x23] == 0
            && d[CAMERA + 0x24] == 1
            && d[CAMERA + 0x31] == 0
            && (d[CAMERA + 0x35] == 0 || self.scene.targeting()))
        .then_some((self.scene.address, self.scene.targeting()))
    }

    /// The inferred coordinates are signed and never unwrapped from a
    /// command. Returning a record is not by itself permission to draw.
    pub(crate) fn witnessed_item(&self, id: u64) -> Option<(Fragment, [u8; 6])> {
        let slot = (id >> 32) as usize & 0x3fff_ffff;
        let location = usize::from((id >> 16) as u16);
        let c = id as u16;
        if slot >= COUNT || location >= CELL_COUNT || !matches!(c, 0xbd12 | 0x1d28 | 0x3d1c) {
            return None;
        }
        let x = (location % WIDTH) as i32 * 24 + 4;
        let y = (location / WIDTH) as i32 * 24 + 4;
        let fragment = self.item_at(x - self.origin.0, y - self.origin.1, c)?;
        if fragment.identity != id {
            return None;
        }

        // An allocated monster sprite can extend past its first tile,
        // even when the actor itself was clipped by the native renderer.
        let tile = c & 1023;
        let d = self.scene.data;
        for i in 0..20 {
            let at = ENTITIES + i * ENTITY_SIZE;
            if word(d, at) != 1 {
                continue;
            }
            let ctrl = at + 0x2c;
            let base = half(d, ctrl + 0x32);
            let span = if d[ctrl + 0x41] & 16 == 0 { 4 } else { 8 };
            if base >= 1024 || (base < tile + 2 && tile < base + span) {
                return None;
            }
        }
        let record = RECORDS + 6 * slot;
        Some((fragment, d.get(record..record + 6)?.try_into().ok()?))
    }
}
