//! C2SP command boundaries. The guest owns the call stack and performs
//! every combat operation. Never edit its code, stack or scheduler table.
use super::*;

// Returning an empty input and resuming the *same* leader decision are a
// single transaction. Its tail stays with the machine even when the player
// switches back to the original controls during another actor's animation.
#[derive(Clone, Copy)]
enum Idle {
    Leaving(Floor),
    Returning(Floor),
}

#[derive(Default)]
pub(in crate::machine) struct PendingTurn(Option<Idle>);

impl PendingTurn {
    pub(in crate::machine) fn pending(&mut self, h: &Hardware) -> bool {
        let Some(Idle::Leaving(floor) | Idle::Returning(floor)) = self.0 else {
            return false;
        };
        if Room::read(&h.mem.bytes).is_some_and(|room| room.matches(floor)) {
            return true;
        }
        self.0 = None;
        false
    }

    pub(in crate::machine) fn complete(&mut self, h: &Hardware, r: &mut [u32; 16]) -> bool {
        match (self.0, r[15]) {
            (Some(Idle::Leaving(floor)), DECIDED) => {
                self.0 = None;
                if r[4] != floor.pointer()
                    || !room::resident(h, DECIDED)
                    || !room::resident(h, END_LEADER)
                    || !Room::read(&h.mem.bytes)
                        .is_some_and(|d| d.matches(floor) && d.control(floor))
                {
                    return false;
                }
                // The leader did not act. Do not select a rest action, consume
                // food, count a wind turn, or start a second regeneration tick.
                self.0 = Some(Idle::Returning(floor));
                r[0] = 0;
                r[15] = END_LEADER;
                true
            }
            (Some(Idle::Returning(floor)), RECOVER) if r[14] == LEADER_TICK => {
                self.0 = None;
                if r[0] == floor.pointer()
                    && room::resident(h, RECOVER)
                    && Room::read(&h.mem.bytes).is_some_and(|d| d.matches(floor))
                {
                    r[15] = r[14];
                    return true;
                }
                false
            }
            (_, EXECUTE) if r[14] == LEADER_ACTION => {
                self.0 = None;
                false
            }
            _ => false,
        }
    }
}

impl Clock {
    /// Only published C2SP data layouts and matching live overlay sites
    /// participate. Leave every other context entirely under guest control.
    pub(in crate::machine) fn dispatch(
        &mut self,
        h: &mut Hardware,
        r: &mut [u32; 16],
        pending: &mut PendingTurn,
    ) {
        let pc = r[15];
        let animation = matches!((r[14], r[0]), (WALK_FRAME, 7) | (SWING_TAIL, 33));
        if !self.started
            || (pc == FRAME && !animation && (r[14] != AWAIT || !self.waiting))
            || (pc == AWAIT && !self.holding)
        {
            return;
        }
        let Some(floor) = self.floor else { return };
        let Some(room) = Room::read(&h.mem.bytes) else {
            return;
        };
        if !room.matches(floor) || !room::resident(h, pc) {
            return;
        }
        match pc {
            impact::CHECK => impact::check(self, h, &room, r),
            FRAME if animation => {
                // Keep each pixel step of the walking loop, but combine up to
                // three waits. Only fold the fixed tail of an ordinary swing,
                // never the damage checks, gameplay decisions or dialog waits.
                let budget = if r[14] == WALK_FRAME { 2 } else { 4 };
                if self.folded < budget
                    && !self.was_menu
                    && !self.holding
                    && room::resident(h, r[14] - 4)
                    && h.spi.backup_idle()
                    && shortcuts::foreground(&h.mem.bytes).is_some()
                    && (r[14] == WALK_FRAME
                        || room
                            .actor(floor.pointer())
                            .is_some_and(|p| p.action == ATTACK))
                {
                    self.folded += 1;
                    r[15] = r[14];
                }
            }
            LOG_PAUSE
                if shortcuts::foreground(&h.mem.bytes) == Some(true)
                    && room::resident(h, LOG_LOADED)
                    && h.spi.backup_idle() =>
            {
                // The two native wait functions share the same ABI. Finish
                // scrolling the passive battle log, omit only its extra hold.
                // Dialogs, item choices and recruitment retain every wait.
                r[15] = LOG_LOADED;
            }
            AWAIT
                if self.holding
                    && r[6] == floor.pointer()
                    && r[9] == floor.record()
                    && room.control(floor)
                    && room::resident(h, FRAME) =>
            {
                // Yield an idle display callback instead of polling keys.
                // Audio and the idle pose continue. The native inactivity
                // prompt cannot displace the player's tactical choice.
                r[0] = 15;
                r[14] = AWAIT;
                r[15] = FRAME;
            }
            FRAME
                if r[0] == 15
                    && r[6] == floor.pointer()
                    && r[9] == floor.record()
                    && room.control(floor)
                    && !room.map()
                    && shortcuts::foreground(&h.mem.bytes).is_some()
                    && h.spi.backup_idle()
                    && room::resident(h, END_INPUT)
                    && room::resident(h, END_LEADER)
                    && room::resident(h, DECIDED) =>
            {
                // The native input handler just declined this sample and is
                // about to wait again. Complete its return with no action.
                self.waiting = false;
                pending.0 = Some(Idle::Leaving(floor));
                self.batch = self.now;
                self.heartbeat = self.now.saturating_add(ENTRY);
                // A slow combatant may be denied this particular fractional
                // phase. Retain its deadline and poll the next native phase.
                self.retry = self.now.saturating_add(STEP / 4);
                r[0] = 1;
                r[15] = END_INPUT;
            }
            DECIDED
                if self.now < self.attack_ready
                    && r[4] == floor.pointer()
                    && room.current(r[4])
                    && room.actor(r[4]).is_some_and(|p| p.action == ATTACK)
                    && shortcuts::foreground(&h.mem.bytes).is_some()
                    && h.spi.backup_idle()
                    && room::resident(h, FRAME) =>
            {
                // Tap-to-attack and the native directional attack setting
                // also resolve here. Keep this one accepted action until
                // recovery; never turn a touch or a menu key into a new one.
                r[0] = 15;
                r[14] = DECIDED;
                r[15] = FRAME;
            }
            RECOVER | PLAN
                if (pc == RECOVER && r[14] == ENEMY_TICK)
                    || (pc == PLAN && r[14] == ENEMY_PLAN) =>
            {
                self.continue_attack(h, &room, r);
            }
            ALLY | ENEMY if r[0] != 0 => self.check_deadline(&room, r),
            EXECUTE => {
                if let Some(actor) = room.actor(r[0]) {
                    let wait =
                        matches!(r[14], ALLY_ACTION | ALLY_RETRY)
                            && actor.action == WALK
                            && self.actors.iter().enumerate().any(|(i, t)| {
                                t.intent.is_some_and(|p| room.walks_into(&actor, i, p))
                            });
                    if wait {
                        if let Some(dir) =
                            room.flank(&actor, room.location(floor.leader), &self.actors)
                        {
                            let at = room.action_offset(actor.index);
                            h.mem.store::<1>(at + 2, u32::from(dir));
                            self.on_action(actor, r[14]);
                            return;
                        }
                        // The ally chooses a normal wait. Keep the native
                        // resolver, including weather and end-of-action costs.
                        let at = room.action_offset(actor.index);
                        self.actors[actor.index].next = self.now.saturating_add(STEP);
                        h.mem.store::<2>(at, 1);
                        return;
                    }
                    if r[14] == ENEMY_ACTION
                        && room.current(r[0])
                        && !actor.leader
                        && self.start_attack(h, &room, &actor, r)
                    {
                        return;
                    }
                    self.on_action(actor, r[14]);
                }
            }
            _ => {}
        }
    }

    fn continue_attack(&mut self, h: &Hardware, room: &Room<'_>, r: &mut [u32; 16]) {
        let Some(actor) = room.actor(r[0]) else {
            return;
        };
        let timer = &mut self.actors[actor.index];
        let Some(intent) = timer.intent else { return };
        // Continue this actor's already rolled move with its original
        // facing. Resolve occupants and damage *after* the dodge.
        // No second status tick or second random decision.
        if actor.id == timer.id && room.current(r[0]) && room.intent(h, actor.index) == Some(intent)
        {
            timer.releasing |= r[15] == PLAN;
            r[0] = 0;
            r[15] = r[14];
        } else {
            timer.intent = None;
            timer.releasing = false;
        }
    }

    fn check_deadline(&mut self, room: &Room<'_>, r: &mut [u32; 16]) {
        let entity = if r[15] == ALLY { r[4] } else { r[8] };
        let Some(actor) = room.actor(entity) else {
            return;
        };
        if actor.leader || !room.current(entity) {
            return;
        }
        let timer = &mut self.actors[actor.index];
        // Never grant an action the native speed table has denied.
        // Suppress an early poll without editing the shared table.
        // An earlier actor can occupy the screen for many frames.
        // Eligibility uses the instant the decision began, so these
        // frames cannot make every opponent chain onto the same hit.
        if self.priority.is_some_and(|id| id != actor.id)
            || (timer.id == actor.id && self.batch < timer.next)
        {
            r[0] = 0;
        } else {
            if timer.id != actor.id {
                *timer = Timer {
                    id: actor.id,
                    ..Timer::default()
                };
            }
            timer.next = self.now.saturating_add(delay(STEP, actor.speed));
        }
    }

    fn start_attack(
        &mut self,
        h: &Hardware,
        room: &Room<'_>,
        actor: &Actor,
        r: &mut [u32; 16],
    ) -> bool {
        let timer = &mut self.actors[actor.index];
        if timer.releasing {
            timer.intent = None;
            timer.releasing = false;
        } else if actor.action == MOVE
            && let Some(intent) = room.intent(h, actor.index)
            && room::resident(h, PLAN)
            && room::resident(h, RECOVER)
        {
            // Leave the native command in its owner's record.
            // Its effects, targets and PP are not evaluated yet.
            timer.id = actor.id;
            timer.intent = Some(intent);
            timer.next = self.now.saturating_add(WINDUP);
            r[0] = 0;
            r[15] = r[14];
            return true;
        }
        false
    }
}
