//! Pre-boot save selection, shared by both players. The host owns the
//! unstepped machine and delivers discrete gestures on the engine thread.
//! No simulation, clock, game audio or save writer starts during browsing.
mod art;
mod home;
pub mod notice;
pub mod options;
mod paint;
mod portraits;
mod view;
pub use home::{Update, UpdateCommand, UpdateState};
pub use portraits::{SMILE_DELAY_MS, SMILE_WORDS, Smile};

use crate::{
    machine::Machine,
    storage::{
        NativeStore,
        catalog::{Catalog, Entry, Error, State},
    },
    summary::Interruption,
};
use art::Art;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

pub const TOP_WIDTH: usize = 1920;
pub const BOTTOM_WIDTH: usize = 1240;
pub const HEIGHT: usize = 1080;
/// Only this region of the detail panel can change between two gestures.
pub const SLEEP_Y: usize = 196;
pub const SLEEP_HEIGHT: usize = 589 - SLEEP_Y;
const ROWS: usize = 3;

#[derive(Debug)]
pub enum Input {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Back,
    Manage,
    New,
    Details,
    Options,
    /// Coordinates in the 1920 by 1080 primary menu, on release.
    Tap {
        x: u32,
        y: u32,
    },
    Scroll(i32),
    Rename(String),
    Refresh,
}

pub enum Outcome {
    Stay,
    Quit,
    /// The selected slot is already locked and attached to this machine.
    Play(NativeStore),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Dialog {
    Resume,
    Archive,
    Restore,
    Error(Error),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    List,
    Versions,
    Manage,
    Archives,
    Details,
    Profile,
    Rename,
    Dialog(Dialog),
}

#[derive(Clone, Copy)]
enum Source {
    New,
    Manual,
    Automatic,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Action {
    Open,
    Options,
    Adjust(i32),
    Setting(usize, i32),
    Update(UpdateCommand),
    Back,
    Manage,
    New,
    Details,
    Select(usize),
    Page(i32),
    Choose(usize),
    Rename,
}

struct Target {
    rect: [i32; 4],
    action: Action,
}

/// Optional display data for added species. This provider never receives
/// the save, party layout, machine or player input.
pub trait PartyArt: crate::video::presentation::DungeonArt {
    fn refresh(&mut self) -> bool;
    fn portrait(&self, kind: u16, expression: u8, pixels: &mut [u32]) -> bool;
}

pub struct Menu {
    home: home::Home,
    catalog: Catalog,
    fingerprint: [u8; 32],
    art: Art,
    active: Vec<Entry>,
    archived: Vec<Entry>,
    wide: bool,
    portraits: portraits::Cache,
    duplicates: BTreeSet<u64>,
    trial: bool,
    unavailable: Option<Error>,
    index: usize,
    first: usize,
    pages: Vec<(Page, usize)>,
    targets: Vec<Target>,
    invalid_name: bool,
    single: bool,
}

impl Menu {
    /// The host can copy the verified menu font for the pause sheet before
    /// handing control to the game, including in the native DS layout.
    pub fn font_rows(&self) -> Option<&[u16; 224 * 13]> {
        self.art.font.as_deref()
    }

    /// Alternate pixels for the focused row only, independent of the two
    /// looping sleep poses. A new revision starts a new one-shot timer.
    pub fn smile(&self) -> Option<Smile<'_>> {
        self.portraits.smile()
    }

    /// Only an opening or closing edge starts the version sheet transition.
    /// Moving between its two choices must keep the surface fully visible.
    pub fn choosing_version(&self) -> bool {
        self.page() == Page::Versions
    }

    /// Two native sleep steps. The UI schedules only these presentation
    /// opportunities. The emulated processors and save data stay untouched.
    pub fn sleep_ms(&self) -> Option<[u32; 2]> {
        if self.sleep_revision() == 0 {
            return None;
        }
        let hz = crate::pacing::BUS_HZ;
        Some(self.art.sleeping.as_ref()?.ticks?.map(|ticks| {
            ((u64::from(ticks) * u64::from(crate::FRAME_CYCLES) * 1000 + hz / 2) / hz) as u32
        }))
    }

    pub fn sleep_revision(&self) -> u64 {
        if self.art.sleeping.as_ref().and_then(|s| s.ticks).is_none()
            || (self.single && !matches!(self.page(), Page::Details | Page::Profile))
        {
            0
        } else {
            self.art.revision
        }
    }

    /// Only the scenery strip is animated. Do not copy the header, name
    /// editor, list or confirmation into a new frame at display cadence.
    pub fn draw_sleep(&self, frame: usize, out: &mut [u32]) -> bool {
        self.sleep_revision() != 0
            && self
                .art
                .sleeping
                .as_ref()
                .is_some_and(|s| s.band(frame, out))
    }

    /// Call on the same worker that will own the guest. The inventory reads
    /// immutable versions and releases their locks before showing any choice.
    pub fn new(root: &Path, machine: &Machine) -> Self {
        let fingerprint = machine.fingerprint();
        let mut menu = Self {
            home: home::Home::default(),
            catalog: Catalog::new(root, fingerprint),
            fingerprint,
            art: Art::load(machine),
            active: Vec::new(),
            archived: Vec::new(),
            wide: false,
            portraits: portraits::Cache::default(),
            duplicates: BTreeSet::new(),
            trial: false,
            unavailable: None,
            index: 0,
            first: 0,
            pages: Vec::new(),
            targets: Vec::with_capacity(12),
            invalid_name: false,
            single: false,
        };
        menu.refresh(None);
        menu
    }

    pub fn with_party_art(mut self, art: Box<dyn PartyArt>) -> Self {
        self.art.extra = Some(art);
        self
    }

    fn refresh(&mut self, prefer: Option<u64>) {
        self.home.close();
        self.pages.clear();
        self.invalid_name = false;
        self.unavailable = None;
        self.targets.clear();
        self.portraits.reset();
        match self.catalog.list() {
            Ok(list) => {
                self.trial = list.trial;
                (self.archived, self.active) = list.entries.into_iter().partition(|e| e.archived);
                self.index_names();
                let preferred = prefer.or(list.selected);
                let index = self
                    .active
                    .iter()
                    .position(|e| Some(e.number) == preferred)
                    .unwrap_or(self.index);
                self.select(index);
            }
            Err(error) => {
                // Inaccessible storage is not an invitation to start over.
                self.unavailable = Some(error);
                self.active.clear();
                self.archived.clear();
                self.wide = false;
                self.duplicates.clear();
                self.select(0);
            }
        }
    }

    // Disambiguate names once on inventory change, never by scanning and
    // allocating lowercase strings across the list for every cursor step.
    fn index_names(&mut self) {
        // Keep the text column and backdrop fixed while paging the list.
        self.wide = self.active.iter().any(|entry| {
            entry
                .latest()
                .or(entry.recovery.as_ref())
                .and_then(|v| v.summary.as_ref())
                .is_some_and(|s| s.party.iter().flatten().count() > 2)
        });
        let mut first = BTreeMap::new();
        self.duplicates.clear();
        for item in &self.active {
            if let Some(other) = first.insert(item.name.to_lowercase(), item.number) {
                self.duplicates.extend([item.number, other]);
            }
        }
    }

    fn select(&mut self, index: usize) {
        self.index = index.min(self.active.len().saturating_sub(1));
        self.first = self
            .first
            .min(self.index)
            .max((self.index + 1).saturating_sub(ROWS))
            .min(self.active.len().saturating_sub(ROWS));
    }

    fn selected(&self) -> Option<&Entry> {
        self.active.get(self.index)
    }

    fn page(&self) -> Page {
        self.pages.last().map_or(Page::List, |&(p, _)| p)
    }

    fn choice(&self) -> usize {
        self.pages.last().map_or(0, |&(_, n)| n)
    }

    fn push(&mut self, next: Page) {
        self.pages.push((next, 0));
    }

    fn back(&mut self) -> Outcome {
        self.invalid_name = false;
        match self.pages.pop() {
            None => return Outcome::Quit,
            Some((
                Page::Dialog(Dialog::Error(Error::Busy | Error::Unavailable | Error::Incompatible)),
                _,
            )) => {
                self.refresh(self.selected().map(|e| e.number));
            }
            _ => {}
        }
        Outcome::Stay
    }

    fn scroll(&mut self, by: i32) {
        let count = match self.page() {
            Page::List => {
                self.select(self.index.saturating_add_signed(by as isize));
                return;
            }
            Page::Manage => 5,
            Page::Archives => self.archived.len(),
            Page::Dialog(Dialog::Error(_)) | Page::Details | Page::Profile | Page::Rename => return,
            Page::Dialog(_) | Page::Versions => 2,
        };
        if let Some((_, focus)) = self.pages.last_mut() {
            *focus = focus
                .saturating_add_signed(by.signum() as isize)
                .min(count.saturating_sub(1));
        }
    }

    pub fn editing(&self) -> Option<&str> {
        if self.page() == Page::Rename {
            Some(&self.selected()?.name)
        } else {
            None
        }
    }

    /// Compare the press and release targets from the same drawing. The
    /// enclosing host must discard gestures on focus, surface or screen change.
    pub fn target(&self, x: u32, y: u32) -> Option<usize> {
        let (x, y) = (i32::try_from(x).ok()?, i32::try_from(y).ok()?);
        self.targets.iter().rposition(|t| {
            let [l, top, w, h] = t.rect;
            (l..l + w).contains(&x) && (top..top + h).contains(&y)
        })
    }

    pub fn rename_at(&self, x: u32, y: u32) -> bool {
        self.target(x, y)
            .is_some_and(|i| self.targets[i].action == Action::Rename)
    }

    pub fn handle(&mut self, input: Input, machine: &mut Machine) -> Outcome {
        if self.fingerprint != machine.fingerprint()
            || machine.frames() != 0
            || machine.cycles() != 0
            || machine.revision() != 0
        {
            return Outcome::Quit;
        }
        let action = match input {
            Input::Tap { x, y } => self.target(x, y).map(|k| self.targets[k].action),
            Input::New => Some(Action::New),
            Input::Manage => Some(Action::Manage),
            Input::Options => Some(Action::Options),
            Input::Details => Some(Action::Details),
            // Only dispatch the command that was drawn, even if a download
            // completed just before the host delivered this button press.
            Input::Confirm if self.in_update() => self.targets.iter().find_map(|target| {
                matches!(target.action, Action::Update(_)).then_some(target.action)
            }),
            Input::Confirm => Some(Action::Open),
            Input::Back => Some(Action::Back),
            Input::Up => Some(Action::Page(-1)),
            Input::Down => Some(Action::Page(1)),
            Input::Left if self.in_options() => Some(Action::Adjust(-1)),
            Input::Right if self.in_options() => Some(Action::Adjust(1)),
            Input::Left => Some(Action::Page(-(ROWS as i32))),
            Input::Right => Some(Action::Page(ROWS as i32)),
            Input::Scroll(by) if self.in_options() => Some(Action::Page(by.signum())),
            Input::Scroll(by)
                if matches!(
                    self.page(),
                    Page::List | Page::Versions | Page::Manage | Page::Archives
                ) =>
            {
                Some(Action::Page(by.clamp(-3, 3)))
            }
            Input::Scroll(_) => None,
            Input::Refresh => {
                self.refresh(self.selected().map(|e| e.number));
                None
            }
            Input::Rename(name) => {
                if self.page() == Page::Rename
                    && let Some(entry) = self.selected()
                {
                    let result = self.catalog.rename(entry, name.trim());
                    if result == Err(Error::InvalidName) {
                        self.invalid_name = true;
                    } else {
                        self.finish(result);
                    }
                }
                None
            }
        };
        if let Some(action) = action {
            self.targets.clear();
            return self.act(action, machine);
        }
        Outcome::Stay
    }

    fn act(&mut self, action: Action, machine: &mut Machine) -> Outcome {
        if self.in_options() || (action == Action::Options && self.page() == Page::List) {
            self.home.handle(action);
            return Outcome::Stay;
        }
        if action == Action::Back {
            return self.back();
        }
        if self.unavailable.is_some() {
            if action == Action::Open {
                self.refresh(None);
            }
            return Outcome::Stay;
        }
        match action {
            Action::Page(by) => self.scroll(by),
            Action::Select(n) if self.page() == Page::List && n < self.active.len() => {
                self.select(n)
            }
            Action::Details => match self.page() {
                Page::List if self.single && self.selected().is_some() => self.push(Page::Details),
                Page::Details | Page::Profile => {
                    let profile = self.page() == Page::Details;
                    if let Some((page, _)) = self.pages.last_mut() {
                        *page = if profile {
                            Page::Profile
                        } else {
                            Page::Details
                        };
                    }
                }
                _ => {}
            },
            Action::New if self.page() == Page::List && !self.trial => {
                return self.launch(machine, Source::New);
            }
            Action::Manage if self.page() == Page::List && !self.trial => {
                if self.selected().is_some_and(Entry::can_manage) {
                    self.push(Page::Manage);
                } else if !self.archived.is_empty() {
                    self.push(Page::Archives);
                }
            }
            Action::Open => return self.choose(self.choice(), machine),
            Action::Choose(n) => {
                if let Some((Page::Versions, focus)) = self.pages.last_mut() {
                    // A touch changes only the preview. Require the separate
                    // confirmation, even when the most recent row is touched.
                    *focus = n.min(1);
                    return Outcome::Stay;
                }
                if let Some((Page::Manage, focus)) = self.pages.last_mut() {
                    *focus = n;
                }
                return self.choose(n, machine);
            }
            _ => {}
        }
        Outcome::Stay
    }

    fn launch(&mut self, machine: &mut Machine, source: Source) -> Outcome {
        let opened = match (source, self.selected()) {
            (Source::New, _) if !self.trial => self.catalog.open(None, machine),
            (Source::Manual, Some(row)) => self.catalog.open(Some(row), machine),
            (Source::Automatic, Some(row)) => self.catalog.open_auto(row, machine),
            _ => return Outcome::Stay,
        };
        match opened {
            Ok(store) => Outcome::Play(store),
            Err(error) => {
                self.fail(error);
                Outcome::Stay
            }
        }
    }

    fn fail(&mut self, error: Error) {
        let number = self.selected().map(|e| e.number);
        self.refresh(number);
        if self.unavailable.is_none() {
            self.push(Page::Dialog(Dialog::Error(error)));
        }
    }

    fn finish(&mut self, result: Result<u64, Error>) {
        match result {
            Ok(number) => self.refresh(Some(number)),
            Err(error) => self.fail(error),
        }
    }

    fn choose(&mut self, n: usize, machine: &mut Machine) -> Outcome {
        match self.page() {
            Page::List => {
                let Some(entry) = self.selected() else {
                    return self.launch(machine, Source::New);
                };
                match entry.state {
                    State::Ready if entry.needs_choice() => self.push(Page::Versions),
                    State::Ready if entry.automatic.is_some() => {
                        return self.launch(machine, Source::Automatic);
                    }
                    State::Ready if interrupted(entry) => self.push(Page::Dialog(Dialog::Resume)),
                    State::Ready => return self.launch(machine, Source::Manual),
                    State::Damaged if entry.recovery.is_some() && !self.trial => {
                        self.push(Page::Dialog(Dialog::Restore))
                    }
                    State::Damaged => self.push(Page::Dialog(Dialog::Error(Error::Damaged))),
                    State::Busy => self.push(Page::Dialog(Dialog::Error(Error::Busy))),
                    State::Incompatible => {
                        self.push(Page::Dialog(Dialog::Error(Error::Incompatible)))
                    }
                    State::Unavailable => {
                        self.push(Page::Dialog(Dialog::Error(Error::Unavailable)))
                    }
                }
            }
            Page::Versions => {
                let source = if n == 0 {
                    Source::Automatic
                } else {
                    Source::Manual
                };
                return self.launch(machine, source);
            }
            Page::Details | Page::Profile => return self.back(),
            Page::Rename => {}
            Page::Manage => {
                let Some(entry) = self.selected() else {
                    return Outcome::Stay;
                };
                if !self.enabled(n) {
                    return Outcome::Stay;
                }
                match n {
                    0 => self.push(Page::Rename),
                    1 => self.finish(self.catalog.duplicate(entry)),
                    2 => self.push(Page::Dialog(Dialog::Restore)),
                    3 => self.push(Page::Dialog(Dialog::Archive)),
                    4 => self.push(Page::Archives),
                    _ => {}
                }
            }
            Page::Archives => {
                if let Some(entry) = self.archived.get(n).filter(|e| e.can_manage()) {
                    self.finish(self.catalog.archive(entry, false));
                }
            }
            Page::Dialog(d) => {
                if n != 1 || matches!(d, Dialog::Error(_)) {
                    return self.back();
                }
                let Some(entry) = self.selected() else {
                    return self.back();
                };
                match d {
                    Dialog::Resume => return self.launch(machine, Source::Manual),
                    Dialog::Archive => self.finish(self.catalog.archive(entry, true)),
                    Dialog::Restore => self.finish(self.catalog.recover(entry)),
                    Dialog::Error(_) => {}
                }
            }
        }
        Outcome::Stay
    }

    fn enabled(&self, n: usize) -> bool {
        let Some(e) = self.selected() else {
            return false;
        };
        match n {
            0 | 3 => e.can_manage(),
            1 => e.state == State::Ready && e.manual().is_some_and(|v| v.can_copy),
            2 => {
                e.recovery.is_some()
                    && !interrupted(e)
                    && matches!(e.state, State::Ready | State::Damaged)
            }
            4 => !self.archived.is_empty(),
            _ => false,
        }
    }
}

fn interrupted(e: &Entry) -> bool {
    e.head
        .as_ref()
        .and_then(|v| v.summary.as_ref())
        .is_some_and(|s| s.interruption == Interruption::Active)
}
