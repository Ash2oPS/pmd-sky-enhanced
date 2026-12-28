//! Private comparison of a continuous normal-save route and two fresh starts.
//! Inputs and reference slots are strictly read-only. Only temporary slots
//! created in this process's test directory may receive publications.
use super::{
    french_start::{Story, script},
    menu_video::{capture, replay},
    *,
};
use crate::{
    boot::{RAM, half, word},
    storage::{NativeStore, check_trial},
};
use sha2::{Digest, Sha256};
use std::{
    env,
    path::{Path, PathBuf},
    time::Instant,
};

const END: usize = 70_050;
const BAG: usize = 0x2a4164;
const MEMBERS: usize = 0x2ac720;
const REPEATS: usize = 20;

fn input(name: &str) -> PathBuf {
    PathBuf::from(env::var_os(name).unwrap())
}
fn machine() -> Machine {
    Machine::new(
        Cartridge::open(&input("SKY_MENU_IMAGE"), &env::var("SKY_MENU_SHA").unwrap()).unwrap(),
    )
}

struct Team {
    // Two permanent ground roster entries. Omit transient flags and padding.
    roster: [[u8; 19]; 2],
    names: [[u8; 10]; 2],
    flags: [u8; 2],
}

struct AtDialog {
    script: Story,
    scene: [u16; 2],
    team: Team,
    bag: [u8; 300],
    team_name: [u8; 10],
    money: [u32; 2],
    bag_level: u8,
}

fn snapshot(m: &Machine) -> AtDialog {
    let ram = &m.hw.mem.bytes[..RAM];
    let script = script(ram);
    let variables = word(ram, 0x4b630).checked_sub(MAIN).unwrap() as usize;
    let members = &ram[MEMBERS..MEMBERS + 136];
    let roster = std::array::from_fn(|i| *members[68 * i + 1..].first_chunk::<19>().unwrap());
    let names = std::array::from_fn(|i| *members[68 * i + 58..].first_chunk::<10>().unwrap());
    let flags = [members[0], members[68]];
    let matches =
        (0..2).all(|i| half(members, 68 * i + 4) == script.species[i] && flags[i] & 1 != 0);
    assert!(matches && word(ram, 0xb138c) == MAIN + MEMBERS as u32);
    assert!(word(ram, 0x2a44e8) == MAIN + BAG as u32 && variables == 0x2ab9ec);
    let used = ram[BAG..BAG + 300]
        .as_chunks::<6>()
        .0
        .iter()
        .filter(|row| row[0] & 1 != 0)
        .count();
    println!("dialogue step={} used={used}", m.frames());
    AtDialog {
        script,
        scene: [half(ram, variables + 52), half(ram, variables + 54)],
        team: Team {
            roster,
            names,
            flags,
        },
        bag: *ram[BAG..].first_chunk::<300>().unwrap(),
        team_name: *ram[0x2ac258..].first_chunk::<10>().unwrap(),
        money: [word(ram, 0x2a54f8), word(ram, 0x2a5504)],
        bag_level: ram[0x2aba9c],
    }
}

fn same(a: &AtDialog, b: &AtDialog) -> bool {
    // Bit 1 is the only observed per-session flag. Check it separately
    // and reject any unexplained difference in the remaining bits.
    let flags = [0, 1].map(|i| a.team.flags[i] ^ b.team.flags[i]);
    let criteria = [
        a.script == b.script,
        a.scene == b.scene,
        a.team.roster == b.team.roster,
        a.team.names == b.team.names && a.team_name == b.team_name,
        a.bag == b.bag,
        a.money == b.money,
        a.bag_level == b.bag_level,
    ];
    println!("story_scene_roster_names_bag_money_level={criteria:?} flag_deltas={flags:?}");
    criteria.into_iter().all(|v| v) && matches!(flags, [0, 0] | [2, 2])
}

fn check_sources() -> Vec<u8> {
    let read = |name| check_trial(&input(name)).unwrap();
    let fast = read("SKY_NORMAL_SAVE");
    let interpreted = read("SKY_SECOND_SAVE");
    let delayed = read("SKY_LATE_SAVE");
    assert!(fast.raw() == interpreted.raw());
    for image in [&fast, &interpreted, &delayed] {
        assert!(image.raw()[..0xb65c] == image.raw()[0xc800..0x17e5c]);
    }
    let differences: Vec<_> = fast
        .raw()
        .iter()
        .zip(delayed.raw())
        .enumerate()
        .filter_map(|(i, (a, b))| (a != b).then_some(i))
        .collect();
    let expected: Vec<_> = [0, 0xc800]
        .into_iter()
        .flat_map(|base| [0, 1, 2, 0x30, 0x31, 0x9960, 0x9961].map(|i| base + i))
        .collect();
    assert!(differences == expected);
    let measured = [0x30, 0x9960].map(|i| word(delayed.raw(), i).wrapping_sub(word(fast.raw(), i)));
    println!("changed={} word_deltas={measured:?}", differences.len());
    fast.raw().to_vec()
}

fn picture(m: &Machine, root: &Path, frame: usize) {
    let expected = capture(&root.join(format!("{frame}.bmp")));
    let (a, b) = m.screens();
    assert_eq!(
        a.iter().chain(b).zip(&expected).position(|(x, y)| x != y),
        None,
        "frame {frame}"
    );
}

fn resumed(bytes: &[u8], morning: bool) -> Vec<AtDialog> {
    let mut m = machine();
    assert!(m.load_save(bytes));
    let (presses, pictures, points) = if morning {
        (
            "SKY_MORNING_INPUTS",
            "SKY_GUILD_FRAMES",
            &[1046, 1450, 2130, 3054, 3325][..],
        )
    } else {
        (
            "SKY_NATIVE_INPUTS",
            "SKY_NORMAL_FRAMES",
            &[930, 1588, 3050][..],
        )
    };
    let mut observations = Vec::new();
    for (i, (keys, touch)) in replay(&input(presses), *points.last().unwrap())
        .into_iter()
        .enumerate()
    {
        let frame = i + 1;
        let check = points.contains(&frame);
        assert!(m.frame(keys, touch, check).is_ok());
        if check {
            picture(&m, &input(pictures), frame);
            observations.push(snapshot(&m));
        }
    }
    assert!(m.save() == bytes);
    observations
}

#[test]
fn busproof_story_roster_inventory_and_location_are_compared_independently() {
    let blank = || AtDialog {
        script: Story {
            scenario: [0; 2],
            species: [0; 2],
            names: [[0; 10]; 2],
            voices: [0; 2],
            main: [0; 16],
            talk: [0; 32],
            open: [0; 32],
            enter: [0; 32],
            arrive: [0; 32],
            target: [0; 3],
        },
        team: Team {
            roster: [[0; 19]; 2],
            names: [[0; 10]; 2],
            flags: [1; 2],
        },
        scene: [0; 2],
        bag: [0; 300],
        team_name: [0; 10],
        money: [0; 2],
        bag_level: 0,
    };
    let initial = blank();
    assert!(same(&initial, &blank()));
    let changes: [fn(&mut AtDialog); 8] = [
        |d| d.script.talk[31] = 1,
        |d| d.team.roster[1][18] = 1,
        |d| d.team.names[0][9] = 1,
        |d| d.scene[1] = 1,
        |d| d.bag[299] = 1,
        |d| d.money[1] = 1,
        |d| d.bag_level = 1,
        |d| d.team_name[0] = 1,
    ];
    for edit in changes {
        let mut current = blank();
        edit(&mut current);
        assert!(!same(&initial, &current));
    }
    let mut resumed = blank();
    resumed.team.flags = [3; 2];
    assert!(same(&initial, &resumed));
    resumed.team.flags[1] ^= 4;
    assert!(!same(&initial, &resumed));
}

#[test]
#[ignore = "private normal generation controls and native dialogue captures"]
fn private_dialogue_sources() {
    let raw = check_sources();
    let short = resumed(&raw, false);
    let stages = resumed(&raw, true);
    assert!(same(&short[1], &short[2]));
    assert!(same(&stages[3], &stages[4]));
}

#[test]
#[ignore = "read-only private normal generations and two sets of native captures"]
fn private_delayed_dialogue() {
    let quick = check_sources();
    let delayed = check_trial(&input("SKY_LATE_SAVE")).unwrap();
    for morning in [false, true] {
        let earlier = resumed(&quick, morning);
        let later = resumed(delayed.raw(), morning);
        assert_eq!(earlier.len(), later.len());
        assert!(earlier.iter().zip(&later).all(|(a, b)| same(a, b)));
    }
}

fn p95(label: &str, times: &mut [u128]) {
    times.sort_unstable();
    assert_eq!(times.len(), REPEATS);
    println!(
        "{label} n={} p50_us={} p95_us={} max_us={}",
        times.len(),
        times[9],
        times[18],
        times[19]
    );
}

fn timings(m: &Machine, mut stores: Vec<NativeStore>, root: &Path) {
    let mut flush = Vec::new();
    for mut store in stores.drain(..) {
        let start = Instant::now();
        store.flush(m).unwrap();
        flush.push(start.elapsed().as_micros());
        assert_eq!(store.generation(), 1);
        assert!(!store.dirty());
    }
    p95("native_flush", &mut flush);
    let mut load = Vec::new();
    for i in 0..REPEATS {
        let mut fresh = machine();
        let start = Instant::now();
        let store = NativeStore::open(root, &format!("test{i}"), &mut fresh).unwrap();
        load.push(start.elapsed().as_micros());
        assert_eq!(store.generation(), 1);
        assert!(fresh.save() == m.save());
    }
    p95("native_open", &mut load);
}

fn ink(screen: &[u32]) -> [u8; 32] {
    let mut h = Sha256::new();
    for line in screen.as_chunks::<256>().0.iter().take(176).skip(134) {
        let mut bits = [0_u8; 224];
        for (byte, dot) in bits.iter_mut().zip(&line[16..240]) {
            *byte = u8::from(*dot == u32::MAX);
        }
        h.update(bits);
    }
    h.finalize().into()
}

#[test]
#[ignore = "private continuous normal route, generated references and disposable publication slots"]
fn private_unbroken_comparison() {
    let raw = check_sources();
    let short = resumed(&raw, false);
    let morning = resumed(&raw, true);
    let commands = replay(&input("SKY_NORMAL_INPUTS"), END);
    let delayed = replay(&input("SKY_LATER_INPUTS"), END + 200);
    let changed = commands
        .iter()
        .zip(&delayed)
        .position(|(a, b)| a != b)
        .unwrap();
    assert!(
        delayed[changed..changed + 200]
            .iter()
            .all(|&s| s == (0, None))
            && delayed[changed + 200..] == commands[changed..]
    );
    let root =
        tempfile::tempdir_in(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target")).unwrap();
    let mut m = machine();
    let stores: Vec<_> = (0..REPEATS)
        .map(|i| NativeStore::open(root.path(), &format!("test{i}"), &mut m).unwrap())
        .collect();
    let frames = input("SKY_NORMAL_FRAMES");
    let morning_frames = input("SKY_GUILD_FRAMES");
    let dialogue = [1450, 2130, 3054, 3325].map(|frame| {
        let reference = capture(&morning_frames.join(format!("{frame}.bmp")));
        ink(&reference[256 * 192..])
    });
    let mut seen = [false; 4];
    let mut matched = [false; 4];
    let mut normal = [false; 2];
    let now = Instant::now();
    for frame in 1..=END + 4200 {
        if frame % 10000 == 0 {
            println!(
                "continuous step={frame} elapsed_ms={}",
                now.elapsed().as_millis()
            );
        }
        let (keys, point) = commands
            .get(frame - 1)
            .copied()
            .unwrap_or_else(|| (u16::from((frame - END - 1) % 24 < 5), None));
        assert!(
            m.frame(keys, point, frame >= 69010).is_ok(),
            "frame {frame}"
        );
        if matches!(
            frame,
            69010 | 69032 | 69078 | 69124 | 69250 | 69490 | 69846 | 70050
        ) {
            picture(&m, &frames, frame);
        }
        if matches!(frame, 69010 | 69032) {
            let i = usize::from(frame == 69032);
            picture(&m, &frames, [930, 1588][i]);
            normal[i] = same(&snapshot(&m), &short[i]);
        }
        if frame >= 69490 {
            let mask = ink(m.screens().1);
            if let Some(i) = dialogue.iter().position(|v| *v == mask)
                && !seen[i]
            {
                seen[i] = true;
                matched[i] = same(&snapshot(&m), &morning[i + 1]);
            }
        }
        if frame >= END {
            assert!(m.save() == raw);
            if seen == [true; 4] {
                break;
            }
        }
    }
    println!(
        "continuous frames={} elapsed_ms={} normal={normal:?} dialogue={seen:?} matched={matched:?}",
        m.frames(),
        now.elapsed().as_millis()
    );
    timings(&m, stores, root.path());
    root.close().unwrap();
    assert!(check_sources() == raw);
    assert!(normal == [true; 2] && matched == [true; 4]);
}
