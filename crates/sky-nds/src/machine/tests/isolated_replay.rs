//! Read-only verification from a generated native origin. No Slot, writer,
//! savestate, extracted content or host storage path reaches the guest.
use super::*;
use sha2::{Digest, Sha256};
use sky_core::replay::{Action, Context, Error, Origin, Phase, Recorder, Replay, Stamp};
use sky_saves::{EEPROM_BYTES, SaveImage};
use std::{
    env, fs,
    io::Read,
    path::{Path, PathBuf},
    time::Instant,
};

mod observation;
use observation::Trial;

const NORMAL: &[usize] = &[621, 809, 930, 1088, 1270, 1588, 1865, 2100, 2500, 3050];
const INTERRUPTED: &[usize] = &[625, 711, 920, 1172, 1381, 1672, 1932, 2164, 2650];

fn bytes(path: &Path, limit: usize) -> Vec<u8> {
    let mut result = Vec::new();
    sky_inspect::open_read_only(path)
        .unwrap()
        .take(limit as u64 + 1)
        .read_to_end(&mut result)
        .unwrap();
    assert!(result.len() <= limit);
    result
}

// Bind to canonical raw schema 1 from this workspace. Comparing the complete
// declaration rejects duplicate fields and unexpected generation identities.
fn manifest(slot: &str, generation: u64, context: [u8; 32], image: &[u8]) -> String {
    let id = context.map(|b| b.to_string()).join(",");
    let digest = Sha256::digest(image);
    format!(
        r#"{{"schema":1,"profile":"local","slot":"{slot}","context_sha256":[{id}],"generation":{generation},"format":"raw","sha256":"{digest:x}"}}"#
    )
}

pub(super) fn source_file(path: &Path, context: [u8; 32], generation: u64) -> SaveImage {
    let parent = path.parent().unwrap();
    let slot = parent
        .parent()
        .unwrap()
        .file_name()
        .unwrap()
        .to_str()
        .unwrap();
    assert!(
        slot.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
    );
    assert!(path.ends_with(format!(
        "profiles/local/saves/{slot}/g{generation:020}/save.sav"
    )));
    assert!(!parent.join("tail.bin").try_exists().unwrap());
    let image = crate::storage::check_trial(path).unwrap();
    let meta = bytes(&parent.join("metadata.json"), 2048);
    assert!(
        meta == manifest(slot, generation, context, image.raw()).as_bytes(),
        "generation identity mismatch"
    );
    image
}

fn tree(slot: &Path) -> [u8; 32] {
    fn visit(path: &Path, h: &mut Sha256, level: usize) {
        assert!(level <= 2);
        let m = fs::symlink_metadata(path).unwrap();
        assert!(!m.is_symlink());
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            assert_eq!(m.file_attributes() & 0x400, 0);
            h.update(m.file_attributes().to_le_bytes());
            h.update(m.creation_time().to_le_bytes());
            h.update(m.last_write_time().to_le_bytes());
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            h.update(m.ino().to_le_bytes());
            h.update(m.mode().to_le_bytes());
            h.update(m.mtime().to_le_bytes());
            h.update(m.mtime_nsec().to_le_bytes());
        }
        h.update([u8::from(m.permissions().readonly()), u8::from(m.is_dir())]);
        let name = path.file_name().unwrap().as_encoded_bytes();
        h.update((name.len() as u64).to_le_bytes());
        h.update(name);
        h.update(m.len().to_le_bytes());
        if m.is_dir() {
            let mut entries: Vec<_> = fs::read_dir(path)
                .unwrap()
                .take(5)
                .map(|p| p.unwrap().path())
                .collect();
            assert!(entries.len() <= 3);
            entries.sort_unstable();
            for entry in entries {
                visit(&entry, h, level + 1);
            }
        } else {
            assert!(m.is_file() && matches!(name, b"metadata.json" | b"save.sav" | b".slot.lock"));
            if name == b".slot.lock" {
                assert_eq!(m.len(), 0);
            } else {
                h.update(bytes(path, EEPROM_BYTES));
            }
        }
    }
    let mut h = Sha256::new();
    visit(slot, &mut h, 0);
    h.finalize().into()
}

struct Case {
    source: SaveImage,
    consumed: Option<SaveImage>,
    context: Context,
    checks: &'static [usize],
    captures: PathBuf,
    report: String,
}

impl Case {
    fn open(path: &Path, interrupted: bool, content: [u8; 32]) -> Self {
        let slot = path.ancestors().nth(2).unwrap();
        let evidence = path.ancestors().nth(7).unwrap();
        let profile = crate::storage::context(content);
        let source = source_file(path, profile, 1);
        let consumed = interrupted
            .then(|| source_file(&slot.join(format!("g{:020}/save.sav", 2)), profile, 2));
        if let Some(after) = &consumed {
            assert!(after.raw() != source.raw());
        }
        let log = bytes(
            &evidence
                .parent()
                .unwrap()
                .parent()
                .unwrap()
                .join("resume.log"),
            1024 * 1024,
        );
        let report = std::str::from_utf8(&log)
            .unwrap()
            .lines()
            .find(|line| line.starts_with("checks="))
            .unwrap()
            .to_owned();
        let context = Context {
            engine: 1,
            profile: Sha256::new()
                .chain_update(b"isolated-resume/v1/fr/normal/step32")
                .chain_update(profile)
                .chain_update(slot.file_name().unwrap().as_encoded_bytes())
                .finalize()
                .into(),
            content,
            origin: Origin::Native {
                generation: 1,
                digest: Sha256::digest(source.raw()).into(),
            },
            seed: 0,
        };
        Self {
            source,
            consumed,
            context,
            checks: if interrupted { INTERRUPTED } else { NORMAL },
            captures: evidence.join("frames"),
            report,
        }
    }

    fn steps(&self) -> usize {
        *self.checks.last().unwrap()
    }
}

fn engine() -> Machine {
    let path = PathBuf::from(env::var_os("SKY_MENU_IMAGE").unwrap());
    let digest = env::var("SKY_MENU_SHA").unwrap();
    Machine::new(Cartridge::open(&path, &digest).unwrap())
}

fn at(i: usize) -> Stamp {
    Stamp {
        tick: i as u64,
        phase: Phase::Before,
        rank: i as u32,
    }
}

fn run(source: &Path, interrupted: bool) {
    let slot = source.ancestors().nth(2).unwrap();
    let before = tree(slot);
    let machine = engine();
    let case = Case::open(source, interrupted, machine.fingerprint());
    let commands = menu_video::replay(
        &PathBuf::from(env::var_os("SKY_NATIVE_INPUTS").unwrap()),
        case.steps(),
    );
    assert!(commands[891..].iter().all(|&input| input == (0, None)));
    let changed = commands
        .iter()
        .position(|&(buttons, _)| buttons != 0)
        .unwrap();
    let started = Instant::now();
    let mut trial = Trial::new(machine, &case);
    let mut recorder = Recorder::new(case.context, case.steps()).unwrap();
    let mut altered = Recorder::new(case.context, case.steps()).unwrap();
    for (i, &(buttons, point)) in commands.iter().enumerate() {
        assert!(point.is_none());
        let effect = trial.step(buttons);
        recorder
            .push(at(i), Action::Buttons(buttons), effect)
            .unwrap();
        altered
            .push(
                at(i),
                Action::Buttons(buttons ^ u16::from(i == changed)),
                effect,
            )
            .unwrap();
    }
    let last = trial.finish();
    drop(trial);
    let journal = recorder.finish(case.steps() as u64, last).unwrap();
    let bad = altered.finish(case.steps() as u64, last).unwrap();
    let captured = started.elapsed();
    let check = Instant::now();
    let replay = Replay::open(&journal, case.context).unwrap();
    let modified = Replay::open(&bad, case.context).unwrap();
    assert_eq!(replay.compare(&modified), Err(Error::Input(at(changed))));
    reject_foreign(&journal, case.context);
    println!(
        "interrupted={interrupted} steps={} captures={} bytes={} capture_ms={} offline_check_us={} first_input_step={}",
        case.steps(),
        case.checks.len(),
        journal.len(),
        captured.as_millis(),
        check.elapsed().as_micros(),
        changed + 1
    );
    for (i, stream) in [&replay, &replay, &modified].into_iter().enumerate() {
        let mut trial = Trial::new(engine(), &case);
        let start = Instant::now();
        let result = stream.verify(|stamp, action| match action {
            Action::Buttons(mask) if stamp == at(trial.steps()) => Some(trial.step(mask)),
            Action::End if trial.steps() == case.steps() => Some(trial.finish()),
            _ => None,
        });
        if i == 2 {
            assert_eq!(result, Err(Error::Effect(at(changed))));
        } else {
            result.unwrap();
        }
        println!("pass={i} replay_ms={}", start.elapsed().as_millis());
        assert!(tree(slot) == before, "source changed");
    }
}

fn reject_foreign(data: &[u8], context: Context) {
    let mut foreign = context;
    foreign.content[0] ^= 1;
    assert!(matches!(Replay::open(data, foreign), Err(Error::Content)));
    let mut foreign = context;
    foreign.profile[0] ^= 1;
    assert!(matches!(Replay::open(data, foreign), Err(Error::Profile)));
    let mut foreign = context;
    if let Origin::Native { generation, digest } = &mut foreign.origin {
        *generation += 1;
        let stale = Context {
            origin: Origin::Native {
                generation: *generation,
                digest: *digest,
            },
            ..context
        };
        assert!(matches!(Replay::open(data, stale), Err(Error::Origin)));
        *generation -= 1;
        digest[0] ^= 1;
        assert!(matches!(Replay::open(data, foreign), Err(Error::Origin)));
    }
}

#[test]
fn bind_native_identity_and_reject_a_single_changed_button() {
    let context = Context {
        engine: 1,
        profile: [1; 32],
        content: [2; 32],
        origin: Origin::Native {
            generation: 1,
            digest: [3; 32],
        },
        seed: 0,
    };
    let journal = |middle: u16| {
        let mut r = Recorder::new(context, 3).unwrap();
        for (i, key) in [0, middle, 0].into_iter().enumerate() {
            r.push(at(i), Action::Buttons(key), u64::from(i == 1))
                .unwrap();
        }
        r.finish(3, 0).unwrap()
    };
    let source = journal(1);
    let mutated = journal(2);
    reject_foreign(&source, context);
    let original = Replay::open(&source, context).unwrap();
    let altered = Replay::open(&mutated, context).unwrap();
    let apply = |_: Stamp, action| match action {
        Action::Buttons(mask) => Some(u64::from(mask)),
        Action::End => Some(0),
        _ => None,
    };
    original.verify(apply).unwrap();
    assert_eq!(original.compare(&altered), Err(Error::Input(at(1))));
    assert_eq!(altered.verify(apply), Err(Error::Effect(at(1))));
}

#[test]
#[ignore = "read-only private slot generations, image, inputs and resume captures"]
fn private_native_replay() {
    for (var, cut) in [("SKY_NORMAL_SAVE", false), ("SKY_CUT_SAVE", true)] {
        run(&PathBuf::from(env::var_os(var).unwrap()), cut);
    }
}
