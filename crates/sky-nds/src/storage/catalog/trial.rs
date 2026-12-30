//! A provisioned test seed is an explicit, exclusive route. Merely viewing
//! the menu must not import it, or fall back to the player's normal profile.

use super::{
    Branch, Catalog, Directory, Entry, Error, List, PROFILE, Result, Selection, SlotDetails, State,
    TRIAL, Version, context,
};
use crate::machine::Machine;
use crate::storage::{NativeStore, acceptable, check_trial};
use sha2::{Digest, Sha256};
use sky_saves::{SaveImage, Slot, StoreError};
use std::io::ErrorKind;

impl Catalog {
    pub(super) fn trial_mode(&self) -> Result<bool> {
        match self.root.join("trial.sav").symlink_metadata() {
            Ok(_) => Ok(true),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
            Err(error) => Err(StoreError::from(error).into()),
        }
    }

    fn trial_entry(
        &self,
        directory: &Directory,
        slot: Option<&Slot>,
        seed: &SaveImage,
    ) -> Result<Entry> {
        let head = match slot {
            Some(slot) => slot.history()?.first().copied(),
            None => None,
        };
        let (mut version, sha256) = if let (Some(slot), Some(generation)) = (slot, head) {
            if slot.load(1)?.raw() != seed.raw() {
                return Err(Error::Damaged);
            }
            let latest = slot.inspect(generation)?;
            let image = latest.image.ok_or(Error::Damaged)?;
            if !acceptable(&image, context(self.fingerprint)) {
                return Err(Error::Damaged);
            }
            (
                Version::verified(&image, generation, latest.saved_at),
                latest.sha256,
            )
        } else {
            (
                Version::verified(seed, 1, None),
                format!("{:x}", Sha256::digest(seed.original())),
            )
        };
        version.can_copy = false;
        let mut entry = Entry::initial(1, &SlotDetails::default());
        entry.name = "Partie d’essai".into();
        entry.selection = Some(Selection {
            directory: directory.identity(),
            revision: 0,
            slot: TRIAL.into(),
            head: Some(Branch {
                slot: TRIAL.into(),
                generation: version.generation,
                sha256,
            }),
            automatic: None,
            recovery: None,
        });
        entry.head = Some(version);
        Ok(entry)
    }

    pub(super) fn trial_list(&self, directory: &Directory) -> Result<List> {
        let read = || -> Result<Entry> {
            let seed = check_trial(&self.root.join("trial.sav"))?;
            let slot = match directory.existing(TRIAL) {
                Ok(slot) => Some(slot),
                Err(StoreError::Missing) => None,
                Err(e) => return Err(e.into()),
            };
            self.trial_entry(directory, slot.as_ref(), &seed)
        };
        let entry = read().unwrap_or_else(|e| {
            let mut failed = Entry::initial(1, &SlotDetails::default()).failed(e);
            failed.name = "Partie d’essai".into();
            failed
        });
        Ok(List {
            trial: true,
            selected: (entry.state == State::Ready).then_some(1),
            entries: vec![entry],
        })
    }

    pub(super) fn open_trial(
        &self,
        directory: &Directory,
        entry: &Entry,
        machine: &mut Machine,
    ) -> Result<NativeStore> {
        if entry.selection.as_ref().is_none_or(|s| s.slot != TRIAL) {
            return Err(Error::Stale);
        }
        let mut slot = Slot::open(&self.root, PROFILE, TRIAL, context(self.fingerprint))?;
        let seed = check_trial(&self.root.join("trial.sav"))?;
        if self.trial_entry(directory, Some(&slot), &seed)? != *entry {
            return Err(Error::Stale);
        }
        if slot.history()?.is_empty() {
            let generation = slot.commit(&seed)?;
            if generation != 1 || slot.load(generation)?.raw() != seed.raw() {
                return Err(Error::Unconfirmed);
            }
        }
        Ok(NativeStore::from_locked(slot, machine)?)
    }
}
