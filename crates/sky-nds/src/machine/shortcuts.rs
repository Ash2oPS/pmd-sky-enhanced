//! A choice is a short-lived request to the native dungeon controller.
//! Nothing queues across turns, menus, focus changes or guest sessions.
#![forbid(unsafe_code)]

use super::{Machine, Stop, realtime};
#[cfg(test)]
mod tests;
use crate::{
    boot::{MAIN, half, word},
    video::diamond::{self, Display, Mode, Status},
    world::{
        letters::Letters,
        moves::{Catalog, Leader},
    },
};

const FACES: u16 = 1 | 2 | 1024 | 2048;
const DIRECTIONS: u16 = 16 | 32 | 64 | 128;
const SET_MOVE: u16 = 512 | 1;

/// Only fresh edges from the same input device form a shortcut. Raw DS
/// buttons still travel separately for the original controls outside a turn.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Gesture {
    pub pressed: bool,
    pub held: bool,
    pub slot: Option<u8>,
    pub cancelled: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layout {
    Thor,
    Xbox,
    Keyboard,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Overlay {
    pub display: Display,
}

impl Overlay {
    fn new(leader: Leader, mode: Mode) -> Self {
        Self {
            display: Display {
                mode,
                slots: leader.slots.map(|s| diamond::Slot {
                    name: s.name,
                    pp: s.pp,
                    max_pp: s.max_pp,
                    status: s.status,
                }),
            },
        }
    }
}

/// One reusable straight-alpha ARGB layer per display owner.
pub struct Layer {
    image: Box<[u32]>,
    last: Option<(Display, Layout)>,
    pub revision: u32,
}

impl Default for Layer {
    fn default() -> Self {
        Self {
            image: vec![0; diamond::WIDTH * diamond::HEIGHT].into_boxed_slice(),
            last: None,
            revision: 0,
        }
    }
}

impl Layer {
    pub fn pixels(&self) -> &[u32] {
        &self.image
    }

    pub fn update(&mut self, machine: &Machine, display: Display, layout: Layout) -> bool {
        if self.last == Some((display, layout)) {
            return true;
        }
        let Some(face) = Letters::read(&machine.hw.mem.bytes) else {
            return false;
        };
        let mut font = [0; 224 * 13];
        face.rows(&mut font);
        let painter = match layout {
            Layout::Thor => diamond::paint,
            Layout::Xbox => diamond::paint_xbox,
            Layout::Keyboard => diamond::paint_keyboard,
        };
        self.last = None;
        if !painter(&mut self.image, &font, &display) {
            return false;
        }
        self.last = Some((display, layout));
        self.revision = self.revision.wrapping_add(1).max(1);
        true
    }
}

/// The optional layer is deliberately outside Machine. Stock, disabled and
/// replay paths continue to use Machine::frame with the original DS sample.
pub struct Shortcuts {
    catalog: Option<Catalog>,
    motion: realtime::Stick,
    clock: Option<Box<realtime::Clock>>,
    armed: Option<Leader>,
    captured: u16,
    contact: bool,
    feedback: u8,
    resume: bool,
    hint: u8,
    overlay: Option<Overlay>,
}

// Never leave an enabled scheduler on an unwrapped Machine if a host
// callback unwinds. The two-part return of an idle decision stays in Core.
struct LiveStep<'a>(&'a mut Machine);

impl Drop for LiveStep<'_> {
    fn drop(&mut self) {
        self.0.a.clock = None;
    }
}

impl Shortcuts {
    pub fn new(machine: &Machine) -> Self {
        Self {
            catalog: Catalog::new(&machine.hw.cart.bytes),
            motion: realtime::Stick::default(),
            clock: None,
            armed: None,
            captured: 0,
            contact: false,
            feedback: 0,
            resume: false,
            hint: 150,
            overlay: None,
        }
    }

    pub fn overlay(&self) -> Option<Overlay> {
        self.overlay
    }

    /// One normalized sample, consumed once. Positive Y points down the screen.
    /// Ordinary DS keys remain available to menus and to the classic mode.
    pub fn set_motion(&mut self, x: i8, y: i8, dash: bool) {
        self.motion = realtime::Stick { x, y, dash };
    }

    #[cfg(test)]
    pub(super) fn charge(&self) -> Option<(u16, u64)> {
        self.clock.as_ref()?.charging()
    }

    #[cfg(test)]
    pub(super) fn center(&self, index: usize, id: u16) -> Option<(i32, i32)> {
        self.clock.as_ref()?.pixel(index, id)
    }

    /// Session preference, independent of the save slot and display layout.
    pub fn set_realtime(&mut self, enabled: bool) {
        if self.clock.is_some() != enabled {
            self.cancel();
            self.clock = enabled.then(Box::default);
        }
    }

    /// Keep a controller disconnect safe even during an action or a menu.
    pub fn in_dungeon(&self, machine: &Machine) -> bool {
        realtime::in_dungeon(machine)
    }

    /// The caller also cancels its own key and pointer sources on focus loss.
    pub fn cancel(&mut self) {
        self.motion = realtime::Stick::default();
        if let Some(clock) = &mut self.clock {
            clock.cancel();
        }
        self.close();
        self.captured = 0;
        self.contact = false;
    }

    /// Advance exactly once. A shortcut never spins the guest through a menu.
    pub fn frame(
        &mut self,
        machine: &mut Machine,
        keys: u16,
        point: Option<(u8, u8)>,
        gesture: Gesture,
        advance: impl FnOnce(&mut Machine, u16, Option<(u8, u8)>) -> Result<(), Stop>,
    ) -> Result<(), Stop> {
        let stick = std::mem::take(&mut self.motion);
        let Some(mut clock) = self.clock.take() else {
            return self.step(machine, keys, point, gesture, advance);
        };
        // A trigger may cross a menu, a floor transition or an animation.
        // Reopen only its panel, never the previous button or confirmation.
        let held = gesture.held && !gesture.cancelled && !gesture.pressed;
        if held && self.armed.is_none() {
            self.resume = true;
        }
        let reopens = held && self.feedback == 0 && keys & FACES == 0 && gesture.slot.is_none();
        let paused =
            (self.armed.is_some() || gesture.pressed || reopens) && self.turn(machine).is_some();
        let capture = gesture.cancelled
            || gesture.pressed
            || gesture.held
            || gesture.slot.is_some()
            || self.armed.is_some()
            || point.is_some();
        clock.sample(stick, capture);
        let keys = clock.prepare(machine, keys, paused);
        machine.a.clock = Some(clock);
        let frame = LiveStep(machine);
        let result = self.step(frame.0, keys, point, gesture, |m, k, p| {
            if let Some(clock) = m.a.clock.as_mut() {
                clock.command(k, p.is_some());
            }
            advance(m, k, p)
        });
        self.clock = frame.0.a.clock.take();
        result
    }

    fn step(
        &mut self,
        machine: &mut Machine,
        keys: u16,
        point: Option<(u8, u8)>,
        gesture: Gesture,
        advance: impl FnOnce(&mut Machine, u16, Option<(u8, u8)>) -> Result<(), Stop>,
    ) -> Result<(), Stop> {
        // The other surface can still report a held stylus when the
        // modifier is released. Require a lift, just like a captured key.
        self.contact = point.is_some()
            && (self.contact
                || self.armed.is_some()
                || (gesture.held || gesture.pressed || gesture.cancelled)
                    && floor_context(&machine.hw.mem.bytes));
        let point = point.filter(|_| !self.contact);
        self.captured &= keys;
        let native = keys & !self.captured;
        if gesture.cancelled {
            let swallowed = self.armed.is_some() || floor_context(&machine.hw.mem.bytes);
            self.close();
            if swallowed {
                self.captured |= keys & (FACES | DIRECTIONS);
                return advance(machine, 0, None);
            }
            return advance(machine, native, point);
        }

        // The player can keep holding R2 for another turn. Never buffer a
        // second choice, even if a face button is still down after the impact.
        if !gesture.held || gesture.pressed || !floor_context(&machine.hw.mem.bytes) {
            self.resume = false;
        }
        let resume = self.resume
            && self.feedback == 0
            && keys & FACES == 0
            && gesture.slot.is_none()
            && self.turn(machine).is_some();
        if self.armed.is_none() && !gesture.pressed && !resume {
            // R2 held across a turn cannot spill a face button into the next
            // turn. After release the captured buttons must also return up.
            if (gesture.held || gesture.slot.is_some()) && floor_context(&machine.hw.mem.bytes) {
                self.captured |= keys & (FACES | DIRECTIONS);
            }
            if self.feedback > 0 {
                self.feedback -= 1;
                if self.feedback == 0 {
                    self.overlay = None;
                }
            } else if self.hint > 0 {
                self.overlay = if keys == 0
                    && point.is_none()
                    && self.turn(machine).is_some()
                    && !journal(machine)
                {
                    self.hint -= 1;
                    Some(Overlay {
                        display: Display::default(),
                    })
                } else {
                    None
                };
            } else {
                self.overlay = None;
            }
            return advance(machine, native & !self.captured, point);
        }
        let Some(leader) = self.turn(machine) else {
            // A new press in a menu belongs to that menu. A gesture that
            // started on the floor can never confirm a newly opened window.
            let owned = self.armed.is_some() || floor_context(&machine.hw.mem.bytes);
            self.close();
            if owned {
                self.captured |= keys & (FACES | DIRECTIONS);
                return advance(machine, 0, None);
            }
            return advance(machine, native, point);
        };
        self.captured |= keys & (FACES | DIRECTIONS);
        if self.armed.is_none() {
            self.resume = false;
            self.hint = 0;
            self.armed = Some(leader);
            self.feedback = 0;
        }
        if self.armed != Some(leader) || (!gesture.held && gesture.slot.is_none()) {
            self.close();
            return advance(machine, 0, None);
        }
        self.feedback = self.feedback.saturating_sub(1);
        if let Some(i) = gesture.slot.filter(|&s| s < 4) {
            if leader.slots[i as usize].status != Status::Ready {
                self.feedback = 36;
                self.overlay = Some(Overlay::new(leader, Mode::Refused(i)));
            } else {
                self.armed = None;
                let choice = Choice::new(machine, leader, i);
                let result = advance(choice.machine, SET_MOVE, None);
                let accepted = choice.accepted();
                drop(choice);
                if result.is_ok() && accepted {
                    self.feedback = 7;
                    self.resume = gesture.held;
                    self.overlay = Some(Overlay::new(leader, Mode::Selected(i)));
                } else {
                    self.close();
                }
                return result;
            }
        }
        if self.feedback == 0 {
            self.overlay = Some(Overlay::new(leader, Mode::Open));
        }
        advance(machine, 0, None)
    }

    fn close(&mut self) {
        self.resume = false;
        self.armed = None;
        self.overlay = None;
        self.feedback = 0;
    }

    fn turn(&self, machine: &Machine) -> Option<Leader> {
        let ram = &machine.hw.mem.bytes;
        let catalog = self.catalog.as_ref()?;
        if !machine.save_idle() || !floor_context(ram) {
            return None;
        }
        let leader = catalog.read(ram)?;
        let base = (word(ram, SCENE) - MAIN) as usize;
        let d = &ram[base..];
        let index = usize::from(leader.actor);
        // The camera also follows a non-acting leader during other actors'
        // turns. Require the active actor, no committed action and no map.
        if word(d, 0xc4) != word(ram, SCENE) + (ENTITIES + index * 184) as u32
            || half(d, INFO + index * STRIDE + ACTION) != 0
            || d[CAMERA + 0x20] != 3
            || d[CAMERA + 0x2d] != 0
            || d[CAMERA + 0x35] != 0
        {
            return None;
        }
        Some(leader)
    }
}

const SCENE: usize = 0x354138;
const CAMERA: usize = 0x1a21c;
const INFO: usize = 0x7f4;
const ENTITIES: usize = 0x12dcc;
const STRIDE: usize = 0x240;
const ACTION: usize = 0x4a;
const SELECTED: usize = 0x54;
const MOVES: usize = 0x124;
const FAVORITE: u8 = 8;

fn floor_context(ram: &[u8]) -> bool {
    foreground(ram).is_some()
}

/// The passive log is the only window that may share the screen with a choice.
pub fn journal(machine: &Machine) -> bool {
    foreground(&machine.hw.mem.bytes) == Some(true)
}

pub(super) fn foreground(ram: &[u8]) -> Option<bool> {
    if word(ram, 0xafad4) != 14 {
        return None;
    }
    let base = word(ram, SCENE);
    if word(ram, SCENE + 4) != base || !(0x0209_0000..0x022d_cb80).contains(&base) {
        return None;
    }
    // An ordinary scrolling battle message is not a decision. A menu,
    // a prompt, or even a window being built/retired keeps the original keys.
    let mut log = false;
    for w in ram[0x2a921c..][..20 * 0xe0].as_chunks::<0xe0>().0 {
        if w[0xb6] == 0 || w[8] == 1 {
            continue;
        }
        if log
            || w[8] != 0
            || word(w, 0) != 0x0203_0568
            || w[4..8] != [2, 17, 28, 5]
            || w[9] != 0xfd
            || w[0xb6] != 2
        {
            return None;
        }
        log = true;
    }
    Some(log)
}

/// L+A resolves the shortcut synchronously on this cartridge. Lend it the
/// selected bit for exactly one guest step. Restore only that bit, retaining
/// every update made by the native resolver, including its last-move flag.
/// The reservation ends before a storage observer or a host can see the turn.
struct Choice<'a> {
    machine: &'a mut Machine,
    leader: Leader,
    base: usize,
    offset: usize,
    slot: u8,
}

impl<'a> Choice<'a> {
    fn new(machine: &'a mut Machine, leader: Leader, slot: u8) -> Self {
        let base = (word(&machine.hw.mem.bytes, SCENE) - MAIN) as usize;
        let offset = base + INFO + STRIDE * usize::from(leader.actor);
        let mem = &mut machine.hw.mem;
        for (i, s) in leader.slots.iter().enumerate() {
            let at = offset + MOVES + 8 * i;
            if s.set != (i == usize::from(slot)) {
                mem.store::<1>(at, u32::from(mem.bytes[at] ^ FAVORITE));
            }
        }
        Self {
            machine,
            leader,
            base,
            offset,
            slot,
        }
    }
    fn current(&self) -> bool {
        let r = &self.machine.hw.mem.bytes;
        word(r, SCENE) == MAIN + self.base as u32
            && half(
                r,
                self.base + ENTITIES + 184 * usize::from(self.leader.actor) + 0x26,
            ) == self.leader.id
    }
    fn accepted(&self) -> bool {
        let r = &self.machine.hw.mem.bytes;
        self.current()
            && half(r, self.offset + ACTION) == 20
            && r[self.offset + SELECTED] == self.slot
    }
}

impl Drop for Choice<'_> {
    fn drop(&mut self) {
        if !self.current() {
            return;
        }
        let mem = &mut self.machine.hw.mem;
        for (i, s) in self.leader.slots.iter().enumerate() {
            let at = self.offset + MOVES + 8 * i;
            if s.set != (i == usize::from(self.slot))
                && half(&mem.bytes, at + 4) == s.id
                && s.set != (mem.bytes[at] & FAVORITE != 0)
            {
                mem.store::<1>(at, u32::from(mem.bytes[at] ^ FAVORITE));
            }
        }
    }
}
