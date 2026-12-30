//! Load pre-expansion saves with the normal player. Fresh laboratory
//! catalogues only, never a user's directory or a saved machine state.
use super::{Machine, advance_to, call, source, story::suspend, write};
use crate::{
    boot::{MAIN, half, word},
    machine::{
        autosave::dungeon::{self, tests::Play},
        tests::{automatic::progress, french_start::script, menu_video::replay},
    },
    storage::{AutoStatus, NativeStore, catalog::Catalog, check_trial, context},
    summary::{self, Interruption},
};
use sky_saves::{ChecksumProfile, ChecksumReport, RegionChecksum, SaveImage, Slot};
use std::{env, path::PathBuf};

fn lab() -> tempfile::TempDir {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/legacy-qa");
    std::fs::create_dir_all(&path).unwrap();
    tempfile::tempdir_in(path.canonicalize().unwrap()).unwrap()
}

fn player(fingerprint: [u8; 32]) -> Machine {
    let machine = Machine::new(source().for_player().unwrap());
    assert!(machine.has_families() && machine.art_identity(537).is_some());
    assert!(machine.fingerprint() == fingerprint);
    machine
}

fn input(key: &str) -> PathBuf {
    let path = PathBuf::from(env::var_os(key).expect("explicit laboratory input"));
    assert!(path.is_absolute());
    path
}

fn checksums(image: &SaveImage, fingerprint: [u8; 32], interruption: Interruption) {
    use RegionChecksum::{Blank, Matches};
    let profile = ChecksumProfile::EuropeanBaseRev0 {
        context_sha256: context(fingerprint),
    };
    let ChecksumReport::Compared {
        first: Matches,
        second: Matches,
        quicksave,
    } = image.compare_checksums(profile)
    else {
        panic!("invalid native records")
    };
    assert!(quicksave == Matches || (interruption == Interruption::Normal && quicksave == Blank));
    assert!(image.raw()[..0xb65c] == image.raw()[0xc800..0x17e5c]);
}

fn verify(image: &SaveImage, fingerprint: [u8; 32], interruption: Interruption) {
    checksums(image, fingerprint, interruption);
    assert_eq!(summary::read(image.raw()).interruption, interruption);
}

fn verify_auto(image: &SaveImage, fingerprint: [u8; 32], interruption: Interruption) {
    checksums(image, fingerprint, interruption);
    assert_eq!(summary::read_auto(image.raw()).interruption, interruption);
}

fn replay_to(m: &mut Machine, store: &mut NativeStore, key: &str, count: usize) {
    for (keys, touch) in replay(&input(key), count) {
        m.frame(keys, touch, false).unwrap();
        store.after_frame(m).unwrap();
    }
    store.flush(m).unwrap();
}

fn floor(m: &Machine) -> &[u8] {
    let ram = &m.hw.mem.bytes;
    let address = word(ram, 0x354138);
    assert_eq!(word(ram, 0xafad4), 14);
    assert!(address == word(ram, 0x35413c) && (0x0209_0000..0x022d_cb80).contains(&address));
    &ram[(address - MAIN) as usize..]
}

fn ready(m: &mut Machine, store: &mut NativeStore) {
    for _ in 0..3200 {
        m.frame(0, None, false).unwrap();
        store.after_frame(m).unwrap();
        if dungeon::ready(m) {
            store.flush(m).unwrap();
            return;
        }
    }
    panic!("resume did not restore dungeon control");
}

fn encounter_table(m: &Machine) -> Vec<u8> {
    let d = floor(m);
    let n = word(d, 0x3e20) as usize;
    assert!((1..=16).contains(&n));
    d[0x3974..0x3974 + n * 8].to_vec()
}

fn changed_floor(current: bool) {
    let root = lab();
    let cart = source();
    let mut m = Machine::new(if current {
        cart.for_player().unwrap()
    } else {
        cart
    });
    if current {
        // Keep the original questionnaire timing for the captured route.
        m.hw.families.as_mut().unwrap().native_quiz = true;
    }
    let fp = m.fingerprint();
    let catalog = Catalog::new(root.path(), fp);
    let mut store = catalog.open(None, &mut m).unwrap();
    assert_eq!(m.has_families(), current);
    advance_to(&mut m, 29078);
    // The test route stops on the first staircase. Prepare only a story
    // stage and destination in the test machine. The guest loads floor 9,
    // selects its roster and creates the real save through the player.
    let d = floor(&m);
    assert_eq!(&d[0x748..0x74a], &[1, 1]);
    assert!(word(d, 0x12dcc + 4) == word(d, 0x40c4 + 0x8c20));
    let ptr = word(&m.hw.mem.bytes, 0x354138);
    let flag = word(&m.hw.mem.bytes, 0x4b630) + 176;
    write(&mut m, flag, &[3]);
    let max = call(&mut m, 0x0204_f8ec, &[4]);
    assert_eq!(max, 10);
    write(&mut m, ptr + 0x2caf4, &[max as u8]);
    write(&mut m, ptr + 0x748, &[4, 8]);
    advance_to(&mut m, 29382);
    for i in 0..350 {
        if dungeon::ready(&m) {
            break;
        }
        m.frame(if i > 0 && i % 33 == 0 { 1 } else { 0 }, None, false)
            .unwrap();
    }
    assert!(dungeon::ready(&m));
    assert_eq!(&floor(&m)[0x748..0x74a], &[4, 9]);
    store.after_frame(&m).unwrap();
    store.flush(&m).unwrap();
    assert_eq!(store.auto_status(), AutoStatus::Saved);
    let original = encounter_table(&m);
    let expected = Play::observe(&m);
    let added = |rows: &[u8]| {
        rows.as_chunks::<8>()
            .0
            .iter()
            .filter(|r| (537..=551).contains(&(half(*r, 6) % 600)))
            .count()
    };
    assert_eq!(added(&original), usize::from(current));
    drop(store);
    drop(m);
    let bank = || {
        Slot::open(root.path(), "local", "main", context(fp))
            .unwrap()
            .automatic()
            .unwrap()
            .unwrap()
    };
    let saved = bank();
    assert_eq!(saved.parent, 0);
    verify_auto(&saved.image, fp, Interruption::Active);
    for upgraded in [false, true] {
        if current && !upgraded {
            continue;
        }
        let mut m = if upgraded {
            player(fp)
        } else {
            Machine::new(source())
        };
        let entry = catalog.list().unwrap().entries.remove(0);
        let mut store = catalog.open_auto(&entry, &mut m).unwrap();
        assert!(m.save() == saved.image.raw());
        ready(&mut m, &mut store);
        assert_eq!(&floor(&m)[0x748..0x74a], &[4, 9]);
        expected.compare(&m);
        assert_eq!(summary::read(m.save()).interruption, Interruption::Consumed);
        assert_eq!(store.generation(), 0);
        drop(store);
        let after = bank();
        assert_eq!(after.sequence, saved.sequence);
        assert!(after.image.raw() == saved.image.raw() && after.details == saved.details);
        let spawns = encounter_table(&m);
        println!(
            "current={current} upgraded={upgraded} original={} loaded={} new_entries={}",
            original.len() / 8,
            spawns.len() / 8,
            added(&spawns)
        );
        assert!(spawns == original, "encounter table changed after resume");
    }
}

#[test]
#[ignore = "verified original C2SP cartridge and first staircase inputs"]
fn private_legacy_auto_on_changed_floor() {
    changed_floor(false);
}

#[test]
#[ignore = "verified original C2SP cartridge and first staircase inputs"]
fn private_current_auto_on_changed_floor() {
    changed_floor(true);
}

#[test]
#[ignore = "original C2SP prologue and first dungeon inputs"]
fn private_legacy_interruption_consumes_once() {
    let root = lab();
    let mut m = Machine::new(source());
    let fp = m.fingerprint();
    let catalog = Catalog::new(root.path(), fp);
    let entry = || catalog.list().unwrap().entries.remove(0);
    let slot = || Slot::open(root.path(), "local", "main", context(fp)).unwrap();
    let mut store = catalog.open(None, &mut m).unwrap();
    for (k, t) in replay(&input("SKY_FAMILIES_INPUT"), 27857) {
        m.frame(k, t, false).unwrap();
        store.after_frame(&m).unwrap();
        if dungeon::ready(&m) {
            break;
        }
    }
    assert!(dungeon::ready(&m));
    let expected = Play::observe(&m);
    let pair = script(&m.hw.mem.bytes).species;
    store.flush(&m).unwrap();
    assert_eq!(store.auto_status(), AutoStatus::Saved);
    drop(store);
    drop(m);
    let initial = slot().automatic().unwrap().unwrap();
    verify_auto(&initial.image, fp, Interruption::Active);
    for _ in 0..2 {
        let mut upgraded = player(fp);
        let mut reader = catalog.open_auto(&entry(), &mut upgraded).unwrap();
        assert!(upgraded.save() == initial.image.raw());
        ready(&mut upgraded, &mut reader);
        expected.compare(&upgraded);
        assert_eq!(reader.generation(), 0);
        drop(reader);
        let bank = slot().automatic().unwrap().unwrap();
        assert_eq!(bank.sequence, initial.sequence);
        assert!(initial.image.raw() == bank.image.raw() && initial.details == bank.details);
    }
    // Reopen the original game to create a voluntary interruption using
    // its actual Rest menu, independently of the automatic point above.
    let mut m = Machine::new(source());
    let mut store = catalog.open_auto(&entry(), &mut m).unwrap();
    ready(&mut m, &mut store);
    expected.compare(&m);
    for _ in 0..100 {
        m.frame(0, None, false).unwrap();
        store.after_frame(&m).unwrap();
    }
    suspend(&mut m, &mut store, pair);
    drop(store);
    drop(m);
    let original = slot().load(1).unwrap();
    verify(&original, fp, Interruption::Active);
    assert!(entry().automatic.is_none());
    let mut upgraded = player(fp);
    let mut store = catalog.open(Some(&entry()), &mut upgraded).unwrap();
    assert!(upgraded.save() == original.raw());
    ready(&mut upgraded, &mut store);
    expected.compare(&upgraded);
    assert_eq!(store.generation(), 2);
    drop(store);
    assert_eq!(slot().history().unwrap(), [2, 1]);
    let consumed = slot().load(2).unwrap();
    verify(&consumed, fp, Interruption::Consumed);
    assert!(slot().load(1).unwrap().raw() == original.raw());
    assert!(consumed.raw()[..0x1ea00] == original.raw()[..0x1ea00]);
    assert!(consumed.raw()[0x1eb00..] == original.raw()[0x1eb00..]);
    let mut restart = player(fp);
    let mut reader = catalog.open(Some(&entry()), &mut restart).unwrap();
    assert!(restart.save() == consumed.raw() && restart.resume.is_none());
    reader.flush(&restart).unwrap();
    assert_eq!(reader.generation(), 2);
}

#[test]
#[ignore = "verified original C2SP cartridge, prologue and second mission inputs"]
fn private_legacy_bed_save_and_guild_auto() {
    let root = lab();
    let mut m = Machine::new(source());
    let fp = m.fingerprint();
    let catalog = Catalog::new(root.path(), fp);
    let entry = || catalog.list().unwrap().entries.remove(0);
    let slot = || Slot::open(root.path(), "local", "main", context(fp)).unwrap();
    // Neither the prologue nor the first bed save receives a test adjustment.
    let mut store = catalog.open(None, &mut m).unwrap();
    replay_to(&mut m, &mut store, "SKY_FAMILIES_INPUT", 70050);
    assert_eq!(store.generation(), 1);
    drop(store);
    let manual = slot().load(1).unwrap();
    assert!(m.save() == manual.raw());
    verify(&manual, fp, Interruption::Normal);
    let summary = summary::read(manual.raw());
    assert_eq!(summary.chapter, Some(2));
    assert_eq!(summary.party.iter().flatten().count(), 2);
    let mut old = Machine::new(m.into_cartridge());
    let mut store = catalog.open(Some(&entry()), &mut old).unwrap();
    replay_to(&mut old, &mut store, "SKY_SECOND_INPUTS", 6400);
    assert_eq!(store.auto_status(), AutoStatus::Saved);
    let expected = progress(&old);
    assert!(summary::live_party(&old) == summary.party);
    drop(store);
    drop(old);
    let auto = slot().automatic().unwrap().unwrap();
    assert_eq!(auto.parent, 1);
    verify_auto(&auto.image, fp, Interruption::Normal);
    assert!(entry().needs_choice());
    let mut current = player(fp);
    let mut store = catalog.open_auto(&entry(), &mut current).unwrap();
    assert!(current.save() == auto.image.raw());
    for _ in 0..1000 {
        current.frame(0, None, false).unwrap();
        store.after_frame(&current).unwrap();
    }
    store.flush(&current).unwrap();
    assert!(current.resume.is_none() && progress(&current) == expected);
    assert_eq!(store.generation(), 1);
    drop(store);
    let unchanged = slot().automatic().unwrap().unwrap();
    assert_eq!(unchanged.sequence, auto.sequence);
    assert!(unchanged.image.raw() == auto.image.raw() && unchanged.details == auto.details);
    // Starting from the original manual instead must reach the same room.
    let mut current = Machine::new(current.into_cartridge());
    let mut store = catalog.open(Some(&entry()), &mut current).unwrap();
    assert!(current.save() == manual.raw());
    replay_to(&mut current, &mut store, "SKY_SECOND_INPUTS", 6400);
    assert!(progress(&current) == expected);
    assert_eq!(store.auto_status(), AutoStatus::Saved);
    drop(store);
    let newer = slot().automatic().unwrap().unwrap();
    assert_eq!(newer.sequence, auto.sequence + 1);
    assert_eq!(newer.parent, 1);
    verify_auto(&newer.image, fp, Interruption::Normal);
    assert_eq!(slot().history().unwrap(), [1]);
    assert!(slot().load(1).unwrap().raw() == manual.raw());
}

#[test]
#[ignore = "four archived laboratory generations and the verified original cartridge"]
fn private_archived_heads_without_player_metadata() {
    let mut cart = source().for_player().unwrap();
    let fp = cart.fingerprint;
    for (key, mode) in [
        ("SKY_NORMAL_SAVE", Interruption::Normal),
        ("SKY_SECOND_SAVE", Interruption::Normal),
        ("SKY_CUT_SAVE", Interruption::Active),
    ] {
        let origin = check_trial(&input(key)).unwrap();
        verify(&origin, fp, mode);
        let root = lab();
        let slot = || Slot::open(root.path(), "local", "main", context(fp)).unwrap();
        assert_eq!(slot().commit(&origin).unwrap(), 1);
        let catalog = Catalog::new(root.path(), fp);
        let row = catalog.list().unwrap().entries.remove(0);
        let mut m = Machine::new(cart);
        let pair = summary::members(&m, &summary::read(origin.raw())).map(|s| s.unwrap().kind);
        let mut store = catalog.open(Some(&row), &mut m).unwrap();
        assert!(m.save() == origin.raw());
        if mode == Interruption::Normal {
            replay_to(&mut m, &mut store, "SKY_FAMILIES_RESUME", 3050);
            assert_eq!(store.generation(), 1);
            assert!(m.save() == origin.raw());
        } else {
            ready(&mut m, &mut store);
            let spent = check_trial(&input("SKY_LEGACY_SPENT")).unwrap();
            verify(&spent, fp, Interruption::Consumed);
            assert_eq!(store.generation(), 2);
            assert!(m.save() == spent.raw());
        }
        assert!(script(&m.hw.mem.bytes).species == pair);
        drop(store);
        assert!(slot().load(1).unwrap().raw() == origin.raw());
        assert!(check_trial(&input(key)).unwrap().raw() == origin.raw());
        cart = m.into_cartridge();
    }
}

#[test]
#[ignore = "archived laboratory generations and the recorded second mission"]
fn private_legacy_second_mission_matches_generation_two() {
    let first = check_trial(&input("SKY_NORMAL_SAVE")).unwrap();
    let second = check_trial(&input("SKY_SECOND_SAVE")).unwrap();
    let root = lab();
    let mut m = Machine::new(source().for_player().unwrap());
    let fp = m.fingerprint();
    verify(&first, fp, Interruption::Normal);
    verify(&second, fp, Interruption::Normal);
    assert!(first.raw() != second.raw());
    let slot = || Slot::open(root.path(), "local", "main", context(fp)).unwrap();
    assert_eq!(slot().commit(&first).unwrap(), 1);
    let catalog = Catalog::new(root.path(), fp);
    let entry = catalog.list().unwrap().entries.remove(0);
    let mut store = catalog.open(Some(&entry), &mut m).unwrap();
    assert!(m.save() == first.raw());
    for (i, (key, touch)) in replay(&input("SKY_SECOND_INPUTS"), 49397)
        .into_iter()
        .enumerate()
    {
        m.frame(key, touch, i % 60 == 59).unwrap();
        store.after_frame(&m).unwrap();
    }
    store.flush(&m).unwrap();
    assert_eq!(store.generation(), 2);
    drop(store);
    assert_eq!(slot().history().unwrap(), [2, 1]);
    assert!(slot().load(1).unwrap().raw() == first.raw());
    let produced = slot().load(2).unwrap();
    verify(&produced, fp, Interruption::Normal);
    assert!(m.save() == produced.raw());
    // A longer resource load can shift the fractional play timer by a
    // few guest ticks on a *new* save. Both redundant records and their
    // checksums were verified above. Check every other byte, including
    // the whole-second clock and the entire interruption region.
    const CLOCK: usize = 0x9960;
    let archived = second.raw();
    let live = produced.raw();
    let old_ticks = word(archived, CLOCK);
    let ticks = word(live, CLOCK);
    println!(
        "second mission fractional timer delta={}",
        i64::from(ticks) - i64::from(old_ticks)
    );
    assert_eq!(ticks >> 6, old_ticks >> 6);
    assert_eq!(summary::read(live), summary::read(archived));
    for (pos, (&a, &b)) in live.iter().zip(archived).enumerate() {
        if a != b {
            let at = pos.checked_sub(0xc800).unwrap_or(pos);
            assert!(matches!(at, 0 | CLOCK), "unexpected change at {pos}");
        }
    }
    let mut resumed = Machine::new(m.into_cartridge());
    let row = catalog.list().unwrap().entries.remove(0);
    let mut store = catalog.open(Some(&row), &mut resumed).unwrap();
    assert!(resumed.save() == live);
    store.flush(&resumed).unwrap();
    assert_eq!(store.generation(), 2);
}
