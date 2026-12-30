use super::*;
use crate::{Branch, Directory, SlotDetails, test_support::dsv};
use std::process::Command;
use std::time::Duration;

const CONTEXT: [u8; 32] = [8; 32];
const PROFILE: &str = "local";
const MAIN: &str = "main";

fn slot(root: &Path) -> Slot {
    Slot::open(root, PROFILE, MAIN, CONTEXT).unwrap()
}

fn file(root: &Path, sequence: u64) -> PathBuf {
    bank(&root.join("profiles/local/automatic"), MAIN, sequence)
}

fn raw(n: u8) -> SaveImage {
    SaveImage::parse(&vec![n; EEPROM_BYTES]).unwrap()
}

#[test]
fn two_banks_and_their_parent_are_independent_of_clocks_and_native_history() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let d = Directory::new(root, PROFILE, CONTEXT).unwrap();
    let mut current = slot(root);
    assert!(current.automatic().unwrap().is_none());
    assert!(!root.join("profiles/local/automatic").exists());
    assert!(d.is_empty(MAIN).unwrap());
    assert_eq!(current.commit_automatic(&raw(1), &[7], 0).unwrap(), 1);
    assert!(!d.is_empty(MAIN).unwrap());
    assert!(current.history().unwrap().is_empty());
    assert!(matches!(d.existing(MAIN), Err(StoreError::Busy)));
    let gate = d.lock().unwrap();
    let label = SlotDetails {
        parent: Some(Branch {
            slot: "other".into(),
            generation: 1,
            sha256: "f".repeat(64),
        }),
        ..Default::default()
    };
    assert!(matches!(
        gate.update(&current, label),
        Err(StoreError::Corrupt)
    ));
    drop(gate);
    assert_eq!(current.commit(&raw(44)).unwrap(), 1);
    for serial in 2..=6 {
        let payload = vec![serial; MAX_DETAILS];
        assert_eq!(
            current.commit_automatic(&raw(serial), &payload, 1).unwrap(),
            u64::from(serial)
        );
    }
    let dir = root.join("profiles/local/automatic");
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
    for serial in [5, 6] {
        let path = file(root, serial);
        let point = current.read_bank(&path, serial).unwrap();
        assert_eq!(point.sequence, serial);
        assert!(point.image.raw() == raw(serial as u8).raw());
        assert_eq!(point.details, [serial as u8; MAX_DETAILS]);
        assert_eq!(point.parent, 1);
        assert_eq!(point.parent_sha256, current.inspect(1).unwrap().sha256);
        fs::File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(UNIX_EPOCH + Duration::from_secs((10 - serial) * 1000))
            .unwrap();
    }
    drop(current);
    let reopened = d.existing(MAIN).unwrap();
    let point = reopened.automatic().unwrap().unwrap();
    assert_eq!(point.sequence, 6);
    assert_eq!(point.saved_at, Some(4_000));
    assert_eq!(reopened.history().unwrap(), [1]);
    assert!(reopened.latest().unwrap().raw() == raw(44).raw());
}

#[test]
fn display_annex_belongs_to_one_manual_generation_and_its_loss_is_optional() {
    let temp = tempfile::tempdir().unwrap();
    let mut slot = slot(temp.path());
    let image = raw(4);
    assert_eq!(slot.commit(&image).unwrap(), 1);
    assert_eq!(slot.inspect(1).unwrap().details, None);
    assert!(matches!(
        slot.commit_with_details(&image, &[12; MAX_DETAILS + 1]),
        Err(StoreError::Corrupt)
    ));
    assert_eq!(slot.commit_with_details(&image, &[4, 5]).unwrap(), 2);
    assert_eq!(slot.commit_with_details(&image, &[6]).unwrap(), 3);
    assert_eq!(slot.inspect(2).unwrap().details, Some(vec![4, 5]));
    let file = |n| {
        slot.dir
            .join(super::super::generation_name(n))
            .join(DETAILS)
    };
    fs::copy(file(2), file(3)).unwrap();
    assert_eq!(slot.inspect(3).unwrap().details, None);
    fs::write(file(3), b"corrupt").unwrap();
    assert_eq!(slot.inspect(3).unwrap().details, None);
    assert!(slot.load(3).unwrap().raw() == image.raw());
    assert_eq!(slot.restore(2).unwrap(), 4);
    assert_eq!(slot.inspect(4).unwrap().details, Some(vec![4, 5]));
}

#[test]
fn reject_cross_slot_context_unknown_schema_stale_parent_and_non_raw_data() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let mut first = slot(root);
    first.commit(&raw(10)).unwrap();
    assert!(matches!(
        first.commit_automatic(&raw(1), &[], 0),
        Err(StoreError::Busy)
    ));
    assert!(matches!(
        first.commit_automatic(&raw(1), &[2; MAX_DETAILS + 1], 1),
        Err(StoreError::Corrupt)
    ));
    let container = SaveImage::parse(&dsv(2, 131_072)).unwrap();
    assert!(matches!(
        first.commit_automatic(&container, &[], 1),
        Err(StoreError::Corrupt)
    ));
    first.commit_automatic(&raw(1), &[1], 1).unwrap();
    let mut other = Slot::open(root, PROFILE, "other", CONTEXT).unwrap();
    let target = root.join("profiles/local/automatic/other.1.auto");
    fs::copy(file(root, 1), &target).unwrap();
    assert!(matches!(
        other.automatic(),
        Err(StoreError::IncompatibleContext)
    ));
    assert!(matches!(
        other.commit_automatic(&raw(2), &[1], 0),
        Err(StoreError::IncompatibleContext)
    ));
    drop(first);
    let mut wrong = Slot::open(root, PROFILE, MAIN, [77; 32]).unwrap();
    assert!(matches!(
        wrong.automatic(),
        Err(StoreError::IncompatibleContext)
    ));
    let foreign = other.commit(&raw(3)).unwrap();
    assert!(matches!(
        wrong.commit_automatic(&other.load(foreign).unwrap(), &[], 1),
        Err(StoreError::IncompatibleContext)
    ));
    drop(wrong);

    let mut first = slot(root);
    first.commit_automatic(&raw(2), &[2], 1).unwrap();
    let mut future = vec![0; EEPROM_BYTES];
    future.extend_from_slice(br#"{"schema":999,"field":"unknown"}"#);
    fs::write(file(root, 2), &future).unwrap();
    assert!(matches!(
        first.automatic(),
        Err(StoreError::UnsupportedSchema(999))
    ));
    assert!(matches!(
        first.commit_automatic(&raw(3), &[3], 1),
        Err(StoreError::UnsupportedSchema(999))
    ));
    assert!(fs::read(file(root, 2)).unwrap() == future);
    assert!(first.latest().unwrap().raw() == raw(10).raw());
}

#[test]
fn payload_and_annex_corruption_never_replace_the_only_good_point() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let mut first = slot(root);
    first.commit_automatic(&raw(2), &[72], 0).unwrap();
    first.commit_automatic(&raw(4), &[75], 0).unwrap();
    let path = file(root, 2);
    let original = fs::read(&path).unwrap();
    for offset in [100, EEPROM_BYTES - 1, original.len() - 3] {
        let mut damaged = original.clone();
        damaged[offset] ^= 1;
        fs::write(&path, damaged).unwrap();
        let backup = first.automatic().unwrap().unwrap();
        assert_eq!(backup.sequence, 1);
        assert_eq!(backup.details, [72]);
        assert!(backup.image.original() == raw(2).original());
    }
    fs::write(&path, b"cut").unwrap();
    assert_eq!(first.automatic().unwrap().unwrap().sequence, 1);
    fs::write(file(root, 1), vec![0; EEPROM_BYTES + MAX_RECORD + 1]).unwrap();
    assert!(matches!(first.automatic(), Err(StoreError::Corrupt)));
    assert!(matches!(
        first.commit_automatic(&raw(8), &[4], 0),
        Err(StoreError::Corrupt)
    ));
    assert!(first.history().unwrap().is_empty());
    assert!(
        !Directory::new(root, PROFILE, CONTEXT)
            .unwrap()
            .is_empty(MAIN)
            .unwrap()
    );
}

#[test]
fn automatic_write_failure_is_distinct_from_an_uncertain_publication() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let mut first = slot(root);
    first.commit(&raw(8)).unwrap();
    first.commit_automatic(&raw(1), &[1], 1).unwrap();
    for published in [false, true] {
        let error = first
            .publish_automatic(&raw(2), &[2], 1, |after| {
                if after == published {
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
        if published {
            assert!(matches!(
                error,
                StoreError::PublishedUnconfirmed { generation: 2, .. }
            ));
        } else {
            assert!(matches!(error, StoreError::Io(e) if e.kind() == io::ErrorKind::StorageFull));
        }
        assert_eq!(
            first.automatic().unwrap().unwrap().sequence,
            if published { 2 } else { 1 }
        );
        assert_eq!(first.history().unwrap(), [1]);
        assert!(first.latest().unwrap().raw() == raw(8).raw());
    }
}

#[test]
fn stopping_a_process_around_replacement_preserves_native_and_previous_auto() {
    const ENV: &str = "SKY_AUTO_EXIT_AFTER_RENAME";
    const PREFIX: &str = "sky-auto-interrupt-";
    const EXIT: i32 = 77;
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
        let mut active = slot(&root);
        active
            .publish_automatic(&raw(3), &[3], 1, |published| {
                if published == (phase == "after") {
                    std::process::exit(EXIT);
                }
                Ok(())
            })
            .unwrap();
        panic!("no automatic publication checkpoint");
    }
    for phase in ["before", "after"] {
        let temp = tempfile::Builder::new().prefix(PREFIX).tempdir().unwrap();
        let root = temp.path();
        let mut first = slot(root);
        first.commit(&raw(19)).unwrap();
        first.commit_automatic(&raw(1), &[1], 1).unwrap();
        first.commit_automatic(&raw(2), &[2], 1).unwrap();
        drop(first);
        let child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "store::automatic::tests::stopping_a_process_around_replacement_preserves_native_and_previous_auto"])
            .current_dir(root).env(ENV, phase).output().unwrap();
        assert_eq!(child.status.code(), Some(EXIT));
        let mut first = slot(root);
        let expected = if phase == "after" { 3 } else { 2 };
        let point = first.automatic().unwrap().unwrap();
        assert_eq!(point.sequence, expected);
        assert!(point.image.raw() == raw(expected as u8).raw());
        assert!(first.read_bank(&file(root, 2), 2).unwrap().image.raw() == raw(2).raw());
        assert_eq!(first.history().unwrap(), [1]);
        assert!(first.latest().unwrap().raw() == raw(19).raw());
        assert_eq!(
            first.commit_automatic(&raw(4), &[4], 1).unwrap(),
            expected + 1
        );
    }
}
