//! End-to-end tests use fresh catalogs with a real, validated EU recording.
//! No player directory is ever opened. Only counts are reported.
use super::{menu_video::replay, *};
use crate::{
    boot::{half, word},
    storage::{AutoStatus, NativeStore, catalog::Catalog, check_trial, context},
    summary::{self, Interruption, Member},
};
use sky_saves::Slot;
use std::{env, path::PathBuf};

fn input(key: &str) -> PathBuf {
    env::var_os(key).expect("explicit laboratory input").into()
}
fn machine() -> Machine {
    Machine::new(
        Cartridge::open(&input("SKY_MENU_IMAGE"), &env::var("SKY_MENU_SHA").unwrap()).unwrap(),
    )
}
fn laboratory() -> tempfile::TempDir {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target");
    tempfile::Builder::new()
        .prefix("autosave-test-")
        .tempdir_in(path.canonicalize().unwrap())
        .unwrap()
}
fn frames(machine: &mut Machine, store: &mut NativeStore, count: usize, keys: u16) {
    for _ in 0..count {
        machine.frame(keys, None, false).unwrap();
        store.after_frame(machine).unwrap();
    }
}

#[derive(PartialEq, Eq)]
pub(super) struct Progress {
    story: [u8; 16],
    bag: [u8; 300],
    money: [u32; 2],
    team: [Option<Member>; 4],
    client: [u8; 68],
    place: u16,
    map: u16,
}
pub(super) fn progress(machine: &Machine) -> Progress {
    let ram = &machine.hw.mem.bytes;
    assert_eq!(word(ram, 0xafad4), 13);
    let at = word(ram, 0x325800).checked_sub(MAIN).unwrap() as usize;
    let s = &ram[0x2ab9ec..];
    let map = half(ram, at + 0x1be);
    assert_eq!(map, half(s, 0x30));
    Progress {
        story: *s[188..].first_chunk().unwrap(),
        bag: *ram[0x2a4164..].first_chunk().unwrap(),
        money: [word(ram, 0x2a54f8), word(ram, 0x2a5504)],
        team: summary::live_party(machine),
        client: *ram[0x2abe58..].first_chunk().unwrap(),
        place: half(s, 54),
        map,
    }
}

#[test]
#[ignore = "verified EU cartridge and laboratory normal save and second-mission inputs"]
fn private_stairs_and_two_cold_starts() {
    let root = laboratory();
    let mut m = machine();
    let origin = check_trial(&input("SKY_NORMAL_SAVE")).unwrap();
    let fingerprint = m.fingerprint();
    let original = || Slot::open(root.path(), "local", "main", context(fingerprint)).unwrap();
    assert_eq!(original().commit(&origin).unwrap(), 1);
    let catalog = Catalog::new(root.path(), fingerprint);
    let row = || catalog.list().unwrap().entries.remove(0);
    let mut writer = catalog.open(Some(&row()), &mut m).unwrap();
    // The recorded human inputs take priority over direct launch. Visit the
    // first room where the player regains control after the morning sequence.
    let mut first = None;
    for (keys, touch) in replay(&input("SKY_SECOND_INPUTS"), 6400) {
        m.frame(keys, touch, false).unwrap();
        writer.after_frame(&m).unwrap();
        if writer.auto_status() != AutoStatus::Idle {
            first.get_or_insert(m.frames());
        }
    }
    assert!(
        matches!(first, Some(6330..=6400)),
        "first playable arrival: {first:?}"
    );
    writer.flush(&m).unwrap();
    assert_eq!(writer.auto_status(), AutoStatus::Saved);
    assert!(m.save() == origin.raw());
    let before = progress(&m);
    assert_eq!(before.team.iter().flatten().count(), 2);
    assert!(summary::read(origin.raw()).party == before.team);
    drop(writer);
    assert!(row().needs_choice());
    assert_eq!(row().automatic.unwrap().generation, 1);
    let mut expected = before;
    for (step, climb) in [(1, false), (1, true), (2, false), (2, false)] {
        let entry = row();
        assert_eq!(entry.automatic.as_ref().unwrap().generation, step);
        let s = entry.latest().unwrap().summary.as_ref().unwrap();
        assert!(s.party == expected.team);
        assert!(s.map == Some(expected.map));
        m = Machine::new(m.into_cartridge());
        writer = catalog.open_auto(&entry, &mut m).unwrap();
        frames(&mut m, &mut writer, 1000, 0);
        assert!(m.resume.is_none());
        let reached = progress(&m);
        assert!(reached == expected, "different ground progress");
        assert_eq!(writer.auto_status(), AutoStatus::Idle);
        if climb {
            frames(&mut m, &mut writer, 112, 64);
            frames(&mut m, &mut writer, 400, 0);
            let next = progress(&m);
            assert!(next.map != expected.map, "stairs did not change rooms");
            expected = next;
        }
        writer.flush(&m).unwrap();
        assert_eq!(
            writer.auto_status(),
            if climb {
                AutoStatus::Saved
            } else {
                AutoStatus::Idle
            }
        );
        drop(writer);
        assert_eq!(original().history().unwrap(), [1]);
        assert!(original().load(1).unwrap().raw() == origin.raw());
    }
    m = Machine::new(m.into_cartridge());
    writer = catalog.open(Some(&row()), &mut m).unwrap();
    assert!(m.save() == origin.raw());
    frames(&mut m, &mut writer, 980, 0);
    assert!(m.resume.is_none());
    assert_eq!(word(&m.hw.mem.bytes, 0xafad4), 13);
    writer.flush(&m).unwrap();
    drop(writer);
    assert!(row().needs_choice());
}

#[test]
#[ignore = "verified EU cartridge and laboratory interruption and normal save"]
fn private_reusable_floor_never_consumes_the_manual() {
    let root = laboratory();
    let mut m = machine();
    let fp = m.fingerprint();
    let native = || Slot::open(root.path(), "local", "main", context(fp)).unwrap();
    let normal = check_trial(&input("SKY_NORMAL_SAVE")).unwrap();
    native().commit(&normal).unwrap();
    let catalog = Catalog::new(root.path(), fp);
    let row = || catalog.list().unwrap().entries.remove(0);
    let saved = check_trial(&input("SKY_CUT_SAVE")).unwrap();
    let dg = saved.raw()[0x1ea2c];
    let floor = saved.raw()[0x1ea2d];
    let mut writer = catalog.open(Some(&row()), &mut m).unwrap();
    let details = summary::SaveDetails {
        dungeon: Some(dg),
        floor: Some(-i16::from(floor)),
        ..Default::default()
    };
    writer
        .save_automatic(sky_saves::SaveImage::parse(saved.raw()).unwrap(), details)
        .unwrap();
    writer.flush(&m).unwrap();
    drop(writer);
    for _ in 0..2 {
        let entry = row();
        assert!(entry.needs_choice());
        assert_eq!(entry.automatic.as_ref().unwrap().generation, 1);
        m = Machine::new(m.into_cartridge());
        let mut writer = catalog.open_auto(&entry, &mut m).unwrap();
        assert!(m.save() == saved.raw());
        frames(&mut m, &mut writer, 2651, 0);
        assert_eq!(word(&m.hw.mem.bytes, 0xafad4), 14);
        assert!(m.resume.is_none());
        let state = word(&m.hw.mem.bytes, 0x354138).checked_sub(MAIN).unwrap() as usize;
        assert!(m.hw.mem.bytes[state + 0x748..state + 0x74a] == [dg, floor]);
        assert_eq!(summary::read(m.save()).interruption, Interruption::Consumed);
        writer.flush(&m).unwrap();
        assert_eq!(
            (writer.generation(), writer.auto_status()),
            (1, AutoStatus::Idle)
        );
        drop(writer);
        assert_eq!(native().history().unwrap(), [1]);
        assert!(native().load(1).unwrap().raw() == normal.raw());
    }
}
