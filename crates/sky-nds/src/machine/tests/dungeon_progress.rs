//! Private first-floor and inventory chronology, without a writable slot.
use super::{
    french_start::{Story, script},
    menu_video::{capture, replay},
    *,
};
use crate::{
    boot::{RAM, half, word},
    storage::check_trial,
};
use sha2::{Digest, Sha256};
use std::{
    path::{Path, PathBuf},
    time::Instant,
};
mod checks;
mod pickup;
mod tests;

const SUCCESS: &[usize] = &[
    1180, 1494, 4170, 5234, 6274, 6869, 8393, 9483, 10469, 13125, 17853, 20781, 24120, 26500,
    27401, 27912, 29078, 29382, 31450, 31566, 32331, 34352, 35006, 35905, 36497, 38369, 39369,
    40791, 42682, 49225, 50871, 54303, 57113, 61791, 63791, 68638, 68680, 68710, 68715, 68740,
    68785, 68820, 68889, 68955, 69010, 69032, 69078, 69124, 69250, 69490, 69846, 70050,
];
const DEFEAT: &[usize] = &[
    950, 1046, 1191, 1450, 3325, 4290, 5195, 6825, 7303, 7866, 10603, 14179, 18255, 18418, 27448,
    30084, 30239, 40456, 40897, 40925, 41209, 41642, 43040, 44391, 44760, 45461, 46312, 48814,
    48907, 49068, 49125, 49219, 49325, 49397,
];
const RESUME: &[usize] = &[621, 711, 809, 930, 1172, 1588, 1672, 1932, 2100, 2500, 3050];
type Item = [u8; 6];

#[derive(Clone, PartialEq, Eq)]
struct Assets {
    bag: [Item; 50],
    money: [u32; 2],
    capacity: u8,
}

#[derive(Clone, PartialEq, Eq)]
struct Floor {
    place: [u8; 2],
    mission: [u8; 30],
    turns: [u16; 2],
    floor: [Item; 64],
    held: [Item; 2],
    action: [u16; 2],
}

fn scene(ram: &[u8]) -> Option<&[u8]> {
    let base = word(ram, 0x354138);
    if word(ram, 0xafad4) != 14
        || base != word(ram, 0x35413c)
        || !(0x0209_0000..0x022d_cb80).contains(&base)
        || !base.is_multiple_of(4)
    {
        return None;
    }
    let at = (base - MAIN) as usize;
    let data = ram.get(..0x2dcb80)?.get(at..at + 0x1a21c)?;
    if data[0x749] == 0 || data[0x749] > 99 {
        return None;
    }
    Some(data)
}

fn floor(ram: &[u8]) -> Option<Floor> {
    let data = scene(ram)?;
    Some(Floor {
        place: [data[0x748], data[0x749]],
        mission: *data[0x760..].first_chunk().unwrap(),
        turns: [half(data, 0x780), half(data, 0x784)],
        floor: *data[0x3e40..].as_chunks::<6>().0.first_chunk().unwrap(),
        held: std::array::from_fn(|i| *data[0x7f4 + i * 0x240 + 0x62..].first_chunk().unwrap()),
        action: std::array::from_fn(|i| half(data, 0x7f4 + i * 0x240 + 0x4a)),
    })
}

#[derive(Clone, PartialEq, Eq)]
struct State {
    progress: Story,
    assets: Assets,
    client: [u8; 68],
    floor: Option<Floor>,
}

fn state(m: &Machine) -> State {
    let ram = &m.hw.mem.bytes[..RAM];
    State {
        progress: script(ram),
        assets: Assets {
            bag: *ram[0x2a4164..].as_chunks::<6>().0.first_chunk().unwrap(),
            money: [word(ram, 0x2a54f8), word(ram, 0x2a5504)],
            capacity: ram[0x2aba9c],
        },
        client: *ram[0x2abe58..].first_chunk().unwrap(),
        floor: floor(ram),
    }
}

type Revision = (usize, u64, Option<(usize, usize)>);

#[derive(Clone, PartialEq, Eq, Default)]
struct History {
    rows: Vec<(usize, State)>,
    writes: Vec<Revision>,
    terrain: Vec<(usize, [u8; 32])>,
    idle: Vec<(usize, State)>,
}
impl History {
    fn at(&self, n: usize) -> &State {
        &self.rows[self.rows.partition_point(|(frame, _)| *frame <= n) - 1].1
    }
}

fn path(key: &str) -> PathBuf {
    std::env::var_os(format!("SKY_PROGRESS_{key}"))
        .expect("missing explicit local input")
        .into()
}

fn generation(root: &Path, slot: &str, g: u64) -> Vec<u8> {
    let file = root.join(format!(
        "target/evidence/qa-slot/profiles/local/saves/{slot}/g{g:020}/save.sav"
    ));
    check_trial(&file)
        .expect("invalid private generation")
        .raw()
        .to_vec()
}

fn run(
    name: &str,
    inputs: &Path,
    points: &[usize],
    root: &Path,
    source: Option<&[u8]>,
    expected: &[u8],
    cached: bool,
) -> History {
    let sha = std::env::var("SKY_PROGRESS_SHA").unwrap();
    let mut m = Machine::new(Cartridge::open(&path("IMAGE"), &sha).unwrap());
    m.set_translation(cached);
    if let Some(raw) = source {
        assert!(m.load_save(raw));
    } else {
        assert!(m.save().iter().all(|&b| b == 255));
    }
    let mut revision = m.revision();
    let mut log = History::default();
    let start = Instant::now();
    for (i, (keys, touch)) in replay(inputs, *points.last().unwrap())
        .into_iter()
        .enumerate()
    {
        let frame = i + 1;
        let render = points.contains(&frame);
        assert!(
            m.frame(keys, touch, render).is_ok(),
            "stopped at {name} {frame}"
        );
        assert!(m.cycles() == 560190 * frame as u64);
        if revision != m.revision() {
            revision = m.revision();
            log.writes.push((frame, revision, m.completed_write()));
        }
        if render {
            let witness = capture(&root.join(format!("target/evidence/frames/{frame}.bmp")));
            let (top, bottom) = m.screens();
            assert!(
                top.iter().chain(bottom).eq(&witness),
                "image drift {name} at {frame}"
            );
            if let Some(data) = scene(&m.hw.mem.bytes[..RAM]) {
                let mut key = Sha256::new();
                for cell in data[0x40e0..0x40e0 + 56 * 32 * 20].as_chunks::<20>().0 {
                    key.update(&cell[..2]);
                    key.update(&cell[7..12]);
                }
                log.terrain.push((frame, key.finalize().into()));
            }
        }
        if frame >= if source.is_some() { 930 } else { 1180 } {
            let now = state(&m);
            if log.rows.last().is_none_or(|(_, prior)| prior != &now) {
                log.rows.push((frame, now));
            }
        }
    }
    assert!(m.save() == expected, "raw output mismatch {name}");
    if name == "defeat" {
        // Separate passive continuation. No injected command, state change
        // or host-side publication. Keep the recorded endpoint unchanged.
        for _ in 0..600 {
            assert!(m.frame(0, None, false).is_ok());
            assert_eq!(m.revision(), revision);
            let now = state(&m);
            if log.idle.last().is_none_or(|(_, prior)| prior != &now) {
                log.idle.push((m.frames() as usize, now));
            }
        }
        assert!(m.save() == expected);
    }
    println!(
        "route={name} blocks={cached} checks={} rows={} first_last_revision={:?}/{:?} ms={}",
        points.len(),
        log.rows.len(),
        log.writes.first().map(|x| x.0),
        log.writes.last().map(|x| x.0),
        start.elapsed().as_millis()
    );
    log
}

fn describe(name: &str, log: &History) {
    let mut transitions = Vec::new();
    let mut takes = Vec::new();
    let mut nearby = Vec::new();
    let mut uses = Vec::new();
    let mut bag = Vec::new();
    let mut funds = Vec::new();
    let mut missions = Vec::new();
    let mut turns = 0;
    let mut consumed = Vec::new();
    let mut held = Vec::new();
    let mut pending = 0;
    let mut destinations = 0;
    let mut flags = Vec::new();
    for (i, pair) in log.rows.windows(2).enumerate() {
        let [(_, a), (frame, b)] = pair else {
            unreachable!()
        };
        if a.floor.as_ref().map(|f| f.place) != b.floor.as_ref().map(|f| f.place) {
            transitions.push((*frame, b.floor.is_some()));
        }
        if a.assets.bag != b.assets.bag || a.assets.capacity != b.assets.capacity {
            bag.push(*frame);
        }
        if a.assets.money != b.assets.money {
            funds.push(*frame);
        }
        if a.progress.main != b.progress.main
            || a.progress.open != b.progress.open
            || a.progress.enter != b.progress.enter
            || a.progress.arrive != b.progress.arrive
        {
            flags.push(*frame);
        }
        if a.client != b.client {
            pending += 1;
        }
        let (Some(x), Some(y)) = (&a.floor, &b.floor) else {
            continue;
        };
        if x.mission != y.mission {
            missions.push(*frame);
        }
        if y.mission[0] == 1 {
            destinations += 1;
        }
        if x.place != y.place {
            continue;
        }
        if x.turns != y.turns {
            turns += 1;
        }
        if x.action != y.action
            && y.action
                .iter()
                .any(|&v| matches!(v, 13 | 14 | 16 | 18 | 35 | 44 | 49))
        {
            uses.push(*frame);
        }
        if checks::pickup(a, b) {
            takes.push(*frame);
        }
        if checks::nearby_pickup(log, i + 1) {
            nearby.push(*frame);
        }
        if checks::consumption(log, i + 1) {
            consumed.push(*frame);
        }
        if x.held != y.held {
            held.push(*frame);
        }
    }
    assert!(transitions.last().is_some_and(|x| !x.1) && turns > 0);
    assert!(log.terrain.windows(2).any(|pair| pair[0].1 != pair[1].1));
    println!(
        "{name} floors={transitions:?} takes={takes:?} nearby={nearby:?} uses={uses:?} turn_changes={turns} maps={}",
        log.terrain.len()
    );
    println!("bag_changes={bag:?} funds_changes={funds:?} mission_changes={missions:?}");
    println!(
        "pending_changes={pending} mission_active_records={destinations} consumed_within_120={consumed:?} held_changes={held:?} flag_changes={flags:?}"
    );
    let positions = if name == "success" {
        &[29382, 30900, 31450, 40900, 63791, 68638][..]
    } else {
        &[30128, 30188, 41084, 41085, 49397][..]
    };
    for &frame in positions {
        println!(
            "state_frame={frame} active_bag_entries={}",
            log.at(frame)
                .assets
                .bag
                .iter()
                .filter(|v| v[0] & 1 != 0)
                .count()
        );
    }
}

fn resume_comparison(name: &str, first: &History, loaded: &History) {
    let end = first.rows.last().unwrap().0;
    for frame in [930, 1588, 3050] {
        let after = loaded.at(frame);
        let after_save = first.at(first.writes.last().unwrap().0);
        let before = first.at(first.writes.first().unwrap().0 - 1);
        for candidate in [before, after_save, first.at(end)] {
            checks::persistent(candidate, after);
        }
        let flags = |a: &State| checks::script_groups(&a.progress, &after.progress);
        let idle = first
            .idle
            .iter()
            .find(|(_, value)| value == after)
            .map(|p| p.0);
        println!(
            "comparison={name} frame={frame} at_write={:?} end={:?} idle={idle:?}",
            flags(before),
            flags(first.at(end))
        );
        if name == "success" {
            assert!(first.at(end) == after);
        }
    }
}

#[test]
#[ignore = "explicit private command streams, captures and immutable native generations"]
fn private_progress() {
    let success = path("FIRST");
    checks::save_history(&success, "normal1", 1);
    let g1 = generation(&success, "normal1", 1);
    let a = path("A");
    let b = path("B");
    let g2 = generation(&a, "trial", 2);
    assert!(generation(&b, "trial", 2) == g2 && g1 != g2);
    for base in [&a, &b] {
        checks::save_history(base, "trial", 2);
        assert!(generation(base, "trial", 1) == g1);
    }
    std::thread::scope(|s| {
        let (success, g1, g2, a, b) = (&success, g1.as_slice(), g2.as_slice(), &a, &b);
        let jobs = [true, false].map(|cached| {
            let play = s.spawn(move || {
                run(
                    "success",
                    &path("NORMAL"),
                    SUCCESS,
                    success,
                    None,
                    g1,
                    cached,
                )
            });
            let other = s.spawn(move || {
                let root = if cached { a } else { b };
                let loss = run(
                    "defeat",
                    &path("SECOND"),
                    DEFEAT,
                    root,
                    Some(g1),
                    g2,
                    cached,
                );
                let cold = run(
                    "resume",
                    &path("INITIAL"),
                    RESUME,
                    root,
                    Some(g2),
                    g2,
                    cached,
                );
                (loss, cold)
            });
            (play, other)
        });
        let [(first, (loss, cold)), (again, (loss2, cold2))] =
            jobs.map(|(x, y)| (x.join().unwrap(), y.join().unwrap()));
        for (stage, one, two) in [
            ("success", &first, &again),
            ("defeat", &loss, &loss2),
            ("resume", &cold, &cold2),
        ] {
            assert_eq!(checks::difference(one, two), None, "first drift on {stage}");
            assert!(one == two);
        }
        assert!(cold.writes.is_empty());
        describe("success", &first);
        describe("defeat", &loss);
        resume_comparison("success", &first, &loss);
        resume_comparison("defeat", &loss, &cold);
    });
    assert!(generation(&success, "normal1", 1) == g1);
    checks::save_history(&success, "normal1", 1);
    for base in [&a, &b] {
        checks::save_history(base, "trial", 2);
        assert!(generation(base, "trial", 1) == g1 && generation(base, "trial", 2) == g2);
    }
}
