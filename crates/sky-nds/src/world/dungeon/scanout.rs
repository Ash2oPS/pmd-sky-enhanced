//! A cleared command list separates a reservation in the simulation from
//! the actor positions still being scanned out. No guest state is retained.
use super::{CAMERA, CELLS, ENTITIES, ENTITY_SIZE, RAM_BASE, Scene, cell, half, point, word};

const GRAPHICS: usize = 0xb0508;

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

    /// On the last level of the fade-in, both engines can still be dimmed
    /// with a blank HUD and an empty list. Require a stationary leader.
    pub(super) fn stationary_fade(&self, io: &[u8]) -> bool {
        const INFO: usize = 0x7f4;
        const TABLE: usize = 0x12b28;
        let d = self.data;
        let leader = self.address + ENTITIES as u32;
        let now = centered(self.focus);
        self.normal_reset()
            && io.len() >= 0x106e
            && half(io, 0x6c) == 0x8001
            && half(io, 0x106c) == 0x8001
            && d[CAMERA + 0x31] == 1
            && d[CAMERA + 0x23] == 0
            && d[CAMERA + 0x24] == 1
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
            && point(d, ENTITIES + 4) == self.focus
            && point(d, ENTITIES + 8) == self.focus
            && placed(d, ENTITIES + 12, now)
            && placed(d, ENTITIES + 20, now)
            && point(d, ENTITIES + 0x2c + 0x1c) == (128, 108)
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
            || !placed(d, actor + 12, aligned)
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
