//! Transient identity and occupancy checks, independent of the renderer.
use super::{ACTORS, Hardware, MAIN, WALK, half, word};

const SCENE: usize = 0x354138;
const CAMERA: usize = 0x1a21c;
const BYTES: usize = CAMERA + 72;
const END: usize = 0x2dcb80;
const ENTITY: usize = 0x12dcc;
const SIZE: usize = 184;
const INFO: usize = 0x7f4;
const STRIDE: usize = 0x240;
const TABLE: usize = 0x12b28;
const PLACE: usize = 0x748;

pub(super) fn resident(h: &Hardware, pc: u32) -> bool {
    let Some(overlay) = h.cart.overlays.get(29) else {
        return false;
    };
    if overlay.id != 29 || !overlay.target.contains(&pc) || pc < MAIN {
        return false;
    }
    let offset = (pc - overlay.target.start) as usize;
    let Some(image) = h
        .cart
        .bytes
        .get(overlay.source.clone())
        .and_then(|b| b.get(offset..offset + 8))
    else {
        return false;
    };
    let at = (pc - MAIN) as usize;
    h.mem.bytes.get(at..at + 8) == Some(image)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Floor {
    address: u32,
    place: u16,
    pub(super) leader: usize,
    id: u16,
}

impl Floor {
    pub fn pointer(self) -> u32 {
        self.address + (ENTITY + SIZE * self.leader) as u32
    }
    pub fn record(self) -> u32 {
        self.address + (INFO + STRIDE * self.leader) as u32
    }
}

pub(super) struct Actor {
    pub index: usize,
    pub id: u16,
    pub leader: bool,
    pub speed: u8,
    pub action: u16,
}

/// Only a pending enemy action can be repeated without a fresh AI roll.
/// No guest pointer or target position survives a change of identity.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Intent {
    id: u16,
    origin: u32,
    direction: u8,
    slot: u8,
    move_id: u16,
    pp: u8,
    shape: u8,
    line_reach: u8,
}

fn tile(packed: u32) -> (i32, i32) {
    ((packed & 0xffff) as i32, (packed >> 16) as i32)
}

// Native screen coordinates, starting south then southeast.
pub(super) fn step((x, y): (i32, i32), facing: u8) -> (i32, i32) {
    const DIRECTIONS: [(i32, i32); 8] = [
        (0, 1),
        (1, 1),
        (1, 0),
        (1, -1),
        (0, -1),
        (-1, -1),
        (-1, 0),
        (-1, 1),
    ];
    let (dx, dy) = DIRECTIONS[usize::from(facing % 8)];
    (x + dx, y + dy)
}

impl Intent {
    fn covers(self, p: (i32, i32), data: &[u8]) -> bool {
        let start = tile(self.origin);
        match self.shape {
            1 => [7, 0, 1]
                .iter()
                .any(|d| step(start, self.direction + d) == p),
            2 => start != p && (p.0 - start.0).abs().max((p.1 - start.1).abs()) == 1,
            0 | 4 | 5 | 8 | 9 => {
                let reach = match self.shape {
                    5 => self.line_reach,
                    4 | 9 => 2,
                    _ => 1,
                };
                let mut next = start;
                for _ in 0..reach {
                    next = step(next, self.direction);
                    if p == next {
                        return true;
                    }
                    let Some(cell) = cell_at(next) else {
                        return false;
                    };
                    if half(data, cell) & 3 != 1 || word(data, cell + 12) != 0 {
                        return false;
                    }
                }
                false
            }
            // Stopping in place is never helpful against room/floor effects.
            _ => false,
        }
    }
}

fn cell_at(p: (i32, i32)) -> Option<usize> {
    ((0..56).contains(&p.0) && (0..32).contains(&p.1))
        .then(|| 0x40e0 + (p.1 as usize * 56 + p.0 as usize) * 20)
}

pub(super) struct Room<'a> {
    address: u32,
    data: &'a [u8],
}

impl<'a> Room<'a> {
    pub fn read(ram: &'a [u8]) -> Option<Self> {
        let header = ram.get(..SCENE + 8)?;
        let address = word(header, SCENE);
        let base = address.checked_sub(MAIN)? as usize;
        if word(header, 0xafad4) != 14
            || word(header, SCENE + 4) != address
            || !base.is_multiple_of(4)
            || !(0x90000..=END - BYTES).contains(&base)
        {
            return None;
        }
        let data = &header[base..base + BYTES];
        (data[PLACE + 1] != 0 && half(data, 0x780) < 24).then_some(Self { address, data })
    }

    pub fn floor(&self) -> Option<Floor> {
        let leader = (0..4).find(|&n| {
            self.data[INFO + STRIDE * n + 7] == 1 && word(self.data, ENTITY + SIZE * n) == 1
        })?;
        let floor = Floor {
            address: self.address,
            place: half(self.data, PLACE),
            leader,
            id: half(self.data, ENTITY + SIZE * leader + 0x26),
        };
        self.matches(floor).then_some(floor)
    }

    pub fn matches(&self, floor: Floor) -> bool {
        floor.address == self.address
            && floor.place == half(self.data, PLACE)
            && self
                .actor(floor.pointer())
                .is_some_and(|p| p.leader && p.id == floor.id)
    }

    pub fn actor(&self, entity: u32) -> Option<Actor> {
        let at = entity.checked_sub(self.address + ENTITY as u32)? as usize;
        let index = at / SIZE;
        if !at.is_multiple_of(SIZE) || index >= ACTORS {
            return None;
        }
        let e = &self.data[ENTITY + at..][..SIZE];
        let offset = INFO + STRIDE * index;
        let m = &self.data[offset..][..STRIDE];
        let id = half(e, 0x26);
        if word(e, 0) != 1
            || id == 0
            || word(self.data, TABLE + index * 4) != entity
            || word(e, 0xb4) != self.address + offset as u32
            || !(1..=999).contains(&half(m, 0x10))
            || word(m, 0x110) > 4
            || cell_at(tile(word(e, 4))).is_none()
            || m[6] > 1
            || m[7] > 1
        {
            return None;
        }
        Some(Actor {
            index,
            id,
            leader: m[7] == 1 && m[6] == 0 && index < 4,
            speed: word(m, 0x110) as u8,
            action: half(m, 0x4a),
        })
    }

    pub fn current(&self, entity: u32) -> bool {
        word(self.data, 0xc4) == entity
    }

    pub fn member(&self, index: usize) -> Option<Actor> {
        if index >= ACTORS {
            return None;
        }
        self.actor(self.address + (ENTITY + index * SIZE) as u32)
    }

    pub fn location(&self, index: usize) -> (i32, i32) {
        tile(word(self.data, ENTITY + index * SIZE + 4))
    }

    pub fn steering(&self, floor: Floor) -> bool {
        let m = &self.data[INFO + floor.leader * STRIDE..];
        // Never project an escape during a forced action, sleep, bind,
        // confusion or fear. The native status handler keeps its input.
        self.data[6..9] == [0; 3]
            && m[0] & 0x23 == 0
            && [0x14, 0x1b, 0x27, 0x5b].iter().all(|i| m[0xa9 + i] == 0)
            && m[0x154] == 0
            && m[0x170] == 0
    }

    pub fn ground(&self, p: (i32, i32)) -> bool {
        cell_at(p).is_some_and(|at| half(self.data, at) & 3 == 1)
    }

    pub fn passable(&self, p: (i32, i32)) -> bool {
        let Some(at) = cell_at(p) else { return false };
        let occupant = word(self.data, at + 12);
        self.ground(p)
            && (occupant == 0
                || self
                    .actor(occupant)
                    .is_some_and(|a| a.index < 4 && self.data[INFO + STRIDE * a.index + 6] == 0))
    }

    pub fn opponent(&self, p: (i32, i32), foe: usize, id: u16) -> bool {
        let m = &self.data[INFO + STRIDE * foe..];
        m[6..10] == [1, 0, 0, 0]
            && m[0x100] == 0
            && self.visible_from(p, foe, id, word(self.data, ENTITY + SIZE * foe + 4))
    }

    pub fn action_offset(&self, index: usize) -> usize {
        (self.address - MAIN) as usize + INFO + STRIDE * index + 0x4a
    }

    pub fn intent(&self, h: &Hardware, index: usize) -> Option<Intent> {
        let actor = self.member(index)?;
        let e = &self.data[ENTITY + index * SIZE..][..SIZE];
        let m = &self.data[INFO + index * STRIDE..][..STRIDE];
        if m[6..9] != [1, 0, 0] || m[0] & 3 != 0 || actor.action != super::MOVE || m[0x4c] >= 8 {
            return None;
        }
        let slot = m[0x4e];
        // An early-game Tackle can already cost a third of the leader's HP.
        let leader = self.floor()?.leader;
        let max_hp = half(self.data, INFO + STRIDE * leader + 0x12);
        let threshold = if max_hp <= 40 { 6 } else { 8 };
        let (move_id, pp, shape) =
            crate::world::moves::heavy_attack(&h.mem.bytes, m, slot, threshold)?;
        Some(Intent {
            id: half(e, 0x26),
            origin: word(e, 4),
            direction: m[0x4c],
            slot,
            move_id,
            pp,
            shape,
            line_reach: if h.cart.has_families() && matches!(move_id, 413 | 415) {
                4
            } else {
                10
            },
        })
    }

    // Use the ordinary room and corridor sight rules. A hidden foe must not
    // change the follower's route, even when its AI has selected an attack.
    fn seen_from(&self, p: (i32, i32), foe: usize, intent: Intent) -> bool {
        self.visible_from(p, foe, intent.id, intent.origin)
    }

    fn visible_from(&self, p: (i32, i32), foe: usize, id: u16, origin: u32) -> bool {
        let enemy = &self.data[ENTITY + foe * SIZE..];
        let info = &self.data[INFO + foe * STRIDE..];
        if enemy[0x20] != 1
            || enemy[0x22] == 2
            || info[0xa9 + 0x46] != 0
            || info[0x170] != 0
            || (info[0x172] != 0 && info[0x174] != 0)
            || !self.present(foe, id)
            || word(enemy, 4) != origin
        {
            return false;
        }
        let Some(cell) = cell_at(tile(origin)) else {
            return false;
        };
        let Some(from) = cell_at(p) else { return false };
        let same_room = self.data[from + 7] < 32 && self.data[from + 7] == self.data[cell + 7];
        let range = match self.data[CAMERA + 0x21] {
            0 => 2,
            n @ 1..=4 => i32::from(n),
            _ => return false,
        };
        let (x, y) = tile(origin);
        same_room || (p.0 - x).abs().max((p.1 - y).abs()) <= range
    }

    pub fn incoming(&self, foe: usize, intent: Intent) -> bool {
        (0..4).any(|n| {
            let at = ENTITY + n * SIZE;
            if word(self.data, at) != 1 || self.data[INFO + n * STRIDE + 6] != 0 {
                return false;
            }
            let p = tile(word(self.data, at + 4));
            self.seen_from(p, foe, intent)
                && (matches!(intent.shape, 3 | 6) || intent.covers(p, self.data))
        })
    }

    // Keep an ordinary follower from stepping straight into a telegraphed
    // lane. Do not divert forced movement or stop a teammate escaping one.
    fn follower(&self, actor: &Actor) -> Option<u8> {
        let ally = &self.data[INFO + actor.index * STRIDE..];
        if actor.index >= 4
            || actor.leader
            || actor.action != WALK
            || ally[6] != 0
            || ally[0] & 0x23 != 0
            || ally[0xa9 + 0x1b] != 0
            || ally[0xa9 + 0x27] != 0
            || ally[0xa9 + 0x5b] != 0
            || ally[0x154] != 0
            || ally[0x4c] >= 8
        {
            return None;
        }
        Some(ally[0x4c])
    }

    pub fn walks_into(&self, actor: &Actor, foe: usize, intent: Intent) -> bool {
        let Some(facing) = self.follower(actor) else {
            return false;
        };
        let p = tile(word(self.data, ENTITY + actor.index * SIZE + 4));
        self.seen_from(p, foe, intent)
            && !intent.covers(p, self.data)
            && intent.covers(step(p, facing), self.data)
    }

    // Divert an ordinary follower only within the same room and onto
    // unobstructed floor. Never choose a different exit, item or trap.
    pub fn flank(
        &self,
        actor: &Actor,
        leader: (i32, i32),
        timers: &[super::Timer; ACTORS],
    ) -> Option<u8> {
        self.follower(actor)?;
        let p = self.location(actor.index);
        let area = self.data[cell_at(p)? + 7];
        if area >= 32 {
            return None;
        }
        let cost = |(x, y): (i32, i32)| (x - leader.0).pow(2) + (y - leader.1).pow(2);
        [0, 2, 4, 6]
            .into_iter()
            .filter_map(|dir| {
                let q = step(p, dir);
                let at = cell_at(q)?;
                if q == leader
                    || !self.ground(q)
                    || self.data[at + 7] != area
                    || word(self.data, at + 12) != 0
                    || word(self.data, at + 16) != 0
                    || cost(q) > cost(p) + 1
                    || timers.iter().enumerate().any(|(i, t)| {
                        t.intent.is_some_and(|intent| {
                            self.seen_from(p, i, intent) && intent.covers(q, self.data)
                        })
                    })
                {
                    return None;
                }
                Some((cost(q), dir))
            })
            .min()
            .map(|(_, dir)| dir)
    }
    pub fn present(&self, index: usize, id: u16) -> bool {
        self.member(index).is_some_and(|p| p.id == id)
    }
    pub fn map(&self) -> bool {
        self.data[CAMERA + 0x2d] != 0 || self.data[CAMERA + 0x35] != 0
    }
    pub fn control(&self, floor: Floor) -> bool {
        self.current(floor.pointer())
            && word(self.data, CAMERA + 16) == floor.pointer()
            && self.data[CAMERA + 0x20] == 3
            && half(self.data, INFO + STRIDE * floor.leader + 0x4a) == 0
    }
    pub fn walking(&self, floor: Floor) -> bool {
        (self.current(0) || self.current(floor.pointer()))
            && half(self.data, INFO + STRIDE * floor.leader + 0x4a) == WALK
    }
    pub fn acting(&self, floor: Floor) -> bool {
        self.current(floor.pointer()) && half(self.data, INFO + STRIDE * floor.leader + 0x4a) != 0
    }
}
