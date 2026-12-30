//! The pause sheet owns input until its closing frame. No guest step, audio
//! submission or save observation occurs while the sheet has control.
use super::{Displays, Event, Machine, Painter, Result, Token, View, Window, moves::Moves};
use sky_core::input::Phase;
use sky_desktop::painter::options::Target;
use sky_nds::selection::options::{Panel, Sheet};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::Instant,
};
#[cfg(test)]
mod tests;
mod visuals;
use visuals::{Outcome, Visuals};

const LIVE: &[u8] = b"dungeon.realtime=1\n";
const CLASSIC: &[u8] = b"dungeon.realtime=0\n";

pub(super) fn read(path: &Path) -> bool {
    let mut bytes = Vec::new();
    fs::File::open(path)
        .and_then(|file| file.take(32).read_to_end(&mut bytes))
        .is_ok()
        && bytes == LIVE
}

// Only an explicit change during a pause may replace this host preference.
// The temporary file is private to this process and outside all game slots.
pub(super) fn save(path: &Path, realtime: bool) -> io::Result<()> {
    let tmp = path.with_extension(format!("pending-{}", std::process::id()));
    let mut file = fs::File::create_new(&tmp)?;
    let result = file.write_all(if realtime { LIVE } else { CLASSIC });
    drop(file);
    let result = result.and_then(|()| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

struct Fade {
    start: Instant,
    from: u8,
    opening: bool,
}

impl Fade {
    fn alpha(&self, now: Instant) -> u8 {
        super::moves::opacity(
            self.from,
            self.opening,
            now.saturating_duration_since(self.start),
        )
    }
}

pub(super) struct Options {
    path: PathBuf,
    panel: Panel,
    visuals: Visuals,
    applied: bool,
    draft: bool,
    failed: bool,
    fade: Option<Fade>,
    capture: Option<(Token, Target)>,
    held: u16,
    dirty: bool,
    alpha: u8,
}

impl Options {
    fn new(machine: &Machine, root: &Path) -> Result<Self> {
        let path = root.join("desktop-options.v1");
        let applied = read(&path);
        Ok(Self {
            path,
            panel: Panel::new(machine).ok_or("missing options font")?,
            visuals: Visuals::new(machine, root),
            applied,
            draft: applied,
            failed: false,
            fade: None,
            capture: None,
            held: 0,
            dirty: false,
            alpha: 0,
        })
    }

    pub(super) fn cancel_contacts(&mut self) {
        self.capture = None;
        self.held = 0;
    }

    pub(super) fn draw(&self, painter: &mut Painter) {
        if self.alpha != 0 {
            painter.options(&self.panel, self.alpha);
        }
    }

    pub(super) fn frame(
        &mut self,
        machine: &mut Machine,
        keys: u16,
        touch: Option<(u8, u8)>,
    ) -> std::result::Result<(), sky_nds::machine::Stop> {
        self.visuals.frame(machine, keys, touch)
    }

    pub(super) fn overlay<'a>(&'a self, screens: super::Screens<'a>) -> super::Screens<'a> {
        self.visuals.overlay(screens)
    }

    fn pointer(&mut self, v: &View, phase: Phase<(i32, i32)>) -> Option<Target> {
        let open = self.fade.as_ref().map(|_| self.panel.sheet());
        let hit = |pt| v.painter.options_target(v.layout, pt, open);
        match phase {
            Phase::Down(p) => self.capture = hit(p).map(|t| (v.token, t)),
            Phase::Cancel => self.capture = None,
            Phase::Move(p) | Phase::Up(p) => {
                let (token, target) = self.capture?;
                if token != v.token || hit(p) != Some(target) {
                    self.capture = None;
                } else if matches!(phase, Phase::Up(_)) {
                    self.capture = None;
                    return Some(target);
                }
            }
        }
        None
    }

    // Both sticks and F1 close the sheet without applying. A keyboard repeat
    // after focus loss cannot commit, close the menu or reopen it.
    fn key(&self, code: isize, down: bool) -> Option<Target> {
        if !down || code & (1 << 30) != 0 {
            return None;
        }
        match (code >> 16) & 0x1ff {
            0x3b => Some(Target::Options),
            _ if self.fade.is_none() => None,
            0x148 => Some(Target::Up),
            0x150 => Some(Target::Down),
            0x14b => Some(Target::Previous),
            0x14d => Some(Target::Next),
            0x2d if matches!(self.panel.sheet(), Sheet::Visuals | Sheet::Packs) => {
                Some(Target::Source)
            }
            0x3e => Some(Target::Source),
            0x1c | 0x11c | 0x2c | 0x1e | 0x10 => Some(Target::Apply),
            0x01 | 0x2d | 0x30 => Some(Target::Cancel),
            _ => None,
        }
    }

    fn pad(&mut self, buttons: u16) -> Option<Target> {
        let edge = buttons & !self.held;
        self.held = buttons;
        match edge {
            1 => Some(Target::Apply),
            2 => Some(Target::Cancel),
            16 => Some(Target::Next),
            32 => Some(Target::Previous),
            64 => Some(Target::Up),
            128 => Some(Target::Down),
            1024 => Some(Target::Source),
            _ => None,
        }
    }

    fn redraw(&mut self, now: Instant) {
        let previous = self.panel.sheet();
        self.visuals.draw(&mut self.panel, self.draft, self.failed);
        if self.panel.sheet() != previous {
            self.capture = None;
            // A short fade on both entry and return without releasing the
            // guest pause or allowing a held button through to the next page.
            if let Some(fade) = &mut self.fade
                && fade.opening
            {
                fade.start = now;
                fade.from = self.alpha.min(140);
            }
        }
        self.dirty = true;
    }

    /// Return true on a change of input ownership, even if the setting
    /// itself did not change.
    fn act(&mut self, target: Target, now: Instant, owner: &Window) -> bool {
        self.capture = None;
        let opening = self.fade.as_ref().is_none_or(|fade| !fade.opening);
        if opening {
            if target != Target::Options {
                return false;
            }
            self.draft = self.applied;
            self.failed = false;
            self.visuals.open();
            self.redraw(now);
        } else {
            match self.visuals.command(
                target,
                |kind| owner.choose_art(kind),
                || owner.open_collab(),
            ) {
                Outcome::Stay => {
                    self.redraw(now);
                    return false;
                }
                Outcome::ToggleRhythm => {
                    self.draft = !self.draft;
                    self.failed = false;
                    self.redraw(now);
                    return false;
                }
                Outcome::Close(true) if self.draft != self.applied => {
                    if !self.failed && save(&self.path, self.draft).is_err() {
                        self.failed = true;
                        self.redraw(now);
                        return false;
                    }
                    self.applied = self.draft;
                }
                _ => {}
            }
        }
        self.fade = Some(Fade {
            start: now,
            from: self.alpha,
            opening,
        });
        self.held = 0;
        true
    }
}

impl Displays {
    pub(super) fn prepare(&mut self, machine: &Machine, root: &Path) -> Result<()> {
        let options = Options::new(machine, root)?;
        let mut moves = Moves::new(machine);
        moves.controller.set_realtime(options.applied);
        self.options = Some(options);
        self.moves = Some(moves);
        Ok(())
    }

    pub(super) fn paused(&self) -> bool {
        self.options.as_ref().is_some_and(|o| o.fade.is_some())
    }

    fn decide(&mut self, command: Target, now: Instant) {
        let owner = self
            .secondary
            .as_ref()
            .filter(|w| w.active())
            .unwrap_or(&self.primary);
        if let Some(menu) = &mut self.options
            && menu.act(command, now, owner)
        {
            self.inputs.reset();
            if let Some(moves) = &mut self.moves {
                moves.reset();
                moves.controller.set_realtime(menu.applied);
            }
        }
    }

    pub(super) fn intercept(&mut self, index: usize, event: Event) -> bool {
        let (Some(menu), Some(view)) = (&mut self.options, &self.views[index]) else {
            return false;
        };
        let captured = menu.capture.is_some();
        let command = match event {
            Event::Key(code, down) => menu.key(code, down),
            Event::Mouse(phase) => menu.pointer(view, phase),
            _ => None,
        };
        if let Some(target) = command {
            self.decide(target, Instant::now());
            return true;
        }
        menu.fade.is_some() || captured || menu.capture.is_some()
    }

    /// Called after polling, before any ordinary sample or root-menu exit.
    pub(super) fn pad_options(&mut self, machine: &Machine, now: Instant) -> bool {
        let chord = self.inputs.take_options();
        let disconnect = self.inputs.take_disconnect();
        let Some(menu) = &mut self.options else {
            return false;
        };
        let unsafe_to_resume = disconnect
            && menu.applied
            && self
                .moves
                .as_ref()
                .is_some_and(|moves| moves.controller.in_dungeon(machine));
        let command = if unsafe_to_resume {
            // A disconnect on the last frame of the closing fade must
            // reopen the menu. A decision still on screen stays intact.
            self.inputs.reset();
            menu.cancel_contacts();
            menu.fade
                .as_ref()
                .is_none_or(|f| !f.opening)
                .then_some(Target::Options)
        } else if chord {
            Some(Target::Options)
        } else if menu.fade.is_some() {
            menu.pad(self.inputs.sample().buttons)
        } else {
            None
        };
        if let Some(target) = command {
            self.decide(target, now);
        }
        self.paused()
    }

    pub(super) fn update_options(&mut self, now: Instant) -> bool {
        let Some(menu) = &mut self.options else {
            return false;
        };
        let prior = menu.visuals.phase();
        if menu.fade.as_ref().is_some_and(|f| f.opening) && menu.visuals.refresh() {
            if menu.visuals.phase() != prior {
                // A gesture begun on "Pause" may not resume an interrupted
                // link or confirm another operation on the same row.
                menu.capture = None;
            }
            menu.redraw(now);
        }
        let Some(fade) = &menu.fade else { return false };
        let alpha = fade.alpha(now);
        let changed = std::mem::take(&mut menu.dirty) || alpha != menu.alpha;
        menu.alpha = alpha;
        if alpha == 0 && !fade.opening {
            menu.fade = None;
            menu.cancel_contacts();
            // Drop input begun during the closing fade as well.
            self.inputs.reset();
        }
        changed
    }
}
