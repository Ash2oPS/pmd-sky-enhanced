//! Playthroughs for the local player. Every action takes the exact row that
//! was shown, then rechecks its identity and contents under the slot lock.
//! Disk access belongs on the host's worker, never in the menu's draw loop.

use super::{Failure, context};
use crate::summary::{Interruption, Summary};
use sky_saves::{Branch, Directory, SlotDetails, StoreError};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

mod edit;
mod read;
#[cfg(test)]
mod tests;
mod trial;

const PROFILE: &str = "local";
const MAIN: &str = "main";
const PREFIX: &str = "adventure-";
const TRIAL: &str = "trial";
const NAME_LIMIT: usize = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Ready,
    Busy,
    Damaged,
    Incompatible,
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Busy,
    Damaged,
    Incompatible,
    Unavailable,
    Full,
    Unconfirmed,
    Stale,
    InvalidName,
    Restricted,
}

type Result<T> = std::result::Result<T, Error>;

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "slot catalog error: {self:?}")
    }
}
impl std::error::Error for Error {}

impl From<StoreError> for Error {
    fn from(error: StoreError) -> Self {
        match error {
            StoreError::Busy => Self::Busy,
            StoreError::Corrupt => Self::Damaged,
            StoreError::Missing => Self::Stale,
            StoreError::IncompatibleContext | StoreError::UnsupportedSchema(_) => {
                Self::Incompatible
            }
            StoreError::PublishedUnconfirmed { .. } | StoreError::DetailsUnconfirmed(_) => {
                Self::Unconfirmed
            }
            StoreError::Io(e)
                if matches!(e.kind(), ErrorKind::StorageFull | ErrorKind::QuotaExceeded) =>
            {
                Self::Full
            }
            _ => Self::Unavailable,
        }
    }
}

impl From<Failure> for Error {
    fn from(error: Failure) -> Self {
        match error {
            Failure::Storage(e) => e.into(),
            Failure::WrongSession => Self::Stale,
            Failure::InvalidNativeData => Self::Damaged,
            Failure::Worker => Self::Unavailable,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    pub generation: u64,
    /// UTC seconds from the Unix epoch, if the filesystem supplies a date.
    pub saved_at: Option<u64>,
    pub summary: Option<Summary>,
    pub can_copy: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Selection {
    directory: [u8; 32],
    revision: u64,
    slot: String,
    head: Option<Branch>,
    automatic: Option<[u8; 32]>,
    recovery: Option<Branch>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub number: u64,
    pub name: String,
    pub archived: bool,
    pub state: State,
    /// The latest native publication, including voluntary interruptions.
    pub head: Option<Version>,
    /// A separately verified automatic point from this exact native head.
    pub automatic: Option<Version>,
    /// The newest earlier, verified normal save, never a quicksave.
    pub recovery: Option<Version>,
    pub parent: Option<u64>,
    /// Last opened by the selector, in UTC seconds from the Unix epoch.
    pub last_used: Option<u64>,
    play_order: u64,
    selection: Option<Selection>,
}

impl Entry {
    /// A consumed voluntary interruption is never a manual choice. Keep its
    /// native head intact while offering the previous verified normal image.
    pub fn manual(&self) -> Option<&Version> {
        let head = self.head.as_ref()?;
        match head.summary.as_ref()?.interruption {
            Interruption::Normal => Some(head),
            Interruption::Consumed if self.automatic.is_some() => {
                self.recovery.as_ref().filter(|v| v.can_copy)
            }
            _ => None,
        }
    }

    pub fn needs_choice(&self) -> bool {
        self.automatic.is_some() && self.manual().is_some()
    }

    pub fn latest(&self) -> Option<&Version> {
        self.automatic.as_ref().or(self.head.as_ref())
    }

    /// Editing the label requires a known identity, even when the native
    /// payload is damaged. The lab route has no management actions.
    pub fn can_manage(&self) -> bool {
        match &self.selection {
            Some(s) => s.slot != TRIAL && matches!(self.state, State::Ready | State::Damaged),
            None => self.state == State::Ready || self.recovery.is_some(),
        }
    }

    #[cfg(test)]
    pub(crate) fn sample(
        number: u64,
        name: &str,
        state: State,
        head: Option<Version>,
        recovery: Option<Version>,
    ) -> Self {
        Self {
            number,
            name: name.into(),
            archived: false,
            state,
            head,
            automatic: None,
            recovery,
            parent: None,
            last_used: None,
            play_order: 0,
            selection: None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct List {
    /// A provisioned test seed is isolated and does not expose player actions.
    pub trial: bool,
    pub selected: Option<u64>,
    pub entries: Vec<Entry>,
}

#[derive(Clone)]
pub struct Catalog {
    root: PathBuf,
    fingerprint: [u8; 32],
}

impl Catalog {
    /// Use the same immutable cartridge fingerprint as the session machine.
    pub fn new(root: &Path, fingerprint: [u8; 32]) -> Self {
        Self {
            root: root.into(),
            fingerprint,
        }
    }

    fn directory(&self) -> Result<Directory> {
        Ok(Directory::new(
            &self.root,
            PROFILE,
            context(self.fingerprint),
        )?)
    }
}

/// Labels have no influence on paths, team names or game data.
pub fn valid_name(name: &str) -> bool {
    let letter =
        |c: char| c.is_ascii_alphanumeric() || "àâäæçéèêëîïôöœùûüÿÀÂÄÆÇÉÈÊËÎÏÔÖŒÙÛÜŸ".contains(c);
    name.len() <= NAME_LIMIT * 4
        && name.trim() == name
        && name.chars().count() <= NAME_LIMIT
        && name.chars().any(letter)
        && name.chars().all(|c| letter(c) || " .-'’_!?()".contains(c))
}

fn id(number: u64) -> String {
    if number == 1 {
        MAIN.into()
    } else {
        format!("{PREFIX}{number}")
    }
}

// Only the public player's namespace is inventoried. Diagnostic slots and
// the original trial retained after adoption never become playable copies.
fn number(name: &str) -> Option<u64> {
    if name == MAIN {
        return Some(1);
    }
    let n: u64 = name.strip_prefix(PREFIX)?.parse().ok()?;
    (n > 1 && name == id(n)).then_some(n)
}

fn details(directory: &Directory, key: &str) -> Result<SlotDetails> {
    let record = directory.details(key)?;
    if record.name.as_deref().is_some_and(|s| !valid_name(s))
        || record
            .parent
            .as_ref()
            .is_some_and(|p| number(&p.slot).is_none())
    {
        return Err(Error::Damaged);
    }
    Ok(record)
}
