//! The hosts own preferences, downloads and installation. This pre-boot
//! sheet only presents their last snapshot and emits explicit user choices.
mod paint;
use super::{Action, Menu};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UpdateState {
    #[default]
    Checking,
    Current,
    Offline,
    Available,
    Downloading,
    Paused,
    Interrupted,
    Verifying,
    Ready,
    Failed,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Update {
    pub current: String,
    /// Empty unless the host has identified a compatible newer release.
    pub version: String,
    pub notes: [String; 2],
    pub state: UpdateState,
    pub percent: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateCommand {
    Check,
    Download,
    Pause,
    Install,
}

impl Update {
    fn badge(&self) -> bool {
        !self.version.is_empty()
            && !matches!(
                self.state,
                UpdateState::Checking | UpdateState::Current | UpdateState::Offline
            )
    }

    fn command(&self) -> Option<UpdateCommand> {
        use UpdateState::*;
        match self.state {
            Checking | Verifying => None,
            Current | Offline => Some(UpdateCommand::Check),
            _ if !self.badge() => Some(UpdateCommand::Check),
            Downloading => Some(UpdateCommand::Pause),
            Ready => Some(UpdateCommand::Install),
            Available | Paused | Interrupted | Failed => Some(UpdateCommand::Download),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Sheet {
    #[default]
    Closed,
    Options(usize),
    Update,
}

#[derive(Default)]
pub(super) struct Home {
    sheet: Sheet,
    update: Update,
    command: Option<UpdateCommand>,
    settings: Option<[String; 5]>,
    realtime: bool,
    setting: Option<(usize, i32)>,
}

const RHYTHM: usize = 4;
const VISUALS: usize = 5;
const UPDATE: usize = 6;

impl Menu {
    pub fn in_options(&self) -> bool {
        self.home.sheet != Sheet::Closed
    }

    pub fn in_update(&self) -> bool {
        self.home.sheet == Sheet::Update
    }

    pub fn set_update(&mut self, mut update: Update) {
        // Cap external text before any glyph metrics. Long notes are fitted
        // again to the actual pixel budget by the cartridge font renderer.
        for value in [&mut update.current, &mut update.version] {
            value.truncate(value.floor_char_boundary(32));
        }
        for line in &mut update.notes {
            line.truncate(line.floor_char_boundary(256));
            line.retain(|c| !c.is_control());
        }
        self.home.update = update;
    }

    pub fn take_update_command(&mut self) -> Option<UpdateCommand> {
        self.home.command.take()
    }

    /// The desktop player supports a single editable pre-boot preference.
    pub fn set_realtime(&mut self, value: bool) {
        self.home.realtime = value;
    }

    /// The Android player supplies the same five labels as its pause menu.
    pub fn set_options(&mut self, values: [String; 5]) {
        self.home.settings = Some(values);
    }

    /// -1/+1 changes a draft. Zero commits it and closes the panel. Closing
    /// via Back leaves the original preferences unchanged.
    pub fn take_setting(&mut self) -> Option<(usize, i32)> {
        self.home.setting.take()
    }
}

impl Home {
    pub(super) fn close(&mut self) {
        self.sheet = Sheet::Closed;
    }

    fn first(&self) -> usize {
        if self.settings.is_some() { 0 } else { RHYTHM }
    }

    pub(super) fn handle(&mut self, action: Action) {
        match (self.sheet, action) {
            (Sheet::Closed, Action::Options) | (Sheet::Update, Action::Back) => {
                self.sheet = Sheet::Options(UPDATE);
            }
            (Sheet::Options(_), Action::Back) => self.close(),
            (Sheet::Options(i), Action::Adjust(step)) if i < VISUALS => {
                self.setting = Some((i, step));
            }
            (Sheet::Options(i), Action::Page(step)) => {
                let first = self.first();
                let next = match step.signum() {
                    -1 if i == first => UPDATE,
                    1 if i == UPDATE => first,
                    _ => i.saturating_add_signed(step.signum() as isize),
                };
                self.sheet = Sheet::Options(next);
            }
            (Sheet::Options(_), Action::Setting(UPDATE, _)) => self.sheet = Sheet::Update,
            (Sheet::Options(_), Action::Setting(i, step)) => {
                self.sheet = Sheet::Options(i);
                if i < VISUALS && step != 0 {
                    self.setting = Some((i, step));
                }
            }
            (Sheet::Options(UPDATE), Action::Open) => self.sheet = Sheet::Update,
            (Sheet::Options(VISUALS), Action::Open) => self.close(),
            (Sheet::Options(i), Action::Open) if i < VISUALS => {
                self.setting = Some((i, 0));
                self.close();
            }
            // A transfer can finish while a finger is down. Never reinterpret
            // an old Pause hit as an instruction to install.
            (Sheet::Update, Action::Update(command)) if self.update.command() == Some(command) => {
                self.command = Some(command);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use UpdateState::*;

    #[test]
    fn only_a_known_release_can_offer_download_or_install() {
        let mut u = Update::default();
        for state in [Checking, Current, Offline, Failed, Ready] {
            u.state = state;
            assert!(!u.badge());
            assert!(matches!(u.command(), None | Some(UpdateCommand::Check)));
        }
        u.version = "0.1.1".into();
        for state in [Checking, Current, Offline] {
            u.state = state;
            assert!(!u.badge());
        }
        for state in [
            Available,
            Downloading,
            Paused,
            Interrupted,
            Verifying,
            Ready,
            Failed,
        ] {
            u.state = state;
            assert!(u.badge());
            assert_eq!(u.command() == Some(UpdateCommand::Install), state == Ready);
        }
    }

    #[test]
    fn back_never_installs_or_changes_a_preference() {
        let mut home = Home::default();
        home.update.version = "0.1.1".into();
        home.update.state = Available;
        home.handle(Action::Options);
        home.handle(Action::Open);
        assert!(home.command.is_none());
        home.handle(Action::Update(UpdateCommand::Download));
        assert_eq!(home.command.take(), Some(UpdateCommand::Download));
        home.update.state = Ready;
        home.handle(Action::Update(UpdateCommand::Pause));
        assert!(home.command.is_none());
        home.handle(Action::Back);
        assert_eq!(home.sheet, Sheet::Options(UPDATE));
        home.handle(Action::Page(1));
        assert_eq!(home.sheet, Sheet::Options(RHYTHM));
        home.handle(Action::Adjust(-1));
        assert_eq!(home.setting.take(), Some((RHYTHM, -1)));
        home.handle(Action::Back);
        assert_eq!(home.sheet, Sheet::Closed);
        assert!(home.setting.is_none() && home.command.is_none());
    }
}
