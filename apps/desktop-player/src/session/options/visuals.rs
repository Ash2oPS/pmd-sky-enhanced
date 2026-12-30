//! The paused sheet owns a draft. Installation, game preferences and the
//! renderer all have separate lifetimes. No game slot is opened here.
use super::{Machine, Panel, Path, Target};
use crate::win::ArtFile;
use sky_art::{
    Manager, Phase, Snapshot,
    render::{Bundle, Forms, Portraits},
};
use sky_nds::{
    machine::Stop,
    selection::options::{Sheet, Transfer},
    video::presentation::DisplayList,
};
use std::{fs::File, io};

mod actions;
mod draw;
#[cfg(test)]
mod tests;

const PER_PAGE: usize = 5;

pub(super) struct Visuals {
    manager: Manager,
    forms: Forms,
    seen: u64,
    drawing: Option<Box<Drawing>>,
    menu: Menu,
}

struct Drawing {
    stage: DisplayList,
    art: Portraits,
}

/// Only once a fully checked generation is available, at a guest frame
/// boundary, may the renderer start to use it. The original path retains
/// no presentation atlas and never needs to examine a scene.
impl Visuals {
    pub(super) fn new(machine: &Machine, root: &Path) -> Self {
        let forms = Forms::from_machine(machine);
        let manager = Manager::new(root, forms.clone());
        Self {
            menu: Menu::new(manager.snapshot()),
            manager,
            forms,
            seen: 0,
            drawing: None,
        }
    }

    pub(super) fn frame(
        &mut self,
        machine: &mut Machine,
        keys: u16,
        touch: Option<(u8, u8)>,
    ) -> Result<(), Stop> {
        if let Some(active) = self.manager.active(&mut self.seen) {
            self.drawing = if active.bundle.is_some() && (active.faces != 0 || active.sprites) {
                let mut stage = self.drawing.take().map(|d| d.stage).unwrap_or_default();
                stage.discontinuity();
                let art = Bundle::apply(
                    active.bundle.as_ref(),
                    &self.forms,
                    active.faces,
                    active.sprites,
                    &mut stage,
                );
                Some(Box::new(Drawing { stage, art }))
            } else {
                None
            };
        }
        match &mut self.drawing {
            Some(d) => d.art.frame(machine, keys, touch, &mut d.stage, None),
            None => machine.frame(keys, touch, true),
        }
    }

    pub(super) fn overlay<'a>(&'a self, screens: (&'a [u32], &'a [u32])) -> (&'a [u32], &'a [u32]) {
        match &self.drawing {
            Some(d) => d.art.overlay(screens),
            None => screens,
        }
    }

    pub(super) fn open(&mut self) {
        // A background import should be announced once, even if the player
        // returned to the dungeon while the archive was being processed.
        self.menu.refresh(self.manager.snapshot());
        let fresh = self.menu.fresh;
        self.menu = Menu::new(self.menu.state);
        self.menu.fresh = fresh;
    }

    pub(super) fn refresh(&mut self) -> bool {
        self.menu.refresh(self.manager.snapshot())
    }

    pub(super) fn phase(&self) -> Phase {
        self.menu.state.phase
    }

    pub(super) fn draw(&self, panel: &mut Panel, realtime: bool, failed: bool) {
        self.menu
            .draw(panel, realtime, failed, |i| self.manager.credit_line(i));
    }

    pub(super) fn command(
        &mut self,
        target: Target,
        choose: impl FnOnce(ArtFile) -> io::Result<Option<File>>,
        browse: impl FnOnce() -> io::Result<()>,
    ) -> Outcome {
        let m = &mut self.menu;
        // A press that began before completion must not activate a control
        // that appeared at the same position while the mouse was held.
        let prior = (m.sheet, m.focus, m.state.phase);
        m.refresh(self.manager.snapshot());
        if target != Target::Options && prior != (m.sheet, m.focus, m.state.phase) {
            return Outcome::Stay;
        }
        let action = match m.action(target) {
            // An installed local pack has no online address. Ask for its
            // replacement through the same bounded picker as a fresh pack.
            Action::Update if !self.manager.start() => Action::Install(ArtFile::Pack),
            other => other,
        };
        match action {
            Action::Host(result) => return result,
            Action::Stay => {}
            Action::Browse => {
                m.browser_error = browse().is_err();
                if !m.browser_error {
                    m.focus = 4;
                    m.file_error = false;
                }
            }
            Action::Install(kind) => {
                m.file_error = false;
                match choose(kind) {
                    Ok(Some(file)) => match kind {
                        ArtFile::Pack => self.manager.install(file),
                        ArtFile::Zip => self.manager.install_zip(file),
                    },
                    Ok(None) => return Outcome::Stay,
                    Err(_) => {
                        m.file_error = true;
                        return Outcome::Stay;
                    }
                }
                m.refresh(self.manager.snapshot());
                m.progress();
            }
            Action::Update => {
                m.file_error = false;
                m.refresh(self.manager.snapshot());
                m.progress();
            }
            Action::Pause => self.manager.pause(),
            Action::Resume => self.manager.resume(),
            Action::Cancel => {
                self.manager.cancel();
                m.back_from_transfer();
            }
            Action::Apply => {
                if (m.faces, m.sprites) == (m.state.faces, m.state.sprites) {
                    m.open(Sheet::Main, 5);
                } else if self.manager.apply(m.faces, m.sprites) {
                    m.pending = true;
                } else {
                    m.setting_error = true;
                }
            }
        }
        m.refresh(self.manager.snapshot());
        Outcome::Stay
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    Stay,
    ToggleRhythm,
    Close(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Stay,
    Host(Outcome),
    Browse,
    Install(ArtFile),
    Update,
    Pause,
    Resume,
    Cancel,
    Apply,
}

struct Menu {
    sheet: Sheet,
    state: Snapshot,
    focus: u8,
    faces: u8,
    sprites: bool,
    page: usize,
    pending: bool,
    setting_error: bool,
    file_error: bool,
    browser_error: bool,
    fresh: bool,
    // Preserve the ZIP cursor through classic settings, credits and progress.
    zip_focus: Option<u8>,
}

impl Menu {
    fn new(state: Snapshot) -> Self {
        Self {
            state,
            sheet: Sheet::Main,
            focus: 4,
            faces: state.faces,
            sprites: state.sprites,
            page: 0,
            pending: false,
            setting_error: false,
            file_error: false,
            browser_error: false,
            fresh: matches!(state.phase, Phase::Imported | Phase::ImportedPartial),
            zip_focus: None,
        }
    }

    fn transfer(&self) -> Option<Transfer> {
        Some(match self.state.phase {
            Phase::Importing => Transfer::Importing,
            Phase::Downloading => Transfer::Downloading,
            Phase::Paused => Transfer::Paused,
            Phase::Interrupted => Transfer::Interrupted,
            Phase::Verifying => Transfer::Verifying,
            _ => return None,
        })
    }

    fn rows(&self) -> &'static [u8] {
        match self.sheet {
            Sheet::Main => &[4, 5],
            Sheet::Visuals | Sheet::Packs => {
                let rows: &'static [u8] = match (self.state.has_faces, self.state.has_motions) {
                    _ if self.state.phase == Phase::Importing => &[3, 4, 5],
                    (true, true) => &[1, 2, 3, 4, 5],
                    (true, false) => &[1, 3, 4, 5],
                    (false, true) => &[2, 3, 4, 5],
                    (false, false) => &[3, 4, 5],
                };
                if self.sheet == Sheet::Packs {
                    &rows[..rows.len() - 1]
                } else {
                    rows
                }
            }
            Sheet::Transfer if self.state.phase == Phase::Importing => &[3],
            Sheet::Transfer if self.state.phase != Phase::Verifying => &[2, 3],
            _ => &[],
        }
    }

    fn open(&mut self, sheet: Sheet, focus: u8) {
        self.sheet = sheet;
        self.focus = focus;
        self.page = 0;
        self.setting_error = false;
        self.file_error = false;
        self.browser_error = false;
    }

    fn progress(&mut self) {
        if let Some(transfer) = self.transfer() {
            self.open(
                Sheet::Transfer,
                if transfer == Transfer::Importing {
                    3
                } else {
                    2
                },
            );
        }
    }

    fn back_from_transfer(&mut self) {
        if self.zip_focus.is_some() {
            self.open(Sheet::Packs, 3);
        } else {
            self.open(Sheet::Visuals, 4);
        }
    }

    fn first_choice(&mut self) {
        self.zip_focus = None;
        self.open(Sheet::Visuals, 3);
        self.focus = if matches!(self.state.phase, Phase::InvalidZip | Phase::Importing) {
            4
        } else {
            self.rows()[0]
        };
        self.faces = self.state.faces;
        self.sprites = self.state.sprites;
    }

    fn refresh(&mut self, state: Snapshot) -> bool {
        if self.state == state && (!self.pending || state.phase == Phase::Saving) {
            return false;
        }
        let previous = std::mem::replace(&mut self.state, state);
        // A replacement may omit a category. This also applies if the
        // credits page was in front while the worker installed the update.
        if !state.has_faces {
            self.faces = 0;
        }
        if !state.has_motions {
            self.sprites = false;
        }
        self.fresh = matches!(state.phase, Phase::Imported | Phase::ImportedPartial);
        if self.fresh || state.phase == Phase::Importing {
            self.faces = state.faces;
            self.sprites = state.sprites;
        }
        let installed = matches!(
            state.phase,
            Phase::Installed | Phase::Imported | Phase::ImportedPartial
        );
        match self.sheet {
            Sheet::Main => {}
            Sheet::Credits => {
                self.page = self.page.min(self.pages().saturating_sub(1));
            }
            Sheet::Visuals | Sheet::Packs if self.pending && state.phase != Phase::Saving => {
                self.pending = false;
                if (self.faces, self.sprites) == (state.faces, state.sprites) {
                    self.open(Sheet::Main, 5);
                } else {
                    self.setting_error = true;
                }
            }
            _ if installed || state.phase == Phase::InvalidZip => self.first_choice(),
            Sheet::Transfer if self.transfer().is_none() => self.back_from_transfer(),
            Sheet::Transfer => {}
            Sheet::Visuals | Sheet::Packs => {
                if !self.rows().contains(&self.focus) || !previous.installed() && state.installed()
                {
                    self.first_choice();
                }
            }
        }
        true
    }

    fn pages(&self) -> usize {
        self.state.credit_lines.div_ceil(PER_PAGE)
    }
}
