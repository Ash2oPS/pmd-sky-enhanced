use super::{
    Branch, Catalog, Directory, Entry, Error, List, Result, Selection, SlotDetails, State, Version,
    context, details, number,
};
use crate::storage::{acceptable, automatic};
use crate::summary::{self, Interruption, SaveDetails};
use sky_saves::{Automatic, SaveImage, Slot};
use std::cmp::Reverse;

impl Entry {
    pub(super) fn initial(number: u64, record: &SlotDetails) -> Self {
        Self {
            number,
            name: record
                .name
                .clone()
                .unwrap_or_else(|| format!("Partie {number}")),
            archived: record.archived,
            state: State::Ready,
            head: None,
            automatic: None,
            recovery: None,
            parent: record.parent.as_ref().and_then(|p| super::number(&p.slot)),
            last_used: record.last_used,
            play_order: record.play_order,
            selection: None,
        }
    }

    pub(super) fn failed(mut self, error: Error) -> Self {
        self.state = match error {
            Error::Busy => State::Busy,
            Error::Damaged => State::Damaged,
            Error::Incompatible => State::Incompatible,
            _ => State::Unavailable,
        };
        self
    }
}

impl Version {
    pub(super) fn verified(image: &SaveImage, generation: u64, saved_at: Option<u64>) -> Self {
        let summary = summary::read(image.raw());
        Self {
            generation,
            saved_at,
            can_copy: summary.interruption == Interruption::Normal,
            summary: Some(summary),
        }
    }

    fn with_details(mut self, bytes: Option<&[u8]>) -> Self {
        if let Some(details) = bytes.and_then(SaveDetails::decode)
            && let Some(summary) = self.summary.as_mut()
        {
            details.apply(summary);
        }
        self
    }

    fn automatic(point: &Automatic, details: &SaveDetails) -> Self {
        let mut summary = summary::read_auto(point.image.raw());
        details.apply(&mut summary);
        Self {
            generation: point.sequence,
            saved_at: point.saved_at,
            summary: Some(summary),
            can_copy: false,
        }
    }
}

impl Catalog {
    /// Read the inventory without starting a guest, acquiring an active
    /// session or consuming an interruption. Reading the two automatic banks
    /// and the native history is bounded independently of their row count.
    pub fn list(&self) -> Result<List> {
        let directory = self.directory()?;
        if self.trial_mode()? {
            return self.trial_list(&directory);
        }
        let mut entries = Vec::new();
        for key in directory.ids()? {
            let Some(n) = number(&key) else { continue };
            // Read the label through the slot lock when possible. A busy
            // slot can still show its independently published label.
            let slot = directory.existing(&key);
            let record = details(&directory, &key);
            let entry = match (slot, &record) {
                (Ok(slot), Ok(record)) => self.inspect(&directory, &slot, n, record),
                (Err(e), _) => Err(e.into()),
                (_, Err(e)) => Err(*e),
            };
            match entry {
                Ok(Some(row)) => entries.push(row),
                Ok(None) => (),
                // Even a busy, in-progress *first* save is still invisible.
                Err(_) if matches!(directory.is_empty(&key), Ok(true)) => (),
                Err(e) => entries.push(Entry::initial(n, &record.unwrap_or_default()).failed(e)),
            }
        }
        entries.sort_unstable_by_key(|v| v.number);
        let selected = entries
            .iter()
            .filter(|v| !v.archived && v.state == State::Ready)
            .max_by_key(|v| (v.play_order, Reverse(v.number)))
            .map(|v| v.number);
        Ok(List {
            entries,
            selected,
            trial: false,
        })
    }

    pub(super) fn inspect(
        &self,
        directory: &Directory,
        slot: &Slot,
        n: u64,
        record: &SlotDetails,
    ) -> Result<Option<Entry>> {
        let history = slot.history()?;
        let mut selection = Selection {
            directory: directory.identity(),
            revision: record.revision,
            slot: super::id(n),
            head: None,
            automatic: None,
            recovery: None,
        };
        let mut entry = Entry::initial(n, record);
        let identity = context(self.fingerprint);
        if let Some(&head) = history.first() {
            // A broken or newer native manifest fails closed, even if an
            // automatic record claims to descend from that generation.
            let latest = slot.inspect(head)?;
            selection.head = Some(Branch {
                slot: super::id(n),
                generation: head,
                sha256: latest.sha256,
            });
            match latest.image {
                Some(image) if acceptable(&image, identity) => {
                    entry.head = Some(
                        Version::verified(&image, head, latest.saved_at)
                            .with_details(latest.details.as_deref()),
                    );
                }
                _ => entry.state = State::Damaged,
            }
        }
        let restricted = entry
            .head
            .as_ref()
            .and_then(|v| v.summary.as_ref())
            .is_some_and(|s| {
                matches!(s.interruption, Interruption::Active | Interruption::Unknown)
            });
        if !restricted && entry.state == State::Ready {
            match self.current_auto(slot, &selection) {
                Ok(Some((point, details))) => {
                    entry.automatic = Some(Version::automatic(&point, &details));
                    selection.automatic = Some(point.sha256);
                }
                Ok(None) if history.is_empty() => return Ok(None),
                Err(error) if history.is_empty() => return Err(error),
                // A faulty or older auto must never hide a healthy manual save.
                _ => (),
            }
        }
        if record.name.is_none()
            && let Some(team) = entry
                .latest()
                .and_then(|v| v.summary.as_ref())
                .and_then(|v| v.team.as_deref())
            && super::valid_name(team)
        {
            entry.name = team.into();
        }
        if !restricted && !entry.archived {
            for &generation in history.iter().skip(1) {
                // Older unreadable data must not prevent opening a healthy
                // head. Never offer an image of uncertain origin or status.
                let Ok(prior) = slot.inspect(generation) else {
                    continue;
                };
                let Some(image) = prior.image else { continue };
                if !acceptable(&image, identity) || !summary::can_copy(image.raw()) {
                    continue;
                }
                selection.recovery = Some(Branch {
                    slot: super::id(n),
                    generation,
                    sha256: prior.sha256,
                });
                entry.recovery = Some(
                    Version::verified(&image, generation, prior.saved_at)
                        .with_details(prior.details.as_deref()),
                );
                break;
            }
        }
        entry.selection = Some(selection);
        Ok(Some(entry))
    }

    pub(super) fn current_auto(
        &self,
        slot: &Slot,
        selection: &Selection,
    ) -> Result<Option<(Automatic, SaveDetails)>> {
        let Some(point) = slot.automatic()? else {
            return Ok(None);
        };
        let (generation, hash) = selection
            .head
            .as_ref()
            .map_or((0, ""), |b| (b.generation, b.sha256.as_str()));
        if point.parent < generation {
            return Ok(None);
        }
        if point.parent != generation || point.parent_sha256 != hash {
            return Err(Error::Incompatible);
        }
        let details = SaveDetails::decode(&point.details).ok_or(Error::Damaged)?;
        if !automatic::verified(&point.image, &details, self.fingerprint) {
            return Err(Error::Damaged);
        }
        Ok(Some((point, details)))
    }
}
