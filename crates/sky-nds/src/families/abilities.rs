//! Additional passive effects during a verified C2SP dungeon action.
//! Neither hook selects a target, starts an attack or writes the PP slots.
use super::roster::{CLAWS, ILLUSION};
use crate::{
    boot::{MAIN, half, word},
    memory::Memory,
};

pub(super) mod scene;
use scene::{Actor, Dungeon, Id, mapped};

const GENERATE_FLOOR: u32 = 0x0233_b2bc;
// This call to ReevaluateSnatchMonster is exclusive to a restored floor.
const RESUME_FLOOR: u32 = 0x022f_a37c;
const FREE_DUNGEON: u32 = 0x022d_f3f0;
pub(super) const BEGIN_ACTION: u32 = 0x022f_ef24;
// Accepted move, before the native projectile and contact paths split.
const ATTACK: u32 = 0x0232_317c;
const FIRST_ROLL: u32 = 0x0232_fd88;
const APPLY_HIT: u32 = 0x0233_3868;
const MOLD_BREAKER: u8 = 83;

#[inline]
pub(super) fn boundary(pc: u32) -> bool {
    matches!(
        pc,
        GENERATE_FLOOR
            | RESUME_FLOOR
            | FREE_DUNGEON
            | BEGIN_ACTION
            | ATTACK
            | FIRST_ROLL
            | APPLY_HIT
    )
}

// Different overlays can occupy the same addresses. Verify both the
// loaded dungeon and the instruction used as the observation point.
fn resident(mem: &Memory, pc: u32) -> bool {
    let expected = match pc {
        GENERATE_FLOOR => 0xe92d_4ff0,
        RESUME_FLOOR => 0xe92d_4070,
        FREE_DUNGEON => 0xe92d_4008,
        BEGIN_ACTION => 0xe1d5_24ba,
        ATTACK => 0xe1d8_10b4,
        FIRST_ROLL => 0xe350_0000,
        APPLY_HIT => 0xebff_55fe,
        _ => return false,
    };
    word(&mem.bytes, (pc - MAIN) as usize) == expected
}

#[derive(Default)]
pub(super) struct Abilities {
    floor: Option<(u32, u16)>,
    pub(super) restoring: bool,
    // The party position alone is not an identity if an ally leaves.
    broken: [u16; 4],
    current: Option<Id>,
    blocked: Option<(Id, u16)>,
    claws_used: bool,
}

impl Abilities {
    pub(super) fn available(&self, scene: &Dungeon<'_>) -> u8 {
        let mut available = 0;
        for (i, &serial) in self.broken.iter().enumerate() {
            if let Some(actor) = scene.at(i)
                && actor.team
                && matches!(half(actor.info, 2), 550 | 551 | 1150 | 1151)
                && (self.floor != Some(scene.key()) || serial != actor.id.serial)
            {
                available |= 1 << i;
            }
        }
        available
    }

    pub(super) fn restore_available(&mut self, scene: &Dungeon<'_>, available: u8) {
        for (i, serial) in self.broken.iter_mut().enumerate() {
            if available & (1 << i) != 0
                && let Some(actor) = scene.at(i)
                && actor.team
                && matches!(half(actor.info, 2), 550 | 551 | 1150 | 1151)
            {
                *serial = 0;
            }
        }
    }

    pub(super) fn dispatch(&mut self, mem: &mut Memory, r: &mut [u32; 16]) {
        let pc = r[15];
        if !resident(mem, pc) {
            return;
        }
        if matches!(pc, GENERATE_FLOOR | FREE_DUNGEON) {
            *self = Self::default();
            return;
        }
        if pc == RESUME_FLOOR {
            if r[14] == 0x022e_0090 {
                self.restoring = true;
            }
            return;
        }
        if pc == BEGIN_ACTION {
            // A malformed transition cannot hand a previous hit to a
            // different actor, even if the same entity slot is reused.
            self.current = None;
            self.blocked = None;
            self.claws_used = false;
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
        let Some(user) = scene.user() else { return };
        if pc == BEGIN_ACTION {
            if self.restoring {
                // Raw saves have no record of a decoy. A matching player
                // annex can subsequently reinstate unused charges.
                self.broken = std::array::from_fn(|i| scene.member_serial(i));
                #[cfg(test)]
                tests::restored(self.broken[0] != 0);
                self.restoring = false;
            }
            // One opportunity, even when several linked moves or several
            // damage pulses are executed before the actor hands over.
            self.current = (r[6] == user.pointer).then_some(user.id);
            return;
        }
        if self.current != Some(user.id) {
            return;
        }
        match pc {
            ATTACK if user.pointer == r[6] && user.illusion() => {
                if scene.attack(r[8]).is_some() {
                    #[cfg(test)]
                    tests::revealed();
                    self.broken[user.id.slot] = user.id.serial;
                }
            }
            FIRST_ROLL if user.pointer == r[9] && !user.team && !scene.boss() => {
                self.illusion(&scene, user, r);
            }
            APPLY_HIT if user.pointer == r[0] && user.claws() && !self.claws_used => {
                if let Some((at, value)) = Self::contact(&scene, user, r) {
                    #[cfg(test)]
                    tests::boost(word(&mem.bytes, at), value);
                    mem.store::<4>(at, value);
                    self.claws_used = true;
                }
            }
            _ => {}
        }
    }

    fn illusion(&mut self, scene: &Dungeon<'_>, user: Actor<'_>, r: &mut [u32; 16]) -> Option<()> {
        let target = scene.actor(r[4])?;
        if !target.illusion()
            || !user.ordinary()
            || user.has(MOLD_BREAKER)
            || r[11] != 1
            || r[0] > 1
        {
            return None;
        }
        let (id, range) = scene.attack(r[8])?;
        let limit = match range {
            0 | 8 => 1,
            4 | 9 => 2,
            5 if matches!(id, 413 | 415) => 4,
            5 => 10,
            _ => return None,
        };
        if u32::from(id) != r[6] || !user.in_line(&target, limit) {
            return None;
        }
        #[cfg(test)]
        tests::targeted();
        let hit = (target.id, id);
        let spent = &mut self.broken[target.id.slot];
        if *spent != target.id.serial {
            *spent = target.id.serial;
            self.blocked = Some(hit);
        }
        if self.blocked == Some(hit) {
            // Preserve the first accuracy roll and let the guest take its
            // usual miss path, including any remaining hits of this move.
            #[cfg(test)]
            tests::deflect(r[0] != 0);
            r[0] = 0;
        }
        Some(())
    }

    fn contact(scene: &Dungeon<'_>, user: Actor<'_>, r: &[u32; 16]) -> Option<(usize, u32)> {
        let target = scene.actor(r[1])?;
        if !user.opposes(&target)
            || !target.adjacent(&user)
            || r[3] != 0
            || r[8] != r[0]
            || r[7] != r[1]
            || r[6] != r[2]
            || !r[13].is_multiple_of(4)
            || r[13].checked_add(60)? != r[2]
        {
            return None;
        }
        let stack = mapped(scene.mem, r[13], 80)?;
        let data = &scene.mem.bytes[stack..stack + 80];
        let id = word(data, 4);
        if !matches!(id, 62 | 63 | 522) || u32::from(half(data, 40)) != id {
            return None;
        }
        let hit = &data[60..];
        let amount = word(hit, 0);
        if amount == 0 || hit[13] != 0 || hit[15] != 0 || hit[16] != 0 {
            return None;
        }
        // Native damage already includes type, ability, item, critical and
        // random modifiers. Round the bonus once, before applying the hit.
        let boosted = (u64::from(amount) * 115 + 50) / 100;
        (boosted <= i32::MAX as u64).then_some((stack + 60, boosted as u32))
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
pub(super) fn scene_fixture() -> Memory {
    tests::synthetic::fixture()
}
