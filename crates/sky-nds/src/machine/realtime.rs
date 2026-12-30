//! Free dungeon motion and optional scheduling. The cartridge still owns
//! occupancy, tactics, item effects, damage, RNG, floor progression and saves.
#![forbid(unsafe_code)]

use super::{Hardware, Machine, shortcuts};
use crate::{
    boot::{MAIN, half, word},
    video::Warning,
};

mod dispatch;
mod impact;
mod motion;
pub(super) use motion::Stick;
mod room;
#[cfg(test)]
mod tests;
pub(super) use dispatch::PendingTurn;
use room::{Actor, Floor, Intent, Room};

// Entry points and return sites of the verified European dungeon overlay.
// The block compiler stops before these addresses. No instruction or table
// in the cartridge or its RAM image is patched.
const FRAME: u32 = 0x022e_a990;
const AWAIT: u32 = 0x022f_3320;
const END_INPUT: u32 = 0x022f_3394;
const DECIDED: u32 = 0x022e_ce14;
const END_LEADER: u32 = 0x022e_cfac;
const ALLY: u32 = 0x022e_c7bc;
const ENEMY: u32 = 0x022e_caf0;
const EXECUTE: u32 = 0x022f_eedc;
const RECOVER: u32 = 0x0231_1ae8;
const LEADER_TICK: u32 = 0x022e_cde4;
const LEADER_ACTION: u32 = 0x022e_ce3c;
const ALLY_ACTION: u32 = 0x022e_c850;
const ALLY_RETRY: u32 = 0x022e_c9a4;
const ENEMY_ACTION: u32 = 0x022e_cb54;
const ENEMY_TICK: u32 = 0x022e_cb1c;
const PLAN: u32 = 0x0230_8d6c;
const ENEMY_PLAN: u32 = 0x022e_cb40;
const LOG_LOADED: u32 = 0x0234_c618;
const LOG_PAUSE: u32 = 0x0234_c654;
const WALK_FRAME: u32 = 0x0230_5be4;
const SWING_TAIL: u32 = 0x0230_556c;
const ACTORS: usize = 20;
const WALK: u16 = 2;
const MOVE: u16 = 21;
const ATTACK: u16 = 50;

pub(super) fn boundary(pc: u32) -> bool {
    matches!(
        pc,
        FRAME
            | AWAIT
            | DECIDED
            | ALLY
            | ENEMY
            | PLAN
            | EXECUTE
            | RECOVER
            | LOG_PAUSE
            | impact::CHECK
    )
}

pub(super) fn in_dungeon(machine: &Machine) -> bool {
    Room::read(&machine.hw.mem.bytes).is_some()
}

// Time is counted in active simulation frames, never in displayed frames or
// wall-clock milliseconds. A blocking move animation consumes no reaction time.
const ENTRY: u64 = 54;
const STEP: u64 = 15;
const REST: u64 = 36;
const RECOVERY: u64 = 36;
const WINDUP: u64 = 33;

#[derive(Clone, Copy, Default)]
struct Timer {
    id: u16,
    next: u64,
    intent: Option<Intent>,
    releasing: bool,
}

impl Timer {
    fn warning(&self, now: u64) -> Warning {
        // A single warm swell, still legible while the diamond is open.
        let remaining = self.next.saturating_sub(now).min(WINDUP);
        let intensity = 120 + 130 * (WINDUP - remaining) / WINDUP;
        Warning {
            id: self.id,
            intensity: intensity as u8,
        }
    }
}

fn delay(base: u64, speed: u8) -> u64 {
    match speed {
        0 => base * 2,
        2..=4 => base.div_ceil(u64::from(speed)),
        _ => base,
    }
}

#[derive(Default)]
pub(super) struct Clock {
    motion: motion::Motion,
    sample: (Stick, bool),
    folded: u8,
    floor: Option<Floor>,
    now: u64,
    heartbeat: u64,
    attack_ready: u64,
    rest: u64,
    resting: bool,
    retry: u64,
    actors: [Timer; ACTORS],
    waiting: bool,
    holding: bool,
    batch: u64,
    priority: Option<u16>,
    was_menu: bool,
    grace: u8,
    started: bool,
    locked: bool,
}

impl Clock {
    pub(super) fn sample(&mut self, stick: Stick, captured: bool) {
        self.sample = (stick, captured);
    }

    pub(super) fn pixel(&self, index: usize, id: u16) -> Option<(i32, i32)> {
        self.motion.pixel(index, id)
    }

    #[cfg(test)]
    pub(super) fn charging(&self) -> Option<(u16, u64)> {
        let timer = self.actors.iter().find(|t| t.intent.is_some())?;
        Some((timer.id, timer.next.saturating_sub(self.now)))
    }

    pub(super) fn command(&mut self, keys: u16, contact: bool) {
        self.holding &= keys == 0 && !contact;
    }

    pub(super) fn cancel(&mut self) {
        self.motion.cancel();
        self.grace = 12;
        self.holding = false;
        self.waiting = false;
        self.resting = false;
    }

    pub(super) fn prepare(&mut self, machine: &mut Machine, keys: u16, paused: bool) -> u16 {
        self.folded = 0;
        self.waiting = false;
        self.holding = false;
        let h = &mut machine.hw;
        let Some(room) = Room::read(&h.mem.bytes) else {
            self.floor = None;
            machine.a.pending_turn = PendingTurn::default();
            h.arm9_boundary = None;
            machine.preview_warnings(&[]);
            return keys;
        };
        let Some(floor) = room.floor() else {
            self.floor = None;
            machine.preview_warnings(&[]);
            return keys;
        };
        if h.arm9_boundary.is_none() {
            // Blocks compiled before a live toggle can span a dispatch site.
            machine.a.engine.clear();
            h.arm9_boundary = Some(boundary);
        }
        if self.floor != Some(floor) {
            *self = Self {
                sample: self.sample,
                floor: Some(floor),
                heartbeat: ENTRY,
                ..Self::default()
            };
        }
        let free = room.control(floor);
        let menu =
            !h.spi.backup_idle() || shortcuts::foreground(&h.mem.bytes).is_none() || room.map();
        if !self.started && free && !menu {
            self.started = true;
            // Walking or swinging on the first frame must not pull an
            // entire room forward. Stagger initial enemy opportunities.
            for (index, timer) in self.actors.iter_mut().enumerate().skip(4) {
                if let Some(actor) = room.member(index) {
                    timer.id = actor.id;
                    timer.next = ENTRY + 5 * ((index - 4) % 4) as u64;
                }
            }
        }
        if self.was_menu && !menu {
            // drive() already captured held axes in the menu. A new
            // direction first seen after it closed must respond immediately.
            self.grace = 12;
            self.resting = false;
        }
        self.was_menu = menu;
        self.holding = paused && free && !menu;
        let advancing = self.started && !self.holding && !menu;
        if advancing {
            self.now = self.now.saturating_add(1);
            if !free && !room.walking(floor) {
                self.locked = true;
                // Allow time to react after an ally or enemy cut-in. An
                // intentional player attack spends that time normally.
                for timer in &mut self.actors {
                    if timer.intent.is_some() && !room.acting(floor) {
                        timer.next = timer.next.saturating_add(1);
                    }
                }
            }
            if free {
                if self.locked {
                    self.grace = self.grace.max(14);
                    self.locked = false;
                }
                self.grace = self.grace.saturating_sub(1);
                self.waiting = self.grace == 0
                    && self.now >= self.retry
                    && (self.now >= self.heartbeat
                        || self.actors.iter().enumerate().any(|(index, timer)| {
                            timer.id != 0
                                && timer.next != 0
                                && timer.next <= self.now
                                && room.present(index, timer.id)
                        }));
            }
        }
        let input = self.rest_input(keys, advancing, free, &room, floor);
        let input = self.drive(&room, floor, input, advancing, free);
        let mut warnings = [Warning::default(); ACTORS];
        let mut count = 0;
        let mut incoming = None;
        for (index, timer) in self.actors.iter_mut().enumerate() {
            if let Some(intent) = timer.intent {
                if room.intent(h, index) != Some(intent) {
                    timer.intent = None;
                    timer.releasing = false;
                } else if !menu {
                    if free || room.walking(floor) {
                        warnings[count] = timer.warning(self.now);
                        count += 1;
                    }
                    if self.waiting
                        && room.incoming(index, intent)
                        && incoming.is_none_or(|(time, _)| timer.next < time)
                    {
                        incoming = Some((timer.next, timer.id));
                    }
                }
            }
        }
        if free {
            // Do not insert unrelated animations inside a visible dodge
            // window. A real player command always takes precedence.
            self.priority = None;
            if let Some((deadline, id)) = incoming {
                self.waiting = self.now >= deadline;
                if self.waiting {
                    self.priority = Some(id);
                }
            }
        }
        // A looks up the occupant facing the leader during input, before
        // EXECUTE. Turn only for an ordinary strike in motion, never R2.
        if input == 1
            && free
            && !self.sample.1
            && let Some(direction) = self.motion.aim(&room, floor)
            && room::resident(h, DECIDED)
        {
            let at = room.action_offset(floor.leader);
            h.mem.store::<1>(at + 2, u32::from(direction));
        }
        self.motion.present(h);
        machine.preview_warnings(&warnings[..count]);
        input
    }

    // Keep the advertised A+B command for deliberate healing. The original
    // chord can otherwise spend a whole turn every frame. Require a release
    // of both buttons before either can become a separate menu/attack input.
    fn rest_input(
        &mut self,
        keys: u16,
        advancing: bool,
        free: bool,
        room: &Room<'_>,
        floor: Floor,
    ) -> u16 {
        if keys & 3 == 0 {
            self.resting = false;
        }
        if advancing && keys & 3 == 3 {
            self.resting = true;
            if free
                && keys == 3
                && self.now >= self.rest
                && let Some(actor) = room.actor(floor.pointer())
            {
                self.rest = self.now.saturating_add(delay(REST, actor.speed));
                return keys;
            }
        }
        if self.resting { keys & !3 } else { keys }
    }

    fn on_action(&mut self, actor: Actor, caller: u32) {
        if actor.leader && caller == LEADER_ACTION {
            self.waiting = false;
            self.priority = None;
            self.batch = self.now;
            self.heartbeat = self.now.saturating_add(ENTRY);
            if actor.action == ATTACK {
                self.attack_ready = self.now.saturating_add(delay(RECOVERY, actor.speed));
            }
            return;
        }
        if actor.leader || !matches!(caller, ALLY_ACTION | ALLY_RETRY | ENEMY_ACTION) {
            return;
        }
        let base = match actor.action {
            MOVE | ATTACK => 48,
            WALK if caller != ENEMY_ACTION => STEP,
            WALK => 21,
            _ => 36,
        };
        let timer = &mut self.actors[actor.index];
        timer.id = actor.id;
        timer.next = self.now.saturating_add(delay(base, actor.speed));
    }
}
