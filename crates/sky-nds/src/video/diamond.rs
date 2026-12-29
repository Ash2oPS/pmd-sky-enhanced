//! The move diamond occupies [1000,1920) x [540,1080) on the 1920 x 1080 stage.
//! Its bitmap can be reused until the slots, feedback or input layout change.
//! Opening and closing motion belong to the host.
use std::io::Write;

mod ink;
#[cfg(test)]
mod tests;
pub use crate::world::moves::Status;
use ink::{Canvas, Theme};

pub const WIDTH: usize = 920;
pub const HEIGHT: usize = 540;
pub const SLOT_WIDTH: usize = 380;
pub const SLOT_HEIGHT: usize = 142;
/// Local top-left coordinates in A, B, X, Y order on the Thor.
pub const POSITIONS: [(usize, usize); 4] = [(512, 178), (264, 338), (264, 18), (16, 178)];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Slot {
    /// Codes from the game's French face, padded with zeroes.
    pub name: [u8; 20],
    pub pp: u8,
    pub max_pp: u8,
    pub status: Status,
}

/// Feedback refers to a logical slot (0..4), independent of screen position.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Hint,
    Open,
    Selected(u8),
    Refused(u8),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Display {
    pub slots: [Slot; 4],
    pub mode: Mode,
}

type Font = [u16; 224 * 13];

/// Paint a straight-alpha ARGB layer with the live font. On failure discard it.
/// The caller owns the buffer. No part of it is retained between calls.
pub fn paint(pixels: &mut [u32], font: &Font, state: &Display) -> bool {
    draw(pixels, font, state, b"R2", b"ABXY", [0, 1, 2, 3])
}

/// Use the actual face positions of an Xbox controller.
pub fn paint_xbox(pixels: &mut [u32], font: &Font, state: &Display) -> bool {
    draw(pixels, font, state, b"RT", b"ABXY", [1, 0, 3, 2])
}

/// Use the French modifier and number-row labels on a keyboard.
pub fn paint_keyboard(pixels: &mut [u32], font: &Font, state: &Display) -> bool {
    draw(pixels, font, state, b"Maj", b"1234", [0, 1, 2, 3])
}

fn draw(
    pixels: &mut [u32],
    font: &Font,
    state: &Display,
    trigger: &[u8],
    keys: &[u8; 4],
    positions: [usize; 4],
) -> bool {
    if pixels.len() != WIDTH * HEIGHT {
        return false;
    }
    pixels.fill(0);
    let mut canvas = Canvas::new(pixels, font);
    let ok = match state.mode {
        Mode::Hint => {
            canvas.frame((450, 382), (432, 116), Theme::Blue);
            canvas.trigger((536, 440), trigger)
                && canvas.label((612, 413), b"Capacit\xe9s", 265, 10, WHITE)
        }
        Mode::Selected(4..) | Mode::Refused(4..) => false,
        _ => {
            canvas.trigger((454, 248), trigger)
                && state.slots.iter().enumerate().all(|(i, slot)| {
                    canvas.slot(POSITIONS[positions[i]], slot, keys[i], i as u8, state.mode)
                })
        }
    };
    if !ok {
        pixels.fill(0);
    }
    ok
}

const WHITE: u32 = 0xfffef8;
const MUTED: u32 = 0xa9b5c8;
const ICE: u32 = 0x44efe6;
const CORAL: u32 = 0xff907c;
const SUN: u32 = 0xffda52;

impl Canvas<'_> {
    fn slot(&mut self, pos: (usize, usize), slot: &Slot, key: u8, i: u8, mode: Mode) -> bool {
        let empty = slot.status == Status::Empty;
        let dry =
            slot.status == Status::Exhausted || (slot.status == Status::Ready && slot.pp == 0);
        let disabled = slot.status != Status::Ready || dry;
        let (theme, name_color) = if mode == Mode::Refused(i) {
            (Theme::Red, MUTED)
        } else if mode == Mode::Selected(i) {
            (Theme::Gold, SUN)
        } else if disabled {
            (Theme::Gray, MUTED)
        } else {
            (Theme::Blue, WHITE)
        };
        let (x, y) = pos;
        self.frame(pos, (SLOT_WIDTH, SLOT_HEIGHT), theme);
        if !self.badge((x + 65, y + 70), key, theme) {
            return false;
        }
        let start = x + 114;
        if empty {
            return self.label((start, y + 50), b"Vide", 248, 8, name_color);
        }
        let name = slot.name.split(|&v| v == 0).next().unwrap_or_default();
        // The approved caption accents the capital without changing the native label.
        let name = if name == b"Eclair" {
            b"\xc9clair"
        } else {
            name
        };
        if !self.label((start, y + 22), name, 240, 8, name_color) {
            return false;
        }
        let refused = mode == Mode::Refused(i);
        let reason: &[u8] = match slot.status {
            Status::Sealed => b"Scell\xe9e",
            Status::Linked => b"Li\xe9e (menu)",
            Status::Unavailable => b"Indisponible",
            _ if dry && refused => b"PP \xe9puis\xe9s",
            _ if refused => b"Indisponible",
            _ => b"",
        };
        if !reason.is_empty() && (refused || slot.pp > slot.max_pp || slot.max_pp == 0) {
            return self.label((start, y + 76), reason, 248, 8, CORAL);
        }
        let mut digits = [0; 7];
        let mut tail = &mut digits[..];
        if write!(tail, "{}/{}", slot.pp, slot.max_pp).is_err() {
            return false;
        }
        let n = 7 - tail.len();
        if !reason.is_empty() {
            return self.label((start, y + 81), reason, 138, 6, CORAL)
                && self.label((x + 266, y + 79), &digits[..n], 96, 7, MUTED);
        }
        let (pp, value) = match slot.pp {
            _ if dry => (CORAL, CORAL),
            1..=3 => (SUN, SUN),
            _ => (ICE, WHITE),
        };
        self.label((start, y + 79), b"PP", 60, 7, pp)
            && self.label((x + 182, y + 76), &digits[..n], 180, 8, value)
    }
}
