//! Physical events become one stable DS sample per committed guest frame.
use sky_core::input::{InputError, Layout, Output, Phase, Pointer, Role, Router, Token};
use sky_nds::machine::{
    Machine, Stop,
    shortcuts::{Gesture, Layout as Guide},
};

mod moves;
use moves::{Chords, Source};

#[cfg(test)]
mod tests;

const RIGHT: u16 = 16;
const LEFT: u16 = 32;
const UP: u16 = 64;
const DOWN: u16 = 128;
// XINPUT_GAMEPAD_LEFT_THUMB and XINPUT_GAMEPAD_RIGHT_THUMB. Neither
// isolated click is a DS key. Never assemble the chord across controllers.
const THUMBS: u16 = 0x0040 | 0x0080;
// In DS register bit order: A, B, Select, Start, right, left, up, down, R, L, X, Y.
const XINPUT: [u16; 12] = [
    0x1000, 0x2000, 0x20, 0x10, 8, 4, 1, 2, 0x200, 0x100, 0x4000, 0x8000,
];

// PC Set 1 scan codes, including the extended bit. Enter and Escape are
// aliases for the face buttons. Keep separate owners until both are lifted.
const KEYS: [(u16, u16); 15] = [
    (0x2c, 1),
    (0x2d, 2),
    (0x1e, 1024),
    (0x1f, 2048),
    (0x10, 512),
    (0x11, 256),
    (0x0e, 4),
    (0x39, 8),
    (0x14d, RIGHT),
    (0x14b, LEFT),
    (0x148, UP),
    (0x150, DOWN),
    (0x1c, 1),
    (0x11c, 1),
    (0x01, 2),
];

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Sample {
    pub buttons: u16,
    pub point: Option<(u8, u8)>,
}

#[derive(Clone, Copy, Default)]
struct Buttons {
    held: u16,
    sent: u16,
    pending: [u8; 12],
}

impl Buttons {
    fn update(&mut self, next: u16) {
        let mut edges = next & !self.held;
        self.held = next;
        while edges != 0 {
            let i = edges.trailing_zeros() as usize;
            // Bound input latency. Never create an unbounded queue on a stall.
            self.pending[i] = (self.pending[i] + 1).min(2);
            edges &= edges - 1;
        }
    }

    fn sample(&mut self) -> u16 {
        let mut bits = self.held;
        for (i, pending) in self.pending.iter_mut().enumerate() {
            if *pending == 0 {
                continue;
            }
            let bit = 1 << i;
            if self.sent & bit != 0 {
                // A second press needs one guest sample of release first.
                bits &= !bit;
            } else {
                bits |= bit;
                *pending -= 1;
            }
        }
        self.sent = bits;
        bits
    }
}

#[derive(Clone, Copy, Default)]
struct Pad {
    active: bool,
    trigger: bool,
    motion_ready: bool,
    dash_ready: bool,
    motion: (i8, i8),
    dash: bool,
    thumbs: bool,
    #[cfg(windows)]
    retry: u8,
    stick: u16,
    buttons: Buttons,
}

// XInput's recommended radial left-stick dead zone. Convert positive-up
// to screen Y before quantizing, including the asymmetrical i16 minimum.
fn motion_axes(x: i16, y: i16) -> (i8, i8) {
    const DEAD: f32 = 7849.;
    let (x, y) = (f32::from(x), -f32::from(y));
    let radius = (x * x + y * y).sqrt();
    if radius <= DEAD {
        return (0, 0);
    }
    let scale = 127. * ((radius - DEAD) / (32767. - DEAD)).min(1.) / radius;
    ((x * scale).round() as i8, (y * scale).round() as i8)
}

fn axis(v: i16, positive: u16, negative: u16, held: u16) -> u16 {
    let bit = if v >= 0 { positive } else { negative };
    let threshold = if held & bit == 0 { 18022 } else { 11469 };
    if v.unsigned_abs() >= threshold {
        bit
    } else {
        0
    }
}

/// One foreground input domain. Tokens are issued by the same layout used
/// for drawing. Loss of focus cancels all buffered events, not just holds.
#[derive(Default)]
pub struct Controls {
    focused: bool,
    router: Router,
    tokens: [Option<Token>; 2],
    down: u16,
    keyboard: Buttons,
    dash_key: bool,
    dash_tap: bool,
    chords: Chords,
    pads: [Pad; 4],
    active_pad: Option<usize>,
    unplugged: bool,
    options: bool,
    contact: Option<(u8, u8)>,
    tap: Option<(u8, u8)>,
}

impl Controls {
    pub fn attach(&mut self, output: Output, layout: Layout) -> Result<Token, InputError> {
        let token = self.router.attach(output, layout)?;
        self.tokens[output as usize] = Some(token);
        Ok(token)
    }

    pub fn detach(&mut self, token: Token) -> Result<(), InputError> {
        self.router.detach(token)?;
        for current in &mut self.tokens {
            if *current == Some(token) {
                *current = None;
            }
        }
        self.reset();
        Ok(())
    }

    /// Cancel held and buffered input without changing focus or detaching
    /// either display. Re-arm each controller on its next neutral packet.
    pub fn reset(&mut self) {
        self.chords = Chords::default();
        self.down = 0;
        self.keyboard = Buttons::default();
        self.dash_key = false;
        self.dash_tap = false;
        self.pads = [Pad::default(); 4];
        self.unplugged = false;
        self.options = false;
        self.cancel_pointer();
    }

    /// A native drag that started before the diamond opened must not turn
    /// back into a stylus tap when the modifier is released.
    pub fn cancel_pointer(&mut self) {
        self.contact = None;
        self.tap = None;
        for token in self.tokens.into_iter().flatten() {
            let _ = self.router.cancel(token, None);
        }
    }

    pub fn focus(&mut self, focused: bool) {
        self.focused = focused;
        if !focused {
            self.reset();
        }
    }

    /// Bits 16..24 and 30 from the Windows key message. Key repeats after a
    /// focus change are not new presses, even if the original down was lost.
    pub fn key(&mut self, token: Token, lparam: isize, pressed: bool) -> bool {
        if !self.focused || !self.tokens.contains(&Some(token)) {
            return false;
        }
        let scan = ((lparam >> 16) & 0x1ff) as u16;
        let repeat = lparam & (1 << 30) != 0;
        // Physical C is free on both layouts. Space still means Start.
        if scan == 0x2e {
            if !pressed || !repeat {
                if pressed && !self.dash_key {
                    self.active_pad = None;
                    self.chords.used(Source::Keys);
                    self.dash_tap = true;
                }
                self.dash_key = pressed;
            }
            return true;
        }
        if self.chords.key(scan, pressed, repeat) {
            if pressed && !repeat {
                self.active_pad = None;
            }
            return true;
        }
        let Some(i) = KEYS.iter().position(|&(code, _)| code == scan) else {
            return false;
        };
        if pressed {
            if repeat {
                return true;
            }
            self.active_pad = None;
            self.chords.used(Source::Keys);
            self.down |= 1 << i;
        } else {
            self.down &= !(1 << i);
        }
        let mut mask = 0;
        for (i, (_, bit)) in KEYS.iter().enumerate() {
            if self.down & (1 << i) != 0 {
                mask |= bit;
            }
        }
        self.keyboard.update(mask);
        true
    }

    /// One XInput report. Disconnection also cancels a tap not yet sampled.
    pub fn pad(&mut self, index: usize, state: Option<(u16, i16, i16)>) {
        self.pad_rt(index, state.map(|(bits, x, y)| (bits, x, y, 0)));
    }

    pub fn pad_rt(&mut self, index: usize, state: Option<(u16, i16, i16, u8)>) {
        self.report(index, state.map(|(bits, x, y, rt)| (bits, x, y, rt, 0)));
    }

    fn report(&mut self, index: usize, state: Option<(u16, i16, i16, u8, u8)>) {
        let Some(pad) = self.pads.get_mut(index) else {
            return;
        };
        let Some((bits, x, y, pressure, left)) = state.filter(|_| self.focused) else {
            self.chords.disconnect(index);
            if self.focused && self.active_pad == Some(index) {
                self.unplugged = true;
                self.active_pad = None;
            }
            *pad = Pad::default();
            return;
        };
        let mut buttons = 0;
        for (i, flag) in XINPUT.into_iter().enumerate() {
            if bits & flag != 0 {
                buttons |= 1 << i;
            }
        }
        pad.stick = axis(x, RIGHT, LEFT, pad.stick) | axis(y, UP, DOWN, pad.stick);
        let next = buttons | pad.stick;
        // Match the Android thresholds on XInput's 0..=255 trigger range.
        let held = pressure >= if pad.trigger { 115 } else { 166 };
        let previous = std::mem::replace(&mut pad.trigger, held);
        let motion = motion_axes(x, y);
        let dash = left >= if pad.dash { 115 } else { 166 };
        // A partly deflected stick may be neutral for DS buttons. Rearm
        // the additional channels independently of the original controls.
        pad.motion_ready |= motion == (0, 0);
        pad.dash_ready |= left < 115;
        // A newly connected device must be neutral before it can confirm.
        if !pad.active {
            pad.active = next == 0 && !held && bits & THUMBS == 0;
            return;
        }
        let thumbs = bits & THUMBS == THUMBS;
        let pause = thumbs && !pad.thumbs;
        pad.thumbs = thumbs;
        self.options |= pause;
        let edges = next & !pad.buttons.held;
        let moved = pad.motion_ready && motion != (0, 0) && motion != pad.motion;
        let dashed = pad.dash_ready && dash && !pad.dash;
        if edges != 0 || held && !previous || pause || moved || dashed {
            self.active_pad = Some(index);
        }
        if pad.motion_ready {
            pad.motion = motion;
        }
        pad.dash = pad.dash_ready && dash;
        if edges != 0 {
            self.chords.used(Source::Pad(index));
        }
        let slot = [1, 2, 1024, 2048].iter().position(|bit| edges & bit != 0);
        self.chords
            .update(Source::Pad(index), previous, held, slot.map(|i| i as u8));
        pad.buttons.update(next);
    }

    /// The last source survives an input reset. Losing it during a modal
    /// pause still matters when control returns to a live dungeon.
    pub fn using_mouse(&mut self) {
        self.active_pad = None;
    }

    pub fn take_options(&mut self) -> bool {
        std::mem::take(&mut self.options)
    }

    pub fn take_disconnect(&mut self) -> bool {
        std::mem::take(&mut self.unplugged)
    }

    #[cfg(windows)]
    pub fn poll_pads(&mut self) {
        if self.focused {
            for i in 0..4 {
                if self.pads[i].retry > 0 {
                    self.pads[i].retry -= 1;
                    continue;
                }
                let report = crate::xinput::state(i as u32);
                self.report(i, report);
                if report.is_none() {
                    self.pads[i].retry = 59;
                }
            }
        }
    }

    pub fn pointer(
        &mut self,
        token: Token,
        pointer: Pointer,
        phase: Phase<(i32, i32)>,
    ) -> Result<(), InputError> {
        if !self.focused {
            return Ok(());
        }
        if let Some(touch) = self.router.route(token, pointer, phase)?
            && touch.role == Role::Info
        {
            match touch.phase {
                Phase::Down(p) => {
                    self.tap = Some(p);
                    self.contact = Some(p);
                }
                Phase::Move(p) => self.contact = Some(p),
                Phase::Up(_) => self.contact = None,
                Phase::Cancel => {
                    self.tap = None;
                    self.contact = None;
                }
            }
        }
        Ok(())
    }

    /// Only a new B/Escape press can leave the verified native root.
    pub fn back_pressed(&self) -> bool {
        self.focused
            && (self.keyboard.pending[1] > 0
                || self.pads.iter().any(|pad| pad.buttons.pending[1] > 0))
    }

    pub fn sample(&mut self) -> Sample {
        self.sample_with_moves().0
    }

    /// Sample alongside the DS word. Never combine X and Y across devices.
    pub fn sample_motion(&mut self) -> (i8, i8, bool) {
        let mut best = 0;
        let mut axes = (0, 0);
        let mut dash = std::mem::take(&mut self.dash_tap) || self.dash_key;
        for pad in &self.pads {
            let (x, y) = pad.motion;
            let length = i32::from(x).pow(2) + i32::from(y).pow(2);
            if length > best {
                best = length;
                axes = pad.motion;
            }
            dash |= pad.dash;
        }
        (axes.0, axes.1, dash)
    }

    /// Keep a shortcut and its ordinary DS sample on the same guest step.
    pub fn sample_with_moves(&mut self) -> (Sample, Gesture, Guide) {
        let mut buttons = self.keyboard.sample();
        for pad in &mut self.pads {
            buttons |= pad.buttons.sample();
        }
        for pair in [LEFT | RIGHT, UP | DOWN] {
            if buttons & pair == pair {
                buttons &= !pair;
            }
        }
        let sample = Sample {
            buttons,
            point: self.tap.take().or(self.contact),
        };
        let (gesture, guide) = self.chords.sample();
        (sample, gesture, guide)
    }

    /// Only call at a guest deadline. A suspended view cannot consume a step.
    pub fn step(&mut self, machine: &mut Machine, render: bool) -> Result<Option<Sample>, Stop> {
        if !self.ready() {
            return Ok(None);
        }
        let input = self.sample();
        machine.frame(input.buttons, input.point, render)?;
        Ok(Some(input))
    }

    pub fn ready(&self) -> bool {
        self.focused && self.tokens != [None, None]
    }
}
