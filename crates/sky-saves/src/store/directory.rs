//! Profile inventory and small replaceable labels. The slot directories and
//! generation manifests remain readable by clients predating the catalog.
//! Listing never creates a folder, a slot, a generation or a lock file.

use super::{
    File, LOCK, MAX_METADATA, META, PENDING, Path, PathBuf, Result, Slot, StoreError, check_path,
    digest, exclusive, fs, generation_name, io, public_io_error, read_bounded, sync_dir, valid_id,
};
use crate::SaveImage;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Write;
use std::time::UNIX_EPOCH;

#[cfg(test)]
mod tests;

const DETAILS: &str = "catalog";
const VERSION: u32 = 1;

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Branch {
    pub slot: String,
    pub generation: u64,
    pub sha256: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SlotDetails {
    /// Zero means no label has ever been published for this slot.
    pub revision: u64,
    pub name: Option<String>,
    pub archived: bool,
    pub parent: Option<Branch>,
    /// Monotonic ordering within the profile, independent of clock changes.
    pub play_order: u64,
    pub last_used: Option<u64>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Label {
    schema: u32,
    profile: String,
    slot: String,
    context: [u8; 32],
    details: SlotDetails,
    sha256: String,
}

impl Label {
    fn checksum(&self) -> Result<String> {
        let fields = (
            self.schema,
            &self.profile,
            &self.slot,
            self.context,
            &self.details,
        );
        Ok(digest(
            &serde_json::to_vec(&fields).map_err(io::Error::other)?,
        ))
    }
}

fn valid_digest(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
}

fn validate_details(id: &str, details: &SlotDetails) -> Result<()> {
    if details.revision == 0
        || details
            .name
            .as_ref()
            .is_some_and(|value| value.len() > MAX_METADATA)
        || details.parent.as_ref().is_some_and(|parent| {
            !valid_id(&parent.slot)
                || parent.slot == id
                || parent.generation == 0
                || !valid_digest(&parent.sha256)
        })
    {
        return Err(StoreError::Corrupt);
    }
    Ok(())
}

pub(super) fn exists(path: &Path, directory: bool) -> Result<bool> {
    match check_path(path, directory) {
        Ok(()) => Ok(true),
        Err(StoreError::Io(e)) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

/// A short-lived view of a single trusted, private application profile.
pub struct Directory {
    root: PathBuf,
    profile: String,
    context: [u8; 32],
}

/// Serialize only catalog edits and allocation. A running session keeps
/// its own Slot lock, never the entire profile lock.
pub struct DirectoryLock<'a> {
    directory: &'a Directory,
    _lock: File,
}

impl Directory {
    pub fn new(root: &Path, profile: &str, context: [u8; 32]) -> Result<Self> {
        if !valid_id(profile) {
            return Err(StoreError::InvalidId);
        }
        check_path(root, true)?;
        Ok(Self {
            root: root.canonicalize()?,
            profile: profile.into(),
            context,
        })
    }

    fn dir(&self, leaf: &str) -> PathBuf {
        self.root.join("profiles").join(&self.profile).join(leaf)
    }

    fn present(&self, leaf: &str) -> Result<bool> {
        let mut path = self.root.clone();
        for component in ["profiles", &self.profile, leaf] {
            path.push(component);
            if !exists(&path, true)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Bind an in-memory selection to this root as well as the edition.
    /// Never persisted: moving a complete profile does not invalidate it.
    pub fn identity(&self) -> [u8; 32] {
        Sha256::new()
            .chain_update(self.context)
            .chain_update(self.profile.as_bytes())
            .chain_update([0])
            .chain_update(self.root.as_os_str().as_encoded_bytes())
            .finalize()
            .into()
    }

    pub fn lock(&self) -> Result<DirectoryLock<'_>> {
        let mut path = self.root.clone();
        for component in ["profiles", &self.profile, DETAILS] {
            let child = path.join(component);
            match fs::create_dir(&child) {
                Ok(()) => (),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
                Err(e) => return Err(e.into()),
            }
            check_path(&child, true)?;
            sync_dir(&path)?;
            path = child;
        }
        let lock = exclusive(&path.join(".catalog.lock"), true)?;
        sync_dir(&path)?;
        Ok(DirectoryLock {
            directory: self,
            _lock: lock,
        })
    }

    /// Candidate identifiers only. Each slot still needs its own checks.
    pub fn ids(&self) -> Result<Vec<String>> {
        let mut ids = Vec::new();
        if self.present("saves")? {
            for entry in fs::read_dir(self.dir("saves"))? {
                if let Ok(id) = entry?.file_name().into_string()
                    && valid_id(&id)
                {
                    ids.push(id);
                }
            }
        }
        Ok(ids)
    }

    fn slot_path(&self, id: &str) -> Result<PathBuf> {
        if !valid_id(id) {
            return Err(StoreError::InvalidId);
        }
        let path = self.dir("saves").join(id);
        if !self.present("saves")? || !exists(&path, true)? {
            return Err(StoreError::Missing);
        }
        Ok(path)
    }

    /// A blank reservation (including a busy one) is not a playthrough.
    /// Unknown names are inspected under lock, never assumed to be blank.
    pub fn is_empty(&self, id: &str) -> Result<bool> {
        for entry in fs::read_dir(self.slot_path(id)?)? {
            let name = entry?.file_name();
            if name != LOCK && !name.to_string_lossy().starts_with(PENDING) {
                return Ok(false);
            }
        }
        Ok(!super::automatic::present(
            &self.dir(super::automatic::FOLDER),
            id,
        )?)
    }

    pub fn existing(&self, id: &str) -> Result<Slot> {
        Slot::acquire(self.slot_path(id)?, &self.profile, id, self.context, false)
    }

    pub fn details(&self, id: &str) -> Result<SlotDetails> {
        if !valid_id(id) {
            return Err(StoreError::InvalidId);
        }
        let path = self.dir(DETAILS).join(format!("{id}.json"));
        if !self.present(DETAILS)? || !exists(&path, false)? {
            return Ok(SlotDetails::default());
        }
        #[derive(Deserialize)]
        struct Version {
            schema: u32,
        }
        let bytes = read_bounded(&path, MAX_METADATA)?;
        let version: Version = serde_json::from_slice(&bytes).map_err(|_| StoreError::Corrupt)?;
        if version.schema != VERSION {
            return Err(StoreError::UnsupportedSchema(version.schema));
        }
        let label: Label = serde_json::from_slice(&bytes).map_err(|_| StoreError::Corrupt)?;
        if label.profile != self.profile || label.slot != id {
            return Err(StoreError::Corrupt);
        }
        if label.context != self.context {
            return Err(StoreError::IncompatibleContext);
        }
        validate_details(id, &label.details)?;
        if label.sha256 != label.checksum()? {
            return Err(StoreError::Corrupt);
        }
        Ok(label.details)
    }
}

impl DirectoryLock<'_> {
    /// The caller also holds the target slot exclusively. New branch labels
    /// are durable before the first generation makes the branch visible.
    pub fn update(&self, slot: &Slot, details: SlotDetails) -> Result<()> {
        self.publish(slot, details, |_| Ok(()))
    }

    fn publish(
        &self,
        slot: &Slot,
        mut details: SlotDetails,
        mut check: impl FnMut(bool) -> io::Result<()>,
    ) -> Result<()> {
        let d = self.directory;
        if slot.profile != d.profile
            || slot.context != d.context
            || slot.dir != d.slot_path(&slot.id)?
        {
            return Err(StoreError::IncompatibleContext);
        }
        let original = d.details(&slot.id)?;
        if original.revision != details.revision {
            return Err(StoreError::Busy);
        }
        // A branch origin is attached before its first publication. Edits
        // to an established playthrough cannot add, replace or erase it.
        if original.parent != details.parent
            && (!slot.history()?.is_empty() || slot.has_automatic()?)
        {
            return Err(StoreError::Corrupt);
        }
        // Existing sessions enter through a read-only inventory. Complete
        // the parent barrier that an interrupted slot creator may have missed.
        sync_dir(&d.dir("saves"))?;
        details.revision = details
            .revision
            .checked_add(1)
            .ok_or(StoreError::GenerationExhausted)?;
        validate_details(&slot.id, &details)?;
        let mut label = Label {
            schema: VERSION,
            profile: d.profile.clone(),
            slot: slot.id.clone(),
            context: d.context,
            sha256: String::new(),
            details,
        };
        label.sha256 = label.checksum()?;
        let bytes = serde_json::to_vec(&label).map_err(io::Error::other)?;
        if bytes.len() > MAX_METADATA {
            return Err(StoreError::Corrupt);
        }
        let parent = d.dir(DETAILS);
        let path = parent.join(format!("{}.json", slot.id));
        let mut stage = tempfile::Builder::new()
            .prefix(PENDING)
            .tempfile_in(&parent)?;
        stage.write_all(&bytes)?;
        stage.as_file().sync_all()?;
        if read_bounded(stage.path(), MAX_METADATA)? != bytes {
            return Err(StoreError::Corrupt);
        }
        check(false)?;
        stage.persist(path).map_err(|e| e.error)?;
        check(true)
            .and_then(|()| sync_dir(&parent))
            .map_err(|e| StoreError::DetailsUnconfirmed(public_io_error(e)))
    }
}

/// A checked manifest, with no image when the payload is damaged.
/// The timestamp is for display only and never orders generations.
pub struct Inspection {
    pub sha256: String,
    pub saved_at: Option<u64>,
    pub image: Option<SaveImage>,
    /// Optional, validated display annex from this exact generation.
    pub details: Option<Vec<u8>>,
}

impl Slot {
    /// Validate the manifest and payload together. Only a recognized,
    /// matching manifest can authorize a separate recovery decision.
    pub fn inspect(&self, generation: u64) -> Result<Inspection> {
        let path = self.dir.join(generation_name(generation));
        if generation == 0 || !exists(&path, true)? {
            return Err(StoreError::Missing);
        }
        let meta = self.read_metadata(&path, generation)?;
        if !valid_digest(&meta.sha256) {
            return Err(StoreError::Corrupt);
        }
        let saved_at = fs::symlink_metadata(path.join(META))?
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|t| t.as_secs());
        let sha256 = meta.sha256.clone();
        let image = match Self::read_payload(&path, meta) {
            Ok(image) => Some(image),
            Err(StoreError::Corrupt) => None,
            Err(e) => return Err(e),
        };
        let details = image
            .as_ref()
            .and_then(|_| self.read_details(&path, generation, &sha256).ok());
        Ok(Inspection {
            sha256,
            saved_at,
            image,
            details,
        })
    }
}
