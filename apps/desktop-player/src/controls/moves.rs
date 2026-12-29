//! A single device owns the modifier and the first fresh face-button edge.
use sky_nds::machine::shortcuts::{Gesture, Layout};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Source {
    Keys,
    Pad(usize),
}

#[derive(Default)]
pub(super) struct Chords {
    shift: u8,
    digits: u8,
    owner: Option<Source>,
    xbox: bool,
    pending: Gesture,
}

impl Chords {
    pub fn used(&mut self, source: Source) {
        if self.owner.is_none() {
            self.xbox = source != Source::Keys;
        }
    }

    // Both Shift keys can be held. The number row uses physical positions
    // on AZERTY and QWERTY. A held key never gains an edge on auto-repeat.
    pub fn key(&mut self, scan: u16, pressed: bool, repeat: bool) -> bool {
        let bit = match scan {
            0x2a => 1,
            0x36 => 2,
            2..=5 => 1 << (scan - 2),
            _ => return false,
        };
        if pressed && repeat {
            return true;
        }
        let modifier = scan > 5;
        let was_held = self.shift != 0;
        let keys = if modifier {
            &mut self.shift
        } else {
            &mut self.digits
        };
        let fresh = pressed && *keys & bit == 0;
        if pressed {
            *keys |= bit;
        } else {
            *keys &= !bit;
        }
        let slot = (fresh && !modifier).then_some((scan - 2) as u8);
        self.update(Source::Keys, was_held, self.shift != 0, slot);
        true
    }

    pub fn update(&mut self, source: Source, previous: bool, held: bool, slot: Option<u8>) {
        if self.pending.cancelled || self.owner.is_some_and(|s| s != source) {
            return;
        }
        if !previous && held {
            self.used(source);
            self.owner = Some(source);
            self.pending.pressed = true;
        }
        if self.owner == Some(source) {
            self.pending.held = held;
            if held {
                self.pending.slot = self.pending.slot.or(slot);
            }
        }
    }

    pub fn disconnect(&mut self, index: usize) {
        if self.owner == Some(Source::Pad(index)) {
            self.pending = Gesture {
                cancelled: true,
                ..Gesture::default()
            };
        }
    }

    pub fn sample(&mut self) -> (Gesture, Layout) {
        let gesture = std::mem::take(&mut self.pending);
        self.pending.held = gesture.held;
        if !gesture.held {
            self.owner = None;
        }
        (
            gesture,
            if self.xbox {
                Layout::Xbox
            } else {
                Layout::Keyboard
            },
        )
    }
}
