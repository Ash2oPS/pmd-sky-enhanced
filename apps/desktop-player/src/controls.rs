//! Physical events become one stable DS sample per committed guest frame.
use sky_core::input::{InputError, Layout, Output, Phase, Pointer, Role, Router, Token};
use sky_nds::machine::{Machine, Stop};

#[cfg(test)]
mod tests;

const RIGHT: u16 = 16;
const LEFT: u16 = 32;
const UP: u16 = 64;
const DOWN: u16 = 128;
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
    #[cfg(windows)]
    retry: u8,
    stick: u16,
    buttons: Buttons,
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
    pads: [Pad; 4],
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

    fn reset(&mut self) {
        self.down = 0;
        self.keyboard = Buttons::default();
        self.pads = [Pad::default(); 4];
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
        let Some(i) = KEYS.iter().position(|&(code, _)| code == scan) else {
            return false;
        };
        if pressed {
            if lparam & (1 << 30) != 0 {
                return true;
            }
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
        let Some(pad) = self.pads.get_mut(index) else {
            return;
        };
        let Some((bits, x, y)) = state.filter(|_| self.focused) else {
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
        // A newly connected device must be neutral before it can confirm.
        if !pad.active {
            pad.active = next == 0;
            return;
        }
        pad.buttons.update(next);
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
                self.pad(i, report);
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

    pub fn sample(&mut self) -> Sample {
        let mut buttons = self.keyboard.sample();
        for pad in &mut self.pads {
            buttons |= pad.buttons.sample();
        }
        for pair in [LEFT | RIGHT, UP | DOWN] {
            if buttons & pair == pair {
                buttons &= !pair;
            }
        }
        Sample {
            buttons,
            point: self.tap.take().or(self.contact),
        }
    }

    /// Only call at a guest deadline. A suspended view cannot consume a step.
    pub fn step(&mut self, machine: &mut Machine, render: bool) -> Result<Option<Sample>, Stop> {
        if !self.focused || self.tokens == [None, None] {
            return Ok(None);
        }
        let input = self.sample();
        machine.frame(input.buttons, input.point, render)?;
        Ok(Some(input))
    }
}
