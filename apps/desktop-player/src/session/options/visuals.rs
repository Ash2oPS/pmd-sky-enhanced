//! The paused sheet owns a draft. Installation, game preferences and the
//! renderer all have separate lifetimes. No game slot is opened here.
use super::{Machine, Panel, Path, Target};
use sky_art::{
    Manager, Phase, Snapshot,
    render::{Bundle, Forms, Portraits},
};
use sky_nds::{
    machine::Stop,
    selection::options::{Page, Sheet, Transfer},
    video::presentation::DisplayList,
};
use std::{fs::File, io};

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
        self.menu = Menu::new(self.manager.snapshot());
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
        choose: impl FnOnce() -> io::Result<Option<File>>,
    ) -> Outcome {
        let m = &mut self.menu;
        // A press that began before completion must not activate a control
        // that appeared at the same position while the mouse was held.
        let prior = (m.sheet, m.focus, m.state.phase);
        m.refresh(self.manager.snapshot());
        if target != Target::Options && prior != (m.sheet, m.focus, m.state.phase) {
            return Outcome::Stay;
        }
        match m.action(target) {
            Action::Host(result) => return result,
            Action::Stay => {}
            Action::Download { change } => {
                if change || !self.manager.start() {
                    match choose() {
                        Ok(Some(file)) => {
                            self.manager.install(file);
                        }
                        Ok(None) => return Outcome::Stay,
                        Err(_) => {
                            m.file_error = true;
                            return Outcome::Stay;
                        }
                    }
                }
                m.file_error = false;
                m.refresh(self.manager.snapshot());
                if m.transfer().is_some() {
                    m.open(Sheet::Transfer, 2);
                }
            }
            Action::Pause => self.manager.pause(),
            Action::Resume => self.manager.resume(),
            Action::Cancel => {
                self.manager.cancel();
                m.open(Sheet::Visuals, 3);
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
    Download { change: bool },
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
        }
    }

    fn transfer(&self) -> Option<Transfer> {
        Some(match self.state.phase {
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
            Sheet::Visuals => match (self.state.has_faces, self.state.has_motions) {
                (true, true) => &[1, 2, 3, 4],
                (true, false) => &[1, 3, 4],
                (false, true) => &[2, 3, 4],
                (false, false) => &[3, 4],
            },
            Sheet::Transfer if self.state.phase != Phase::Verifying => &[2, 3],
            _ => &[],
        }
    }

    fn open(&mut self, sheet: Sheet, focus: u8) {
        self.sheet = sheet;
        self.focus = focus;
        self.page = 0;
        self.setting_error = false;
    }

    fn first_choice(&mut self) {
        self.open(Sheet::Visuals, 3);
        self.focus = self.rows()[0];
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
        match self.sheet {
            Sheet::Main => {}
            Sheet::Credits => {
                self.page = self.page.min(self.pages().saturating_sub(1));
            }
            Sheet::Transfer if self.transfer().is_none() => {
                if state.phase == Phase::Installed {
                    self.first_choice();
                } else {
                    self.open(Sheet::Visuals, 3);
                }
            }
            Sheet::Transfer => {}
            Sheet::Visuals if self.pending && state.phase != Phase::Saving => {
                self.pending = false;
                if (self.faces, self.sprites) == (state.faces, state.sprites) {
                    self.open(Sheet::Main, 5);
                } else {
                    self.setting_error = true;
                }
            }
            Sheet::Visuals => {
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

    fn action(&mut self, mut target: Target) -> Action {
        use Target::*;
        if target == Options {
            return Action::Host(Outcome::Close(false));
        }
        if self.pending {
            return Action::Stay;
        }
        if self.sheet == Sheet::Credits {
            match target {
                Apply | Down | Next if self.page + 1 < self.pages() => self.page += 1,
                Apply | Cancel => self.open(Sheet::Visuals, 4),
                Up | Previous => self.page = self.page.saturating_sub(1),
                _ => {}
            }
            return Action::Stay;
        }
        if let Row { index, previous } = target {
            if !self.rows().contains(&index) {
                return Action::Stay;
            }
            self.focus = index;
            target = match (self.sheet, index) {
                (Sheet::Main, 4) | (Sheet::Visuals, 1..=2) => {
                    if previous {
                        Previous
                    } else {
                        Next
                    }
                }
                _ => Apply,
            };
        }
        if matches!(target, Up | Down) {
            let rows = self.rows();
            if let Some(i) = rows.iter().position(|&n| n == self.focus) {
                self.focus = rows[if target == Up {
                    (i + rows.len() - 1) % rows.len()
                } else {
                    (i + 1) % rows.len()
                }];
            }
            return Action::Stay;
        }
        match (self.sheet, target, self.focus) {
            (Sheet::Main, Cancel, _) => return Action::Host(Outcome::Close(false)),
            (Sheet::Main, Apply, 4) => return Action::Host(Outcome::Close(true)),
            (Sheet::Main, Previous | Next, 4) => return Action::Host(Outcome::ToggleRhythm),
            (Sheet::Main, Apply | Next, 5) => self.first_choice(),
            (Sheet::Visuals, Cancel, _) => self.open(Sheet::Main, 5),
            (Sheet::Visuals, Previous | Next, 1) => {
                self.setting_error = false;
                self.faces = (self.faces + if target == Previous { 2 } else { 1 }) % 3;
            }
            (Sheet::Visuals, Previous | Next, 2) => {
                self.setting_error = false;
                self.sprites = !self.sprites;
            }
            (Sheet::Visuals, Apply, 1..=2) => return Action::Apply,
            (Sheet::Visuals, Apply | Source, 3) => {
                if self.transfer().is_some() {
                    if target == Apply {
                        self.open(Sheet::Transfer, 2);
                    }
                } else if !matches!(self.state.phase, Phase::Saving | Phase::Loading)
                    && (target == Apply || self.state.installed() || self.note().is_some())
                {
                    return Action::Download {
                        change: target == Source,
                    };
                }
            }
            (Sheet::Visuals, Apply, 4) => self.open(Sheet::Credits, 0),
            (Sheet::Transfer, Cancel, _) => self.open(Sheet::Visuals, 3),
            (Sheet::Transfer, Apply, _) if self.state.phase == Phase::Verifying => {
                self.open(Sheet::Visuals, 3)
            }
            (Sheet::Transfer, Apply, 2) if self.state.phase == Phase::Downloading => {
                return Action::Pause;
            }
            (Sheet::Transfer, Apply, 2) => return Action::Resume,
            (Sheet::Transfer, Apply, 3) => return Action::Cancel,
            _ => {}
        }
        Action::Stay
    }

    fn note(&self) -> Option<[&'static str; 2]> {
        if self.pending || self.setting_error && self.focus <= 2 {
            return Some(if self.pending {
                ["Enregistrement des réglages.", "Patiente un instant."]
            } else {
                [
                    "Impossible de garder ce réglage.",
                    "Réessaie ou annule avec B.",
                ]
            });
        }
        if self.focus != 3 {
            return None;
        }
        let choose = "X ou F4  Choisir .skypack ou .skysource";
        if self.file_error {
            return Some(["Impossible de lire ce fichier.", choose]);
        }
        Some(match self.state.phase {
            Phase::Invalid => ["Pack invalide ou incomplet.", choose],
            Phase::Storage => ["Vérifie l'espace disponible.", choose],
            Phase::Current => ["Ce pack est déjà à jour.", "X ou F4  Changer de source"],
            Phase::Loading => ["Lecture du pack installé.", "Patiente un instant."],
            _ => return None,
        })
    }

    fn draw(
        &self,
        panel: &mut Panel,
        realtime: bool,
        write_failed: bool,
        credit: impl Fn(usize) -> Option<String>,
    ) {
        let transfer = self.transfer();
        let transferring = transfer.is_some();
        let installed = self.state.installed();
        let percent;
        let lines;
        let page = match self.sheet {
            Sheet::Main => Page::Main {
                realtime,
                write_failed,
                transferring,
            },
            Sheet::Visuals => {
                let status = match transfer {
                    Some(Transfer::Paused) => "En pause",
                    Some(Transfer::Interrupted) => "Hors ligne",
                    Some(_) => {
                        percent = format!("{} %", self.state.percent);
                        &percent
                    }
                    None if installed => "Installé",
                    None => "Non installé",
                };
                Page::Visuals {
                    status,
                    installed,
                    portraits: self.state.has_faces.then_some(self.faces),
                    sprites: self.state.has_motions.then_some(self.sprites),
                    transferring,
                    note: self.note(),
                }
            }
            Sheet::Transfer => {
                Page::Transfer(transfer.unwrap_or(Transfer::Verifying), self.state.percent)
            }
            Sheet::Credits => {
                let first = self.page * PER_PAGE;
                lines = (first..self.state.credit_lines)
                    .take(PER_PAGE)
                    .filter_map(credit)
                    .collect::<Vec<_>>();
                Page::Credits {
                    page: self.page,
                    pages: self.pages(),
                    lines: &lines,
                }
            }
        };
        sky_desktop::painter::draw_options(panel, self.focus, page);
    }
}
