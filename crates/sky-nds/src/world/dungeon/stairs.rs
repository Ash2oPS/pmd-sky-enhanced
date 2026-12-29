//! Only the staircase already drawn by the public dungeon plane can rise
//! above it. A floor flag or the direction of a dungeon is not sufficient.
use super::{
    CELLS, Dungeon, GEN, HIDDEN, ORDINARY, PATTERN_MASK, TERRAIN_ONLY, cell, descriptor, half,
    point,
};
use sky_relief::batch::{Direction, Stairs};

impl Dungeon<'_> {
    fn stair_slot(&self, pending: bool) -> Option<(Stairs, u16)> {
        let data = self.scene.data;
        let pos = point(data, GEN + 0x8c20);
        let index = cell(pos)?;
        let slot = self.slots[index];
        let at = CELLS + 20 * index;
        if slot & TERRAIN_ONLY != 0 || (slot & HIDDEN != 0) != pending {
            return None;
        }
        if pending {
            // Room entry can precede the discovery update. Only propose
            // the current room, never a distant or corridor-resident cell.
            if half(data, at + 2) != 0 || self.scene.room >= 32 || data[at + 7] != self.scene.room {
                return None;
            }
        } else if half(data, at + 2) != 3 {
            return None;
        }
        let direction = match usize::from(slot & PATTERN_MASK).checked_sub(ORDINARY)? {
            27 => Direction::Down,
            28 => Direction::Up,
            _ => return None,
        };
        let (x, y) = (pos.0 * 24, pos.1 * 24);
        Some((
            Stairs {
                origin: (x, y),
                direction,
            },
            slot,
        ))
    }

    pub(crate) fn stairs(&self) -> Option<Stairs> {
        let (stairs, slot) = self.stair_slot(false)?;
        let (x, y) = stairs.origin;
        // Verify all four extremes of the light mask and each of the
        // nine actual characters. A distant stair may still be in VRAM.
        for dy in [0, 8, 23] {
            for dx in [0, 8, 23] {
                let (u, v) = (x + dx, y + dy);
                let graphic = descriptor(self.scene.data, slot, u as usize / 8, v as usize / 8);
                if self.extension(u, v)? != (graphic, false) {
                    return None;
                }
            }
        }
        Some(stairs)
    }

    // The discovery flags can lag the scrolling BG3. Dungeon::probe
    // compares each 8x8 character touched by the native viewport, including
    // both partial edges. Only use that proof if it covered all nine.
    // Candidate only. Require actual, uncovered BG3 pixels in the final image.
    pub(crate) fn stair_candidate(&self) -> Option<(Stairs, [u16; 9])> {
        let (stairs, slot) = self.stair_slot(true)?;
        let (x, y) = stairs.origin;
        if !(-7..256 - 16).contains(&(x - self.origin.0))
            || !(-7..192 - 16).contains(&(y - self.origin.1))
        {
            return None;
        }
        for (u, v) in [(0, 0), (23, 0), (0, 23), (23, 23)] {
            if self.extension(x + u, y + v)?.1 {
                return None;
            }
        }
        let entries = std::array::from_fn(|i| descriptor(self.scene.data, slot, i % 3, i / 3));
        Some((stairs, entries))
    }
}

#[test]
fn a_pending_stair_needs_nine_lit_characters_in_the_current_room() {
    use super::{CAMERA, CELL_COUNT, PATTERNS, Scene, terrain::Terrain};
    let mut ram = vec![0; CAMERA + 72];
    let mut io = [0; 0x54];
    io[..4].copy_from_slice(&0xc021_1f18u32.to_le_bytes());
    io[12..14].copy_from_slice(&0x5c12u16.to_le_bytes());
    io[0x50..].copy_from_slice(&0x0808_3e41u32.to_le_bytes());
    ram[CAMERA + 0x21] = 2;
    for i in 0..9 {
        ram[PATTERNS + 18 * (ORDINARY + 27) + i * 2] = 10 + i as u8;
    }
    let mut view = Dungeon {
        scene: Scene {
            data: &ram,
            address: 0,
            focus: (2, 3),
            room: 0,
            range: 2,
            lit: true,
            revealed: false,
            resetting: false,
        },
        ram: &ram,
        linear_objects: false,
        terrain: None,
        origin: (-68, 4),
        awaiting_start: false,
        slots: [0; CELL_COUNT],
    };
    view.terrain = Terrain::read(&view.scene, &io, &mut |_| 0);
    view.slots[0] = HIDDEN | (ORDINARY as u16 + 27);
    assert!(view.stairs().is_none());
    for y in [4, -16, -21] {
        view.origin.1 = y;
        let (s, entries) = view.stair_candidate().unwrap();
        assert_eq!(s.direction, Direction::Down);
        assert_eq!(entries, [10, 11, 12, 13, 14, 15, 16, 17, 18]);
    }
    for origin in [(-68, 8), (8, -16), (-240, -16), (-68, -176)] {
        view.origin = origin;
        assert!(view.stair_candidate().is_none());
    }
    view.origin = (-68, -16);
    view.slots[0] |= TERRAIN_ONLY;
    assert!(view.stair_candidate().is_none());
    view.slots[0] &= !TERRAIN_ONLY;
    view.scene.room = 1;
    assert!(view.stair_candidate().is_none());
    view.scene.room = 0xff;
    assert!(view.stair_candidate().is_none());
}
