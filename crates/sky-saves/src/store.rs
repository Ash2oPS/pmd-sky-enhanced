//! One immutable directory per committed generation. A directory rename is
//! the sole publication point. Old generations remain available for recovery.

use super::{EEPROM_BYTES, FOOTER_BYTES, Format, SaveImage};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fmt;
use std::fs::{self, File, Metadata, TryLockError};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

pub(crate) mod automatic;
pub(crate) mod directory;
#[cfg(test)]
mod tests;

const SCHEMA: u32 = 1;
const MAX_METADATA: usize = 2048;
const LOCK: &str = ".slot.lock";
const PENDING: &str = ".pending-";
const RAW: &str = "save.sav";
const TAIL: &str = "container.tail";
const META: &str = "metadata.json";

type Result<T> = std::result::Result<T, StoreError>;

#[derive(Debug)]
pub enum StoreError {
    InvalidId,
    UnsafePath,
    Busy,
    Missing,
    Corrupt,
    IncompatibleContext,
    UnsupportedSchema(u32),
    GenerationExhausted,
    Io(io::Error),
    /// The new generation became visible. Inspect it before retrying.
    PublishedUnconfirmed {
        generation: u64,
        source: io::Error,
    },
    /// The new catalog record is visible. Refresh instead of replaying the edit.
    DetailsUnconfirmed(io::Error),
}

impl From<io::Error> for StoreError {
    fn from(error: io::Error) -> Self {
        Self::Io(public_io_error(error))
    }
}

// tempfile can include the private slot path in its error payload. Remove it
// at the boundary, before Display, Debug or the source chain can expose it.
fn public_io_error(error: io::Error) -> io::Error {
    match error.raw_os_error() {
        Some(code) => io::Error::from_raw_os_error(code),
        None => io::Error::from(error.kind()),
    }
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "save I/O error: {error}"),
            Self::PublishedUnconfirmed { generation, source } => {
                write!(
                    f,
                    "generation {generation} published, durability unconfirmed: {source}"
                )
            }
            Self::DetailsUnconfirmed(source) => {
                write!(
                    f,
                    "slot details published, durability unconfirmed: {source}"
                )
            }
            other => write!(f, "save storage error: {other:?}"),
        }
    }
}

impl std::error::Error for StoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error)
            | Self::DetailsUnconfirmed(error)
            | Self::PublishedUnconfirmed { source: error, .. } => Some(error),
            _ => None,
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct MetadataV1 {
    schema: u32,
    profile: String,
    slot: String,
    context_sha256: [u8; 32],
    generation: u64,
    format: Format,
    sha256: String,
}

/// Exclusive access to a single slot. The lock is released on drop, including
/// by the OS on process termination. All cooperating readers use the same lock.
pub struct Slot {
    dir: PathBuf,
    profile: String,
    id: String,
    context: [u8; 32],
    _lock: File,
}

impl Slot {
    /// The root must already be a private, trusted application directory.
    /// Do not use shared storage or a directory writable by other applications.
    /// The caller supplies the identity of its verified compatibility manifest
    /// (edition, save layout, ordered gameplay mods and their versions).
    pub fn open(root: &Path, profile: &str, id: &str, context: [u8; 32]) -> Result<Self> {
        Self::open_with_sync(root, profile, id, context, sync_dir)
    }

    fn open_with_sync(
        root: &Path,
        profile: &str,
        id: &str,
        context: [u8; 32],
        mut sync_parent: impl FnMut(&Path) -> io::Result<()>,
    ) -> Result<Self> {
        if !valid_id(profile) || !valid_id(id) {
            return Err(StoreError::InvalidId);
        }
        check_path(root, true)?;
        let mut dir = root.canonicalize()?;
        for component in ["profiles", profile, "saves", id] {
            let child = dir.join(component);
            match fs::create_dir(&child) {
                Ok(()) => (),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
                Err(e) => return Err(e.into()),
            }
            check_path(&child, true)?;
            // A previous creator may have stopped after mkdir but before the
            // parent sync. An existing name alone is not a durability barrier.
            sync_parent(&dir)?;
            dir = child;
        }
        Self::acquire(dir, profile, id, context, true)
    }

    fn acquire(
        dir: PathBuf,
        profile: &str,
        id: &str,
        context: [u8; 32],
        create: bool,
    ) -> Result<Self> {
        let lock = exclusive(&dir.join(LOCK), create)?;
        Ok(Self {
            dir,
            profile: profile.to_owned(),
            id: id.to_owned(),
            context,
            _lock: lock,
        })
    }

    /// Newest first. Presence in the list does not imply a verified digest.
    pub fn history(&self) -> Result<Vec<u64>> {
        let mut generations = Vec::new();
        for entry in fs::read_dir(&self.dir)? {
            let entry = entry?;
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| StoreError::UnsafePath)?;
            if name == LOCK || name.starts_with(PENDING) {
                continue;
            }
            let generation = name
                .strip_prefix('g')
                .and_then(|v| v.parse::<u64>().ok())
                .filter(|&v| v != 0 && name == generation_name(v))
                .ok_or(StoreError::Corrupt)?;
            check_path(&entry.path(), true)?;
            generations.push(generation);
        }
        generations.sort_unstable_by(|a, b| b.cmp(a));
        Ok(generations)
    }

    /// A corrupt or unsupported head is never silently replaced by older data.
    pub fn latest(&self) -> Result<SaveImage> {
        let generation = self
            .history()?
            .first()
            .copied()
            .ok_or(StoreError::Missing)?;
        self.load(generation)
    }

    pub fn load(&self, generation: u64) -> Result<SaveImage> {
        if generation == 0 {
            return Err(StoreError::Missing);
        }
        let dir = self.dir.join(generation_name(generation));
        match check_path(&dir, true) {
            Err(StoreError::Io(e)) if e.kind() == io::ErrorKind::NotFound => {
                return Err(StoreError::Missing);
            }
            result => result?,
        }
        self.read_image(&dir, generation)
    }

    /// Append without overwriting existing bytes. No automatic history pruning.
    /// External bytes have no recorded context. Their initial association with
    /// this slot requires independent validation by the caller.
    pub fn commit(&mut self, image: &SaveImage) -> Result<u64> {
        self.commit_with_details(image, &[])
    }

    /// Optional display data is bound to this exact slot, generation and
    /// image. Its absence never prevents opening a valid native generation.
    pub fn commit_with_details(&mut self, image: &SaveImage, details: &[u8]) -> Result<u64> {
        if image
            .origin_context
            .is_some_and(|origin| origin != self.context)
        {
            return Err(StoreError::IncompatibleContext);
        }
        let head = self.history()?.first().copied().unwrap_or_default();
        if head != 0 {
            self.load(head)?;
        }
        self.publish(image, head, details, |_| Ok(()))
    }

    /// Restore an explicitly selected, verified generation as a new head.
    pub fn restore(&mut self, generation: u64) -> Result<u64> {
        let image = self.load(generation)?;
        let head = self
            .history()?
            .first()
            .copied()
            .ok_or(StoreError::Missing)?;
        // A deliberate restore may supersede a damaged payload only after
        // establishing the head's schema and full compatibility identity.
        let dir = self.dir.join(generation_name(head));
        check_path(&dir, true)?;
        let meta = self.read_metadata(&dir, head)?;
        match Self::read_payload(&dir, meta) {
            Ok(_) | Err(StoreError::Corrupt) => (),
            Err(error) => return Err(error),
        }
        let details = self.inspect(generation)?.details.unwrap_or_default();
        self.publish(&image, head, &details, |_| Ok(()))
    }

    fn read_image(&self, dir: &Path, generation: u64) -> Result<SaveImage> {
        Self::read_payload(dir, self.read_metadata(dir, generation)?)
    }

    fn read_metadata(&self, dir: &Path, generation: u64) -> Result<MetadataV1> {
        let bytes = read_bounded(&dir.join(META), MAX_METADATA)?;
        #[derive(Deserialize)]
        struct Version {
            schema: u32,
        }
        let version: Version = serde_json::from_slice(&bytes).map_err(|_| StoreError::Corrupt)?;
        if version.schema != SCHEMA {
            return Err(StoreError::UnsupportedSchema(version.schema));
        }
        let meta: MetadataV1 = serde_json::from_slice(&bytes).map_err(|_| StoreError::Corrupt)?;
        if meta.context_sha256 != self.context {
            return Err(StoreError::IncompatibleContext);
        }
        if meta.profile != self.profile || meta.slot != self.id || meta.generation != generation {
            return Err(StoreError::Corrupt);
        }
        Ok(meta)
    }

    fn read_payload(dir: &Path, meta: MetadataV1) -> Result<SaveImage> {
        let mut bytes = read_bounded(&dir.join(RAW), EEPROM_BYTES)?;
        if bytes.len() != EEPROM_BYTES {
            return Err(StoreError::Corrupt);
        }
        let tail = dir.join(TAIL);
        if meta.format != Format::Raw {
            bytes.extend(read_bounded(&tail, EEPROM_BYTES + FOOTER_BYTES)?);
        } else {
            match fs::symlink_metadata(&tail) {
                Err(e) if e.kind() == io::ErrorKind::NotFound => (),
                Err(e) => return Err(e.into()),
                Ok(_) => return Err(StoreError::Corrupt),
            }
        }
        if digest(&bytes) != meta.sha256 {
            return Err(StoreError::Corrupt);
        }
        let format = SaveImage::detect(&bytes).map_err(|_| StoreError::Corrupt)?;
        if format != meta.format {
            return Err(StoreError::Corrupt);
        }
        Ok(SaveImage {
            bytes,
            format,
            origin_context: Some(meta.context_sha256),
        })
    }

    fn publish(
        &mut self,
        image: &SaveImage,
        head: u64,
        details: &[u8],
        mut check: impl FnMut(Step) -> io::Result<()>,
    ) -> Result<u64> {
        let generation = head.checked_add(1).ok_or(StoreError::GenerationExhausted)?;
        let dest = self.dir.join(generation_name(generation));
        let stage = tempfile::Builder::new()
            .prefix(PENDING)
            .tempdir_in(&self.dir)?;
        check(Step::Staged)?;
        let metadata = MetadataV1 {
            schema: SCHEMA,
            profile: self.profile.clone(),
            slot: self.id.clone(),
            context_sha256: self.context,
            generation,
            format: image.format(),
            sha256: digest(image.original()),
        };
        let json = serde_json::to_vec(&metadata).map_err(io::Error::other)?;
        let attached = self.attach(generation, &metadata.sha256, details)?;
        for (name, data) in [
            (RAW, image.raw()),
            (TAIL, &image.original()[EEPROM_BYTES..]),
            (META, json.as_slice()),
            (automatic::DETAILS, attached.as_slice()),
        ] {
            if data.is_empty() {
                continue;
            }
            let mut file = File::create_new(stage.path().join(name))?;
            check(Step::Created(name))?;
            file.write_all(data)?;
            check(Step::Written(name))?;
            file.sync_all()?;
            check(Step::Synced(name))?;
        }
        let verified = self.read_image(stage.path(), generation)?;
        if verified.original() != image.original()
            || (!details.is_empty()
                && self.read_details(stage.path(), generation, &metadata.sha256)? != details)
        {
            return Err(StoreError::Corrupt);
        }
        check(Step::Verified)?;
        sync_dir(stage.path())?;
        check(Step::Ready)?;
        fs::rename(stage.path(), &dest)?;
        // The temporary name no longer belongs to this transaction.
        let _ = stage.keep();
        check(Step::Published)
            .and_then(|()| sync_dir(&self.dir))
            .and_then(|()| check(Step::Confirmed))
            .map_err(|source| StoreError::PublishedUnconfirmed {
                generation,
                source: public_io_error(source),
            })?;
        Ok(generation)
    }
}

fn exclusive(path: &Path, create: bool) -> Result<File> {
    match check_path(path, false) {
        Err(StoreError::Io(e)) if e.kind() == io::ErrorKind::NotFound && create => (),
        result => result?,
    }
    let lock = File::options()
        .create(create)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path)?;
    match lock.try_lock() {
        Ok(()) => Ok(lock),
        Err(TryLockError::WouldBlock) => Err(StoreError::Busy),
        Err(TryLockError::Error(e)) => Err(e.into()),
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Step {
    Staged,
    Created(&'static str),
    Written(&'static str),
    Synced(&'static str),
    Verified,
    Ready,
    Published,
    Confirmed,
}

fn generation_name(generation: u64) -> String {
    format!("g{generation:020}")
}

fn digest(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}

fn valid_id(id: &str) -> bool {
    let reserved = matches!(id, "con" | "aux" | "prn" | "nul")
        || ((id.starts_with("com") || id.starts_with("lpt"))
            && id.len() == 4
            && id.as_bytes()[3].is_ascii_digit());
    !reserved
        && (1..=64).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-'))
}

fn check_path(path: &Path, directory: bool) -> Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    let expected_kind = if directory {
        metadata.is_dir()
    } else {
        metadata.is_file()
    };
    if is_redirect(&metadata) || !expected_kind {
        return Err(StoreError::UnsafePath);
    }
    Ok(())
}

#[cfg(windows)]
fn is_redirect(metadata: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(not(windows))]
fn is_redirect(metadata: &Metadata) -> bool {
    metadata.is_symlink()
}

fn read_bounded(path: &Path, limit: usize) -> Result<Vec<u8>> {
    match check_path(path, false) {
        Err(StoreError::Io(e)) if e.kind() == io::ErrorKind::NotFound => {
            return Err(StoreError::Corrupt);
        }
        result => result?,
    }
    let file = File::open(path)?;
    let len = file.metadata()?.len();
    if len > limit as u64 {
        return Err(StoreError::Corrupt);
    }
    let mut bytes = Vec::with_capacity(len as usize + 1);
    file.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(StoreError::Corrupt);
    }
    Ok(bytes)
}

#[cfg(unix)]
fn sync_dir(dir: &Path) -> io::Result<()> {
    File::open(dir)?.sync_all()
}

// The standard library exposes no portable directory sync on Windows.
// File data is synced, but power-loss durability of the name is unverified.
#[cfg(not(unix))]
fn sync_dir(_dir: &Path) -> io::Result<()> {
    Ok(())
}
