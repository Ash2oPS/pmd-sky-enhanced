//! One bounded, synthetic exercise inside a newly-created private directory.
#![forbid(unsafe_code)]

use sky_saves::{EEPROM_BYTES, SaveImage, Slot, StoreError};
use std::io::ErrorKind;
use std::path::Path;
use std::time::{Duration, Instant};

const CONTEXT: [u8; 32] = [0x42; 32];
const LIMIT: Duration = Duration::from_secs(3);

fn budget(start: Instant) -> Result<(), i32> {
    (start.elapsed() < LIMIT).then_some(()).ok_or(-23)
}

fn timed(
    start: Instant,
    expected: u64,
    operation: impl FnOnce() -> Result<u64, StoreError>,
) -> Result<i64, i32> {
    budget(start)?;
    let before = Instant::now();
    let generation = operation().map_err(|_| -27)?;
    let micros = before.elapsed().as_micros();
    budget(start)?;
    if generation != expected || micros == 0 {
        return Err(-27);
    }
    i64::try_from(micros).map_err(|_| -27)
}

fn exercise(root: &Path, start: Instant) -> Result<[i64; 3], i32> {
    budget(start)?;
    let first = SaveImage::parse(&vec![0x51; EEPROM_BYTES]).map_err(|_| -25)?;
    let second = SaveImage::parse(&vec![0x52; EEPROM_BYTES]).map_err(|_| -25)?;
    let open = |context| Slot::open(root, "a", "demo", context);
    let mut slot = open(CONTEXT).map_err(|_| -25)?;
    if !matches!(open(CONTEXT), Err(StoreError::Busy)) {
        return Err(-26);
    }

    let initial = timed(start, 1, || slot.commit(&first))?;
    let update = timed(start, 2, || slot.commit(&second))?;
    if slot.latest().map_err(|_| -28)?.original() != second.original()
        || slot.load(1).map_err(|_| -28)?.original() != first.original()
    {
        return Err(-28);
    }
    drop(slot);

    // Refuse reading, appending and restoring against a different context.
    budget(start)?;
    let mut wrong = open([0x43; 32]).map_err(|_| -29)?;
    if !matches!(wrong.latest(), Err(StoreError::IncompatibleContext))
        || !matches!(wrong.commit(&first), Err(StoreError::IncompatibleContext))
        || !matches!(wrong.restore(1), Err(StoreError::IncompatibleContext))
        || wrong.history().map_err(|_| -29)? != [2, 1]
    {
        return Err(-29);
    }
    drop(wrong);

    budget(start)?;
    let mut other = Slot::open(root, "b", "demo", CONTEXT).map_err(|_| -30)?;
    if other.commit(&second).map_err(|_| -30)? != 1 {
        return Err(-30);
    }
    let mut slot = open(CONTEXT).map_err(|_| -25)?;
    let restore = timed(start, 3, || slot.restore(1))?;
    drop(slot);

    // Reopen after releasing the lock and check all bytes, not just identifiers.
    let slot = open(CONTEXT).map_err(|_| -31)?;
    if slot.history().map_err(|_| -31)? != [3, 2, 1]
        || slot.latest().map_err(|_| -31)?.original() != first.original()
        || slot.load(2).map_err(|_| -31)?.original() != second.original()
        || slot.load(1).map_err(|_| -31)?.original() != first.original()
        || other.latest().map_err(|_| -31)?.original() != second.original()
        || other.history().map_err(|_| -31)? != [1]
    {
        return Err(-31);
    }
    budget(start)?;
    Ok([initial, update, restore])
}

pub fn run(root: &Path) -> Result<[i64; 3], i32> {
    let start = Instant::now();
    // Fail closed on a different lab identity, layout or directory alias.
    if !root.is_absolute()
        || !root.ends_with("org.skyfoundation.probe/no_backup")
        || root.canonicalize().map_err(|_| -22)? != root
        || !root.symlink_metadata().map_err(|_| -22)?.is_dir()
    {
        return Err(-22);
    }
    budget(start)?;
    let dir = tempfile::Builder::new()
        .prefix("sky-saves-")
        .tempdir_in(root)
        .map_err(|_| -24)?;
    let owned = dir.path().to_path_buf();
    let result = exercise(&owned, start);
    // Always close our own TempDir, even after a storage or deadline failure.
    // No parent enumeration, stale-run reclamation or removal by prefix.
    dir.close().map_err(|_| -32)?;
    if !matches!(owned.symlink_metadata(), Err(e) if e.kind() == ErrorKind::NotFound) {
        return Err(-32);
    }
    result
}
