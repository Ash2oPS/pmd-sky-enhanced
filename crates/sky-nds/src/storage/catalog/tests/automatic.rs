//! Real filesystem, writer and selector. Only the cartridge and native
//! records are synthetic. Each restart creates a fresh session machine.
use super::*;
use crate::selection::{Input, Menu, Outcome};
use crate::storage::{AutoStatus, Failure, NativeStore, PAGE};
use crate::summary::{self, Member, SaveDetails};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
    mpsc,
};
use std::time::{Duration, Instant};

fn team(level: u8) -> SaveDetails {
    SaveDetails {
        party: std::array::from_fn(|i| {
            Some(Member {
                kind: i as u16 + 1,
                level,
                name: Some(format!("Île {i}")),
            })
        }),
        ..Default::default()
    }
}

fn dungeon() -> (SaveImage, SaveDetails) {
    let mut bytes = interrupted(Interruption::Active).raw().to_vec();
    let page = &mut bytes[CONTROL..CONTROL + PAGE];
    page[0x28..0x2c].copy_from_slice(&0x000f_1207u32.to_le_bytes());
    page[0xfc..].fill(0);
    checksum(page);
    let mut details = team(19);
    details.dungeon = Some(1);
    details.floor = Some(-2);
    assert_eq!(summary::read(&bytes).interruption, Interruption::Unknown);
    assert_eq!(
        summary::read_auto(&bytes).interruption,
        Interruption::Active
    );
    (SaveImage::parse(&bytes).unwrap(), details)
}

#[test]
fn private_floor_requires_matching_payload_and_terminal_marker() {
    let (image, info) = dungeon();
    for offset in [0x1900c, 0x1900d, 0x1e7fc] {
        let mut bytes = image.raw().to_vec();
        bytes[offset] ^= 1;
        checksum(&mut bytes[0x19000..0x1e800]);
        let altered = SaveImage::parse(&bytes).unwrap();
        assert!(crate::storage::acceptable(&altered, [0; 32]));
        assert_eq!(
            summary::read_auto(&bytes).interruption,
            Interruption::Unknown
        );
        assert!(!info.matches_image(&altered));
    }
}

fn publish(catalog: &Catalog, n: u64, image: SaveImage, details: SaveDetails) {
    let mut m = machine(&[]);
    let entry = row(catalog, n);
    let mut current = catalog.open(Some(&entry), &mut m).unwrap();
    current.save_automatic(image, details).unwrap();
    current.flush(&m).unwrap();
    assert_eq!(current.auto_status(), AutoStatus::Saved);
    assert!(!current.dirty());
}

#[test]
fn an_auto_only_adventure_has_a_reserved_manageable_slot_and_no_fake_manual() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let mut m = machine(&[]);
    let catalog = Catalog::new(root, m.fingerprint());
    let mut current = catalog.open(None, &mut m).unwrap();
    assert!(current.autosave_enabled());
    assert_eq!(current.initial_auto(), None);
    assert_eq!(
        (current.auto_status(), current.auto_revision()),
        (AutoStatus::Idle, 0)
    );
    current.save_automatic(normal(42), team(12)).unwrap();
    assert_eq!(
        (current.auto_status(), current.auto_revision()),
        (AutoStatus::Saving, 1)
    );
    assert!(current.dirty());
    current.flush(&m).unwrap();
    assert_eq!(
        (current.auto_status(), current.auto_revision()),
        (AutoStatus::Saved, 2)
    );
    assert_eq!(current.generation(), 0);
    assert!(m.save().iter().all(|&b| b == 255));
    assert_eq!(row(&catalog, 1).state, State::Busy);
    drop(current);
    let first = row(&catalog, 1);
    assert_eq!(first.state, State::Ready);
    assert!(!first.needs_choice() && first.can_manage());
    assert!(first.head.is_none() && first.recovery.is_none());
    assert_eq!(first.latest(), first.automatic.as_ref());
    let version = first.latest().unwrap();
    assert!(!version.can_copy);
    assert_eq!(version.summary.as_ref().unwrap().party, team(12).party);
    assert!(matches!(
        catalog.open(Some(&first), &mut m),
        Err(Error::Restricted)
    ));
    assert!(matches!(
        NativeStore::open(root, MAIN, &mut m),
        Err(Failure::WrongSession)
    ));
    assert_eq!(catalog.duplicate(&first), Err(Error::Restricted));
    assert_eq!(catalog.recover(&first), Err(Error::Restricted));
    assert_eq!(catalog.rename(&first, "Première"), Ok(1));
    assert!(matches!(
        catalog.open_auto(&first, &mut m),
        Err(Error::Stale)
    ));
    assert_eq!(catalog.archive(&row(&catalog, 1), true), Ok(1));
    assert!(matches!(
        catalog.open_auto(&row(&catalog, 1), &mut m),
        Err(Error::Restricted)
    ));
    assert_eq!(m.revision(), 0);
    let mut second = catalog.open(None, &mut m).unwrap();
    second.save_automatic(normal(73), team(6)).unwrap();
    drop(second);
    assert_eq!(catalog.list().unwrap().selected, Some(2));
    assert_eq!(catalog.archive(&row(&catalog, 1), false), Ok(1));
    for (number, n, level) in [(1, 42, 12), (2, 73, 6), (1, 42, 12)] {
        let fresh = row(&catalog, number);
        let mut reboot = machine(&[]);
        let active = catalog.open_auto(&fresh, &mut reboot).unwrap();
        assert_eq!(active.initial_auto(), Some(&team(level)));
        assert_eq!(active.generation(), 0);
        assert!(!active.dirty());
        assert!(reboot.save() == normal(n).raw());
        assert_eq!(catalog.archive(&fresh, true), Err(Error::Busy));
        drop(active);
        assert!(slot(&catalog, &id(number)).history().unwrap().is_empty());
    }
    let mut m = machine(&[]);
    let mut menu = Menu::new(root, &m);
    let Outcome::Play(active) = menu.handle(Input::Confirm, &mut m) else {
        panic!("one automatic version should open directly")
    };
    assert_eq!(active.initial_auto(), Some(&team(12)));
    assert!(m.save() == normal(42).raw());
}

#[test]
fn ground_identity_must_match_the_playable_map_and_does_not_consume_a_native_write() {
    let temp = tempfile::tempdir().unwrap();
    let mut bytes = normal(43).raw().to_vec();
    const SCRIPT: usize = 0x38;
    for (offset, value) in [(48, 198u16), (52, 200), (54, 211)] {
        bytes[SCRIPT + offset..SCRIPT + offset + 2].copy_from_slice(&value.to_le_bytes());
    }
    checksum(&mut bytes[..0xb65c]);
    bytes.copy_within(..0xb65c, 0xc800);
    let mut next = bytes.clone();
    next[CONTROL + 0x24] = 4;
    checksum(&mut next[CONTROL..CONTROL + PAGE]);
    let script = program(CONTROL, &next[CONTROL..CONTROL + PAGE]);
    let mut m = machine(&script);
    let catalog = Catalog::new(temp.path(), m.fingerprint());
    let mut current = catalog.open(None, &mut m).unwrap();
    let mut details = team(9);
    details.ground = Some((200, 211));
    assert!(matches!(
        current.save_automatic(SaveImage::parse(&bytes).unwrap(), details.clone()),
        Err(Failure::InvalidNativeData)
    ));
    details.ground = Some((198, 211));
    current
        .save_automatic(SaveImage::parse(&bytes).unwrap(), details.clone())
        .unwrap();
    current.flush(&m).unwrap();
    drop(current);
    let entry = row(&catalog, 1);
    assert_eq!(
        entry.latest().unwrap().summary.as_ref().unwrap().map,
        Some(198)
    );
    let mut current = catalog.open_auto(&entry, &mut m).unwrap();
    assert_eq!(current.initial_auto(), Some(&details));
    assert!(m.save() == bytes);
    m.frame(0, None, false).unwrap();
    current.flush(&m).unwrap();
    assert_eq!(current.generation(), 1);
    drop(current);
    assert!(row(&catalog, 1).automatic.is_none());
    assert!(slot(&catalog, MAIN).latest().unwrap().raw() == next);
}

#[test]
fn automatic_first_floor_is_reusable_without_any_manual_history() {
    let temp = tempfile::tempdir().unwrap();
    let consumed = interrupted(Interruption::Consumed);
    let script = program(CONTROL, &consumed.raw()[CONTROL..CONTROL + PAGE]);
    let mut m = machine(&script);
    let catalog = Catalog::new(temp.path(), m.fingerprint());
    let mut current = catalog.open(None, &mut m).unwrap();
    current.prepare_automatic(|| Some(dungeon())).unwrap();
    current.flush(&m).unwrap();
    drop(current);
    for _ in 0..2 {
        let fresh = row(&catalog, 1);
        assert!(fresh.manual().is_none() && fresh.head.is_none() && fresh.automatic.is_some());
        let mut m = machine(&script);
        let mut active = catalog.open_auto(&fresh, &mut m).unwrap();
        m.frame(0, None, false).unwrap();
        active.set_manual_details(team(99));
        active.flush(&m).unwrap();
        assert!(m.save() == consumed.raw());
        assert_eq!(active.generation(), 0);
        drop(active);
        let stored = slot(&catalog, MAIN);
        assert!(stored.history().unwrap().is_empty());
        assert!(stored.automatic().unwrap().unwrap().image.raw() == dungeon().0.raw());
    }
}

#[test]
fn automatic_parent_requires_the_same_bytes_not_just_the_same_generation_number() {
    let first = tempfile::tempdir().unwrap();
    let second = tempfile::tempdir().unwrap();
    let mut m = machine(&[]);
    let origin = Catalog::new(first.path(), m.fingerprint());
    let other = Catalog::new(second.path(), m.fingerprint());
    slot(&origin, MAIN).commit(&normal(31)).unwrap();
    slot(&other, MAIN).commit(&normal(32)).unwrap();
    publish(&origin, 1, normal(40), team(14));
    let leaked = first.path().join("profiles/local/automatic/main.1.auto");
    let dir = second.path().join("profiles/local/automatic");
    fs::create_dir(&dir).unwrap();
    let path = dir.join("main.1.auto");
    fs::copy(&leaked, &path).unwrap();
    let entry = row(&other, 1);
    assert!(entry.automatic.is_none());
    assert!(matches!(
        other.open_auto(&entry, &mut m),
        Err(Error::Restricted)
    ));
    let mut active = other.open(Some(&entry), &mut m).unwrap();
    assert!(m.save() == normal(32).raw());
    active.save_automatic(normal(41), team(16)).unwrap();
    active.flush(&m).unwrap();
    assert_eq!(active.auto_status(), AutoStatus::Failed);
    drop(active);
    assert!(fs::read(path).unwrap() == fs::read(leaked).unwrap());
    assert_eq!(slot(&other, MAIN).history().unwrap(), [1]);
}

#[test]
fn repeated_auto_consumption_stays_private_and_a_later_manual_commit_supersedes_it() {
    let temp = tempfile::tempdir().unwrap();
    let (active, details) = dungeon();
    let consumed = interrupted(Interruption::Consumed);
    let mut next = normal(99).raw().to_vec();
    next[0x19000..0x1e800].copy_from_slice(&active.raw()[0x19000..0x1e800]);
    next[CONTROL + 0x2c..CONTROL + 0x2e].copy_from_slice(&[1, 2]);
    checksum(&mut next[CONTROL..CONTROL + PAGE]);
    assert!(summary::can_copy(&next));
    let mut script = program(CONTROL, &consumed.raw()[CONTROL..CONTROL + PAGE]);
    // Let the private consumption settle before the native manual save.
    script.push(0x8000_0000 | 2_000_000);
    for address in [0xc800, 0, CONTROL] {
        script.extend(program(address, &next[address..address + PAGE]));
        script.push(0x8000_0000 | 42_000);
    }
    let mut m = machine(&script);
    let catalog = Catalog::new(temp.path(), m.fingerprint());
    slot(&catalog, MAIN).commit(&normal(31)).unwrap();
    let mut current = catalog.open(Some(&row(&catalog, 1)), &mut m).unwrap();
    current.save_automatic(active, details.clone()).unwrap();
    current.flush(&m).unwrap();
    assert_eq!(current.auto_status(), AutoStatus::Saved);
    drop(current);
    for attempt in 0..3 {
        let entry = row(&catalog, 1);
        assert!(entry.needs_choice());
        assert_eq!(
            entry.latest().unwrap().summary.as_ref().unwrap().floor,
            Some(-2)
        );
        let mut m = machine(&script);
        let mut current = catalog.open_auto(&entry, &mut m).unwrap();
        assert_eq!(current.generation(), 1);
        assert_eq!(current.initial_auto(), Some(&details));
        assert!(m.save() == dungeon().0.raw());
        for _ in 0..12 {
            m.frame(0, None, false).unwrap();
            current.after_frame(&m).unwrap();
        }
        assert!(m.save() == consumed.raw());
        current.flush(&m).unwrap();
        assert!(!current.dirty());
        assert_eq!(current.generation(), 1);
        if attempt == 2 {
            current.set_manual_details(team(24));
            for _ in 0..40 {
                m.frame(0, None, false).unwrap();
                current.after_frame(&m).unwrap();
            }
            current.flush(&m).unwrap();
            assert!(m.save() == next);
            assert_eq!(current.generation(), 2);
        }
        drop(current);
        let native = slot(&catalog, MAIN);
        assert!(native.load(1).unwrap().raw() == normal(31).raw());
        assert!(native.automatic().unwrap().unwrap().image.raw() == dungeon().0.raw());
        if attempt != 2 {
            assert_eq!(native.history().unwrap(), [1]);
        }
    }
    let latest = row(&catalog, 1);
    assert!(!latest.needs_choice() && latest.automatic.is_none());
    assert_eq!(
        latest
            .head
            .as_ref()
            .unwrap()
            .summary
            .as_ref()
            .unwrap()
            .party,
        team(24).party
    );
    assert_eq!(latest.recovery.as_ref().unwrap().generation, 1);
    assert!(matches!(
        catalog.open_auto(&latest, &mut machine(&script)),
        Err(Error::Restricted)
    ));
    assert_eq!(catalog.duplicate(&latest), Ok(2));
    let copy = row(&catalog, 2);
    assert_eq!(
        copy.head.as_ref().unwrap().summary.as_ref().unwrap().party,
        team(24).party
    );
    assert!(copy.automatic.is_none());
    assert!(slot(&catalog, &id(2)).latest().unwrap().raw() == next);
    assert_eq!(catalog.recover(&latest), Ok(3));
    assert!(slot(&catalog, &id(3)).latest().unwrap().raw() == normal(31).raw());
}

#[test]
fn automatic_data_is_never_an_alternate_way_to_replay_a_voluntary_interruption() {
    let temp = tempfile::tempdir().unwrap();
    let consumed = interrupted(Interruption::Consumed);
    let script = program(CONTROL, &consumed.raw()[CONTROL..CONTROL + PAGE]);
    let mut m = machine(&script);
    let catalog = Catalog::new(temp.path(), m.fingerprint());
    let mut native = slot(&catalog, MAIN);
    native
        .commit_with_details(&normal(11), &team(11).encode())
        .unwrap();
    native
        .commit_automatic(&normal(12), &team(6).encode(), 1)
        .unwrap();
    native.commit(&interrupted(Interruption::Active)).unwrap();
    drop(native);
    let entry = row(&catalog, 1);
    assert!(entry.automatic.is_none() && !entry.needs_choice());
    assert!(matches!(
        catalog.open_auto(&entry, &mut m),
        Err(Error::Restricted)
    ));
    let mut current = catalog.open(Some(&entry), &mut m).unwrap();
    assert!(!current.autosave_enabled());
    assert!(matches!(
        current.save_automatic(normal(18), team(8)),
        Err(Failure::WrongSession)
    ));
    m.frame(0, None, false).unwrap();
    current.flush(&m).unwrap();
    assert_eq!(current.generation(), 3);
    assert!(current.autosave_enabled());
    current.save_automatic(normal(20), team(8)).unwrap();
    current.flush(&m).unwrap();
    drop(current);
    let choice = row(&catalog, 1);
    assert!(choice.needs_choice());
    assert_eq!(choice.head.as_ref().unwrap().generation, 3);
    let manual = choice.manual().unwrap();
    assert_eq!(manual.generation, 1);
    assert_eq!(manual.summary.as_ref().unwrap().party, team(11).party);
    assert_eq!(catalog.duplicate(&choice), Ok(2));
    let copy = row(&catalog, 2);
    assert!(copy.automatic.is_none());
    assert_eq!(
        copy.manual().unwrap().summary.as_ref().unwrap().party,
        team(11).party
    );
    assert!(slot(&catalog, &id(2)).latest().unwrap().raw() == normal(11).raw());
    let mut m = machine(&script);
    let current = catalog.open(Some(&choice), &mut m).unwrap();
    assert!(m.save() == normal(11).raw());
    assert_eq!(current.generation(), 3);
    assert!(current.initial_auto().is_none());
    drop(current);
    let fresh = row(&catalog, 1);
    let mut m = machine(&script);
    let current = catalog.open_auto(&fresh, &mut m).unwrap();
    assert!(m.save() == normal(20).raw());
    assert_eq!(current.generation(), 3);
    drop(current);
    let slot = slot(&catalog, MAIN);
    assert_eq!(slot.history().unwrap(), [3, 2, 1]);
    assert!(slot.latest().unwrap().raw() == consumed.raw());
    assert_eq!(slot.automatic().unwrap().unwrap().parent, 3);
}

#[test]
fn consumed_interruption_without_a_normal_save_cannot_be_a_manual_choice() {
    let temp = tempfile::tempdir().unwrap();
    let mut m = machine(&[]);
    let catalog = Catalog::new(temp.path(), m.fingerprint());
    let mut native = slot(&catalog, MAIN);
    native.commit(&interrupted(Interruption::Active)).unwrap();
    native.commit(&interrupted(Interruption::Consumed)).unwrap();
    native
        .commit_automatic(&normal(27), &team(9).encode(), 2)
        .unwrap();
    drop(native);
    let choice = row(&catalog, 1);
    assert!(!choice.needs_choice());
    assert!(choice.manual().is_none() && choice.recovery.is_none());
    assert_eq!(catalog.duplicate(&choice), Err(Error::Restricted));
    assert!(matches!(
        catalog.open(Some(&choice), &mut m),
        Err(Error::Restricted)
    ));
    let mut menu = Menu::new(temp.path(), &m);
    let Outcome::Play(active) = menu.handle(Input::Confirm, &mut m) else {
        panic!("no normal save to offer against this automatic point")
    };
    assert!(m.save() == normal(27).raw());
    assert_eq!(active.initial_auto(), Some(&team(9)));
    drop(active);
    assert_eq!(slot(&catalog, MAIN).history().unwrap(), [2, 1]);
}

#[test]
fn two_versions_require_an_explicit_choice_and_duplicate_only_the_manual_head() {
    let temp = tempfile::tempdir().unwrap();
    let catalog = Catalog::new(temp.path(), machine(&[]).fingerprint());
    slot(&catalog, MAIN).commit(&normal(14)).unwrap();
    let before = row(&catalog, 1);
    publish(&catalog, 1, normal(39), team(39));
    let choice = row(&catalog, 1);
    assert!(choice.needs_choice());
    assert!(matches!(
        catalog.open(Some(&before), &mut machine(&[])),
        Err(Error::Stale)
    ));
    assert_eq!(catalog.duplicate(&choice), Ok(2));
    assert!(slot(&catalog, &id(2)).latest().unwrap().raw() == normal(14).raw());
    assert!(row(&catalog, 2).automatic.is_none());
    for manual in [false, true] {
        let mut m = machine(&[]);
        let mut menu = Menu::new(temp.path(), &m);
        assert!(matches!(menu.handle(Input::Confirm, &mut m), Outcome::Stay));
        assert_eq!(m.revision(), 0);
        if manual {
            assert!(matches!(menu.handle(Input::Down, &mut m), Outcome::Stay));
        }
        let Outcome::Play(store) = menu.handle(Input::Confirm, &mut m) else {
            panic!("missing requested save")
        };
        assert_eq!(store.initial_auto().is_none(), manual);
        assert!(m.save() == normal(if manual { 14 } else { 39 }).raw());
    }
    let entry = row(&catalog, 1);
    slot(&catalog, MAIN)
        .commit_automatic(&normal(55), &team(39).encode(), 1)
        .unwrap();
    assert!(matches!(
        catalog.open_auto(&entry, &mut machine(&[])),
        Err(Error::Stale)
    ));
    assert_eq!(catalog.archive(&entry, true), Err(Error::Stale));
    assert_eq!(slot(&catalog, MAIN).history().unwrap(), [1]);
}

#[test]
fn invalid_image_metadata_or_auto_file_never_hides_a_valid_native_generation() {
    let temp = tempfile::tempdir().unwrap();
    let mut m = machine(&[]);
    let catalog = Catalog::new(temp.path(), m.fingerprint());
    slot(&catalog, MAIN).commit(&normal(7)).unwrap();
    let mut current = catalog.open(Some(&row(&catalog, 1)), &mut m).unwrap();
    current.save_automatic(normal(8), team(3)).unwrap();
    current.flush(&m).unwrap();
    let (bad_location, mut mismatched) = dungeon();
    mismatched.floor = Some(5);
    let mut bad = normal(12).raw().to_vec();
    bad[0xc800 + 40] ^= 1;
    for (image, details) in [
        (SaveImage::parse(&bad).unwrap(), team(1)),
        (interrupted(Interruption::Consumed), team(1)),
        (normal(8), team(0)),
        (bad_location, mismatched),
    ] {
        let old = current.auto_revision();
        assert!(matches!(
            current.save_automatic(image, details),
            Err(Failure::InvalidNativeData)
        ));
        assert!(current.auto_revision() > old);
        assert_eq!(current.auto_status(), AutoStatus::Failed);
        current.flush(&m).unwrap();
        assert_eq!(current.generation(), 1);
    }
    drop(current);
    let ready = row(&catalog, 1);
    assert!(ready.needs_choice());
    let path = temp.path().join("profiles/local/automatic/main.1.auto");
    fs::write(&path, b"incomplete").unwrap();
    let manual = row(&catalog, 1);
    assert_eq!(manual.state, State::Ready);
    assert!(manual.automatic.is_none());
    let mut fresh = machine(&[]);
    assert!(matches!(
        catalog.open_auto(&ready, &mut fresh),
        Err(Error::Stale)
    ));
    assert_eq!(fresh.revision(), 0);
    let current = catalog.open(Some(&manual), &mut fresh).unwrap();
    assert!(fresh.save() == normal(7).raw());
    drop(current);
    assert_eq!(fs::read(path).unwrap(), b"incomplete");
}

#[test]
fn an_auto_io_failure_is_nonfatal_and_the_next_manual_still_commits() {
    let temp = tempfile::tempdir().unwrap();
    let page = normal(17);
    let script = program(CONTROL, &page.raw()[CONTROL..CONTROL + PAGE]);
    let mut m = machine(&script);
    let catalog = Catalog::new(temp.path(), m.fingerprint());
    let mut current = catalog.open(None, &mut m).unwrap();
    current.save_automatic(normal(8), team(8)).unwrap();
    current.flush(&m).unwrap();
    let file = temp.path().join("profiles/local/automatic/main.0.auto");
    fs::create_dir(&file).unwrap();
    current.save_automatic(normal(9), team(9)).unwrap();
    assert_eq!(current.auto_status(), AutoStatus::Saving);
    current.flush(&m).unwrap();
    assert_eq!(current.auto_status(), AutoStatus::Failed);
    assert!(!current.dirty());
    assert_eq!(current.generation(), 0);
    fs::remove_dir(&file).unwrap();
    assert!(m.load_save(page.raw()));
    m.frame(0, None, false).unwrap();
    current.flush(&m).unwrap();
    assert_eq!(current.generation(), 1);
    drop(current);
    let native = slot(&catalog, MAIN);
    assert!(native.latest().unwrap().raw() == page.raw());
    let previous = native.automatic().unwrap().unwrap();
    assert_eq!(previous.sequence, 1);
    assert!(previous.image.raw() == normal(8).raw());
    drop(native);
    assert!(row(&catalog, 1).automatic.is_none());
}

#[test]
fn an_unreadable_auto_reserves_its_number_and_a_test_seed_never_touches_it() {
    let temp = tempfile::tempdir().unwrap();
    let mut m = machine(&[]);
    let catalog = Catalog::new(temp.path(), m.fingerprint());
    let mut first = catalog.open(None, &mut m).unwrap();
    first.save_automatic(normal(8), team(8)).unwrap();
    drop(first);
    let file = temp.path().join("profiles/local/automatic/main.1.auto");
    fs::write(&file, b"cut").unwrap();
    assert_eq!(row(&catalog, 1).state, State::Damaged);
    let mut second = catalog.open(None, &mut m).unwrap();
    second.save_automatic(normal(12), team(5)).unwrap();
    drop(second);
    let later = row(&catalog, 2);
    assert_eq!(later.state, State::Ready);
    let marker = temp.path().join("trial.sav");
    fs::write(&marker, normal(100).raw()).unwrap();
    assert!(matches!(
        catalog.open_auto(&later, &mut m),
        Err(Error::Restricted)
    ));
    let trial = row(&catalog, 1);
    let mut current = catalog.open(Some(&trial), &mut m).unwrap();
    assert!(!current.autosave_enabled());
    assert!(current.save_automatic(normal(57), team(50)).is_err());
    drop(current);
    fs::remove_file(marker).unwrap();
    assert_eq!(row(&catalog, 2), later);
    assert_eq!(fs::read(file).unwrap(), b"cut");
    let mut tool = NativeStore::open(temp.path(), "tool", &mut machine(&[])).unwrap();
    assert!(!tool.autosave_enabled());
    assert!(tool.save_automatic(normal(13), team(2)).is_err());
}

#[test]
fn a_burst_keeps_the_latest_request_and_does_not_advance_the_manual_counter() {
    let temp = tempfile::tempdir().unwrap();
    let mut m = machine(&[]);
    let catalog = Catalog::new(temp.path(), m.fingerprint());
    let mut current = catalog.open(None, &mut m).unwrap();
    for i in 1..=32 {
        current.save_automatic(normal(i), team(i as u8)).unwrap();
        assert!(current.writer.pending <= 2);
        assert_eq!(current.auto_status(), AutoStatus::Saving);
    }
    current.flush(&m).unwrap();
    assert_eq!(current.auto_status(), AutoStatus::Saved);
    assert!(current.auto_revision() >= 33);
    assert_eq!(current.generation(), 0);
    assert!(!current.dirty());
    drop(current);
    let mut fresh = machine(&[]);
    let store = catalog.open_auto(&row(&catalog, 1), &mut fresh).unwrap();
    assert!(fresh.save() == normal(32).raw());
    assert_eq!(store.initial_auto(), Some(&team(32)));
    assert_eq!(store.generation(), 0);
}

#[test]
fn isolated_preparation_cannot_stall_publication_or_reorder_a_manual_request() {
    let temp = tempfile::tempdir().unwrap();
    let manual = normal(17);
    let script = program(CONTROL, &manual.raw()[CONTROL..CONTROL + PAGE]);
    let mut m = machine(&script);
    let catalog = Catalog::new(temp.path(), m.fingerprint());
    let mut current = catalog.open(None, &mut m).unwrap();
    let (started, ready) = mpsc::channel();
    let (release, locked) = mpsc::channel();
    let timeout = Duration::from_secs(10);
    current
        .prepare_automatic(move || {
            started.send(std::thread::current().id()).ok()?;
            locked.recv_timeout(timeout).ok()?;
            Some((normal(5), team(5)))
        })
        .unwrap();
    assert_ne!(
        ready.recv_timeout(timeout).unwrap(),
        std::thread::current().id()
    );
    let discarded = Arc::new(AtomicUsize::new(0));
    for level in 6..=16 {
        let discarded = Arc::clone(&discarded);
        current
            .prepare_automatic(move || {
                discarded.fetch_add(1, Ordering::SeqCst);
                Some((normal(level), team(level as u8)))
            })
            .unwrap();
        assert_eq!(current.writer.pending, 1);
        assert_eq!(current.auto_status(), AutoStatus::Saving);
    }
    // The automatic preparation above is still explicitly blocked. A new
    // native request must fit immediately, cancelling the obsolete candidate.
    current.set_manual_details(team(17));
    assert!(m.load_save(manual.raw()));
    for _ in 0..9 {
        m.frame(0, None, false).unwrap();
        current.after_frame(&m).unwrap();
    }
    assert_eq!(current.writer.pending, 2);
    assert_eq!(current.generation(), 0);
    current
        .prepare_automatic(|| Some((normal(22), team(22))))
        .unwrap();
    release.send(()).unwrap();
    current.flush(&m).unwrap();
    assert_eq!(discarded.load(Ordering::SeqCst), 0);
    assert_eq!(current.generation(), 1);
    assert_eq!(current.auto_status(), AutoStatus::Saved);
    drop(current);
    let entry = row(&catalog, 1);
    assert!(entry.needs_choice());
    assert_eq!(entry.head.unwrap().summary.unwrap().party, team(17).party);
    assert_eq!(
        entry.automatic.unwrap().summary.unwrap().party,
        team(22).party
    );
    let native = slot(&catalog, MAIN);
    assert_eq!(native.history().unwrap(), [1]);
    assert!(native.latest().unwrap().raw() == manual.raw());
    let auto = native.automatic().unwrap().unwrap();
    assert_eq!((auto.sequence, auto.parent), (2, 1));
    assert!(auto.image.raw() == normal(22).raw());
}

#[test]
fn failed_or_incoherent_jobs_are_reported_without_losing_the_previous_point() {
    let temp = tempfile::tempdir().unwrap();
    let mut m = machine(&[]);
    let catalog = Catalog::new(temp.path(), m.fingerprint());
    let mut current = catalog.open(None, &mut m).unwrap();
    current
        .prepare_automatic(|| Some((normal(11), team(11))))
        .unwrap();
    current.flush(&m).unwrap();
    assert_eq!(current.auto_status(), AutoStatus::Saved);
    for failure in 0..3 {
        let before = current.auto_revision();
        current
            .prepare_automatic(move || match failure {
                0 => None,
                1 => Some((normal(50), team(0))),
                _ => Some((dungeon().0, team(15))),
            })
            .unwrap();
        assert_eq!(current.auto_revision(), before + 1);
        assert_eq!(current.auto_status(), AutoStatus::Saving);
        current.flush(&m).unwrap();
        assert_eq!(current.auto_status(), AutoStatus::Failed);
        assert_eq!(current.auto_revision(), before + 2);
        assert!(!current.dirty());
    }
    drop(current);
    let prior = slot(&catalog, MAIN).automatic().unwrap().unwrap();
    assert_eq!(prior.sequence, 1);
    assert!(prior.image.raw() == normal(11).raw());
    let mut current = catalog.open_auto(&row(&catalog, 1), &mut m).unwrap();
    current
        .prepare_automatic(|| Some((normal(12), team(12))))
        .unwrap();
    current.flush(&m).unwrap();
    assert_eq!(current.auto_status(), AutoStatus::Saved);
    drop(current);
    assert_eq!(
        slot(&catalog, MAIN).automatic().unwrap().unwrap().sequence,
        2
    );
}

#[test]
fn measure_distinct_enqueue_and_confirmation_costs() {
    let temp = tempfile::tempdir().unwrap();
    let mut m = machine(&[]);
    let catalog = Catalog::new(temp.path(), m.fingerprint());
    slot(&catalog, MAIN).commit(&normal(7)).unwrap();
    let mut current = catalog.open(Some(&row(&catalog, 1)), &mut m).unwrap();
    let mut enqueue = Vec::new();
    let mut completed = Vec::new();
    for n in 1..=if cfg!(debug_assertions) { 2 } else { 20 } {
        let image = normal(n);
        let details = team(6);
        let start = Instant::now();
        current
            .prepare_automatic(move || Some((image, details)))
            .unwrap();
        enqueue.push(start.elapsed().as_micros());
        current.flush(&m).unwrap();
        completed.push(start.elapsed().as_micros());
        assert_eq!(current.auto_status(), AutoStatus::Saved);
    }
    if enqueue.len() == 20 {
        enqueue.sort_unstable();
        completed.sort_unstable();
        println!(
            "automatic samples=20 enqueue_us_p50={} enqueue_us_p95={} confirmed_us_p50={} confirmed_us_p95={}",
            enqueue[9], enqueue[18], completed[9], completed[18]
        );
    }
}
