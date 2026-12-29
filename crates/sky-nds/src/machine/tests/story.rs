//! Full-speed simulation from fresh guest state. Never attach a native store.
//! Compare the actual prompt and an explicitly delayed answer on the same route.
use super::*;
use super::{
    french_start::{Story, script},
    menu_video::{capture, replay},
};
use crate::boot::{RAM, half, word};
use std::{
    path::{Path, PathBuf},
    time::Instant,
};

mod outputs;
mod rendering;
use outputs::Outputs;
const ASK: usize = 68638;
const CONFIRM: usize = 68696;
const DELAY: usize = 200;
const END: usize = 70050;
const CHECKS: &[usize] = &[
    1180, 1494, 4170, 5234, 6274, 6869, 8393, 9483, 10469, 13125, 17853, 20781, 24120, 26500,
    27401, 27912, 29078, 29382, 31450, 31566, 32331, 34352, 35006, 35905, 36497, 38369, 39369,
    40791, 42682, 49225, 50871, 54303, 57113, 61791, 63791, 68638, 68680, 68710, 68715, 68740,
    68785, 68820, 68889, 68955,
];
const FAST: &[usize] = &[69010, 69032, 69078, 69124, 69250, 69490, 69846, 70050];
const LATE: &[usize] = &[69089, 69155, 69210, 69450, 69690, 70046, 70250];
type Input = (u16, Option<(u8, u8)>);

fn delayed(a: &[Input], b: &[Input], at: usize, delay: usize) -> bool {
    a.get(at).is_some_and(|x| *x != (0, None))
        && at.checked_add(delay).is_some_and(|cut| {
            b.get(at..cut)
                .is_some_and(|gap| gap.iter().all(|&x| x == (0, None)))
                && a[..at] == b[..at]
                && a[at..] == b[cut..]
        })
}

fn path(key: &str) -> PathBuf {
    std::env::var_os(format!("SKY_STORY_{key}"))
        .expect("missing private path")
        .into()
}

#[derive(Clone, PartialEq, Eq)]
struct Marker {
    script: Story,
    map: [u16; 2],
    team: [u8; 10],
    bag: [u8; 300],
    level: u8,
    funds: [u32; 2],
}

impl Marker {
    fn read(ram: &[u8]) -> Self {
        let at = word(ram, 0x4b630).checked_sub(MAIN).unwrap() as usize;
        Self {
            script: script(ram),
            map: [half(ram, at + 52), half(ram, at + 54)],
            team: *ram[0x2ac258..].first_chunk().unwrap(),
            bag: *ram[0x2a4164..].first_chunk().unwrap(),
            level: ram[at + 176],
            funds: [word(ram, 0x2a54f8), word(ram, 0x2a5504)],
        }
    }
    fn items(&self) -> usize {
        self.bag
            .as_chunks::<6>()
            .0
            .iter()
            .filter(|v| v[0] & 1 != 0)
            .count()
    }
}

#[derive(Default)]
struct Timeline {
    changes: Vec<(usize, Marker)>,
    first_write: Option<usize>,
    last_write: usize,
    revisions: u64,
    camera: Vec<(usize, u32, u32)>,
}

impl Timeline {
    fn record(&mut self, m: &Machine) {
        let frame = m.frames() as usize;
        if m.revision() != self.revisions {
            assert!(m.revision() > self.revisions && m.completed_write().is_some());
            self.first_write.get_or_insert(frame);
            self.last_write = frame;
            self.revisions = m.revision();
        }
        if frame < CHECKS[0] {
            return;
        }
        let ram = &m.hw.mem.bytes[..RAM];
        let now = Marker::read(ram);
        if self.changes.last().is_none_or(|(_, old)| *old != now) {
            self.changes.push((frame, now));
        }
        if word(ram, 0xafad4) == 13 {
            let map = word(ram, 0x325800);
            if (0x0209_0000..0x022d_c000).contains(&map) && map.is_multiple_of(4) {
                let at = (map - MAIN) as usize;
                if half(ram, at) == 1 && ram[at + 0x200..at + 0x208] == ram[at + 0x244..at + 0x24c]
                {
                    let x = word(ram, at + 0x200);
                    let y = word(ram, at + 0x204);
                    if self.camera.last().is_none_or(|&(_, a, b)| (a, b) != (x, y)) {
                        self.camera.push((frame, x, y));
                    }
                }
            }
        }
    }
    fn at(&self, frame: usize) -> &Marker {
        &self.changes[self.changes.partition_point(|(n, _)| *n <= frame) - 1].1
    }
}

fn run(name: &str, delay: usize, inputs: &[Input]) -> Timeline {
    let sha = std::env::var("SKY_STORY_SHA").unwrap();
    let mut m = Machine::new(Cartridge::open(&path("IMAGE"), &sha).unwrap());
    assert!(m.save().iter().all(|&x| x == 255));
    let root = path(&format!("{name}_RUN"));
    let folder = root.join("target/evidence/frames");
    let extra = if delay == 0 { FAST } else { LATE };
    let mut track = Timeline::default();
    let mut outputs = Outputs::default();
    let prompt = capture(&folder.join(format!("{ASK}.bmp")));
    let start = Instant::now();
    for (i, &(keys, point)) in inputs.iter().enumerate() {
        let frame = i + 1;
        let selected = CHECKS.contains(&frame) || extra.contains(&frame);
        let expected = selected.then(|| capture(&folder.join(format!("{frame}.bmp"))));
        let waiting = (ASK..CONFIRM + delay).contains(&frame);
        let render = selected || waiting || frame.is_multiple_of(60);
        assert!(m.frame(keys, point, render).is_ok(), "stopped at {frame}");
        outputs.record(&m, expected.as_deref());
        track.record(&m);
        if waiting {
            assert!((keys, point) == (0, None) && m.revision() == 0);
            assert!(
                track.at(ASK) == track.at(frame),
                "changed progress during pause"
            );
            let (_, bottom) = m.screens();
            // The cursor blinks independently of the prompt's fixed label.
            assert!(
                bottom[138 * 256..172 * 256] == prompt[330 * 256..364 * 256],
                "lost prompt at {frame}"
            );
        }
        if selected && delay == 0 {
            let marker = track.at(frame);
            let r = &m.hw.mem.bytes;
            println!(
                "checkpoint={frame} elapsed={} items={} level={} pointers={} team={} story_changes={} writes={}",
                start.elapsed().as_secs(),
                marker.items(),
                marker.level,
                word(r, 0x2a44e8) == MAIN + 0x2a4164,
                marker.team[0] != 0,
                track.changes.len(),
                track.revisions
            );
        }
    }
    assert_eq!(outputs.captures, CHECKS.len() + extra.len());
    assert!(track.at(27401).script.species == track.at(ASK).script.species);
    assert!(track.at(ASK).team[0] != 0);
    assert!(track.at(ASK).bag == track.at(inputs.len()).bag);
    assert!(track.at(ASK).funds == track.at(inputs.len()).funds);
    assert!(track.at(ASK).level == track.at(inputs.len()).level);
    println!(
        "case={name} frames={} samples={} elapsed_ms={} changes={} camera={} first={:?} last={} revisions={}",
        outputs.frames,
        outputs.samples,
        start.elapsed().as_millis(),
        track.changes.len(),
        track.camera.len(),
        track.first_write,
        track.last_write,
        track.revisions
    );
    outputs.finish(&m, &root, if delay == 0 { "normal2" } else { "late1" });
    track
}

#[test]
#[ignore = "two explicit private input and CLI reference sets"]
fn private_prologue() {
    let normal = replay(&path("FAST"), END);
    let late = replay(&path("LATE"), END + DELAY);
    assert!(delayed(&normal, &late, CONFIRM - 1, DELAY));
    let fast = std::thread::scope(|s| {
        let slow = s.spawn(|| run("LATE", DELAY, &late));
        let quick = run("FAST", 0, &normal);
        let other = slow.join().unwrap();
        assert_eq!(quick.first_write.map(|n| n + DELAY), other.first_write);
        assert_eq!(quick.last_write + DELAY, other.last_write);
        assert_eq!(quick.revisions, other.revisions);
        assert!(!quick.camera.is_empty());
        let earlier = |x: &&(usize, u32, u32)| x.0 < CONFIRM;
        assert!(
            quick
                .camera
                .iter()
                .filter(earlier)
                .eq(other.camera.iter().filter(earlier))
        );
        assert!(quick.changes.len() == other.changes.len());
        for ((n, x), (k, y)) in quick.changes.iter().zip(&other.changes) {
            assert!(
                x == y && *k == if *n < CONFIRM { *n } else { n + DELAY },
                "marker at {n}"
            );
        }
        quick
    });
    assert!(fast.first_write.unwrap() > CONFIRM && fast.last_write < END);
}

#[test]
fn busproof_confirmation_cannot_be_fabricated_during_a_wait() {
    let press = (1, None);
    let tap = (0, Some((4, 5)));
    let idle = (0, None);
    let quick = [press, idle, tap, press];
    let slow = [press, idle, idle, idle, tap, press];
    assert!(delayed(&quick, &slow, 2, 2));
    for (index, action) in [(0, idle), (2, press), (3, tap), (4, idle), (5, tap)] {
        let mut bad = slow;
        bad[index] = action;
        assert!(!delayed(&quick, &bad, 2, 2));
    }
    assert!(!delayed(&quick, &slow, 1, 2));
    assert!(!delayed(&quick, &slow, 2, usize::MAX));
}
