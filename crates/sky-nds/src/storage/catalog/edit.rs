use super::{
    Catalog, Directory, Entry, Error, NAME_LIMIT, PROFILE, Result, SlotDetails, State, TRIAL,
    context, details, id, number, valid_name,
};
use crate::machine::Machine;
use crate::storage::{NativeStore, acceptable};
use crate::summary;
use sha2::{Digest, Sha256};
use sky_saves::{DirectoryLock, Slot, StoreError};
use std::collections::BTreeSet;
use std::time::{SystemTime, UNIX_EPOCH};

impl Catalog {
    /// A new session is invisible until the game publishes its first save.
    /// A failed or abandoned launch may leave a blank, reusable reservation.
    pub fn open(&self, entry: Option<&Entry>, machine: &mut Machine) -> Result<NativeStore> {
        if machine.fingerprint() != self.fingerprint {
            return Err(Error::Incompatible);
        }
        if machine.frames() != 0
            || machine.cycles() != 0
            || machine.revision() != 0
            || !machine.save_idle()
        {
            return Err(Error::Stale);
        }
        let directory = self.directory()?;
        if self.trial_mode()? {
            return self.open_trial(&directory, entry.ok_or(Error::Restricted)?, machine);
        }
        let lock = self.lock(&directory)?;
        let (slot, mut record) = if let Some(entry) = entry {
            let checked = self.checked(&directory, entry)?;
            if entry.archived || entry.state != State::Ready {
                return Err(Error::Restricted);
            }
            checked
        } else {
            let (_, slot, record) = self.reserve(&directory)?;
            (slot, record)
        };
        // Use the clock for display only. Even two opens in one second or
        // a clock moved backwards have an unambiguous last selection.
        let newest = directory
            .ids()?
            .into_iter()
            .filter(|key| number(key).is_some())
            .filter_map(|key| directory.details(&key).ok())
            .map(|r| r.play_order)
            .max()
            .unwrap_or_default();
        record.play_order = newest.checked_add(1).ok_or(Error::Full)?;
        record.last_used = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .map(|t| t.as_secs());
        lock.update(&slot, record)?;
        Ok(NativeStore::from_locked(slot, machine)?)
    }

    pub fn rename(&self, entry: &Entry, name: &str) -> Result<u64> {
        if !valid_name(name) {
            return Err(Error::InvalidName);
        }
        let directory = self.directory()?;
        let lock = self.lock(&directory)?;
        let (slot, mut record) = self.checked(&directory, entry)?;
        if entry.archived || !entry.can_manage() {
            return Err(Error::Restricted);
        }
        if record.name.as_deref() != Some(name) {
            record.name = Some(name.into());
            lock.update(&slot, record)?;
        }
        Ok(entry.number)
    }

    pub fn archive(&self, entry: &Entry, archived: bool) -> Result<u64> {
        let directory = self.directory()?;
        let lock = self.lock(&directory)?;
        let (slot, mut record) = self.checked(&directory, entry)?;
        if record.archived != archived {
            record.archived = archived;
            lock.update(&slot, record)?;
        }
        Ok(entry.number)
    }

    pub fn duplicate(&self, entry: &Entry) -> Result<u64> {
        self.branch(entry, false)
    }

    /// Publish the exact earlier version shown to the player as a *new*
    /// playthrough. Never repair, rewind or consume anything in the source.
    pub fn recover(&self, entry: &Entry) -> Result<u64> {
        self.branch(entry, true)
    }

    fn branch(&self, entry: &Entry, recovery: bool) -> Result<u64> {
        let directory = self.directory()?;
        let lock = self.lock(&directory)?;
        let (source, _) = self.checked(&directory, entry)?;
        if entry.archived {
            return Err(Error::Restricted);
        }
        let selection = entry.selection.as_ref().ok_or(Error::Stale)?;
        let parent = if recovery {
            selection.recovery.as_ref().ok_or(Error::Restricted)?
        } else {
            if !entry.head.as_ref().is_some_and(|v| v.can_copy) {
                return Err(Error::Restricted);
            }
            &selection.head
        };
        let image = source.load(parent.generation)?;
        if format!("{:x}", Sha256::digest(image.original())) != parent.sha256 {
            return Err(Error::Stale);
        }
        if !acceptable(&image, context(self.fingerprint)) || !summary::can_copy(image.raw()) {
            return Err(Error::Restricted);
        }
        let (n, mut destination, mut record) = self.reserve(&directory)?;
        let prefix = if recovery { "Récup. de " } else { "Copie de " };
        let label: String = format!("{prefix}{}", entry.name)
            .chars()
            .take(NAME_LIMIT)
            .collect();
        record.name = Some(label.trim_end().into());
        record.parent = Some(parent.clone());
        lock.update(&destination, record)?;
        let generation = destination.commit(&image)?;
        if generation != 1
            || !destination
                .load(generation)
                .is_ok_and(|v| v.original() == image.original())
        {
            return Err(Error::Unconfirmed);
        }
        Ok(n)
    }

    fn lock<'a>(&self, directory: &'a Directory) -> Result<DirectoryLock<'a>> {
        if self.trial_mode()? {
            return Err(Error::Restricted);
        }
        Ok(directory.lock()?)
    }

    fn checked(&self, directory: &Directory, entry: &Entry) -> Result<(Slot, SlotDetails)> {
        let Some(selection) = &entry.selection else {
            return Err(match entry.state {
                State::Busy => Error::Busy,
                State::Damaged => Error::Damaged,
                State::Incompatible => Error::Incompatible,
                State::Unavailable => Error::Unavailable,
                State::Ready => Error::Stale,
            });
        };
        let key = &selection.head.slot;
        if key == TRIAL
            || number(key) != Some(entry.number)
            || directory.identity() != selection.directory
        {
            return Err(Error::Stale);
        }
        let slot = directory.existing(key)?;
        let record = details(directory, key)?;
        if self
            .inspect(directory, &slot, entry.number, &record)?
            .as_ref()
            != Some(entry)
        {
            return Err(Error::Stale);
        }
        Ok((slot, record))
    }

    fn reserve(&self, directory: &Directory) -> Result<(u64, Slot, SlotDetails)> {
        let used: BTreeSet<_> = directory.ids()?.iter().filter_map(|v| number(v)).collect();
        let mut n = 1u64;
        loop {
            let key = id(n);
            let found = used.contains(&n);
            if !found || matches!(directory.is_empty(&key), Ok(true)) {
                let slot = Slot::open(&self.root, PROFILE, &key, context(self.fingerprint));
                match slot {
                    Ok(slot) => {
                        let record = details(directory, &key);
                        if let Ok(record) = record
                            && !record.archived
                            && slot.history()?.is_empty()
                        {
                            let blank = SlotDetails {
                                revision: record.revision,
                                ..SlotDetails::default()
                            };
                            return Ok((n, slot, blank));
                        }
                        if !found {
                            return Err(Error::Stale);
                        }
                    }
                    Err(StoreError::Busy | StoreError::UnsafePath) if found => (),
                    Err(e) => return Err(e.into()),
                }
            }
            n = n.checked_add(1).ok_or(Error::Full)?;
        }
    }
}
