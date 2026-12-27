//! Stationary ground actor at the observed right-hand cutoff. The witness
//! is used only for equality. Rendering always samples this frame's VRAM.
use super::{
    Boundary, DisplayList, MAX_PIECES, Memory, OBJ, Part, Piece, Scene, complete, disjoint, pose,
    shifted, slots,
};
use crate::video::memory::OBJ_EXT;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Ink {
    body: [u8; 256],
    colors: [u16; 15],
    footprint: u64,
    index: u8,
    shade: u16,
}

#[derive(Clone, Copy)]
pub(super) struct Still {
    event: Boundary,
    ink: Ink,
}

impl Ink {
    fn read(b: Boundary, memory: &Memory, display: u32) -> Option<Self> {
        let shadow = b.shadow?;
        if shadow.attrs[2] != 0x0bc0 || shadow.attrs[0] & !255 != 0x2000 {
            return None;
        }
        let base = usize::from(b.body.attrs[2] & 1023) * 128;
        let palette = usize::from(b.body.attrs[2] >> 12) * 16;
        // A nonempty monochrome tile can be compared exactly with a single
        // bit per pixel plus its index. Reject every other representation.
        let mut footprint = 0;
        let mut index = 0;
        for i in 0..64 {
            let v = memory.byte(OBJ[0], 960 * 128 + i);
            if v != 0 {
                if index != 0 && index != v {
                    return None;
                }
                index = v;
                footprint |= 1u64 << i;
            }
        }
        if index == 0 {
            return None;
        }
        let shade = if display & 0x8000_0000 != 0 {
            memory.half(OBJ_EXT[0], usize::from(index) * 2) | 0x8000
        } else {
            memory.color(0, true, usize::from(index))
        };
        Some(Self {
            body: std::array::from_fn(|i| memory.byte(OBJ[0], base + i)),
            colors: std::array::from_fn(|i| memory.color(0, true, palette + i + 1)),
            footprint,
            index,
            shade,
        })
    }

    fn supported(&self, memory: &Memory, entries: &[Option<Part>; MAX_PIECES]) -> bool {
        // A different small tile cannot be substituted. A live medium
        // shadow must independently use the same opaque palette entry.
        if !entries.iter().flatten().any(|p| {
            (p.key >> 36) & 127 == 127
                && p.attrs[0] & !255 == 0x6000
                && p.attrs[2] == 0x0bc1
                && (0..=240).contains(&p.x)
                && (0..=184).contains(&p.y)
        }) {
            return false;
        }
        let mut any = false;
        for i in 0..128 {
            match memory.byte(OBJ[0], 961 * 128 + i) {
                0 => {}
                n if n == self.index => any = true,
                _ => return false,
            }
        }
        any
    }
}

fn uncontested(body: Part, shadow: Part, entries: &[Option<Part>; MAX_PIECES]) -> bool {
    let (Some(b), Some(s), Some(tiles), Some(foot)) = (
        pose(body),
        pose(shadow),
        slots(body.attrs),
        slots(shadow.attrs),
    ) else {
        return false;
    };
    for &other in entries.iter().flatten() {
        let (Some(p), Some(bytes)) = (pose(other), slots(other.attrs)) else {
            return false;
        };
        if !disjoint(p, b)
            || !disjoint(p, s)
            || (bytes.start < tiles.end && tiles.start < bytes.end)
            || (bytes.start < foot.end && foot.start < bytes.end)
        {
            return false;
        }
    }
    true
}

impl DisplayList {
    // The padded sampling margin is not evidence that the player saw a
    // body. Require actual ink in the physical presentation rectangle.
    fn on_surface(&self, slot: usize) -> bool {
        let piece = self.current[slot];
        let Some(p) = piece.pose else { return false };
        let [left, top, ..] = self.view.original();
        let scale = self.view.scale;
        let (w, h) = self.view.target.size();
        for y in 0..p.h {
            let ty = top + (p.y + y) * scale;
            if ty + scale <= 0 || ty >= h {
                continue;
            }
            let row = (piece.src.1 + y as usize) * self.width + piece.src.0;
            for x in 0..p.w {
                let tx = left + (p.x + x) * scale;
                if tx + scale > 0 && tx < w && self.pixels[row + x as usize] >> 24 != 0 {
                    return true;
                }
            }
        }
        false
    }

    pub(super) fn observe_right(
        &self,
        last: Option<Still>,
        event: Boundary,
        slot: usize,
        memory: &Memory,
        display: u32,
    ) -> Option<Still> {
        if !self.on_surface(slot) || !self.on_surface(slot + 1) {
            return None;
        }
        let ink = Ink::read(event, memory, display)?;
        if event.pulse.at_boundary() {
            let old = last?;
            let prev = old.event;
            let dx = prev.camera.0 - event.camera.0;
            if old.ink != ink
                || prev.step.checked_add(1) != Some(event.step)
                || prev.camera.1 != event.camera.1
                || !(0..=1).contains(&dx)
                || !event.pulse.same_still(prev.pulse)
                || shifted(prev.body, dx) != event.body
                || shifted(prev.shadow?, dx) != event.shadow?
            {
                return None;
            }
        }
        Some(Still { event, ink })
    }

    pub(super) fn continue_right(
        &mut self,
        last: Still,
        scene: &Scene<'_>,
        memory: &Memory,
        attrs: &[[u16; 3]; MAX_PIECES],
        entries: &[Option<Part>; MAX_PIECES],
        display: u32,
    ) {
        let Scene::Ground(g) = scene else { return };
        let event = last.event;
        let camera = g.camera();
        let dx = event.camera.0 - camera.0;
        if !event.pulse.at_boundary()
            || event.step.checked_add(1) != Some(self.step)
            || event.camera.1 != camera.1
            || !(-1..=1).contains(&dx)
            || !complete(attrs, entries)
            || !last.ink.supported(memory, entries)
        {
            return;
        }
        let Some((b, s)) = g.right_continuation(
            event.pulse,
            attrs,
            |at| memory.byte(OBJ[0], at),
            |n| memory.color(0, true, n),
        ) else {
            return;
        };
        let body = Part {
            key: b.identity,
            x: b.x,
            y: b.y,
            attrs: b.attributes,
        };
        let shadow = Part {
            key: s.identity,
            x: s.x,
            y: s.y,
            attrs: s.attributes,
        };
        if body != shifted(event.body, dx)
            || !event.shadow.is_some_and(|p| shifted(p, dx) == shadow)
            || !uncontested(body, shadow, entries)
        {
            return;
        }
        let next = Boundary {
            body,
            shadow: Some(shadow),
            camera,
            step: self.step,
            ..event
        };
        if Ink::read(next, memory, display) != Some(last.ink) {
            return;
        }
        let old_height = self.height;
        let Some(slot) = self.add_outside(memory, display, attrs, [Some(body), Some(shadow)], true)
        else {
            return;
        };
        if !self.on_surface(slot) {
            self.current[slot..slot + 2].fill(Piece::default());
            self.height = old_height;
            return;
        }
        self.edges.right = Some(Still {
            event: next,
            ..last
        });
    }
}
