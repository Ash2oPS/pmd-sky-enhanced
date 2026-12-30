//! One shortcut controller per local game, independent of the client layout.
use super::{Controls, Layout, Machine, Painter, Result, Token};
use sky_core::input::Phase;
use sky_desktop::painter::moves::{Anchor, Target, hit};
use sky_nds::{
    machine::shortcuts::{Gesture, Layer, Layout as Guide, Overlay, Shortcuts},
    video::diamond::Mode,
};
use std::time::{Duration, Instant};

pub(super) fn opacity(from: u8, opening: bool, elapsed: Duration) -> u8 {
    let (to, ms) = if opening { (255, 95) } else { (0, 85) };
    let t = elapsed.as_millis().min(ms as u128) as i32;
    let tail = (ms - t) * (ms - t);
    (to + (i32::from(from) - to) * tail / (ms * ms)) as u8
}

pub(super) struct Moves {
    pub(super) controller: Shortcuts,
    layer: Layer,
    guide: Guide,
    anchor: Anchor,
    pub(super) overlay: Option<Overlay>,
    capture: Option<(Token, Target)>,
    click: Option<Target>,
    pinned: bool,
    changed: Instant,
    from: u8,
    shown: u8,
}

impl Moves {
    pub fn new(machine: &Machine) -> Self {
        Self {
            controller: Shortcuts::new(machine),
            layer: Layer::default(),
            guide: Guide::Keyboard,
            anchor: Anchor::Lower,
            overlay: None,
            capture: None,
            click: None,
            pinned: false,
            changed: Instant::now(),
            from: 0,
            shown: 0,
        }
    }

    pub fn reset(&mut self) {
        self.controller.cancel();
        self.overlay = None;
        self.capture = None;
        self.click = None;
        self.pinned = false;
        self.shown = 0;
        self.from = 0;
    }

    pub fn dismiss(&mut self) -> bool {
        if self
            .overlay
            .is_some_and(|o| matches!(o.display.mode, Mode::Open | Mode::Refused(_)))
        {
            self.click = Some(Target::Dismiss);
            self.capture = None;
            return true;
        }
        false
    }

    pub fn pointer(&mut self, token: Token, layout: Layout, phase: Phase<(i32, i32)>) -> bool {
        let Some(o) = self.overlay else {
            return false;
        };
        let at = |p| {
            hit(
                layout,
                p,
                o.display.mode,
                self.guide,
                self.anchor,
                self.shown,
            )
        };
        match phase {
            Phase::Down(p) => {
                self.capture = at(p).map(|target| (token, target));
                self.capture.is_some()
            }
            _ => {
                let Some((source, target)) = self.capture else {
                    return false;
                };
                if token != source {
                    return false;
                }
                match phase {
                    Phase::Move(p) if at(p) == Some(target) => return true,
                    Phase::Up(p) if at(p) == Some(target) && self.click.is_none() => {
                        self.click = Some(target);
                    }
                    _ => {}
                }
                self.capture = None;
                true
            }
        }
    }

    fn combine(&mut self, mut g: Gesture) -> Gesture {
        let click = self.click.take();
        if g.cancelled || click == Some(Target::Dismiss) {
            self.pinned = false;
            return Gesture {
                cancelled: true,
                ..Gesture::default()
            };
        }
        if g.pressed {
            self.pinned = false;
        } else if click == Some(Target::Open) {
            self.pinned = true;
            g.pressed = true;
        }
        g.held |= self.pinned;
        if g.held
            && !g.pressed
            && let Some(Target::Slot(slot)) = click
        {
            g.slot = g.slot.or(Some(slot));
        }
        g
    }

    pub fn step(
        &mut self,
        machine: &mut Machine,
        inputs: &mut Controls,
        now: Instant,
        compact: bool,
        options: Option<&mut super::options::Options>,
    ) -> Result<()> {
        if !inputs.ready() {
            return Err("no current output".into());
        }
        let (sample, pad, guide) = inputs.sample_with_moves();
        let (x, y, dash) = inputs.sample_motion();
        self.controller.set_motion(x, y, dash);
        let gesture = self.combine(pad);
        self.controller.frame(
            machine,
            sample.buttons,
            sample.point,
            gesture,
            |machine, keys, point| match options {
                Some(menu) => menu.frame(machine, keys, point),
                None => machine.frame(keys, point, true),
            },
        )?;
        let next = self
            .controller
            .overlay()
            .filter(|o| self.layer.update(machine, o.display, guide));
        if sample.point.is_some() && next.is_some_and(|o| o.display.mode != Mode::Hint) {
            inputs.cancel_pointer();
        }
        if self.overlay.is_some_and(|o| o.display.mode == Mode::Hint)
            && next.is_some_and(|o| o.display.mode != Mode::Hint)
        {
            self.from = 0;
            self.changed = now;
        } else if self.overlay.is_some() != next.is_some() {
            self.from = self.alpha(now);
            self.changed = now;
        }
        if self.guide != guide || next != self.overlay {
            self.capture = None;
        }
        // Keep a passive battle log and the health bar readable. At native
        // 1x the full diamond would cover adjacent tiles, so borrow only the
        // other panel while choosing.
        if let Some(next) = next {
            let anchor = if compact && next.display.mode != Mode::Hint {
                Anchor::OtherPanel
            } else if sky_nds::machine::shortcuts::journal(machine)
                || (self.overlay.is_some() && self.anchor == Anchor::AboveLog)
            {
                Anchor::AboveLog
            } else {
                Anchor::Lower
            };
            if self.anchor != anchor {
                self.capture = None;
                self.anchor = anchor;
            }
        }
        if next.is_none_or(|o| matches!(o.display.mode, Mode::Selected(_))) {
            self.pinned = false;
        }
        self.guide = guide;
        self.overlay = next;
        Ok(())
    }

    fn alpha(&self, now: Instant) -> u8 {
        opacity(
            self.from,
            self.overlay.is_some(),
            now.saturating_duration_since(self.changed),
        )
    }

    pub fn draw(&mut self, painter: &mut Painter, now: Instant) {
        self.shown = self.alpha(now);
        painter.moves(&self.layer, self.anchor, self.shown);
    }
}

#[test]
fn enter_and_exit_are_bounded_and_can_reverse_midway() {
    for (opening, from, to, end) in [(true, 0, 255, 95), (false, 255, 0, 85)] {
        let value = |t| opacity(from, opening, Duration::from_millis(t));
        assert_eq!(value(0), from);
        assert_eq!(value(end), to);
        for t in 0..end {
            assert!(value(t + 1).abs_diff(to) <= value(t).abs_diff(to));
        }
        let middle = value(40);
        assert!((1..255).contains(&middle));
        assert_eq!(opacity(middle, !opening, Duration::ZERO), middle);
        assert_eq!(opacity(middle, !opening, Duration::MAX), from);
    }
}
