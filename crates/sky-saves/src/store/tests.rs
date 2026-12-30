use super::*;
use crate::{DSV_COOKIE, FormatError, test_support::dsv};
use std::process::Command;

const CONTEXT: [u8; 32] = [0x42; 32];
const SENTINEL: &str = "private-path-sentinel";

fn raw(fill: u8) -> SaveImage {
    SaveImage::parse(&vec![fill; EEPROM_BYTES]).unwrap()
}

fn check_redacted(error: &StoreError) {
    let mut current: Option<&dyn std::error::Error> = Some(error);
    while let Some(cause) = current {
        assert!(!format!("{cause} {cause:?} {cause:#?}").contains(SENTINEL));
        current = cause.source();
    }
}

#[test]
fn temporary_directory_errors_keep_kind_without_paths() {
    let temp = tempfile::tempdir().unwrap();
    let missing = temp.path().join(SENTINEL);
    let cause = tempfile::Builder::new().tempdir_in(missing).unwrap_err();
    let kind = cause.kind();
    let error = StoreError::from(cause);
    assert!(matches!(&error, StoreError::Io(e) if e.kind() == kind));
    check_redacted(&error);

    // The meaning of the numeric error is platform specific.
    let cause = io::Error::from_raw_os_error(5);
    let kind = cause.kind();
    let error = StoreError::from(cause);
    assert!(matches!(&error, StoreError::Io(e) if e.kind() == kind && e.raw_os_error() == Some(5)));
}

#[test]
fn published_errors_keep_generation_and_kind_without_paths() {
    let temp = tempfile::tempdir().unwrap();
    let mut slot = Slot::open(temp.path(), "p", "s", CONTEXT).unwrap();
    slot.commit(&raw(1)).unwrap();
    let error = slot
        .publish(&raw(2), 1, &[], |step| {
            if step == Step::Published {
                return Err(io::Error::new(io::ErrorKind::StorageFull, SENTINEL));
            }
            Ok(())
        })
        .unwrap_err();
    assert!(
        matches!(&error, StoreError::PublishedUnconfirmed { generation: 2, source }
        if source.kind() == io::ErrorKind::StorageFull)
    );
    check_redacted(&error);
    assert_eq!(slot.history().unwrap(), [2, 1]);
    assert_eq!(slot.latest().unwrap().raw(), raw(2).raw());
}

#[test]
fn reopening_syncs_each_parent_even_after_an_interrupted_creation() {
    let components = ["profiles", "p", "saves", "s"];
    for stop in 0..components.len() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let mut parents = Vec::new();
        let mut dir = root.clone();
        for component in components {
            parents.push(dir.clone());
            dir.push(component);
        }
        let interrupted = || {
            let mut visits = 0;
            Slot::open_with_sync(&root, "p", "s", CONTEXT, |parent| {
                assert!(parent == parents[visits]);
                visits += 1;
                if visits - 1 == stop {
                    return Err(io::ErrorKind::StorageFull.into());
                }
                sync_dir(parent)
            })
        };
        assert!(matches!(interrupted(), Err(StoreError::Io(e))
            if e.kind() == io::ErrorKind::StorageFull));
        assert!(parents[stop].join(components[stop]).is_dir());
        assert!(!dir.join(LOCK).exists());

        let mut visits = 0;
        let mut slot = Slot::open_with_sync(&root, "p", "s", CONTEXT, |parent| {
            assert!(parent == parents[visits]);
            visits += 1;
            sync_dir(parent)
        })
        .unwrap();
        assert_eq!(visits, components.len());
        assert!(slot.history().unwrap().is_empty());
        assert_eq!(slot.commit(&raw(1)).unwrap(), 1);
        drop(slot);
        // A failed barrier on an existing hierarchy must also stop the opener.
        assert!(matches!(interrupted(), Err(StoreError::Io(e))
            if e.kind() == io::ErrorKind::StorageFull));
        let slot = Slot::open(&root, "p", "s", CONTEXT).unwrap();
        assert_eq!(slot.history().unwrap(), [1]);
        assert_eq!(slot.latest().unwrap().raw(), raw(1).raw());
    }
}

#[test]
fn round_trip_both_dsv_sizes_through_disk() {
    let temp = tempfile::tempdir().unwrap();
    let mut slot = Slot::open(temp.path(), "p", "one", CONTEXT).unwrap();
    for (padded, format) in [(131_072, Format::DsvV0), (262_144, Format::DsvV0Padded)] {
        let bytes = dsv(0x71, padded);
        assert_eq!(bytes.len(), padded + 122);
        let image = SaveImage::parse(&bytes).unwrap();
        assert_eq!(image.format(), format);
        assert_eq!(image.raw(), vec![0x71; 131_072]);
        let generation = slot.commit(&image).unwrap();
        let dir = slot.dir.join(generation_name(generation));
        assert_eq!(fs::read(dir.join(RAW)).unwrap(), image.raw());
        assert_eq!(fs::read(dir.join(TAIL)).unwrap(), &bytes[131_072..]);
        assert_eq!(slot.latest().unwrap().original(), bytes);
    }
    slot.commit(&raw(8)).unwrap();
    slot.restore(1).unwrap();
    assert_eq!(slot.latest().unwrap().original(), dsv(0x71, 131_072));
}

#[test]
fn reject_false_positives_empty_oversized_and_unknown_envelopes() {
    for n in [
        0, 1, 122, 8_192, 65_536, 131_071, 131_073, 131_193, 262_144, 262_267,
    ] {
        assert_eq!(
            SaveImage::parse(&vec![2; n]).err(),
            Some(FormatError::UnsupportedLength)
        );
    }
    for fill in [0, 0xff] {
        assert_eq!(
            SaveImage::parse(&vec![fill; EEPROM_BYTES]).err(),
            Some(FormatError::Uninitialized)
        );
    }
    for magic in [
        "#RZIPv",
        "MELN",
        "DeSmuME SState",
        "NocashGbaBackupMediaSavDataFile",
    ] {
        let mut bytes = vec![1; EEPROM_BYTES];
        bytes[..magic.len()].copy_from_slice(magic.as_bytes());
        assert_eq!(
            SaveImage::parse(&bytes).err(),
            Some(FormatError::UnsupportedContainer)
        );
    }
    let mut bytes = vec![1; EEPROM_BYTES];
    bytes[EEPROM_BYTES - 16..].copy_from_slice(DSV_COOKIE);
    assert_eq!(
        SaveImage::parse(&bytes).err(),
        Some(FormatError::UnsupportedContainer)
    );
}

#[test]
fn reject_dsv_size_cookie_version_and_ambiguous_padding() {
    let mut bytes = dsv(9, 262_144);
    bytes[131_074] = 3;
    assert_eq!(
        SaveImage::parse(&bytes).err(),
        Some(FormatError::AmbiguousPadding)
    );
    for offset in [0, 81, 85, 86, 93, 94, 98, 102, 106, 121] {
        let mut bytes = dsv(9, 131_072);
        bytes[131_072 + offset] ^= 0x80;
        assert_eq!(
            SaveImage::parse(&bytes).err(),
            Some(FormatError::InvalidFooter)
        );
    }
}

#[test]
fn busy_lock_and_independent_slots_and_profiles() {
    let temp = tempfile::tempdir().unwrap();
    let mut slot = Slot::open(temp.path(), "main", "slot-1", CONTEXT).unwrap();
    assert!(matches!(slot.latest(), Err(StoreError::Missing)));
    slot.commit(&raw(1)).unwrap();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            assert!(matches!(
                Slot::open(temp.path(), "main", "slot-1", CONTEXT),
                Err(StoreError::Busy)
            ));
            let mut other = Slot::open(temp.path(), "main", "slot-2", CONTEXT).unwrap();
            other.commit(&raw(2)).unwrap();
            let mut profile = Slot::open(temp.path(), "alt", "slot-1", CONTEXT).unwrap();
            profile.commit(&raw(3)).unwrap();
            assert_eq!(other.latest().unwrap().raw(), raw(2).raw());
            assert_eq!(profile.latest().unwrap().raw(), raw(3).raw());
        });
    });
    drop(slot);
    let mut slot = Slot::open(temp.path(), "main", "slot-1", CONTEXT).unwrap();
    assert_eq!(slot.latest().unwrap().raw(), raw(1).raw());
    assert!(matches!(slot.restore(42), Err(StoreError::Missing)));
    assert_eq!(slot.history().unwrap(), [1]);
}

#[test]
fn refuse_mixed_mod_profiles_and_future_layouts() {
    let temp = tempfile::tempdir().unwrap();
    let mut slot = Slot::open(temp.path(), "p", "s", CONTEXT).unwrap();
    slot.commit(&raw(1)).unwrap();
    slot.commit(&raw(2)).unwrap();
    let original = slot.latest().unwrap();
    let meta = slot.dir.join(generation_name(2)).join(META);
    drop(slot);
    let incompatible = [0x73; 32];
    let mut wrong = Slot::open(temp.path(), "p", "s", incompatible).unwrap();
    assert!(matches!(
        wrong.latest(),
        Err(StoreError::IncompatibleContext)
    ));
    assert!(matches!(
        wrong.commit(&raw(3)),
        Err(StoreError::IncompatibleContext)
    ));
    assert!(matches!(
        wrong.restore(1),
        Err(StoreError::IncompatibleContext)
    ));
    drop(wrong);
    let mut copy = Slot::open(temp.path(), "p", "copy", incompatible).unwrap();
    assert!(matches!(
        copy.commit(&original),
        Err(StoreError::IncompatibleContext)
    ));
    assert!(copy.history().unwrap().is_empty());
    let mut slot = Slot::open(temp.path(), "p", "s", CONTEXT).unwrap();
    fs::write(meta, br#"{"schema":2,"new_field":true}"#).unwrap();
    assert!(matches!(
        slot.restore(1),
        Err(StoreError::UnsupportedSchema(2))
    ));
    assert_eq!(slot.history().unwrap(), [2, 1]);
}

#[test]
fn reject_aliases_and_wrong_path_types_before_access() {
    let temp = tempfile::tempdir().unwrap();
    for id in [
        "",
        ".",
        "..",
        "p/q",
        "A",
        "con",
        "aux",
        "nul",
        "lpt9",
        "com1",
        "x ",
        "a:b",
        "p\\q",
        "é",
        "x.",
        &"a".repeat(65),
    ] {
        assert!(matches!(
            Slot::open(temp.path(), id, "ok", CONTEXT),
            Err(StoreError::InvalidId)
        ));
        assert!(matches!(
            Slot::open(temp.path(), "ok", id, CONTEXT),
            Err(StoreError::InvalidId)
        ));
    }
    assert!(!temp.path().join("profiles").exists());
    fs::write(temp.path().join("profiles"), b"occupied").unwrap();
    assert!(matches!(
        Slot::open(temp.path(), "p", "s", CONTEXT),
        Err(StoreError::UnsafePath)
    ));
    assert_eq!(fs::read(temp.path().join("profiles")).unwrap(), b"occupied");
}

#[cfg(unix)]
#[test]
fn reject_directory_and_payload_links() {
    use std::os::unix::fs::symlink;
    let temp = tempfile::tempdir().unwrap();
    let external = tempfile::tempdir().unwrap();
    let link = temp.path().join("profiles");
    symlink(external.path(), &link).unwrap();
    assert!(matches!(
        Slot::open(temp.path(), "p", "s", CONTEXT),
        Err(StoreError::UnsafePath)
    ));
    fs::remove_file(link).unwrap();
    let mut slot = Slot::open(temp.path(), "p", "s", CONTEXT).unwrap();
    slot.commit(&raw(1)).unwrap();
    let raw_file = slot.dir.join(generation_name(1)).join(RAW);
    fs::remove_file(&raw_file).unwrap();
    symlink(external.path().join("unopened"), &raw_file).unwrap();
    assert!(matches!(slot.latest(), Err(StoreError::UnsafePath)));
}

#[test]
fn restore_cannot_mask_an_unverified_head_identity() {
    let temp = tempfile::tempdir().unwrap();
    let mut slot = Slot::open(temp.path(), "p", "s", CONTEXT).unwrap();
    slot.commit(&raw(1)).unwrap();
    slot.commit(&raw(2)).unwrap();
    let path = slot.dir.join(generation_name(2)).join(META);
    let original = fs::read(&path).unwrap();
    let mut cases = vec![
        serde_json::to_vec(&serde_json::json!({"schema": 2, "extra":"x".repeat(3000)})).unwrap(),
        original[..original.len() / 2].to_vec(),
    ];
    for (field, value) in [
        ("profile", serde_json::json!("another")),
        ("slot", serde_json::json!("other")),
        ("generation", serde_json::json!(900)),
    ] {
        let mut object: serde_json::Value = serde_json::from_slice(&original).unwrap();
        object[field] = value;
        cases.push(serde_json::to_vec(&object).unwrap());
    }
    for input in cases {
        fs::write(&path, &input).unwrap();
        assert!(slot.restore(1).is_err());
        assert_eq!(slot.history().unwrap(), [2, 1]);
        assert_eq!(fs::read(&path).unwrap(), input);
    }
    fs::remove_file(&path).unwrap();
    assert!(slot.restore(1).is_err());
    assert_eq!(slot.history().unwrap(), [2, 1]);
    assert_eq!(slot.load(1).unwrap().raw(), raw(1).raw());
}

#[test]
fn damaged_head_requires_explicit_verified_restore() {
    let temp = tempfile::tempdir().unwrap();
    let mut slot = Slot::open(temp.path(), "p", "s", CONTEXT).unwrap();
    slot.commit(&raw(1)).unwrap();
    slot.commit(&raw(2)).unwrap();
    let damaged = slot.dir.join(generation_name(2)).join(RAW);
    fs::write(&damaged, raw(3).raw()).unwrap();
    assert!(matches!(slot.latest(), Err(StoreError::Corrupt)));
    assert!(matches!(slot.commit(&raw(4)), Err(StoreError::Corrupt)));
    assert!(matches!(slot.restore(2), Err(StoreError::Corrupt)));
    assert_eq!(slot.restore(1).unwrap(), 3);
    assert_eq!(slot.history().unwrap(), [3, 2, 1]);
    assert_eq!(slot.latest().unwrap().raw(), raw(1).raw());
    assert_eq!(fs::read(damaged).unwrap(), raw(3).raw());
}

#[test]
fn bounded_reads_and_strict_metadata() {
    let temp = tempfile::tempdir().unwrap();
    let mut slot = Slot::open(temp.path(), "p", "s", CONTEXT).unwrap();
    slot.commit(&raw(5)).unwrap();
    let dir = slot.dir.join(generation_name(1));
    let meta = dir.join(META);
    let original = fs::read(&meta).unwrap();
    for (field, value) in [
        ("profile", "other".into()),
        ("slot", "other".into()),
        ("generation", 2.into()),
        ("format", "unknown".into()),
        ("extra", true.into()),
        ("sha256", "00".into()),
    ] {
        let mut object: serde_json::Value = serde_json::from_slice(&original).unwrap();
        object[field] = value;
        fs::write(&meta, serde_json::to_vec(&object).unwrap()).unwrap();
        assert!(matches!(slot.latest(), Err(StoreError::Corrupt)));
    }
    let mut object: serde_json::Value = serde_json::from_slice(&original).unwrap();
    object["schema"] = 2.into();
    fs::write(&meta, serde_json::to_vec(&object).unwrap()).unwrap();
    assert!(matches!(
        slot.latest(),
        Err(StoreError::UnsupportedSchema(2))
    ));
    fs::write(&meta, vec![b' '; MAX_METADATA + 1]).unwrap();
    assert!(matches!(slot.latest(), Err(StoreError::Corrupt)));
    fs::write(&meta, original).unwrap();
    for length in [1, EEPROM_BYTES + 1] {
        fs::write(dir.join(RAW), vec![3; length]).unwrap();
        assert!(matches!(slot.latest(), Err(StoreError::Corrupt)));
    }
}

#[test]
fn tail_tamper_and_unknown_generation_names_fail_closed() {
    let temp = tempfile::tempdir().unwrap();
    let mut slot = Slot::open(temp.path(), "p", "s", CONTEXT).unwrap();
    let bytes = dsv(3, 131_072);
    slot.commit(&SaveImage::parse(&bytes).unwrap()).unwrap();
    let path = slot.dir.join(generation_name(1)).join(TAIL);
    let mut tail = fs::read(&path).unwrap();
    tail[90] = 6;
    fs::write(path, tail).unwrap();
    assert!(matches!(slot.latest(), Err(StoreError::Corrupt)));
    fs::create_dir(slot.dir.join("g2")).unwrap();
    assert!(matches!(slot.history(), Err(StoreError::Corrupt)));
}

const STEPS: [Step; 14] = [
    Step::Staged,
    Step::Created(RAW),
    Step::Written(RAW),
    Step::Synced(RAW),
    Step::Created(TAIL),
    Step::Written(TAIL),
    Step::Synced(TAIL),
    Step::Created(META),
    Step::Written(META),
    Step::Synced(META),
    Step::Verified,
    Step::Ready,
    Step::Published,
    Step::Confirmed,
];

#[test]
fn out_of_space_errors_distinguish_publication() {
    let image = SaveImage::parse(&dsv(2, 262_144)).unwrap();
    for step in STEPS {
        let temp = tempfile::tempdir().unwrap();
        let mut slot = Slot::open(temp.path(), "p", "s", CONTEXT).unwrap();
        slot.commit(&raw(1)).unwrap();
        let result = slot.publish(&image, 1, &[], |point| {
            if point == step {
                Err(io::ErrorKind::StorageFull.into())
            } else {
                Ok(())
            }
        });
        if matches!(step, Step::Published | Step::Confirmed) {
            assert!(
                matches!(result, Err(StoreError::PublishedUnconfirmed { generation: 2, source })
                if source.kind() == io::ErrorKind::StorageFull)
            );
            assert_eq!(slot.latest().unwrap().original(), image.original());
        } else {
            assert!(
                matches!(result, Err(StoreError::Io(e)) if e.kind() == io::ErrorKind::StorageFull)
            );
            assert_eq!(slot.history().unwrap(), [1]);
        }
        assert_eq!(slot.load(1).unwrap().raw(), raw(1).raw());
    }
}

#[test]
fn detect_partial_file_before_publication() {
    let temp = tempfile::tempdir().unwrap();
    let mut slot = Slot::open(temp.path(), "p", "s", CONTEXT).unwrap();
    slot.commit(&raw(1)).unwrap();
    let dir = slot.dir.clone();
    let result = slot.publish(&raw(2), 1, &[], |point| {
        if point == Step::Created(META) {
            let stage = fs::read_dir(&dir)?
                .filter_map(|e| e.ok())
                .find(|e| e.file_name().to_string_lossy().starts_with(PENDING))
                .unwrap();
            File::options()
                .write(true)
                .open(stage.path().join(RAW))?
                .set_len(11)?;
        }
        Ok(())
    });
    assert!(matches!(result, Err(StoreError::Corrupt)));
    assert_eq!(slot.history().unwrap(), [1]);
    assert_eq!(slot.latest().unwrap().raw(), raw(1).raw());
}

#[test]
fn abrupt_process_exit() {
    const ENV: &str = "SKY_SAVES_TEST_EXIT_AT";
    const PREFIX: &str = "sky-saves-crash-";
    const STOP: i32 = 77;
    let image = SaveImage::parse(&dsv(8, 262_144)).unwrap();
    if let Ok(index) = std::env::var(ENV) {
        let root = std::env::current_dir().unwrap();
        assert!(
            root.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with(PREFIX)
        );
        let mut slot = Slot::open(&root, "p", "s", CONTEXT).unwrap();
        let head = slot.history().unwrap().first().copied().unwrap_or_default();
        let at = STEPS[index.parse::<usize>().unwrap()];
        slot.publish(&image, head, &[], |point| {
            if point == at {
                // Skip Rust destructors, leaving any pending files and the open lock.
                std::process::exit(STOP);
            }
            Ok(())
        })
        .unwrap();
        panic!("checkpoint never reached");
    }
    for existing in [false, true] {
        for (index, step) in STEPS.into_iter().enumerate() {
            let temp = tempfile::Builder::new().prefix(PREFIX).tempdir().unwrap();
            if existing {
                Slot::open(temp.path(), "p", "s", CONTEXT)
                    .unwrap()
                    .commit(&raw(1))
                    .unwrap();
            }
            let child = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "store::tests::abrupt_process_exit"])
                .current_dir(temp.path())
                .env(ENV, index.to_string())
                .output()
                .unwrap();
            assert_eq!(child.status.code(), Some(STOP), "{step:?}: {child:?}");
            let mut slot = Slot::open(temp.path(), "p", "s", CONTEXT).unwrap();
            let published = matches!(step, Step::Published | Step::Confirmed);
            let count = u64::from(existing) + u64::from(published);
            assert_eq!(slot.history().unwrap().len() as u64, count);
            if existing {
                assert_eq!(slot.load(1).unwrap().raw(), raw(1).raw());
            }
            if published {
                assert_eq!(slot.latest().unwrap().original(), image.original());
            } else if !existing {
                assert!(matches!(slot.latest(), Err(StoreError::Missing)));
            }
            assert_eq!(slot.commit(&raw(3)).unwrap(), count + 1);
        }
    }
}
