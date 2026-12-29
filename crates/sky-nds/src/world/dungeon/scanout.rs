//! A cleared command list separates a reservation in the simulation from
//! the actor positions still being scanned out. No guest state is retained.
use super::{CAMERA, CELLS, ENTITIES, ENTITY_SIZE, GEN, RAM_BASE, Scene, cell, half, point, word};

const GRAPHICS: usize = 0xb0508;
const INFO: usize = 0x7f4;
const TABLE: usize = 0x12b28;
const STEPS: [(i32, i32); 8] = [
    (0, 1),
    (1, 1),
    (1, 0),
    (1, -1),
    (0, -1),
    (-1, -1),
    (-1, 0),
    (-1, 1),
];

fn table(ram: &[u8], address: u32, length: usize) -> Option<&[u8]> {
    let at = address.checked_sub(RAM_BASE)? as usize;
    if at < 0x90000 || at & 3 != 0 {
        return None;
    }
    ram.get(..0x2dcb80)?.get(at..at.checked_add(length)?)
}

pub(super) fn cleared_queue(ram: &[u8]) -> bool {
    let Some(gfx) = table(ram, word(ram, GRAPHICS), 0x68) else {
        return false;
    };
    word(gfx, 0x40) == 0
        && word(gfx, 0x20) == 112
        && word(gfx, 0x38) == 0x0700_0000
        && word(gfx, 0x64) == 0x0640_0000
        && table(ram, word(gfx, 0x3c), 8 * 112).is_some_and(|group| {
            group
                .as_chunks::<8>()
                .0
                .iter()
                .all(|obj| word(obj, 0) == 0x200 && half(obj, 4) == 0)
        })
}

fn near(a: (i32, i32), b: (i32, i32)) -> bool {
    a != b && (a.0 - b.0).abs() <= 1 && (a.1 - b.1).abs() <= 1
}

fn placed(d: &[u8], at: usize, (x, y): (i32, i32)) -> bool {
    word(d, at) == ((x + 128) << 8) as u32 && word(d, at + 4) == ((y + 108) << 8) as u32
}

fn centered((x, y): (i32, i32)) -> (i32, i32) {
    (x * 24 - 116, y * 24 - 92)
}

impl Scene<'_> {
    fn normal_reset(&self) -> bool {
        self.resetting
            && self.data[CAMERA + 0x20] == 3
            && self.data[CAMERA + 0x2c] == 0
            && self.data[CAMERA + 0x2f] == 1
            && self.data[CAMERA + 0x35] == 0
    }

    /// With an empty list and a blank HUD, the software camera and both
    /// pixel positions must still agree on the stationary view.
    pub(super) fn stationary_fade(&self, io: &[u8]) -> bool {
        let d = self.data;
        let leader = self.address + ENTITIES as u32;
        let now = centered(self.focus);
        self.normal_reset()
            && io.len() >= 0x106e
            && d[CAMERA + 0x2d] == 0
            && point(d, CAMERA + 4) == self.focus
            && point(d, CAMERA + 8) == now
            && point(d, CAMERA + 12) == now
            && word(d, CAMERA + 16) == leader
            && word(d, TABLE) == leader
            && word(d, TABLE + 0x50) == leader
            && word(d, ENTITIES + 0xb4) == self.address + INFO as u32
            && d[INFO + 6] == 0
            && d[INFO + 7] == 1
            && (1..=999).contains(&half(d, INFO + 0x10))
            && placed(d, ENTITIES + 12, now)
            && placed(d, ENTITIES + 20, now)
            && point(d, ENTITIES + 0x2c + 0x1c) == (128, 108)
            && self.entry_latch(half(io, 0x6c), half(io, 0x106c))
    }

    fn entry_latch(&self, main: u16, secondary: u16) -> bool {
        let d = self.data;
        if d[CAMERA + 0x23] == 1 {
            // The beach fight cross-fades from white on A and black on B.
            // The allies do not spawn on adjacent tiles here. Validate the
            // stationary leader only. All terrain and actor checks still run.
            return matches!((main, secondary), (0x4001, 0x8001) | (0, 0))
                && half(d, GEN + 0x10) == 170
                && d[CAMERA + 0x21] == 0
                && d[CAMERA + 0x24] == 1
                && d[CAMERA + 0x31] == 1
                && d[CAMERA + 0x38..CAMERA + 0x44] == [0xff; 12]
                && point(d, GEN + 0x8c1c) == self.focus
                && point(d, ENTITIES + 4) == self.focus
                && point(d, ENTITIES + 8) == (-2, -2)
                && d[ENTITIES + 0x20] == 1
                && half(d, ENTITIES + 0x26) != 0;
        }
        main == secondary
            && ((d[CAMERA + 0x24] == 1
                && main == 0x8001
                && d[CAMERA + 0x31] == 1
                && point(d, ENTITIES + 4) == self.focus
                && point(d, ENTITIES + 8) == self.focus)
                || self.spawn_latch(main))
    }

    // At floor entry previous tiles are (-2,-2). This is only a sentinel,
    // never a world position. Require all occupied party slots on the
    // initial formation, including the first reservation while
    // the camera, feet and animation controllers are still stationary.
    fn spawn_latch(&self, brightness: u16) -> bool {
        let d = self.data;
        if self.focus != point(d, GEN + 0x8c1c)
            || d[CAMERA + 0x38..CAMERA + 0x44] != [0xff; 12]
            || d[0x749] == 0
        {
            return false;
        }
        let starting = match (d[CAMERA + 0x24], d[CAMERA + 0x31], brightness) {
            (1, 1, 0x8001 | 0) => false,
            (1, 0, 0) => true,
            (0, 1, 0) if matches!(d[CAMERA + 0x21], 1 | 2) => false,
            _ => return false,
        };
        let mut origins = [(0, 0); 4];
        let mut generations = [0; 4];
        let mut following = false;
        for i in 0..4 {
            let at = ENTITIES + i * ENTITY_SIZE;
            // A short party leaves unused entity slots. The compact active
            // list may already contain enemies at those same indices.
            if word(d, at) == 0 {
                return !starting
                    && (i..4).all(|j| {
                        let vacant = ENTITIES + j * ENTITY_SIZE;
                        word(d, vacant) == 0
                            && word(d, vacant + 0xb4) == 0
                            && word(d, TABLE + 4 * j) == self.address + vacant as u32
                    });
            }
            let generation = half(d, at + 0x26);
            let dest = point(d, at + 4);
            let previous = point(d, at + 8);
            let fresh = previous == (-2, -2);
            let shown = if fresh { dest } else { previous };
            if generation == 0
                || generations[..i].contains(&generation)
                || origins[..i].contains(&shown)
                || (i == 0 && (shown != self.focus || fresh == starting))
                || (i != 0 && !near(self.focus, shown))
                || !self.initial_pose(i, shown, dest)
            {
                return false;
            }
            origins[i] = shown;
            generations[i] = generation;
            if fresh {
                if d[at + 0xb0] != d[at + 0xb1] {
                    return false;
                }
            } else {
                let delta = (dest.0 - shown.0, dest.1 - shown.1);
                if !starting || STEPS.get(usize::from(d[at + 0xb0])) != Some(&delta) {
                    return false;
                }
                if i != 0 {
                    if following || dest != self.focus {
                        return false;
                    }
                    following = true;
                }
            }
        }
        following == starting
    }

    fn initial_pose(&self, slot: usize, shown: (i32, i32), dest: (i32, i32)) -> bool {
        let d = self.data;
        let at = ENTITIES + slot * ENTITY_SIZE;
        let ptr = self.address + at as u32;
        let info = INFO + slot * 0x240;
        let c = at + 0x2c;
        let (ox, oy) = centered(self.focus);
        let (x, y) = centered(shown);
        word(d, at) == 1
            && word(d, TABLE + 4 * slot) == ptr
            && word(d, TABLE + 0x50 + 4 * slot) == ptr
            && word(d, at + 0xb4) == self.address + info as u32
            && d[info + 6] == 0
            && d[info + 7] == u8::from(slot == 0)
            && half(d, info + 12) == slot as u16
            && (1..=999).contains(&half(d, info + 16))
            && d[at + 0x20] == 1
            && cell(dest).is_some_and(|n| {
                let tile = CELLS + 20 * n;
                half(d, tile + 2) == 3 && word(d, tile + 12) == ptr
            })
            && cell(shown).is_some_and(|n| half(d, CELLS + 20 * n + 2) == 3)
            && placed(d, at + 12, (x, y))
            && placed(d, at + 20, (x, y))
            && point(d, c + 0x1c) == (x + 128 - ox, y + 108 - oy)
            && half(d, c + 0x1a) == 0x0c00
            && half(d, c + 0x3a) < 1024
            && half(d, c + 0x3c) < 1024
            // A new idle frame may be queued while the feet are stationary.
            // This admits the camera only. Art still needs live OAM evidence.
            && if half(d, c + 0x3a) == half(d, c + 0x3c) {
                word(d, c) == 0x0231_8000
            } else {
                shown == dest && word(d, c) == 0x0231_8800
            }
            && half(d, at + 0xae) == 0x0707
            && half(d, c + 0x76) == 7
            && d[at + 0xb1] < 8
            && half(d, c + 0x78) == u16::from(d[at + 0xb1])
    }

    // At the last two pixels of a walk the simulation can finish a whole
    // run step before either software camera advances. Only accept that
    // reservation when every party control still owns its old position.
    fn reserved_run(&self, next: (i32, i32), party: &super::party::Party) -> bool {
        let d = self.data;
        let dir = d[ENTITIES + 0xb0];
        let Some(&(dx, dy)) = STEPS.get(usize::from(dir)) else {
            return false;
        };
        let (x, y) = centered(self.focus);
        let (ox, oy) = point(d, CAMERA + 8);
        if next != (self.focus.0 + dx, self.focus.1 + dy)
            || point(d, CAMERA + 4) != self.focus
            || (ox, oy) != (x - 2 * dx, y - 2 * dy)
            || point(d, CAMERA + 12) != (x - 4 * dx, y - 4 * dy)
            || d[CAMERA + 0x23] != 0
            || d[CAMERA + 0x24] != 1
            || half(d, ENTITIES + 0xae) != 0
            || d[ENTITIES + 0xb1] != dir
        {
            return false;
        }
        let known = |p| cell(p).is_some_and(|n| half(d, CELLS + 20 * n + 2) == 3);
        party.members.iter().enumerate().all(|(i, member)| {
            let Some(m) = member else {
                return true;
            };
            let at = ENTITIES + i * ENTITY_SIZE;
            let c = at + 0x2c;
            let old = point(d, at + 8);
            let dest = point(d, at + 4);
            let (cx, cy) = point(d, c + 0x1c);
            let shown = (ox + cx - 128, oy + cy - 108);
            let (px, py) = centered(old);
            m.leader == (i == 0)
                && self.held_actor(at)
                && near(old, dest)
                && known(old)
                && known(dest)
                && matches!(shown.0 - px, -2 | 0 | 2)
                && matches!(shown.1 - py, -2 | 0 | 2)
                && placed(d, at + 12, centered(dest))
                && placed(d, at + 20, shown)
                && word(d, c) == 0x0231_8000
                && half(d, c + 0x1a) == 0x0c00
                && half(d, c + 0x3a) < 1024
                && half(d, c + 0x3a) == half(d, c + 0x3c)
                && d[at + 0xb1] < 8
                && d[at + 0xb0] < 8
                && half(d, c + 0x76) == u16::from(d[at + 0xaf])
                && half(d, c + 0x78) == u16::from(d[at + 0xb1])
        })
    }

    /// The actor has reserved a neighboring tile. The focused tile may
    /// already hold a follower, but it may never contain a foreign pointer.
    pub(super) fn incoming_step(&self, actor: usize, source: usize) -> bool {
        let d = self.data;
        let next = point(d, actor + 4);
        let origin = point(d, CAMERA + 8);
        let aligned = centered(self.focus);
        let residual = |delta: i32| matches!(delta, -2 | 0 | 2);
        if !self.normal_reset()
            || actor >= ENTITIES + 4 * ENTITY_SIZE
            || !near(self.focus, next)
            || point(d, actor + 8) != self.focus
            || !placed(d, actor + 20, origin)
            || !residual(origin.0 - aligned.0)
            || !residual(origin.1 - aligned.1)
            || !cell(next).is_some_and(|n| {
                let at = CELLS + 20 * n;
                word(d, at + 12) == self.address + actor as u32 && half(d, at + 2) == 3
            })
        {
            return false;
        }
        let Some(party) = self.team(true) else {
            return false;
        };
        let occupant = word(d, source + 12);
        if !placed(d, actor + 12, aligned)
            && (actor != ENTITIES || occupant == 0 || !self.reserved_run(next, &party))
        {
            return false;
        }
        occupant == 0
            || party.members.iter().enumerate().any(|(i, member)| {
                let at = ENTITIES + i * ENTITY_SIZE;
                member.is_some_and(|m| !m.leader)
                    && self.address + at as u32 == occupant
                    && point(d, at + 4) == self.focus
                    && cell(point(d, at + 8)).is_some()
                    && near(point(d, at + 8), self.focus)
            })
    }

    /// Called only after checking both adjacent camera tiles, the old
    /// hardware scroll and any residual two-pixel walking component.
    pub(super) fn final_run_step(&self, previous: (i32, i32)) -> bool {
        if !self.normal_reset() || point(self.data, CAMERA + 8) != centered(self.focus) {
            return false;
        }
        let d = self.data;
        let actor = (word(d, CAMERA + 16) - self.address) as usize;
        point(d, actor + 8) == point(d, CAMERA + 4)
            && placed(d, actor + 12, centered(self.focus))
            && placed(d, actor + 20, previous)
            && self.team(true).is_some()
    }

    /// During a list reset the position, direction and animation that the
    /// controller still owns are in the previous fields. Accept only the
    /// idle/walking pair. The control, resource, tile and OAM checks follow.
    pub(super) fn held_actor(&self, entity: usize) -> bool {
        let d = self.data;
        self.normal_reset()
            && matches!(d[entity + 0xae], 0 | 7)
            && matches!(d[entity + 0xaf], 0 | 7)
            && (0..2).all(|axis| {
                let at = entity + 12 + 4 * axis;
                (word(d, at) as i32).abs_diff(word(d, at + 8) as i32) <= 26 * 256
            })
    }
}
