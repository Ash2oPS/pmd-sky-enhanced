//! Short-lived identity of regular ground actors. No sprite bytes are decoded.
use super::{ACTOR_BYTES, Actor, Fragment, Ground, half, heap, heap_halfwords, word};

const CONTROL: usize = 0x198;
const SIZE: usize = 10;

fn signed(bytes: &[u8], at: usize) -> i32 {
    i32::from(half(bytes, at) as i16)
}

impl Ground<'_> {
    /// Match candidates to actual entries before use. A matching OAM index is
    /// not persistent, nor does an actor own a palette or a tile slot forever.
    pub(crate) fn fragments(&self) -> impl Iterator<Item = Fragment> + '_ {
        self.actors()
            .flat_map(|actor| self.candidates(actor, true).unwrap_or_default())
            .flatten()
    }

    pub(super) fn candidates(&self, actor: Actor, clip: bool) -> Option<[Option<Fragment>; 2]> {
        let start = usize::from(actor.id) * ACTOR_BYTES;
        let record = &self.actors[start..start + ACTOR_BYTES];
        let output = half(record, 0x12a);
        let ctrl = &record[CONTROL..];
        let priority = half(ctrl, 0x1a);
        // Restrict output modes, palette handling and all six OAM adjustments
        // to the observed world-space, opaque 4-bit actors.
        if !self.linear_objects
            || !matches!(output, 0x0300 | 0x0302)
            || half(ctrl, 2) != 0x0231
            || half(ctrl, 0x60) != 0
            || half(ctrl, 0x10) != 0xf3ff
            || half(ctrl, 0x12) != 0xffff
            || half(ctrl, 0x14) != 0xf3ff
            || word(ctrl, 0x16) != 0
            || !matches!(priority, 0x0800 | 0x0c00)
        {
            return None;
        }
        let screen = |camera: (i32, i32)| (actor.x - camera.0, actor.y - actor.height - camera.1);
        let controller = (signed(ctrl, 0x1c), signed(ctrl, 0x1e));
        let (x, y) = screen(self.camera);
        // A controller may already use next tick's scroll. Produce only
        // the position that still has to match this frame's hardware OAM.
        if controller != (x, y) && controller != screen(self.queued_camera) {
            return None;
        }
        let tile = half(ctrl, 0x32);
        let palette = ctrl[0x41];
        let sprite = half(ctrl, 0x70);
        let frame = usize::from(half(ctrl, 0x3a));
        if tile >= 1024 || palette >= 16 || sprite >= 96 || frame >= 1024 {
            return None;
        }
        let table = word(ctrl, 0x54);
        let frames = heap(self.ram, table, (frame + 1) * 4)?;
        let address = word(frames, frame * 4);
        let front = heap_halfwords(self.ram, address, SIZE)?;
        let second = half(front, 6) & 0x0800 == 0;
        let count = if second { 2 } else { 1 };
        let list = heap_halfwords(self.ram, address, SIZE * count)?;

        // Pack disjoint fields. A different actor, loaded sprite, table,
        // allocation, palette, or list length breaks continuity. Neither
        // animation frame nor position nor OAM ordering defines identity.
        let key = (u64::from(actor.kind) << 48)
            | (u64::from(actor.id) << 43)
            | (u64::from(sprite) << 36)
            | (u64::from((table - 0x0200_0000) / 4) << 16)
            | (u64::from(tile) << 6)
            | (u64::from(palette) << 2)
            | (u64::from(second) << 1);
        let mut result = [None; 2];
        for (index, part) in list.as_chunks::<SIZE>().0.iter().enumerate() {
            let fy = half(part, 4);
            let fx = half(part, 6);
            let attr = half(part, 8);
            let local_tile = attr & 1023;
            if (half(part, 0) as i16) < 0
                || fy & 0x3c00 != 0
                || fy >> 14 == 3
                || attr >> 12 != 0
                || (fx & 0x0800 != 0) != (index + 1 == count)
                || tile + local_tile >= 1024
            {
                return None;
            }
            let left = x + signed(ctrl, 0x20) + i32::from(fx & 511) - 256;
            let top = y + signed(ctrl, 0x22) + i32::from(part[4] as i8);
            // Do not mistake a distant actor for an object at wrapped OAM
            // coordinates. The actual list may cull additional fragments.
            if !clip || ((-64..256).contains(&left) && (-64..192).contains(&top)) {
                result[index] = Some(Fragment {
                    identity: key | index as u64,
                    attributes: [
                        (fy & 0xc000) | (top as u16 & 255),
                        (fx & 0xf000) | (left as u16 & 511),
                        (u16::from(palette) << 12) | priority | (tile + local_tile),
                    ],
                    x: left,
                    y: top,
                });
            }
        }
        Some(result)
    }
}
