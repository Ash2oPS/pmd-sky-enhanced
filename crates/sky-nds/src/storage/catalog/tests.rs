use super::*;
use crate::storage::cut_tests::{machine, program};
use crate::summary::Interruption;
use sky_saves::{EEPROM_BYTES, SaveImage, Slot};
use std::fs;

mod automatic;
mod selection;

const CONTROL: usize = super::super::CONTROL;

fn checksum(block: &mut [u8]) {
    let sum = block[4..]
        .as_chunks::<4>()
        .0
        .iter()
        .copied()
        .map(u32::from_le_bytes)
        .fold(0u32, u32::wrapping_add);
    block[..4].copy_from_slice(&sum.to_le_bytes());
}

fn normal(n: u32) -> SaveImage {
    let mut bytes = vec![0; EEPROM_BYTES];
    for base in [0, CONTROL] {
        bytes[base + 4..base + 17].copy_from_slice(b"EXAMPLE_TITLE");
    }
    bytes[0x2c..0x30].copy_from_slice(&1u32.to_le_bytes());
    bytes[0x30..0x34].copy_from_slice(&n.to_le_bytes());
    checksum(&mut bytes[..0xb65c]);
    bytes.copy_within(..0xb65c, 0xc800);
    bytes[CONTROL + 0x28] = 6;
    checksum(&mut bytes[CONTROL..CONTROL + 256]);
    SaveImage::parse(&bytes).unwrap()
}

fn slot(catalog: &Catalog, key: &str) -> Slot {
    Slot::open(&catalog.root, PROFILE, key, context(catalog.fingerprint)).unwrap()
}

fn row(catalog: &Catalog, n: u64) -> Entry {
    catalog
        .list()
        .unwrap()
        .entries
        .into_iter()
        .find(|e| e.number == n)
        .unwrap()
}

fn interrupted(kind: Interruption) -> SaveImage {
    let mut bytes = normal(6).raw().to_vec();
    bytes[0x2c..0x30].copy_from_slice(&2u32.to_le_bytes());
    checksum(&mut bytes[..0xb65c]);
    bytes.copy_within(..0xb65c, 0xc800);
    bytes[0x19004..0x19011].copy_from_slice(b"EXAMPLE_TITLE");
    bytes[0x1900c..0x1900e].copy_from_slice(&[1, 2]);
    bytes[0x1e7fc..0x1e800].copy_from_slice(&0x2106_1522u32.to_le_bytes());
    checksum(&mut bytes[0x19000..0x1e800]);
    bytes[CONTROL + 0x28] = if kind == Interruption::Consumed { 8 } else { 7 };
    bytes[CONTROL + 0x2c..CONTROL + 0x2e].copy_from_slice(&[1, 2]);
    match kind {
        Interruption::Active => {
            bytes[CONTROL + 0xfc..CONTROL + 0x100].copy_from_slice(&i32::MAX.to_le_bytes())
        }
        Interruption::Consumed => {
            bytes[CONTROL + 0xf0] = 3;
            bytes[CONTROL + 0xfc] = 1;
        }
        Interruption::Unknown => bytes[CONTROL + 0x2c] = 0xfe,
        Interruption::Normal => unreachable!(),
    }
    checksum(&mut bytes[CONTROL..CONTROL + 256]);
    SaveImage::parse(&bytes).unwrap()
}

#[test]
fn browsing_a_new_profile_is_read_only_and_no_row_can_be_forged() {
    let root = tempfile::tempdir().unwrap();
    let mut m = machine(&[]);
    let catalog = Catalog::new(root.path(), m.fingerprint());
    assert_eq!(catalog.list().unwrap(), List::default());
    assert_eq!(root.path().read_dir().unwrap().count(), 0);
    slot(&catalog, MAIN).commit(&normal(4)).unwrap();
    let row = catalog.list().unwrap().entries.remove(0);
    assert_eq!(row.state, State::Ready);
    assert!(row.head.as_ref().unwrap().can_copy);
    let fake = Entry::sample(1, &row.name, State::Ready, row.head.clone(), None);
    assert!(matches!(
        catalog.open(Some(&fake), &mut m),
        Err(Error::Stale)
    ));
    assert_eq!(m.revision(), 0);
}

#[test]
fn new_games_appear_only_after_native_publication_and_reopen_separately() {
    let root = tempfile::tempdir().unwrap();
    let script = program(CONTROL, &normal(1).raw()[CONTROL..CONTROL + 256]);
    let mut first = machine(&script);
    let catalog = Catalog::new(root.path(), first.fingerprint());
    // Abandon once, then start two separate sessions with no generation yet.
    drop(catalog.open(None, &mut first).unwrap());
    assert_eq!(catalog.list().unwrap(), List::default());
    let mut one = catalog.open(None, &mut first).unwrap();
    let mut second = machine(&script);
    let mut two = catalog.open(None, &mut second).unwrap();
    assert_eq!(catalog.list().unwrap(), List::default());
    for (m, store, n) in [(&mut first, &mut one, 11), (&mut second, &mut two, 12)] {
        // A synthetic ARM7 program supplies the final control-page write.
        assert!(m.load_save(normal(n).raw()));
        m.frame(0, None, false).unwrap();
        store.after_frame(m).unwrap();
        store.flush(m).unwrap();
        assert_eq!(store.generation(), 1);
        assert!(!store.dirty());
    }
    assert!(matches!(catalog.open(None, &mut first), Err(Error::Stale)));
    assert!(
        catalog
            .list()
            .unwrap()
            .entries
            .iter()
            .all(|e| e.state == State::Busy)
    );
    drop((one, two));
    let list = catalog.list().unwrap();
    assert_eq!(list.selected, Some(2));
    assert_eq!(list.entries.len(), 2);
    assert_eq!((list.entries[0].number, list.entries[1].number), (1, 2));
    for n in [2, 1] {
        let fresh = row(&catalog, n);
        let mut m = machine(&script);
        let stored = catalog.open(Some(&fresh), &mut m).unwrap();
        assert_eq!(m.save(), normal(10 + n as u32).raw());
        assert_eq!(m.frames(), 0);
        assert_eq!(stored.generation(), 1);
        assert!(!stored.dirty());
        drop(stored);
        assert_eq!(catalog.list().unwrap().selected, Some(n));
        assert!(row(&catalog, n).last_used.is_some());
        assert!(matches!(
            catalog.open(Some(&fresh), &mut m),
            Err(Error::Stale)
        ));
    }
}

#[test]
fn independent_copies_homonyms_archive_and_undo_preserve_generations() {
    let root = tempfile::tempdir().unwrap();
    let catalog = Catalog::new(root.path(), machine(&[]).fingerprint());
    slot(&catalog, MAIN).commit(&normal(31)).unwrap();
    let name = "L’Équipe des Îles";
    let first = row(&catalog, 1);
    assert_eq!(catalog.rename(&first, name), Ok(1));
    assert_eq!(catalog.archive(&first, true), Err(Error::Stale));
    let named = row(&catalog, 1);
    assert_eq!(catalog.duplicate(&named), Ok(2));
    let copy = row(&catalog, 2);
    assert_eq!(copy.parent, Some(1));
    assert_eq!(copy.name.chars().count(), 24);
    assert_eq!(catalog.rename(&copy, name), Ok(2));
    let mut branch = slot(&catalog, &id(2));
    assert_eq!(branch.load(1).unwrap().raw(), normal(31).raw());
    branch.commit(&normal(32)).unwrap();
    drop(branch);
    let list = catalog.list().unwrap();
    assert_eq!(list.entries[0].name, list.entries[1].name);
    assert_eq!(list.selected, Some(1));
    assert_eq!(catalog.archive(&named, true), Ok(1));
    assert_eq!(catalog.list().unwrap().selected, Some(2));
    let archived = row(&catalog, 1);
    assert!(archived.archived);
    assert!(matches!(
        catalog.open(Some(&archived), &mut machine(&[])),
        Err(Error::Restricted)
    ));
    assert_eq!(catalog.duplicate(&archived), Err(Error::Restricted));
    assert_eq!(catalog.archive(&archived, false), Ok(1));
    assert!(!row(&catalog, 1).archived);
    let original = slot(&catalog, MAIN);
    assert_eq!(original.history().unwrap(), [1]);
    assert_eq!(original.load(1).unwrap().raw(), normal(31).raw());
    let branch = slot(&catalog, &id(2));
    assert_eq!(branch.history().unwrap(), [2, 1]);
    assert_eq!(branch.latest().unwrap().raw(), normal(32).raw());
    let source = catalog
        .directory()
        .unwrap()
        .details(&id(2))
        .unwrap()
        .parent
        .unwrap();
    assert_eq!(source.slot, MAIN);
    assert_eq!(source.generation, 1);
    assert_eq!(source.sha256, original.inspect(1).unwrap().sha256);
}

#[test]
fn stale_rows_busy_sessions_and_invalid_names_do_not_change_any_slot() {
    let root = tempfile::tempdir().unwrap();
    let mut m = machine(&[]);
    let catalog = Catalog::new(root.path(), m.fingerprint());
    slot(&catalog, MAIN).commit(&normal(40)).unwrap();
    let entry = row(&catalog, 1);
    let original = slot(&catalog, MAIN);
    assert_eq!(row(&catalog, 1).state, State::Busy);
    assert!(matches!(
        catalog.open(Some(&entry), &mut m),
        Err(Error::Busy)
    ));
    assert_eq!(catalog.duplicate(&entry), Err(Error::Busy));
    assert_eq!(catalog.archive(&entry, true), Err(Error::Busy));
    assert_eq!(catalog.rename(&entry, "Archives"), Err(Error::Busy));
    drop(original);
    for name in [
        "",
        " ",
        " Z",
        "Z ",
        "../",
        "a/b",
        "a\\b",
        "A\nB",
        "a\u{202e}b",
        "🐾",
        &"É".repeat(25),
    ] {
        assert_eq!(catalog.rename(&entry, name), Err(Error::InvalidName));
    }
    for name in [
        "A",
        "1",
        "Œuf d’or",
        "Ça roule !",
        "Cœur-de-l'Île",
        &"É".repeat(24),
    ] {
        assert!(valid_name(name));
    }
    assert_eq!(row(&catalog, 1), entry);
    let other = tempfile::tempdir().unwrap();
    let foreign = Catalog::new(other.path(), m.fingerprint());
    slot(&foreign, MAIN).commit(&normal(40)).unwrap();
    assert_eq!(foreign.archive(&entry, true), Err(Error::Stale));
    let wrong = Catalog::new(root.path(), [77; 32]);
    assert_eq!(row(&wrong, 1).state, State::Incompatible);
    assert!(matches!(
        wrong.open(Some(&entry), &mut m),
        Err(Error::Incompatible)
    ));
    let mut tampered = entry.clone();
    tampered.name = "Renommée".into();
    assert_eq!(catalog.duplicate(&tampered), Err(Error::Stale));
    slot(&catalog, MAIN).commit(&normal(41)).unwrap();
    assert!(matches!(
        catalog.open(Some(&entry), &mut m),
        Err(Error::Stale)
    ));
    assert_eq!(catalog.rename(&entry, "Avant"), Err(Error::Stale));
    assert_eq!(catalog.duplicate(&entry), Err(Error::Stale));
    assert_eq!(m.revision(), 0);
    assert_eq!(catalog.list().unwrap().entries.len(), 1);
    assert_eq!(slot(&catalog, MAIN).history().unwrap(), [2, 1]);
}

#[test]
fn a_corrupt_payload_can_only_recover_a_known_normal_record_as_a_new_slot() {
    let root = tempfile::tempdir().unwrap();
    let catalog = Catalog::new(root.path(), machine(&[]).fingerprint());
    let mut source = slot(&catalog, MAIN);
    for image in [
        normal(1),
        normal(2),
        interrupted(Interruption::Active),
        interrupted(Interruption::Consumed),
        normal(9),
    ] {
        source.commit(&image).unwrap();
    }
    drop(source);
    let before = row(&catalog, 1);
    assert_eq!(before.recovery.as_ref().unwrap().generation, 2);
    let path = root
        .path()
        .join("profiles/local/saves/main/g00000000000000000005");
    let damaged = path.join("save.sav");
    fs::write(&damaged, b"cut").unwrap();
    assert_eq!(catalog.recover(&before), Err(Error::Stale));
    let row1 = row(&catalog, 1);
    assert_eq!(row1.state, State::Damaged);
    assert_eq!(row1.recovery.as_ref().unwrap().generation, 2);
    assert_eq!(catalog.duplicate(&row1), Err(Error::Restricted));
    assert_eq!(catalog.recover(&row1), Ok(2));
    assert_eq!(row(&catalog, 2).parent, Some(1));
    assert_eq!(
        slot(&catalog, &id(2)).latest().unwrap().raw(),
        normal(2).raw()
    );
    assert_eq!(slot(&catalog, MAIN).history().unwrap(), [5, 4, 3, 2, 1]);
    assert_eq!(fs::read(&damaged).unwrap(), b"cut");
    for (metadata, state) in [
        (r#"{"schema":12}"#, State::Incompatible),
        ("broken", State::Damaged),
    ] {
        fs::write(path.join("metadata.json"), metadata).unwrap();
        let unknown = row(&catalog, 1);
        assert_eq!(unknown.state, state);
        assert!(!unknown.can_manage() && unknown.recovery.is_none());
        assert!(catalog.recover(&unknown).is_err());
        assert!(catalog.archive(&unknown, true).is_err());
        assert_eq!(catalog.list().unwrap().entries.len(), 2);
        assert_eq!(row(&catalog, 2).state, State::Ready);
    }
}

#[test]
fn interruptions_cannot_be_copied_replayed_or_consumed_by_the_menu() {
    let root = tempfile::tempdir().unwrap();
    let catalog = Catalog::new(root.path(), machine(&[]).fingerprint());
    for kind in [
        Interruption::Active,
        Interruption::Consumed,
        Interruption::Unknown,
    ] {
        let image = interrupted(kind);
        let generation = slot(&catalog, MAIN).commit(&image).unwrap();
        let entry = row(&catalog, 1);
        assert_eq!(entry.state, State::Ready);
        assert_eq!(
            entry
                .head
                .as_ref()
                .unwrap()
                .summary
                .as_ref()
                .unwrap()
                .interruption,
            kind
        );
        assert!(!entry.head.as_ref().unwrap().can_copy);
        assert!(entry.recovery.is_none());
        assert_eq!(catalog.duplicate(&entry), Err(Error::Restricted));
        assert_eq!(catalog.recover(&entry), Err(Error::Restricted));
        let mut m = machine(&[]);
        let mut running = catalog.open(Some(&entry), &mut m).unwrap();
        assert_eq!(m.frames(), 0);
        running.flush(&m).unwrap();
        assert_eq!(running.generation(), generation);
        drop(running);
        assert_eq!(slot(&catalog, MAIN).latest().unwrap().raw(), image.raw());
    }
    assert_eq!(catalog.list().unwrap().entries.len(), 1);
}

#[test]
fn consumption_is_published_once_and_a_branch_can_only_use_the_earlier_normal_save() {
    let root = tempfile::tempdir().unwrap();
    let consumed = interrupted(Interruption::Consumed);
    let script = program(CONTROL, &consumed.raw()[CONTROL..CONTROL + 256]);
    let mut m = machine(&script);
    let catalog = Catalog::new(root.path(), m.fingerprint());
    let mut source = slot(&catalog, MAIN);
    source.commit(&normal(31)).unwrap();
    source.commit(&interrupted(Interruption::Active)).unwrap();
    drop(source);
    let before = row(&catalog, 1);
    assert!(before.recovery.is_none());
    assert_eq!(catalog.recover(&before), Err(Error::Restricted));
    let mut active = catalog.open(Some(&before), &mut m).unwrap();
    assert_eq!(active.generation(), 2);
    m.frame(0, None, false).unwrap();
    active.after_frame(&m).unwrap();
    active.flush(&m).unwrap();
    active.flush(&m).unwrap();
    assert_eq!(active.generation(), 3);
    drop(active);
    let after = row(&catalog, 1);
    assert_eq!(after.recovery.as_ref().unwrap().generation, 1);
    assert_eq!(catalog.duplicate(&after), Err(Error::Restricted));
    assert_eq!(catalog.recover(&after), Ok(2));
    assert_eq!(slot(&catalog, MAIN).latest().unwrap().raw(), consumed.raw());
    assert_eq!(
        slot(&catalog, &id(2)).latest().unwrap().raw(),
        normal(31).raw()
    );
    let mut fresh = machine(&script);
    let reopened = catalog.open(Some(&after), &mut fresh).unwrap();
    assert_eq!(reopened.generation(), 3);
    assert_eq!(fresh.save(), consumed.raw());
    drop(reopened);

    // A later normal save can retain the old quicksave payload, but the
    // control page must no longer identify an active or consumed save.
    let mut later = normal(48).raw().to_vec();
    later[0x19000..0x1e800].copy_from_slice(&consumed.raw()[0x19000..0x1e800]);
    let mut original = slot(&catalog, MAIN);
    original.commit(&SaveImage::parse(&later).unwrap()).unwrap();
    drop(original);
    let ambiguous = row(&catalog, 1);
    assert_eq!(catalog.duplicate(&ambiguous), Err(Error::Restricted));
    assert!(ambiguous.recovery.is_none());
    later[CONTROL + 0x2c..CONTROL + 0x2e].copy_from_slice(&[1, 2]);
    checksum(&mut later[CONTROL..CONTROL + 256]);
    slot(&catalog, MAIN)
        .commit(&SaveImage::parse(&later).unwrap())
        .unwrap();
    let latest = row(&catalog, 1);
    assert_eq!(latest.recovery.as_ref().unwrap().generation, 1);
    assert_eq!(catalog.duplicate(&latest), Ok(3));
    assert_eq!(slot(&catalog, &id(3)).latest().unwrap().raw(), later);
}

#[cfg(windows)]
#[test]
fn denial_of_label_access_leaves_the_choice_and_the_machine_intact() {
    use std::os::windows::fs::OpenOptionsExt;
    let root = tempfile::tempdir().unwrap();
    let mut m = machine(&[]);
    let catalog = Catalog::new(root.path(), m.fingerprint());
    slot(&catalog, MAIN).commit(&normal(19)).unwrap();
    catalog.rename(&row(&catalog, 1), "Îles").unwrap();
    let good = row(&catalog, 1);
    let file = root.path().join("profiles/local/catalog/main.json");
    let bytes = fs::read(&file).unwrap();
    let refusal = fs::File::options()
        .read(true)
        .share_mode(0)
        .open(&file)
        .unwrap();
    assert_eq!(row(&catalog, 1).state, State::Unavailable);
    assert_eq!(catalog.rename(&good, "Autre"), Err(Error::Unavailable));
    assert_eq!(catalog.archive(&good, true), Err(Error::Unavailable));
    assert_eq!(catalog.duplicate(&good), Err(Error::Unavailable));
    assert!(matches!(
        catalog.open(Some(&good), &mut m),
        Err(Error::Unavailable)
    ));
    assert_eq!(m.revision(), 0);
    drop(refusal);
    assert_eq!(fs::read(&file).unwrap(), bytes);
    assert_eq!(row(&catalog, 1), good);
    let active = catalog.open(Some(&good), &mut m).unwrap();
    assert_eq!(active.generation(), 1);
    assert_eq!(m.save(), normal(19).raw());
}

#[test]
fn trial_is_an_explicit_read_only_preview_before_the_first_open() {
    let root = tempfile::tempdir().unwrap();
    let catalog = Catalog::new(root.path(), machine(&[]).fingerprint());
    let seed = normal(4);
    let marker = root.path().join("trial.sav");
    fs::write(&marker, seed.raw()).unwrap();
    let list = catalog.list().unwrap();
    assert!(list.trial);
    assert_eq!(list.entries.len(), 1);
    assert!(!root.path().join("profiles").exists());
    let row1 = &list.entries[0];
    assert!(!row1.can_manage());
    assert_eq!(catalog.duplicate(row1), Err(Error::Restricted));
    assert!(matches!(
        catalog.open(None, &mut machine(&[])),
        Err(Error::Restricted)
    ));
    fs::write(&marker, normal(5).raw()).unwrap();
    assert!(matches!(
        catalog.open(Some(row1), &mut machine(&[])),
        Err(Error::Stale)
    ));
    fs::write(&marker, seed.raw()).unwrap();
    let mut m = machine(&[]);
    drop(catalog.open(Some(row1), &mut m).unwrap());
    assert_eq!(m.save(), seed.raw());
    slot(&catalog, TRIAL).commit(&normal(6)).unwrap();
    slot(&catalog, MAIN).commit(&normal(7)).unwrap();
    let newest = row(&catalog, 1);
    let mut second = machine(&[]);
    drop(catalog.open(Some(&newest), &mut second).unwrap());
    assert_eq!(second.save(), normal(6).raw());
    assert_eq!(fs::read(&marker).unwrap(), seed.raw());
    fs::write(&marker, b"invalid").unwrap();
    assert_eq!(row(&catalog, 1).state, State::Damaged);
    fs::remove_file(&marker).unwrap();
    assert!(matches!(
        catalog.open(Some(&newest), &mut machine(&[])),
        Err(Error::Stale)
    ));
    let ordinary = catalog.list().unwrap();
    assert!(!ordinary.trial);
    assert_eq!(ordinary.entries.len(), 1);
    let mut third = machine(&[]);
    drop(
        catalog
            .open(Some(&ordinary.entries[0]), &mut third)
            .unwrap(),
    );
    assert_eq!(third.save(), normal(7).raw());
    assert_eq!(slot(&catalog, TRIAL).history().unwrap(), [2, 1]);
}

#[test]
fn long_profiles_are_ordered_by_number_and_ignore_non_player_slots() {
    let root = tempfile::tempdir().unwrap();
    let catalog = Catalog::new(root.path(), machine(&[]).fingerprint());
    for n in (1..=12).rev() {
        let mut current = slot(&catalog, &id(n));
        current.commit(&normal(n as u32)).unwrap();
        current.commit(&normal(100 + n as u32)).unwrap();
    }
    for lab in [
        TRIAL,
        "normal1",
        "adventure-01",
        "adventure-1",
        "adventure-0",
    ] {
        slot(&catalog, lab).commit(&normal(999)).unwrap();
    }
    let expected: Vec<_> = (1..=12).collect();
    let mut scans = Vec::new();
    let mut opens = Vec::new();
    for _ in 0..if cfg!(debug_assertions) { 1 } else { 20 } {
        let start = std::time::Instant::now();
        let list = catalog.list().unwrap();
        scans.push(start.elapsed().as_micros());
        assert_eq!(
            list.entries.iter().map(|e| e.number).collect::<Vec<_>>(),
            expected
        );
        for entry in &list.entries {
            let head = entry.head.as_ref().unwrap();
            assert!(head.can_copy && head.saved_at.is_some());
            assert_eq!(head.generation, 2);
            assert_eq!(entry.recovery.as_ref().unwrap().generation, 1);
        }
        let mut fresh = machine(&[]);
        let start = std::time::Instant::now();
        let active = catalog.open(list.entries.last(), &mut fresh).unwrap();
        opens.push(start.elapsed().as_micros());
        assert_eq!(fresh.save(), normal(112).raw());
        drop(active);
    }
    if scans.len() == 20 {
        scans.sort_unstable();
        opens.sort_unstable();
        println!(
            "catalog slots=12 generations=24 samples=20 scan_us_p50={} scan_us_p95={} open_us_p50={} open_us_p95={}",
            scans[9], scans[18], opens[9], opens[18]
        );
    }
    assert_eq!(catalog.list().unwrap().selected, Some(12));
}

#[test]
fn a_stale_recovery_and_an_unavailable_neighbor_do_not_clobber_anything() {
    let root = tempfile::tempdir().unwrap();
    let mut m = machine(&[]);
    let catalog = Catalog::new(root.path(), m.fingerprint());
    let mut original = slot(&catalog, MAIN);
    for n in 1..=3 {
        original.commit(&normal(n)).unwrap();
    }
    drop(original);
    let saves = root.path().join("profiles/local/saves");
    fs::write(saves.join(id(2)), b"not a directory").unwrap();
    let first = row(&catalog, 1);
    assert_eq!(row(&catalog, 2).state, State::Unavailable);
    assert_eq!(first.recovery.as_ref().unwrap().generation, 2);
    fs::write(saves.join("main/g00000000000000000002/save.sav"), b"cut").unwrap();
    assert_eq!(catalog.recover(&first), Err(Error::Stale));
    let next = row(&catalog, 1);
    assert_eq!(next.recovery.as_ref().unwrap().generation, 1);
    assert_eq!(catalog.recover(&next), Ok(3));
    assert_eq!(
        slot(&catalog, &id(3)).latest().unwrap().raw(),
        normal(1).raw()
    );
    assert_eq!(fs::read(saves.join(id(2))).unwrap(), b"not a directory");
    let d = catalog.directory().unwrap();
    let lock = d.lock().unwrap();
    assert!(matches!(
        catalog.open(Some(&next), &mut m),
        Err(Error::Busy)
    ));
    assert_eq!(catalog.duplicate(&next), Err(Error::Busy));
    drop(lock);
    assert_eq!(m.revision(), 0);
    let session = catalog.open(Some(&next), &mut m).unwrap();
    assert_eq!(m.save(), normal(3).raw());
    drop(session);
    assert_eq!(slot(&catalog, MAIN).history().unwrap(), [3, 2, 1]);
}

#[test]
fn no_space_and_uncertain_publication_are_distinct() {
    let full = || std::io::Error::from(ErrorKind::StorageFull);
    assert_eq!(Error::from(StoreError::Io(full())), Error::Full);
    assert_eq!(
        Error::from(StoreError::Io(ErrorKind::QuotaExceeded.into())),
        Error::Full
    );
    assert_eq!(
        Error::from(StoreError::PublishedUnconfirmed {
            generation: 1,
            source: full()
        }),
        Error::Unconfirmed
    );
    assert_eq!(
        Error::from(StoreError::DetailsUnconfirmed(full())),
        Error::Unconfirmed
    );
}
