//! C2SP overlay 29. Native targeting, both hit checks, damage, PP, all
//! resistances, animations and messages run on the original guest timeline.
use super::{FIRST, LAST};
use crate::{
    boot::{MAIN, half, word},
    families::abilities::scene::{Actor, Dungeon, Id, mapped},
    memory::Memory,
};

#[cfg(test)]
mod tests;

const NEW_FLOOR: u32 = 0x0233_b2bc;
const RESUME_FLOOR: u32 = 0x022f_a37c;
const FREE_DUNGEON: u32 = 0x022d_f3f0;
const BEGIN_ACTION: u32 = 0x022f_ef24;
const RANGE_END: u32 = 0x0232_2dd8;
const TARGETS: u32 = 0x0232_f2a4;
const ANIMATION: u32 = 0x0232_6578;
const FIRST_CASE: u32 = 0x0233_096c;
const LAST_CASE: u32 = 0x0233_097c;
// Existing guest handlers inside ExecuteMoveEffect. The dispatch table
// selects a handler only. The damage function reads the actual equipped
// move, so type, power, hit count and resource cost keep their own IDs.
const DIRECT: u32 = 0x0233_0b74;
const DIRECT_END: u32 = 0x0233_0b88;
const SHADOW: u32 = 0x0233_0efc;
const SHADOW_END: u32 = 0x0233_0f10;
const SPECIAL_DROP: u32 = 0x0233_1114;
const ACCURACY_DROP: u32 = 0x0233_1f00;
const CHANCE: u32 = 0x0232_539c;
const FIRE_ROLL_END: u32 = 0x0232_c2cc;
const DARK_ROLL_END: u32 = 0x0232_aa88;
const DARK_DROP_END: u32 = 0x0232_aaa8;

#[inline]
pub(in crate::families) fn boundary(pc: u32) -> bool {
    matches!(
        pc,
        NEW_FLOOR
            | RESUME_FLOOR
            | FREE_DUNGEON
            | BEGIN_ACTION
            | RANGE_END
            | TARGETS
            | ANIMATION
            | FIRST_CASE..=LAST_CASE | DIRECT_END | SHADOW_END | CHANCE | DARK_DROP_END
    )
}

fn resident(mem: &Memory, pc: u32) -> bool {
    let marker = match pc {
        NEW_FLOOR => 0xe92d_4ff0,
        BEGIN_ACTION => 0xe1d5_24ba,
        FREE_DUNGEON => 0xe92d_4008,
        RANGE_END => 0xe8bd_80f8,
        TARGETS => 0xe92d_4ff8,
        ANIMATION => 0xe350_001f,
        FIRST_CASE..=LAST_CASE if pc.is_multiple_of(4) => 0xea00_09e5 - (pc - FIRST_CASE) / 4,
        DIRECT | SHADOW | SPECIAL_DROP | ACCURACY_DROP => 0xe1a0_0009,
        DIRECT_END | SHADOW_END => 0xe1a0_a000,
        CHANCE | RESUME_FLOOR => 0xe92d_4070,
        DARK_DROP_END => 0xe1a0_0004,
        _ => return false,
    };
    word(&mem.bytes, (pc - MAIN) as usize) == marker
}

fn reaches(user: &Actor<'_>, target: &Actor<'_>, id: u16) -> bool {
    user.opposes(target)
        && match id {
            413 | 415 => user.in_line(target, 4),
            414 | 416 => user.in_line(target, 2),
            417 => user.adjacent(target),
            _ => false,
        }
}

struct Volley {
    user: Id,
    target: Option<Id>,
    shots: u8,
}

impl Volley {
    fn allows(&self, user: Id, target: Option<Id>) -> bool {
        self.shots <= 2 && self.user == user && self.target == target
    }
}

enum FollowUp {
    Damage(Id, u16),
    Hold(Id),
    Accuracy(Id, u16),
}

#[derive(Default)]
pub(in crate::families) struct Actions {
    floor: Option<(u32, u16)>,
    restoring: bool,
    // The second water hit may lose its target. It may never adopt another one.
    pinned: Option<Volley>,
    pending: Option<FollowUp>,
    // A hit-chance penalty can be refreshed only after recovery or replacement.
    penalties: [Option<(u16, u16)>; 20],
}

impl Actions {
    pub(in crate::families) fn reductions(&self, scene: &Dungeon<'_>) -> [u8; 20] {
        let mut stages = [0; 20];
        if self.floor == Some(scene.key()) {
            for (i, stage) in stages.iter_mut().enumerate() {
                if let Some((serial, after)) = self.penalties[i]
                    && let Some(target) = scene.at(i)
                    && target.id.serial == serial
                    && half(target.info, 0x2c) <= after
                    && after < 20
                {
                    // Zero denotes no effect. Stage zero is a valid penalty.
                    *stage = after as u8 + 1;
                }
            }
        }
        stages
    }

    pub(in crate::families) fn restore_reductions(
        &mut self,
        scene: &Dungeon<'_>,
        stages: &[u8; 20],
    ) {
        self.penalties = std::array::from_fn(|i| {
            let after = u16::from(stages[i].checked_sub(1)?);
            let target = scene.at(i)?;
            (half(target.info, 0x2c) <= after).then_some((target.id.serial, after))
        });
    }

    pub(in crate::families) fn dispatch(&mut self, mem: &mut Memory, r: &mut [u32; 16]) {
        let pc = r[15];
        #[cfg(test)]
        tests::record(self, mem, r, pc);
        if !resident(mem, pc) {
            return;
        }
        if matches!(pc, NEW_FLOOR | FREE_DUNGEON) {
            *self = Self::default();
            return;
        }
        if pc == RESUME_FLOOR {
            if r[14] == 0x022e_0090 {
                self.restoring = true;
            }
            return;
        }
        let Some(scene) = Dungeon::read(mem) else {
            return;
        };
        if self.floor != Some(scene.key()) {
            *self = Self {
                floor: Some(scene.key()),
                restoring: self.restoring,
                ..Default::default()
            };
        }
        match pc {
            BEGIN_ACTION => {
                self.pinned = None;
                self.pending = None;
                if self.restoring {
                    // A raw interruption records the stage but not its cause.
                    // A matching player annex replaces this conservative set.
                    self.penalties = std::array::from_fn(|i| {
                        let actor = scene.actor(word(scene.data, 0x12b28 + 4 * i))?;
                        let value = half(actor.info, 0x2c);
                        (value < 10).then_some((actor.id.serial, value))
                    });
                    self.restoring = false;
                }
            }
            // Tighten the native maximum; never turn a rejected action into a valid one.
            RANGE_END
                if r[0] == 10
                    && scene.actor(r[7]).is_some()
                    && matches!(scene.move_id(r[6]), Some(413 | 415)) =>
            {
                r[0] = 4
            }
            ANIMATION if (u32::from(FIRST)..=u32::from(LAST)).contains(&r[0]) => {
                r[0] = [127, 262, 310, 28, 436][(r[0] - u32::from(FIRST)) as usize];
            }
            TARGETS => {
                self.shots(&scene, r);
            }
            FIRST_CASE..=LAST_CASE => {
                self.effect(&scene, r);
            }
            DIRECT_END if r[6] == 413 => {
                self.shadow(&scene, r);
            }
            SHADOW_END if r[6] == 413 => {
                if let Some(at) = self.bound(&scene, r) {
                    mem.store::<1>(at, 2);
                }
            }
            CHANCE
                if r[0] == r[6]
                    && r[1] == r[5]
                    && scene.actor(r[0]).is_some()
                    && scene.actor(r[1]).is_some() =>
            {
                match (r[14], r[2], scene.move_id(r[8])) {
                    // The native helper treats zero as a guaranteed attempt.
                    (FIRE_ROLL_END, 50, Some(414)) => r[2] = 0,
                    (DARK_ROLL_END, 0, Some(417)) => r[2] = 30,
                    _ => {}
                }
            }
            DARK_DROP_END => {
                self.mark(&scene, r);
            }
            _ => {}
        }
    }

    fn shots(&mut self, scene: &Dungeon<'_>, r: &mut [u32; 16]) -> Option<()> {
        let id @ (413 | 415) = scene.move_id(r[2])? else {
            return None;
        };
        let user = scene.actor(r[1])?;
        // Native line shots bypass BuildMoveTargetList. At ExecuteMoveEffect
        // they present one target followed by the normal null terminator.
        // An invalid shot can only advance to this terminator, never select
        // a different actor or overwrite a guest pointer.
        if !r[0].is_multiple_of(4) {
            return None;
        }
        let at = mapped(scene.mem, r[0], 8)?;
        let first = word(&scene.mem.bytes, at);
        let target = if first == 0 {
            None
        } else {
            let actor = scene.actor(first)?;
            reaches(&user, &actor, id).then_some(actor.id)
        };
        let changed = if id == 415 {
            let volley = self.pinned.get_or_insert(Volley {
                user: user.id,
                target,
                shots: 0,
            });
            volley.shots = volley.shots.saturating_add(1);
            !volley.allows(user.id, target)
        } else {
            false
        };
        if first != 0 && (changed || target.is_none()) && word(&scene.mem.bytes, at + 4) == 0 {
            r[0] += 4;
        }
        Some(())
    }

    fn effect(&mut self, scene: &Dungeon<'_>, r: &mut [u32; 16]) -> Option<()> {
        let id = FIRST + ((r[15] - FIRST_CASE) / 4) as u16;
        if r[6] != u32::from(id) || scene.move_id(r[8])? != id {
            return None;
        }
        let user = scene.actor(r[9])?;
        let target = scene.actor(r[4])?;
        if !reaches(&user, &target, id)
            || (id == 415
                && self
                    .pinned
                    .as_ref()
                    .is_some_and(|p| !p.allows(user.id, Some(target.id))))
        {
            return None;
        }
        self.pending = None;
        let handler = match id {
            413 => {
                self.pending = Some(FollowUp::Damage(target.id, half(target.info, 16)));
                DIRECT
            }
            414 => SPECIAL_DROP,
            417 => {
                let stage = half(target.info, 0x2c);
                let old = &mut self.penalties[target.id.slot];
                if old.is_some_and(|(serial, after)| serial == target.id.serial && stage <= after) {
                    DIRECT
                } else {
                    *old = None;
                    self.pending = Some(FollowUp::Accuracy(target.id, stage));
                    ACCURACY_DROP
                }
            }
            _ => DIRECT,
        };
        if resident(scene.mem, handler) {
            r[15] = handler;
        }
        Some(())
    }

    fn shadow(&mut self, scene: &Dungeon<'_>, r: &mut [u32; 16]) -> Option<()> {
        let FollowUp::Damage(id, hp) = self.pending.take()? else {
            return None;
        };
        let target = scene.actor(r[4])?;
        if r[0] != 0
            && target.id == id
            && scene.move_id(r[8])? == 413
            && half(target.info, 16) < hp
            && target.info[0xc4] == 0
            && target.info[0x100] == 0
            && (target.team || !scene.boss())
            && resident(scene.mem, SHADOW)
        {
            self.pending = Some(FollowUp::Hold(id));
            r[15] = SHADOW;
        }
        Some(())
    }

    fn bound(&mut self, scene: &Dungeon<'_>, r: &mut [u32; 16]) -> Option<usize> {
        let FollowUp::Hold(id) = self.pending.take()? else {
            return None;
        };
        let target = scene.actor(r[4])?;
        if target.id != id || scene.move_id(r[8])? != 413 {
            return None;
        }
        // A protected target still took the original damage. Status, immunity,
        // feedback and expiration are native, only its duration is capped.
        r[0] = 1;
        if target.info[0xc4] != 2 || target.info[0xcc] <= 2 {
            return None;
        }
        let info = scene.mem.peek::<true>(target.pointer + 0xb4, 4)?;
        mapped(scene.mem, info.checked_add(0xcc)?, 1)
    }

    fn mark(&mut self, scene: &Dungeon<'_>, r: &[u32; 16]) -> Option<()> {
        if scene.move_id(r[8])? != 417 {
            return None;
        }
        let FollowUp::Accuracy(id, before) = self.pending.take()? else {
            return None;
        };
        let target = scene.actor(r[5])?;
        let after = half(target.info, 0x2c);
        if target.id == id && before <= 20 && after < before {
            self.penalties[id.slot] = Some((id.serial, after));
        }
        Some(())
    }
}
