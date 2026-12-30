//! Per-scanout projection of continuous dungeon positions. The hardware
//! memory, guest OAM reads and capture path always keep the original OAM.
use super::{Video, half, memory::BG, presentation, word};
use crate::world::dungeon::Dungeon;

pub(super) type Sources = [Option<(u16, (i32, i32))>; 128];

#[derive(Default)]
pub(super) struct Motion {
    layer: Option<Box<Layer>>,
    active: bool,
    sampling: Option<u64>,
    prior: Option<u64>,
}

struct Layer {
    oam: [u8; 1024],
    shifts: [(i8, i8); 128],
}

impl Video {
    /// Positions are world-space *centers* keyed by spawn, not party slot.
    /// The caller sets them before preparing either presentation.
    pub(crate) fn set_motion(&mut self, positions: &[(u16, i32, i32)], ram: &[u8], io: &[u8]) {
        self.memory.motion.clear();
        self.memory.motion.sampling = None;
        if positions.is_empty()
            || positions.len() > 20
            || io.len() < 0x306
            || half(io, 0x304) & 0x8003 != 3
            || word(io, 0x64) >> 31 != 0
            || half(io, 0x6c) & 31 != 0
        {
            return;
        }
        let Some(mut map) = Dungeon::probe(ram, io, |at| self.memory.half(BG[0], at)) else {
            return;
        };
        map.check_step_start(&self.memory.oam);
        let (cx, cy) = map.camera();
        let mut actors = [None; 20];
        for (slot, actor) in actors.iter_mut().zip(map.actors()) {
            *slot = Some(actor);
        }
        let mut shifts = [(0, 0); 128];
        let contact = self.motion_contact.get_or_insert_with(Default::default);
        let key = Some(map.identity());
        contact.advance(self.memory.motion.prior == key);
        self.memory.motion.sampling = key;
        let source = presentation::motion_sources(&map, &self.memory, contact);
        for &(id, x, y) in positions {
            if id == 0 || !(0..56 * 24).contains(&x) || !(0..32 * 24).contains(&y) {
                continue;
            }
            let mut matching = actors.iter().flatten().filter(|a| a.id == id);
            let Some(actor) = matching.next() else {
                continue;
            };
            if matching.next().is_some() || actor.height != 0 {
                continue;
            }
            // The controller can already be one movement ahead of scanout.
            // For a pending scroll, follow the submitted contact instead.
            let mut anchors = source.iter().flatten().filter(|s| s.0 == id);
            let Some(&(_, anchor)) = anchors.next() else {
                continue;
            };
            if !anchors.all(|s| s.1 == anchor) {
                continue;
            }
            let (fx, fy) = if map.pending_scroll() {
                (cx + anchor.0, cy + anchor.1)
            } else {
                (actor.x, actor.y)
            };
            // Native feet are four pixels below the center of the cell.
            // Allow one pending native step plus the free controller's
            // one-and-a-half cell envelope. Larger jumps are teleports.
            let (dx, dy) = (x - fx, y + 4 - fy);
            if dx.abs() > 60 || dy.abs() > 60 || (dx, dy) == (0, 0) {
                continue;
            }
            for (i, slot) in source.iter().enumerate() {
                if slot.is_some_and(|s| s.0 == id) {
                    shifts[i] = (dx as i8, dy as i8);
                }
            }
        }
        self.memory
            .motion
            .project(&self.memory.oam, shifts, &source);
    }
}

impl Motion {
    pub(super) fn finish(&mut self) {
        self.clear();
        self.prior = self.sampling.take();
    }

    pub(super) fn active(&self) -> bool {
        self.active
    }

    pub(super) fn clear(&mut self) {
        self.active = false;
    }

    fn project(&mut self, oam: &[u8; 2048], shifts: [(i8, i8); 128], source: &Sources) {
        if shifts.iter().all(|&d| d == (0, 0)) {
            self.clear();
            return;
        }
        let layer = self.layer.get_or_insert_with(|| {
            Box::new(Layer {
                oam: [0; 1024],
                shifts: [(0, 0); 128],
            })
        });
        layer.shifts = shifts;
        layer.oam.copy_from_slice(&oam[..1024]);
        for (i, attr) in layer.oam.as_chunks_mut::<8>().0.iter_mut().enumerate() {
            let (dx, dy) = shifts[i];
            if (dx, dy) != (0, 0)
                && let Some((_, (_, anchor))) = source[i]
            {
                // Change only the 9-bit and 8-bit coordinates. The original
                // texture, flips, palette, owner and priority are unchanged.
                // Unwrap around the foot first. A fragment leaving above
                // the screen must not wrap back in from the bottom.
                let top = anchor + i32::from(attr[0].wrapping_sub(anchor as u8) as i8);
                attr[0] = (top + i32::from(dy)).clamp(-64, 192) as u8;
                let b = half(attr, 2);
                let x = b.wrapping_add_signed(i16::from(dx)) & 511;
                attr[2..4].copy_from_slice(&((b & !511) | x).to_le_bytes());
            }
        }
        self.active = true;
    }

    pub(super) fn for_draw<'a>(&'a self, oam: &'a [u8; 2048], engine: usize) -> &'a [u8; 1024] {
        if self.active
            && engine == 0
            && let Some(layer) = &self.layer
        {
            return &layer.oam;
        }
        &oam.as_chunks::<1024>().0[engine]
    }

    pub(super) fn offset(&self, slot: usize) -> (i32, i32) {
        if self.active
            && let Some(layer) = &self.layer
        {
            let (x, y) = layer.shifts[slot];
            return (i32::from(x), i32::from(y));
        }
        (0, 0)
    }
}

#[test]
fn projected_slots_expire_on_reuse_capture_or_vblank() {
    let mut video = Video::new();
    let mut io = [0; 8192];
    io[0x304] = 3;
    let mut shifts = [(0, 0); 128];
    shifts[0] = (-3, -9);
    shifts[1] = (0, -50);
    let mut source = [None; 128];
    source[0] = Some((1, (9, 20)));
    source[1] = Some((2, (9, 2)));
    video.write8(true, 0x0700_0008, 226);
    video.write8(true, 0x0700_0000, 4);
    video.write8(true, 0x0700_0002, 1);
    video.write8(true, 0x0700_0003, 0x50);
    for stop in 0..3 {
        let memory = &mut video.memory;
        memory.motion.project(&memory.oam, shifts, &source);
        let shifted = memory.motion.for_draw(&memory.oam, 0);
        assert_eq!(half(shifted, 0), 251);
        assert_eq!(half(shifted, 2), 0x51fe);
        assert_eq!(shifted[8], 192);
        assert_eq!(half(memory.motion.for_draw(&memory.oam, 1), 0), 0);
        assert_eq!(video.read8(true, 0x0700_0000), 4);
        assert_eq!(video.read8(true, 0x0700_0002), 1);
        match stop {
            0 => {
                video.end_visible();
            }
            1 => video.write8(true, 0x0700_0004, 8),
            _ => {
                io[0x67] = 0x80;
                video.render_line(0, &io);
            }
        }
        assert!(!video.memory.motion.active());
    }
}
