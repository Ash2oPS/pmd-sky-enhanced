//! A session may only publish completed writes from its private cartridge.
//! The simulation never lends RAM to another thread. Only immutable, validated
//! 128 KiB images cross this channel. Shutdown waits for publication receipts.
use crate::machine::{Machine, autosave::Tracker};
use crate::summary::SaveDetails;
use sha2::{Digest, Sha256};
use sky_saves::{
    ChecksumProfile, ChecksumReport, EEPROM_BYTES, RegionChecksum, SaveImage, Slot, StoreError,
};
use std::io::Read;
use std::path::Path;

mod automatic;
pub mod catalog;
pub use automatic::AutoStatus;
mod writer;
use writer::Writer;
mod promotion;
pub use promotion::{promote_trial, verify_promotion};

const QUIET_FRAMES: u64 = 8;

#[derive(Debug)]
pub enum Failure {
    Storage(StoreError),
    InvalidNativeData,
    Worker,
    WrongSession,
}
impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "private save failure {self:?}")
    }
}
impl std::error::Error for Failure {}
impl From<StoreError> for Failure {
    fn from(e: StoreError) -> Self {
        Self::Storage(e)
    }
}
type Result<T> = std::result::Result<T, Failure>;

/// Stable domain for this EU cartridge and raw save layout. Use the
/// verified source identity, independent of in-memory player tables.
pub fn context(fingerprint: [u8; 32]) -> [u8; 32] {
    Sha256::new()
        .chain_update(b"sky-player:1\0C2SP:0\0eeprom:131072\0mods:0\0")
        .chain_update(fingerprint)
        .finalize()
        .into()
}
// The control page can precede both normal records, follow a quicksave,
// or be the only page written when consuming an interrupted adventure.
// The header is the wrapping sum of the remaining 63 little-endian words.
const CONTROL: usize = 0x1ea00;
const PAGE: usize = 256;
const NORMAL_END: (usize, usize) = (0xb600, 0x5c);
fn quick_region(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(&bytes[0x19000..0x1e800]).into()
}
fn at_boundary(last: Option<(usize, usize)>, previous: &[u8; 32], bytes: &[u8]) -> bool {
    match last {
        Some((CONTROL, PAGE)) => true,
        // A quicksave writes its 88 pages before the two normal records.
        // Do not publish those records until the following control page.
        Some(NORMAL_END) => &quick_region(bytes) == previous,
        _ => false,
    }
}
fn control_page(image: &SaveImage) -> bool {
    let bytes = &image.raw()[CONTROL..CONTROL + PAGE];
    let mut words = bytes
        .as_chunks::<4>()
        .0
        .iter()
        .copied()
        .map(u32::from_le_bytes);
    let expected = words.next().unwrap();
    bytes.iter().any(|b| *b != 0) && words.fold(0, u32::wrapping_add) == expected
}
fn acceptable(image: &SaveImage, id: [u8; 32]) -> bool {
    use RegionChecksum::{Blank, Matches};
    let report = image.compare_checksums(ChecksumProfile::EuropeanBaseRev0 { context_sha256: id });
    // On the verified normal-save path, the second record becomes valid
    // before the first one has even begun. Never expose that intermediate state.
    matches!(
        report,
        ChecksumReport::Compared {
            first: Matches,
            second: Matches,
            quicksave: Matches | Blank
        }
    ) && image.raw()[..0xb65c] == image.raw()[0xc800..0x17e5c]
        && control_page(image)
}

/// Check a caller-identified raw EU save, with no storage or session mutation.
pub fn check_trial(path: &Path) -> Result<SaveImage> {
    let metadata = path.symlink_metadata().map_err(StoreError::from)?;
    if !metadata.is_file() || metadata.len() != EEPROM_BYTES as u64 {
        return Err(Failure::InvalidNativeData);
    }
    let mut bytes = vec![0; EEPROM_BYTES];
    let mut file = std::fs::File::open(path).map_err(StoreError::from)?;
    file.read_exact(&mut bytes).map_err(StoreError::from)?;
    if file.read(&mut [0]).map_err(StoreError::from)? != 0 {
        return Err(Failure::InvalidNativeData);
    }
    let image = SaveImage::parse(&bytes).map_err(|_| Failure::InvalidNativeData)?;
    if !acceptable(&image, [0; 32]) {
        return Err(Failure::InvalidNativeData);
    }
    Ok(image)
}

/// Seed an isolated slot only once. Never supersede its current head on restart.
/// The caller verified the input belongs to the same unmodified EU cartridge.
pub fn seed_trial(root: &Path, path: &Path, fingerprint: [u8; 32]) -> Result<u64> {
    let id = context(fingerprint);
    let image = check_trial(path)?;
    let mut slot = Slot::open(root, "local", "trial", id)?;
    if let Some(&head) = slot.history()?.first() {
        if slot.load(1)?.raw() != image.raw() || !acceptable(&slot.load(head)?, id) {
            return Err(Failure::InvalidNativeData);
        }
        return Ok(head);
    }
    let head = slot.commit(&image)?;
    if slot.load(head)?.raw() != image.raw() {
        return Err(Failure::InvalidNativeData);
    }
    Ok(head)
}

enum Initial {
    Head,
    EarlierManual(SaveImage),
    Automatic(SaveImage, SaveDetails),
}

pub struct NativeStore {
    // Both are allocated once at slot selection. Do not copy the queued
    // request and two party descriptions through every menu outcome.
    writer: Box<Writer>,
    automatic: Box<automatic::Session>,
    tracker: Option<Box<Tracker>>,
    fingerprint: [u8; 32],
    current: u64,
    submitted: u64,
    quick: [u8; 32],
    last_change: u64,
}
impl NativeStore {
    /// A locally provisioned read-only seed selects a distinct test profile.
    /// Missing and unreadable are different. Never silently load another slot.
    pub fn selected(root: &Path, machine: &mut Machine) -> Result<Self> {
        if machine.frames() != 0 || machine.cycles() != 0 || machine.revision() != 0 {
            return Err(Failure::WrongSession);
        }
        let source = root.join("trial.sav");
        let slot_id = match source.symlink_metadata() {
            Ok(_) => {
                seed_trial(root, &source, machine.fingerprint())?;
                "trial"
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => "main",
            Err(error) => return Err(StoreError::from(error).into()),
        };
        Self::open(root, slot_id, machine)
    }

    /// The caller owns a trusted private root. No image may be loaded twice
    /// into a running machine or from a slot with an invalid head generation.
    pub fn open(root: &Path, slot_id: &str, machine: &mut Machine) -> Result<Self> {
        Self::open_in_profile(root, "local", slot_id, machine)
    }

    fn open_in_profile(
        root: &Path,
        profile: &str,
        slot_id: &str,
        machine: &mut Machine,
    ) -> Result<Self> {
        if machine.frames() != 0 || machine.cycles() != 0 || machine.revision() != 0 {
            return Err(Failure::WrongSession);
        }
        let id = context(machine.fingerprint());
        let slot = Slot::open(root, profile, slot_id, id)?;
        Self::from_locked(slot, machine)
    }

    // Keep the lock acquired during selection through the entire session.
    // Start the worker before loading the machine: an error must leave the
    // unstepped machine available to the menu for another selection.
    fn from_locked(slot: Slot, machine: &mut Machine) -> Result<Self> {
        Self::start(slot, machine, false, Initial::Head)
    }

    fn start(slot: Slot, machine: &mut Machine, player: bool, source: Initial) -> Result<Self> {
        let fingerprint = machine.fingerprint();
        let generation = slot.history()?.first().copied().unwrap_or(0);
        let mut interrupted = None;
        let (image, initial) = match source {
            Initial::Automatic(image, details) => (Some(image), Some(details)),
            // Continue publishing from the actual head even when the chosen
            // normal image predates a consumed voluntary interruption.
            Initial::EarlierManual(image) => (Some(image), None),
            Initial::Head if player && machine.has_families() && generation != 0 => {
                let record = slot.inspect(generation)?;
                let image = record.image.ok_or(Failure::InvalidNativeData)?;
                interrupted = record
                    .details
                    .as_deref()
                    .and_then(SaveDetails::decode)
                    .filter(|details| details.matches_image(&image));
                (Some(image), None)
            }
            Initial::Head if generation != 0 => (Some(slot.load(generation)?), None),
            Initial::Head if slot.has_automatic()? => return Err(Failure::WrongSession),
            Initial::Head => (None, None),
        };
        let automatic = automatic::Session::new(player, initial, image.as_ref());
        let mut writer = Writer::new(slot, generation, 0)?;
        if let Some(image) = image.as_ref()
            && (!acceptable(image, context(fingerprint)) || !machine.load_save(image.raw()))
        {
            return Err(Failure::InvalidNativeData);
        }
        let current = machine.revision();
        writer.confirmed = current;
        let mut store = Self {
            writer: Box::new(writer),
            automatic: Box::new(automatic),
            tracker: None,
            fingerprint,
            current,
            submitted: current,
            quick: quick_region(machine.save()),
            last_change: 0,
        };
        if player {
            use crate::summary::{Interruption, read};
            if let Some(details) = store.initial_auto().or(interrupted.as_ref()) {
                machine.restore_effects(details);
            }
            if image.is_some()
                && (store.initial_auto().is_some()
                    || matches!(
                        read(machine.save()).interruption,
                        Interruption::Normal | Interruption::Active
                    ))
            {
                machine.request_resume();
            }
            store.tracker = Some(Box::new(Tracker::new(machine, store.initial_auto())));
        }
        Ok(store)
    }
    pub fn generation(&self) -> u64 {
        self.writer.generation
    }
    pub fn dirty(&self) -> bool {
        self.current != self.writer.confirmed || self.writer.pending != 0
    }
    fn update(&mut self, m: &Machine, wait: bool) -> Result<()> {
        self.writer.check(false)?;
        if m.fingerprint() != self.fingerprint
            || m.revision() < self.current
            || m.frames() < self.last_change
        {
            return Err(Failure::WrongSession);
        }
        // A direct flush can be the first observation of a completed native
        // write. Gather its details before deciding whether to publish.
        if let Some(mut tracker) = self.tracker.take() {
            tracker.observe(m, self);
            self.tracker = Some(tracker);
        }
        if m.revision() != self.current {
            self.current = m.revision();
            self.last_change = m.frames();
        }
        if self.current != self.submitted
            && m.save_idle()
            && (wait || m.frames().saturating_sub(self.last_change) >= QUIET_FRAMES)
            && at_boundary(m.completed_write(), &self.quick, m.save())
        {
            let Ok(image) = SaveImage::parse(m.save()) else {
                return Err(Failure::InvalidNativeData);
            };
            if !acceptable(&image, context(self.fingerprint)) {
                if wait {
                    return Err(Failure::InvalidNativeData);
                }
                self.last_change = m.frames();
                return Ok(());
            }
            if self.automatic.control_only(&image, m.completed_write()) {
                // Only the private session consumes an automatic interruption.
                // No native generation or change to the reusable point.
                self.writer.confirmed = self.current;
            } else {
                let details = self.automatic.native_write(&image);
                self.writer.publish(image, self.current, details)?;
            }
            self.submitted = self.current;
            self.quick = quick_region(m.save());
        }
        if wait {
            self.writer.check(true)?;
        }
        Ok(())
    }
    pub fn after_frame(&mut self, m: &Machine) -> Result<()> {
        self.update(m, false)
    }
    pub fn flush(&mut self, m: &Machine) -> Result<()> {
        self.update(m, true)?;
        if self.dirty() {
            return Err(Failure::InvalidNativeData);
        }
        Ok(())
    }
}

#[cfg(test)]
mod cut_tests;

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(windows)]
    mod slot_process;

    pub(super) fn sample(n: u32) -> SaveImage {
        let mut b = vec![0; sky_saves::EEPROM_BYTES];
        b[0..4].copy_from_slice(&n.to_le_bytes());
        b[4..8].copy_from_slice(&n.to_le_bytes());
        b.copy_within(..0xb65c, 0xc800);
        b[CONTROL..CONTROL + 4].copy_from_slice(&n.to_le_bytes());
        b[CONTROL + 4..CONTROL + 8].copy_from_slice(&n.to_le_bytes());
        SaveImage::parse(&b).unwrap()
    }
    #[test]
    fn normal_record_ends_at_92_bytes_and_changed_interrupt_waits_for_control() {
        let mut bytes = sample(13).raw().to_vec();
        let prior = quick_region(&bytes);
        assert!(at_boundary(Some((0xb600, 92)), &prior, &bytes));
        for last in [
            None,
            Some((0xb600, 91)),
            Some((0x17e00, 92)),
            Some((0x1e700, 256)),
            Some((CONTROL, 255)),
        ] {
            assert!(!at_boundary(last, &prior, &bytes));
        }
        bytes[0x19000] = 9;
        bytes[0x19004] = 9;
        assert!(acceptable(
            &SaveImage::parse(&bytes).unwrap(),
            context([1; 32])
        ));
        assert!(!at_boundary(Some(NORMAL_END), &prior, &bytes));
        assert!(at_boundary(Some((CONTROL, PAGE)), &prior, &bytes));
        assert!(at_boundary(Some(NORMAL_END), &quick_region(&bytes), &bytes));
    }
    #[test]
    fn test_seed_never_replaces_progress_or_another_slot() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let path = root.join("trial.sav");
        let seed = sample(10);
        let fingerprint = [7; 32];
        let id = context(fingerprint);
        let mut main = Slot::open(root, "local", "main", id).unwrap();
        main.commit(&sample(60)).unwrap();
        let start = || seed_trial(root, &path, fingerprint);
        let trial = || Slot::open(root, "local", "trial", id).unwrap();
        std::fs::write(&path, seed.raw()).unwrap();
        assert_eq!(start().unwrap(), 1);
        trial().commit(&sample(20)).unwrap();
        assert_eq!(start().unwrap(), 2);
        assert_eq!(trial().latest().unwrap().raw(), sample(20).raw());
        assert!(seed_trial(root, &path, [8; 32]).is_err());
        std::fs::write(&path, sample(15).raw()).unwrap();
        assert!(start().is_err());
        let mut data = seed.raw().to_owned();
        for at in [0x100, 0x19008, CONTROL + 40, CONTROL + 255] {
            data[at] ^= 1;
            assert!(!acceptable(&SaveImage::parse(&data).unwrap(), id));
            std::fs::write(&path, &data).unwrap();
            assert!(start().is_err());
            data[at] ^= 1;
        }
        std::fs::write(&path, &data[..EEPROM_BYTES - 1]).unwrap();
        assert!(start().is_err());
        assert_eq!(trial().history().unwrap(), [2, 1]);
        assert_eq!(trial().load(1).unwrap().raw(), seed.raw());
        assert_eq!(main.latest().unwrap().raw(), sample(60).raw());
    }
    #[test]
    fn writer_orders_receipts_and_releases_lock() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let id = context([0; 32]);
        let open = || Slot::open(root, "local", "main", id);
        {
            let mut writer = Writer::new(open().unwrap(), 0, 0).unwrap();
            assert!(matches!(open(), Err(StoreError::Busy)));
            for n in 1..=4 {
                let img = sample(n);
                assert!(acceptable(&img, id));
                writer.publish(img, u64::from(n) * 50, Vec::new()).unwrap();
            }
            writer.check(true).unwrap();
            assert_eq!((writer.generation, writer.confirmed), (4, 200));
        }
        let slot = open().unwrap();
        assert_eq!(slot.history().unwrap(), [4, 3, 2, 1]);
        for n in 1..=4 {
            assert_eq!(slot.load(n).unwrap().raw(), sample(n as u32).raw());
        }
    }
    #[test]
    fn reject_damaged_native_save_and_distinct_cartridge_context() {
        let id = context([0; 32]);
        assert_ne!(id, context([1; 32]));
        let mut bytes = sample(15).raw().to_vec();
        let earlier = sample(12);
        bytes[0xc800..0x17e5c].copy_from_slice(&earlier.raw()[..0xb65c]);
        assert!(!acceptable(&SaveImage::parse(&bytes).unwrap(), id));
        bytes.copy_within(..0xb65c, 0xc800);
        bytes[1234] = 6;
        assert!(!acceptable(&SaveImage::parse(&bytes).unwrap(), id));
    }
}
