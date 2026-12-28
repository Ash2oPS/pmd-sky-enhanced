//! Windows-only lock contention and failed receipt across process boundaries.
//! Each subprocess works in the unique tempdir created by its parent.
use super::*;
use crate::storage::cut_tests::{machine, program};
use std::fs::File;
use std::os::windows::fs::OpenOptionsExt;
use std::process::Command;
use std::time::Instant;

const CHILD: &str = "SKY_NATIVE_SLOT_CHILD";
const PREFIX: &str = "sky-native-isolation-";
const LOCAL: &str = "local";
const SECOND: &str = "second";
const SLOT: &str = "main";

fn fixture() -> Machine {
    // Both profiles use the same cartridge and differ only in saved progress.
    let update = sample(37);
    machine(&program(CONTROL, &update.raw()[CONTROL..CONTROL + PAGE]))
}

fn expected(profile: &str, generation: u64) -> Vec<u8> {
    let seed = match profile {
        LOCAL => 11,
        SECOND => 23,
        _ => unreachable!(),
    };
    let mut raw = sample(seed).raw().to_vec();
    if generation == 2 {
        raw[CONTROL..CONTROL + PAGE].copy_from_slice(&sample(37).raw()[CONTROL..CONTROL + PAGE]);
    }
    raw
}

fn history(root: &Path, profile: &str, head: u64) {
    let id = context(fixture().fingerprint());
    let slot = Slot::open(root, profile, SLOT, id).unwrap();
    assert_eq!(
        slot.history().unwrap(),
        (1..=head).rev().collect::<Vec<_>>()
    );
    for generation in 1..=head {
        let image = slot.load(generation).unwrap();
        assert!(acceptable(&image, id));
        assert!(image.original() == expected(profile, generation));
    }
}

fn resume(root: &Path, profile: &str, head: u64) -> (NativeStore, Machine) {
    let mut m = fixture();
    let store = if profile == LOCAL {
        NativeStore::selected(root, &mut m)
    } else {
        NativeStore::open_in_profile(root, profile, SLOT, &mut m)
    }
    .unwrap();
    assert_eq!(store.generation(), head);
    assert!(m.save() == expected(profile, head));
    assert!(!store.dirty() && m.save_idle() && m.completed_write().is_none());
    (store, m)
}

fn advance(store: &mut NativeStore, m: &mut Machine, profile: &str) {
    m.frame(0, None, false).unwrap();
    assert_eq!(m.completed_write(), Some((CONTROL, PAGE)));
    assert!(m.save_idle() && m.save() == expected(profile, 2));
    store.after_frame(m).unwrap();
    assert!(store.dirty());
    assert_eq!(store.generation(), 1);
}

fn commit(root: &Path, profile: &str) {
    let (mut store, mut m) = resume(root, profile, 1);
    advance(&mut store, &mut m, profile);
    let start = Instant::now();
    store.flush(&m).unwrap();
    let micros = start.elapsed().as_micros();
    store.flush(&m).unwrap();
    assert!(!store.dirty());
    assert_eq!(store.generation(), 2);
    drop(store);
    history(root, profile, 2);
    println!("confirmed={profile} flush_us={micros}");
}

fn wrong_context(root: &Path, profile: &str) {
    let mut other = machine(&[]);
    let before = other.save().to_vec();
    assert!(matches!(
        NativeStore::open_in_profile(root, profile, SLOT, &mut other),
        Err(Failure::Storage(StoreError::IncompatibleContext))
    ));
    assert_eq!(other.revision(), 0);
    assert!(other.save() == before);
}

fn check_child(stage: &str) {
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
    let path = root.as_path();
    match stage {
        "concurrent" => {
            let mut m = fixture();
            assert!(matches!(
                NativeStore::selected(path, &mut m),
                Err(Failure::Storage(StoreError::Busy))
            ));
            assert_eq!(m.revision(), 0);
            commit(path, SECOND);
        }
        "retry" => {
            wrong_context(path, LOCAL);
            history(path, LOCAL, 1);
            history(path, SECOND, 2);
            let (_other, _machine) = resume(path, SECOND, 2);
            commit(path, LOCAL);
        }
        "final" => {
            for profile in [SECOND, LOCAL] {
                wrong_context(path, profile);
                history(path, profile, 2);
            }
            let (_a, local) = resume(path, LOCAL, 2);
            let (_b, second) = resume(path, SECOND, 2);
            assert!(local.save() != second.save());
        }
        _ => panic!("unknown test phase"),
    }
    println!("slot_stage={stage} ok");
}

fn child(root: &Path, stage: &str) {
    let reply = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "storage::tests::slot_process::profile_isolation",
            "--nocapture",
            "--test-threads=1",
        ])
        .current_dir(root)
        .env(CHILD, stage)
        .output()
        .unwrap();
    let stdout = String::from_utf8(reply.stdout).unwrap();
    assert!(
        reply.status.success()
            && stdout
                .lines()
                .any(|line| line.ends_with(&format!("slot_stage={stage} ok"))),
        "missing child completion for {stage}"
    );
    for line in stdout.lines() {
        if let Some((_, summary)) = line.split_once("confirmed=") {
            println!("confirmed={summary}");
        }
    }
}

#[test]
fn profile_isolation() {
    if let Ok(stage) = std::env::var(CHILD) {
        return check_child(&stage);
    }
    let tmp = tempfile::Builder::new().prefix(PREFIX).tempdir().unwrap();
    let root = tmp.path();
    let id = context(fixture().fingerprint());
    for profile in [LOCAL, SECOND] {
        let mut slot = Slot::open(root, profile, SLOT, id).unwrap();
        let seed = SaveImage::parse(&expected(profile, 1)).unwrap();
        assert!(acceptable(&seed, id));
        assert_eq!(slot.commit(&seed).unwrap(), 1);
    }
    let (mut store, mut m) = resume(root, LOCAL, 1);
    child(root, "concurrent");
    advance(&mut store, &mut m, LOCAL);
    // Force ERROR_SHARING_VIOLATION in Slot::commit's last head check
    // immediately before publish(). No production failure switch or mutation.
    let head = root.join("profiles/local/saves/main/g00000000000000000001/metadata.json");
    let blocked = File::options().read(true).share_mode(0).open(head).unwrap();
    assert!(
        matches!(store.flush(&m), Err(Failure::Storage(StoreError::Io(e))) if e.raw_os_error()==Some(32))
    );
    assert!(store.dirty());
    assert_eq!(store.generation(), 1);
    drop(blocked);
    assert!(matches!(store.flush(&m), Err(Failure::Worker)));
    drop(store);
    drop(m);
    child(root, "retry");
    child(root, "final");
    tmp.close().unwrap();
}
