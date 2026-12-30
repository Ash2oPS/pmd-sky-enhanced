//! Two replaceable automatic points under the owning slot's exclusive lock.
//! Neither is a native generation. A fresh reader can still open the native
//! history with an older client. Only the optional display annex lives next
//! to a manual save, inside the same immutable directory publication.
use super::{
    EEPROM_BYTES, Format, MAX_METADATA, PENDING, Path, PathBuf, Result, SaveImage, Slot,
    StoreError, check_path, directory::exists, fs, io, public_io_error, read_bounded, sync_dir,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Write;
use std::time::UNIX_EPOCH;

#[cfg(test)]
mod tests;

pub(super) const FOLDER: &str = "automatic";
pub(super) const DETAILS: &str = "details.json";
const SCHEMA: u32 = 1;
const MAX_DETAILS: usize = 1024;
// In JSON, a byte occupies up to three digits and a delimiter.
const MAX_RECORD: usize = MAX_METADATA + 4 * MAX_DETAILS;

/// Sequence numbers order automatic points only. A later manual publication
/// supersedes both banks, even if the device's wall clock moved backwards.
pub struct Automatic {
    pub sequence: u64,
    pub parent: u64,
    pub parent_sha256: String,
    pub sha256: [u8; 32],
    pub saved_at: Option<u64>,
    pub image: SaveImage,
    pub details: Vec<u8>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    schema: u32,
    profile: String,
    slot: String,
    context: [u8; 32],
    /// Zero identifies a manual display annex, which never carries raw bytes.
    sequence: u64,
    parent: u64,
    parent_sha256: String,
    details: Vec<u8>,
    sha256: [u8; 32],
}

impl Record {
    fn checksum(&self, raw: &[u8]) -> Result<[u8; 32]> {
        let fields = (
            self.schema,
            &self.profile,
            &self.slot,
            self.context,
            self.sequence,
            self.parent,
            &self.parent_sha256,
            &self.details,
        );
        Ok(Sha256::new()
            .chain_update(b"sky-save-details\0")
            .chain_update(serde_json::to_vec(&fields).map_err(io::Error::other)?)
            .chain_update(raw)
            .finalize()
            .into())
    }
}

fn bank(dir: &Path, id: &str, index: u64) -> PathBuf {
    dir.join(format!("{id}.{}.auto", index % 2))
}

pub(super) fn present(dir: &Path, id: &str) -> Result<bool> {
    Ok(exists(dir, true)?
        && (exists(&bank(dir, id, 0), false)? || exists(&bank(dir, id, 1), false)?))
}

impl Slot {
    fn profile_dir(&self) -> Result<&Path> {
        self.dir
            .parent()
            .and_then(Path::parent)
            .ok_or(StoreError::UnsafePath)
    }

    /// Even a damaged or incompatible automatic point reserves this slot.
    pub fn has_automatic(&self) -> Result<bool> {
        present(&self.profile_dir()?.join(FOLDER), &self.id)
    }

    fn record(
        &self,
        sequence: u64,
        parent: u64,
        parent_sha256: &str,
        details: &[u8],
        raw: &[u8],
    ) -> Result<Vec<u8>> {
        if details.len() > MAX_DETAILS {
            return Err(StoreError::Corrupt);
        }
        let mut record = Record {
            schema: SCHEMA,
            profile: self.profile.clone(),
            slot: self.id.clone(),
            context: self.context,
            sequence,
            parent,
            parent_sha256: parent_sha256.to_owned(),
            details: details.to_owned(),
            sha256: [0; 32],
        };
        record.sha256 = record.checksum(raw)?;
        let bytes = serde_json::to_vec(&record).map_err(io::Error::other)?;
        if bytes.len() > MAX_RECORD {
            return Err(StoreError::Corrupt);
        }
        Ok(bytes)
    }

    fn parse_record(&self, bytes: &[u8], raw: &[u8]) -> Result<Record> {
        #[derive(Deserialize)]
        struct Version {
            schema: u32,
        }
        let version: Version = serde_json::from_slice(bytes).map_err(|_| StoreError::Corrupt)?;
        if version.schema != SCHEMA {
            return Err(StoreError::UnsupportedSchema(version.schema));
        }
        let record: Record = serde_json::from_slice(bytes).map_err(|_| StoreError::Corrupt)?;
        if record.profile != self.profile
            || record.slot != self.id
            || record.context != self.context
        {
            return Err(StoreError::IncompatibleContext);
        }
        if record.details.len() > MAX_DETAILS || record.sha256 != record.checksum(raw)? {
            return Err(StoreError::Corrupt);
        }
        Ok(record)
    }

    pub(super) fn attach(&self, generation: u64, hash: &str, details: &[u8]) -> Result<Vec<u8>> {
        if details.is_empty() {
            return Ok(Vec::new());
        }
        self.record(0, generation, hash, details, &[])
    }

    pub(super) fn read_details(&self, dir: &Path, generation: u64, hash: &str) -> Result<Vec<u8>> {
        let bytes = read_bounded(&dir.join(DETAILS), MAX_RECORD)?;
        let record = self.parse_record(&bytes, &[])?;
        if record.sequence != 0 || record.parent != generation || record.parent_sha256 != hash {
            return Err(StoreError::Corrupt);
        }
        Ok(record.details)
    }

    fn read_bank(&self, path: &Path, index: u64) -> Result<Automatic> {
        let mut bytes = read_bounded(path, EEPROM_BYTES + MAX_RECORD)?;
        let Some((raw, json)) = bytes.split_at_checked(EEPROM_BYTES) else {
            return Err(StoreError::Corrupt);
        };
        let record = self.parse_record(json, raw)?;
        if record.sequence == 0
            || record.sequence % 2 != index % 2
            || SaveImage::detect(raw) != Ok(Format::Raw)
        {
            return Err(StoreError::Corrupt);
        }
        bytes.truncate(EEPROM_BYTES);
        let saved_at = fs::symlink_metadata(path)?
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|t| t.as_secs());
        Ok(Automatic {
            sequence: record.sequence,
            parent: record.parent,
            parent_sha256: record.parent_sha256,
            saved_at,
            sha256: record.sha256,
            image: SaveImage {
                bytes,
                format: Format::Raw,
                origin_context: Some(self.context),
            },
            details: record.details,
        })
    }

    /// The caller still verifies game semantics and the exact native parent.
    /// An incompatible identity or unknown schema must never be overwritten.
    pub fn automatic(&self) -> Result<Option<Automatic>> {
        let dir = self.profile_dir()?.join(FOLDER);
        if !exists(&dir, true)? {
            return Ok(None);
        }
        let mut latest: Option<Automatic> = None;
        let mut damaged = false;
        for index in 0..2 {
            let path = bank(&dir, &self.id, index);
            if !exists(&path, false)? {
                continue;
            }
            match self.read_bank(&path, index) {
                Ok(point) => {
                    if latest
                        .as_ref()
                        .is_none_or(|old| point.sequence > old.sequence)
                    {
                        latest = Some(point);
                    }
                }
                Err(StoreError::Corrupt) => damaged = true,
                Err(e) => return Err(e),
            }
        }
        if damaged && latest.is_none() {
            return Err(StoreError::Corrupt);
        }
        Ok(latest)
    }

    pub fn commit_automatic(
        &mut self,
        image: &SaveImage,
        details: &[u8],
        expected_parent: u64,
    ) -> Result<u64> {
        self.publish_automatic(image, details, expected_parent, |_| Ok(()))
    }

    fn publish_automatic(
        &mut self,
        image: &SaveImage,
        details: &[u8],
        expected_parent: u64,
        mut check: impl FnMut(bool) -> io::Result<()>,
    ) -> Result<u64> {
        if image.format() != Format::Raw || details.len() > MAX_DETAILS {
            return Err(StoreError::Corrupt);
        }
        if image.origin_context.is_some_and(|id| id != self.context) {
            return Err(StoreError::IncompatibleContext);
        }
        let head = self.history()?.first().copied().unwrap_or_default();
        if head != expected_parent {
            return Err(StoreError::Busy);
        }
        let hash = if head == 0 {
            String::new()
        } else {
            let parent = self.inspect(head)?;
            if parent.image.is_none() {
                return Err(StoreError::Corrupt);
            }
            parent.sha256
        };
        let previous = self.automatic()?;
        if previous.as_ref().is_some_and(|old| {
            old.parent > head || (old.parent == head && old.parent_sha256 != hash)
        }) {
            return Err(StoreError::IncompatibleContext);
        }
        let sequence = previous
            .map_or(0, |p| p.sequence)
            .checked_add(1)
            .ok_or(StoreError::GenerationExhausted)?;
        let bytes = self.record(sequence, head, &hash, details, image.raw())?;
        let profile = self.profile_dir()?;
        let dir = profile.join(FOLDER);
        match fs::create_dir(&dir) {
            Ok(()) => (),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
            Err(e) => return Err(e.into()),
        }
        check_path(&dir, true)?;
        sync_dir(profile)?;
        let mut stage = tempfile::Builder::new().prefix(PENDING).tempfile_in(&dir)?;
        stage.write_all(image.raw())?;
        stage.write_all(&bytes)?;
        stage.as_file().sync_all()?;
        let verified = self.read_bank(stage.path(), sequence)?;
        if verified.sequence != sequence
            || verified.image.raw() != image.raw()
            || verified.details != details
            || verified.parent != head
            || verified.parent_sha256 != hash
        {
            return Err(StoreError::Corrupt);
        }
        check(false)?;
        stage
            .persist(bank(&dir, &self.id, sequence))
            .map_err(|e| e.error)?;
        check(true)
            .and_then(|()| sync_dir(&dir))
            .map_err(|source| StoreError::PublishedUnconfirmed {
                generation: sequence,
                source: public_io_error(source),
            })?;
        Ok(sequence)
    }
}
