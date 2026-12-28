//! Ordered ARM9 and ARM7 memory effects within the live dungeon. No addresses,
//! RNG contents or undiscovered map data are emitted into test diagnostics.
use super::*;
use crate::{
    boot::{RAM, half, word},
    hardware::Effect,
};
use sha2::{Digest, Sha256};

const RNG: usize = 0x354170;
const INFO: usize = 0x7f4;
const CELLS: usize = 0x40e0;
const ENTITY: usize = 0x12dcc;
const SIZE: usize = 0x1a21c;
const END: usize = 0x2dcb80;
const WIND: usize = 0x784;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Monster {
    serial: u16,
    kind: u16,
    pos: u32,
    hp: u16,
    moves: [(u16, u8); 4],
    status: [u8; 6],
    target: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Row {
    pub floor: u8,
    pub wind: u16,
    pub phase: u16,
    pub actors: [Option<Monster>; 20],
    pub draws: [u8; 42],
    pub layout: [u8; 32],
    pub actions: [u8; 32],
    pub ordered: [u8; 32],
}

#[derive(Default, Debug, PartialEq, Eq)]
pub struct Stats {
    pub wind_steps: usize,
    pub moves: [usize; 3],
    pub losses: [usize; 3],
    pub pp: [usize; 3],
    pub flags: usize,
    pub targets: usize,
    pub exits: usize,
    pub active: usize,
    pub random: usize,
    pub peak: usize,
    pub regular: [usize; 3],
    pub abilities: [usize; 3],
    pub wait: usize,
}

fn monster(d: &[u8], slot: usize) -> Option<Monster> {
    let e = ENTITY + slot * 184;
    if word(d, e) != 1 {
        return None;
    }
    let i = INFO + slot * 0x240;
    let moves = std::array::from_fn(|j| {
        let at = i + 0x124 + j * 8;
        (half(d, at + 4), d[at + 6])
    });
    Some(Monster {
        serial: half(d, e + 0x26),
        kind: half(d, i + 4),
        pos: word(d, e + 4),
        hp: half(d, i + 16),
        moves,
        status: [0x14, 0x16, 0x19, 0x27, 0x2c, 0x31].map(|at| d[i + 0xa9 + at]),
        target: word(d, i + 0x84),
    })
}

pub fn validate(m: &Machine) -> bool {
    let Some((base, d)) = live(m) else {
        return false;
    };
    let mut occupied = [false; 56 * 32];
    for n in 0..20 {
        let Some(actor) = monster(d, n) else { continue };
        let [x, y] = [actor.pos as u16, (actor.pos >> 16) as u16].map(usize::from);
        if x >= 56 || y >= 32 {
            return false;
        }
        let at = ENTITY + n * 184;
        let cell = y * 56 + x;
        let ptr = MAIN + (base + at) as u32;
        if occupied[cell]
            || word(d, 0x12b28 + 4 * n) != ptr
            || word(d, CELLS + cell * 20 + 12) != ptr
            || word(d, at + 0xb4) != MAIN + (base + INFO + n * 0x240) as u32
        {
            return false;
        }
        occupied[cell] = true;
    }
    word(d, ENTITY) == 1 && word(d, ENTITY + 184) == 1
}

fn live(m: &Machine) -> Option<(usize, &[u8])> {
    let r = &m.hw.mem.bytes[..RAM];
    let ptr = word(r, 0x354138);
    let base = ptr.checked_sub(MAIN)? as usize;
    if word(r, 0xafad4) != 14
        || ptr != word(r, 0x35413c)
        || !base.is_multiple_of(4)
        || base < 0x90000
    {
        return None;
    }
    let d = r[..END].get(base..base + SIZE)?;
    (word(d, ENTITY) == 1).then_some((base, d))
}

impl Stats {
    pub fn compare(&mut self, old: &Row, new: &Row) {
        if old.floor != new.floor {
            return;
        }
        if old.wind.checked_sub(new.wind) == Some(1) {
            self.wind_steps += 1;
        }
        for (n, (a, b)) in old.actors.iter().zip(new.actors.iter()).enumerate() {
            let role = n.min(2);
            if a.is_some() && b.is_none() {
                self.exits += 1;
            }
            let (Some(a), Some(b)) = (a, b) else {
                continue;
            };
            if a.serial != b.serial || a.kind != b.kind {
                continue;
            }
            if a.pos != b.pos {
                self.moves[role] += 1;
            }
            if a.hp > b.hp {
                self.losses[role] += 1;
            }
            if a.status != b.status {
                self.flags += 1;
            }
            if a.target != b.target {
                self.targets += 1;
            }
            for ((id, pp), (next, left)) in a.moves.into_iter().zip(b.moves) {
                if id == next && id != 0 && left < pp {
                    self.pp[role] += usize::from(pp - left);
                }
            }
        }
    }

    pub fn sample(&mut self, m: &Machine) -> Option<Row> {
        let (base, d) = live(m)?;
        let ram = &m.hw.mem.bytes[..RAM];
        let mut draws = [0; 42];
        draws[..40].copy_from_slice(&ram[RNG..RNG + 40]);
        draws[40..].copy_from_slice(&ram[0xaf7cc..0xaf7ce]);
        let actors = std::array::from_fn(|n| monster(d, n));
        self.peak = self.peak.max(actors.iter().flatten().count());
        let mut actions = Sha256::new();
        actions.update(&d[0xc4..0xc8]);
        actions.update(&d[0x780..0x7b0]);
        for (n, actor) in actors.iter().enumerate() {
            if actor.is_some() {
                let at = INFO + n * 0x240;
                actions.update([n as u8]);
                actions.update(&d[at..at + 0x240]);
                actions.update(&d[ENTITY + n * 184..ENTITY + (n + 1) * 184]);
            }
        }
        let mut ordered = Sha256::new();
        for &(tick, p, e) in m.hw.audit.as_ref().unwrap() {
            let Effect::Data {
                backing: Some(addr),
                write: true,
                width,
                value,
                dma,
                ..
            } = e
            else {
                continue;
            };
            let a = addr as usize;
            if (RNG..RNG + 40).contains(&a) || (0xaf7cc..0xaf7ce).contains(&a) {
                self.random += 1;
            } else if (base..base + SIZE).contains(&a) {
                let rel = a - base;
                if rel == 0xc4 && value != 0 {
                    self.active += 1;
                }
                if (INFO..INFO + 20 * 0x240).contains(&rel) {
                    let slot = (rel - INFO) / 0x240;
                    let off = (rel - INFO) % 0x240;
                    if off <= 0x4a && off + width as usize >= 0x4c {
                        let action = (value >> (8 * (0x4a - off))) as u16;
                        match action {
                            1 if slot == 0 => self.wait += 1,
                            20 | 21 => self.abilities[slot.min(2)] += 1,
                            50 => self.regular[slot.min(2)] += 1,
                            _ => {}
                        }
                    }
                }
            } else {
                continue;
            }
            ordered.update(tick.to_le_bytes());
            ordered.update([p as u8, width, dma as u8]);
            ordered.update(addr.to_le_bytes());
            ordered.update(value.to_le_bytes());
        }
        Some(Row {
            floor: d[0x749],
            wind: half(d, WIND),
            phase: half(d, 0x780),
            actors,
            draws,
            layout: Sha256::digest(&d[CELLS..CELLS + 20 * 56 * 32]).into(),
            actions: actions.finalize().into(),
            ordered: ordered.finalize().into(),
        })
    }
}

#[test]
fn busproof_visible_costs_require_the_same_spawn_and_move() {
    let actor = Monster {
        serial: 1,
        kind: 1,
        pos: 0,
        hp: 3,
        moves: [(2, 5); 4],
        status: [0; 6],
        target: 0,
    };
    let mut before = Row {
        floor: 1,
        wind: 100,
        phase: 2,
        actors: [None; 20],
        draws: [0; 42],
        layout: [0; 32],
        actions: [0; 32],
        ordered: [0; 32],
    };
    before.actors[0] = Some(actor);
    for change in 0..5 {
        let mut after = before;
        let current = after.actors[0].as_mut().unwrap();
        match change {
            0 => current.pos += 1,
            1 => current.hp -= 1,
            2 => current.moves[1].1 -= 1,
            3 => current.status[1] ^= 1,
            _ => current.target = 1,
        }
        assert_eq!(
            super::mismatch(Some(&before), Some(&after)),
            Some(super::Drift::Monster)
        );
        let mut fresh = Stats::default();
        fresh.compare(&before, &after);
        assert_eq!(
            [
                fresh.moves[0],
                fresh.losses[0],
                fresh.pp[0],
                fresh.flags,
                fresh.targets
            ],
            std::array::from_fn(|i| usize::from(i == change))
        );
        let replacement = after.actors[0].as_mut().unwrap();
        replacement.serial += 1;
        let mut reset = Stats::default();
        reset.compare(&before, &after);
        assert_eq!(reset, Stats::default());
    }
    let mut swapped = before;
    swapped.actors[0].as_mut().unwrap().moves[1] = (3, 1);
    let mut costs = Stats::default();
    costs.compare(&before, &swapped);
    assert_eq!(costs.pp, [0; 3]);
}
