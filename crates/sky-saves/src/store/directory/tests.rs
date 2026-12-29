use super::*;

const CONTEXT: [u8; 32] = [17; 32];

#[test]
fn directory_listing_is_read_only_and_edits_are_serialized() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let directory = Directory::new(root, "first", CONTEXT).unwrap();
    assert!(directory.ids().unwrap().is_empty());
    assert!(matches!(
        directory.existing("main"),
        Err(StoreError::Missing)
    ));
    assert_eq!(directory.details("main").unwrap(), SlotDetails::default());
    assert_eq!(root.read_dir().unwrap().count(), 0);
    let gate = directory.lock().unwrap();
    assert!(matches!(directory.lock(), Err(StoreError::Busy)));
    let slot = Slot::open(root, "first", "main", CONTEXT).unwrap();
    assert!(directory.is_empty("main").unwrap());
    assert!(matches!(directory.existing("main"), Err(StoreError::Busy)));
    let details = SlotDetails {
        name: Some("Îles".into()),
        ..SlotDetails::default()
    };
    gate.update(&slot, details.clone()).unwrap();
    assert!(matches!(gate.update(&slot, details), Err(StoreError::Busy)));
    drop(gate);
    drop(slot);
    assert_eq!(directory.ids().unwrap(), ["main"]);
    assert_eq!(
        directory.details("main").unwrap().name.as_deref(),
        Some("Îles")
    );
    assert!(
        directory
            .existing("main")
            .unwrap()
            .history()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn interrupted_label_updates_are_either_old_or_fully_visible() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let directory = Directory::new(root, "first", CONTEXT).unwrap();
    let gate = directory.lock().unwrap();
    let mut slot = Slot::open(root, "first", "main", CONTEXT).unwrap();
    let image = crate::SaveImage::parse(&vec![7; crate::EEPROM_BYTES]).unwrap();
    slot.commit(&image).unwrap();
    gate.update(&slot, SlotDetails::default()).unwrap();
    let first = directory.details("main").unwrap();
    let mut second = first.clone();
    second.name = Some("Étape".into());
    for after_rename in [false, true] {
        let error = gate
            .publish(&slot, second.clone(), |published| {
                if published == after_rename {
                    Err(io::Error::new(
                        io::ErrorKind::StorageFull,
                        "private-sentinel",
                    ))
                } else {
                    Ok(())
                }
            })
            .unwrap_err();
        assert!(!format!("{error} {error:?}").contains("private-sentinel"));
        let actual = directory.details("main").unwrap();
        if after_rename {
            assert!(matches!(error, StoreError::DetailsUnconfirmed(e)
                if e.kind() == io::ErrorKind::StorageFull));
            second.revision += 1;
            assert_eq!(actual, second);
        } else {
            assert!(matches!(error, StoreError::Io(e)
                if e.kind() == io::ErrorKind::StorageFull));
            assert_eq!(actual, first);
        }
        assert_eq!(fs::read_dir(directory.dir(DETAILS)).unwrap().count(), 2);
        assert_eq!(slot.history().unwrap(), [1]);
        assert_eq!(slot.load(1).unwrap().original(), image.original());
    }
}

#[test]
fn foreign_labels_invalid_schemas_and_wrong_directory_types_fail_closed() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let directory = Directory::new(root, "first", CONTEXT).unwrap();
    let gate = directory.lock().unwrap();
    let slot = Slot::open(root, "first", "main", CONTEXT).unwrap();
    let wrong = Slot::open(root, "other", "main", CONTEXT).unwrap();
    assert!(matches!(
        gate.update(&wrong, SlotDetails::default()),
        Err(StoreError::IncompatibleContext)
    ));
    assert!(matches!(
        directory.existing("../other"),
        Err(StoreError::InvalidId)
    ));
    assert!(matches!(
        directory.details("../other"),
        Err(StoreError::InvalidId)
    ));
    let huge = SlotDetails {
        name: Some("a".repeat(MAX_METADATA)),
        ..SlotDetails::default()
    };
    assert!(matches!(gate.update(&slot, huge), Err(StoreError::Corrupt)));
    gate.update(&slot, SlotDetails::default()).unwrap();
    let foreign = Directory::new(root, "first", [18; 32]).unwrap();
    assert!(matches!(
        foreign.details("main"),
        Err(StoreError::IncompatibleContext)
    ));
    let path = directory.dir(DETAILS).join("main.json");
    let original = fs::read(&path).unwrap();
    fs::write(directory.dir(DETAILS).join("elsewhere.json"), &original).unwrap();
    assert!(matches!(
        directory.details("elsewhere"),
        Err(StoreError::Corrupt)
    ));
    let mut tampered: serde_json::Value = serde_json::from_slice(&original).unwrap();
    tampered["details"]["archived"] = true.into();
    fs::write(&path, serde_json::to_vec(&tampered).unwrap()).unwrap();
    assert!(matches!(
        directory.details("main"),
        Err(StoreError::Corrupt)
    ));
    fs::write(&path, br#"{"schema":4,"future":"opaque"}"#).unwrap();
    assert!(matches!(
        directory.details("main"),
        Err(StoreError::UnsupportedSchema(4))
    ));
    assert!(matches!(
        gate.update(&slot, SlotDetails::default()),
        Err(StoreError::UnsupportedSchema(4))
    ));
    fs::write(directory.dir("saves").join("occupied"), b"").unwrap();
    assert!(matches!(
        directory.existing("occupied"),
        Err(StoreError::UnsafePath)
    ));
    assert!(matches!(
        directory.is_empty("occupied"),
        Err(StoreError::UnsafePath)
    ));
}

#[test]
fn committed_lineage_is_not_editable() {
    let temp = tempfile::tempdir().unwrap();
    let directory = Directory::new(temp.path(), "first", CONTEXT).unwrap();
    let gate = directory.lock().unwrap();
    let mut slot = Slot::open(temp.path(), "first", "copy", CONTEXT).unwrap();
    let image = crate::SaveImage::parse(&vec![4; crate::EEPROM_BYTES]).unwrap();
    let record = SlotDetails {
        parent: Some(Branch {
            slot: "main".into(),
            generation: 7,
            sha256: digest(image.original()),
        }),
        ..SlotDetails::default()
    };
    gate.update(&slot, record).unwrap();
    slot.commit(&image).unwrap();
    let first = directory.details("copy").unwrap();
    let mut edited = first.clone();
    edited.parent = None;
    assert!(matches!(
        gate.update(&slot, edited),
        Err(StoreError::Corrupt)
    ));
    assert_eq!(directory.details("copy").unwrap(), first);
}

#[test]
fn stopping_a_process_during_a_label_edit_never_damages_the_native_slot() {
    const ENV: &str = "SKY_LABEL_STOP_AFTER_RENAME";
    const PREFIX: &str = "sky-label-interrupt-";
    const STOP: i32 = 77;
    if let Ok(phase) = std::env::var(ENV) {
        let root = std::env::current_dir().unwrap().canonicalize().unwrap();
        assert_eq!(
            root.parent(),
            Some(std::env::temp_dir().canonicalize().unwrap().as_path())
        );
        assert!(
            root.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with(PREFIX)
        );
        let directory = Directory::new(&root, "first", CONTEXT).unwrap();
        let gate = directory.lock().unwrap();
        let slot = directory.existing("main").unwrap();
        let mut details = directory.details("main").unwrap();
        details.archived = true;
        gate.publish(&slot, details, |published| {
            if published == (phase == "after") {
                std::process::exit(STOP);
            }
            Ok(())
        })
        .unwrap();
        panic!("missing catalog checkpoint")
    }

    for phase in ["before", "after"] {
        let temp = tempfile::Builder::new().prefix(PREFIX).tempdir().unwrap();
        let directory = Directory::new(temp.path(), "first", CONTEXT).unwrap();
        let mut slot = Slot::open(temp.path(), "first", "main", CONTEXT).unwrap();
        let image = crate::SaveImage::parse(&vec![9; crate::EEPROM_BYTES]).unwrap();
        slot.commit(&image).unwrap();
        directory
            .lock()
            .unwrap()
            .update(&slot, SlotDetails::default())
            .unwrap();
        drop(slot);
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "store::directory::tests::stopping_a_process_during_a_label_edit_never_damages_the_native_slot"])
            .current_dir(temp.path()).env(ENV, phase).output().unwrap();
        assert_eq!(child.status.code(), Some(STOP));
        let lock = directory.lock().unwrap();
        let slot = directory.existing("main").unwrap();
        let details = directory.details("main").unwrap();
        assert_eq!(details.archived, phase == "after");
        assert_eq!(details.revision, if phase == "after" { 2 } else { 1 });
        lock.update(&slot, details).unwrap();
        assert_eq!(slot.history().unwrap(), [1]);
        assert_eq!(slot.latest().unwrap().original(), image.original());
    }
}
