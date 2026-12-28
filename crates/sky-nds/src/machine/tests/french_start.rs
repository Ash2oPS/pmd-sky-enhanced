//! Opt-in French new-game probes. Retain only comparison observations in
//! memory, never print private inputs, names, registers or story values.
use super::menu_language::line;
use super::menu_video::{capture, replay};
use super::*;
use crate::boot::{RAM, half, word};
use sha2::{Digest, Sha256};
use std::{
    path::Path,
    time::{Duration, Instant},
};

const CHECKS: &[usize] = &[
    1180, 4418, 4948, 5234, 8393, 8699, 9373, 9445, 9551, 10147, 12169, 13593, 22371, 23181, 23589,
    24083, 24120, 24215, 24787, 25463, 26500, 27096, 27251, 27401, 27574, 27857,
];
const FLOOR: usize = 27251;
const END: usize = 27857;
const CAMERA: usize = 0x1a21c;
const ENTITIES: usize = 0x12dcc;

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Story {
    pub(super) scenario: [u8; 2],
    pub(super) species: [u16; 2],
    pub(super) names: [[u8; 10]; 2],
    pub(super) voices: [u8; 2],
    pub(super) main: [u8; 16],
    pub(super) talk: [u8; 32],
    pub(super) open: [u8; 32],
    pub(super) enter: [u8; 32],
    pub(super) arrive: [u8; 32],
    pub(super) target: [u16; 3],
}

fn bytes<const N: usize>(s: &[u8], at: usize) -> [u8; N] {
    *s[at..].first_chunk().unwrap()
}

pub(super) fn script(ram: &[u8]) -> Story {
    // Check four documented EU links and the variable descriptors before
    // using offsets. No script is executed or modified by this observer.
    let link = word(ram, 0x4b630);
    assert!(
        [0x4b81c, 0x4c764, 0x4c7bc]
            .into_iter()
            .all(|i| word(ram, i) == link)
    );
    let base = link.checked_sub(MAIN).unwrap() as usize;
    let s = &ram[base..base + 1024];
    for (id, offset, count) in [
        (3, 188, 2),
        (17, 284, 128),
        (18, 300, 256),
        (39, 98, 1),
        (40, 100, 1),
        (41, 102, 1),
        (62, 134, 1),
        (63, 263, 10),
        (64, 136, 1),
        (65, 273, 10),
        (66, 178, 1),
        (67, 179, 1),
        (79, 407, 256),
        (80, 439, 256),
        (81, 471, 256),
    ] {
        let desc = 0x9ddf4 + 16 * id;
        assert!(half(ram, desc + 4) == offset && half(ram, desc + 8) == count);
    }
    Story {
        scenario: bytes(s, 188),
        species: [half(s, 134), half(s, 136)],
        names: [bytes(s, 263), bytes(s, 273)],
        voices: bytes(s, 178),
        main: bytes(s, 284),
        talk: bytes(s, 300),
        open: bytes(s, 407),
        enter: bytes(s, 439),
        arrive: bytes(s, 471),
        target: [half(s, 98), half(s, 100), half(s, 102)],
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Actor {
    kind: u16,
    level: u8,
    hp: u16,
    max: u16,
    pos: [u16; 2],
    stats: [u8; 4],
}

fn actor(data: &[u8], base: u32, n: usize, kind: u16) -> Option<Actor> {
    if n >= 2 || data.len() < CAMERA + 72 {
        return None;
    }
    let entity = ENTITIES + n * 184;
    let info = 0x7f4 + n * 0x240;
    let ptr = base.checked_add(entity as u32)?;
    let pos = [half(data, entity + 4), half(data, entity + 6)];
    let [x, y] = pos.map(usize::from);
    if x >= 56
        || y >= 32
        || word(data, entity) != 1
        || word(data, 0x12b28 + 4 * n) != ptr
        || word(data, entity + 0xb4) != base.checked_add(info as u32)?
        || word(data, 0x40e0 + (y * 56 + x) * 20 + 12) != ptr
        || word(data, entity + 12) >> 8 != (24 * x + 12) as u32
        || word(data, entity + 16) >> 8 != (24 * y + 16) as u32
        || half(data, info + 4) != kind
        || !(1..2048).contains(&kind)
        || data[info + 6] != 0
        || data[info + 7] != u8::from(n == 0)
        || half(data, info + 12) as usize != n
    {
        return None;
    }
    let max = half(data, info + 18).checked_add(half(data, info + 22))?;
    let hp = half(data, info + 16);
    let level = data[info + 10];
    if !(1..=999).contains(&max) || !(1..=max).contains(&hp) || !(1..=100).contains(&level) {
        return None;
    }
    Some(Actor {
        kind,
        level,
        hp,
        max,
        pos,
        stats: bytes(data, info + 0x1a),
    })
}

fn party(ram: &[u8], kinds: [u16; 2]) -> [Actor; 2] {
    let base = word(ram, 0x354138);
    assert!(base == word(ram, 0x35413c) && word(ram, 0xafad4) == 14 && base.is_multiple_of(4));
    let data = &ram[base.checked_sub(MAIN).unwrap() as usize..];
    // The numeric HUD can be absent while the introductory transition
    // already exposes the team. The dungeon owns the floor number.
    assert_eq!(data[0x749], 1, "floor");
    let pair = std::array::from_fn(|i| actor(data, base, i, kinds[i]).expect("inconsistent party"));
    let leader = pair[0];
    if half(data, CAMERA + 0x3c) == 1 && word(data, CAMERA + 16) == base + ENTITIES as u32 {
        assert!(
            half(data, CAMERA + 0x3e) == u16::from(leader.level)
                && half(data, CAMERA + 0x42) == leader.max
        );
    }
    pair
}

fn verify_name(font: &[u8], image: &[u32], name: &[u8; 10]) {
    let len = name.iter().position(|&b| b == 0).unwrap_or(10);
    assert!(len > 0);
    let mut ink = vec![false; 256 * 192];
    line(font, &name[..len], &mut ink, 98, 38).unwrap();
    for y in 35..50 {
        for x in 96..162 {
            let at = y * 256 + x;
            assert!(
                ink[at] == (image[256 * 192 + at] == u32::MAX),
                "name mask at {x},{y}"
            );
        }
    }
}

// Compare every completed frame, including frames without a screenshot.
// Frame digests are observations only, never persisted or fed to the engine.
fn signal(m: &Machine) -> [u8; 32] {
    let mut sum = Sha256::new();
    for s in m.cores() {
        for value in s
            .regs
            .into_iter()
            .chain([s.cpsr, s.mask, s.flags])
            .chain(s.calls)
        {
            sum.update(value.to_le_bytes());
        }
        sum.update([s.sleep as u8, s.master as u8]);
        sum.update(s.instructions.to_le_bytes());
        sum.update(s.interrupts.to_le_bytes());
    }
    for v in [m.a.credit, m.b.credit] {
        sum.update(v.to_le_bytes());
    }
    sum.update(m.words_read().to_le_bytes());
    sum.finalize().into()
}

#[derive(PartialEq, Eq)]
struct Observation {
    frame: usize,
    script: Story,
    actors: Option<[Actor; 2]>,
    ram: [u8; 32],
}

fn run(branch: char, cached: bool) -> (Vec<[u8; 32]>, Vec<Observation>) {
    let replay_file = std::env::var_os(format!("SKY_START_{branch}")).unwrap();
    let folder = std::env::var_os(format!("SKY_START_FRAMES_{branch}")).unwrap();
    let inputs = replay(Path::new(&replay_file), END);
    let image = std::env::var_os("SKY_START_IMAGE").unwrap();
    let sha = std::env::var("SKY_START_SHA").unwrap();
    let mut m = Machine::new(Cartridge::open(Path::new(&image), &sha).unwrap());
    assert!(m.save().iter().all(|&b| b == 255));
    m.set_translation(cached);
    let mut observed = Vec::new();
    let mut signals = Vec::with_capacity(END);
    let mut duration = Duration::ZERO;
    for (i, (keys, touch)) in inputs.into_iter().enumerate() {
        let frame = i + 1;
        let checkpoint = CHECKS.contains(&frame);
        let start = Instant::now();
        assert!(
            m.frame(keys, touch, checkpoint).is_ok(),
            "branch {branch} stopped at {frame}"
        );
        duration += start.elapsed();
        assert_eq!(m.cycles(), frame as u64 * 560190);
        assert_eq!(m.revision(), 0);
        signals.push(signal(&m));
        if !checkpoint {
            continue;
        }
        let expected = capture(&Path::new(&folder).join(format!("{frame}.bmp")));
        let (a, b) = m.screens();
        assert!(
            a.iter().chain(b).eq(expected.iter()),
            "branch {branch} changed screen at {frame}"
        );
        let ram = &m.hw.mem.bytes[..RAM];
        let script = script(ram);
        if frame == 10147 || frame == 24215 {
            let (at, index) = if frame == 10147 {
                (9373, 1)
            } else {
                (24083, 0)
            };
            let image = capture(&Path::new(&folder).join(format!("{at}.bmp")));
            let font = word(ram, 0x2a839c).checked_sub(MAIN).unwrap() as usize;
            verify_name(&ram[font..font + 6472], &image, &script.names[index]);
        }
        let actors = (frame >= FLOOR).then(|| party(ram, script.species));
        observed.push(Observation {
            frame,
            script,
            actors,
            ram: Sha256::digest(&m.hw.mem.bytes).into(),
        });
        if matches!(frame, 10147 | 22371 | FLOOR | END) {
            println!(
                "branch={branch} translated={cached} frame={frame} elapsed_ms={}",
                duration.as_millis()
            );
        }
    }
    (signals, observed)
}

fn at(observed: &[Observation], frame: usize) -> &Observation {
    observed
        .iter()
        .find(|row| row.frame == frame)
        .expect("missing checkpoint")
}

fn bits(data: &[u8]) -> u32 {
    data.iter().map(|b| b.count_ones()).sum()
}

fn progression(observed: &[Observation]) {
    let chapter = &at(observed, 10147).script;
    let named = &at(observed, 24215).script;
    assert!(chapter.species.iter().all(|&id| (1..2048).contains(&id)));
    assert!(chapter.species[0] != chapter.species[1]);
    assert!(chapter.names[0] != named.names[0] && chapter.names[1] == named.names[1]);
    for row in observed {
        let s = &row.script;
        let stage = match row.frame {
            1180 => [0, 0],
            4418..=9551 => [1, 0],
            10147..=26500 => [2, 1],
            _ => [2, 2],
        };
        assert!(
            s.scenario == stage,
            "unexpected script phase at {}",
            row.frame
        );
        assert!(bits(&s.talk) == 0 && bits(&s.enter) == 0 && bits(&s.arrive) == 0);
        assert_eq!(bits(&s.open), u32::from(stage == [2, 2]));
        if row.frame >= 4418 {
            assert_eq!(bits(&s.main), 20);
        }
        if row.frame < 10147 {
            assert!(s.species == [0; 2] && s.names == [[0; 10]; 2]);
        } else {
            assert!(s.species == chapter.species && s.voices == chapter.voices);
            assert!(
                s.names
                    == if row.frame < 24215 {
                        chapter.names
                    } else {
                        named.names
                    }
            );
        }
        if stage == [2, 2] {
            assert!(s.target == [1, 0, 1]);
        }
    }
    let [hero, partner] = at(observed, FLOOR).actors.unwrap();
    for a in [hero, partner] {
        assert!(a.level == 5 && a.hp == a.max && !a.stats.contains(&0));
    }
    assert!(hero.pos[1] == partner.pos[1] && hero.pos[0] == partner.pos[0] + 1);
    // The controls become available after the introductory transition.
    // No steps until the first attacks. The lead actor subsequently takes damage.
    assert!(at(observed, 27401).actors == Some([hero, partner]));
    assert!(at(observed, END).actors.unwrap()[0].hp < hero.hp);
}

#[derive(Debug, PartialEq, Eq)]
enum Drift {
    Story,
    Actor,
    Position,
    Memory,
}

fn drift(a: &Observation, b: &Observation) -> Option<Drift> {
    if a.frame != b.frame || a.script != b.script {
        return Some(Drift::Story);
    }
    if let (Some(left), Some(right)) = (a.actors, b.actors)
        && left.map(|x| x.pos) != right.map(|x| x.pos)
    {
        return Some(Drift::Position);
    }
    if a.actors != b.actors {
        return Some(Drift::Actor);
    }
    (a.ram != b.ram).then_some(Drift::Memory)
}

#[test]
fn busproof_new_game_flags_actor_and_position_fail_independently() {
    let story = Story {
        scenario: [1, 1],
        species: [1, 2],
        names: [[0; 10]; 2],
        voices: [0; 2],
        main: [0; 16],
        talk: [0; 32],
        open: [0; 32],
        enter: [0; 32],
        arrive: [0; 32],
        target: [0; 3],
    };
    let member = Actor {
        kind: 1,
        level: 2,
        hp: 3,
        max: 4,
        pos: [1, 2],
        stats: [4; 4],
    };
    let fixture = || Observation {
        frame: 5,
        script: story.clone(),
        actors: Some([member; 2]),
        ram: [0; 32],
    };
    let original = fixture();
    assert_eq!(drift(&original, &fixture()), None);
    let mut changed = fixture();
    changed.script.main[1] ^= 1;
    assert_eq!(drift(&original, &changed), Some(Drift::Story));
    changed = fixture();
    changed.actors.as_mut().unwrap()[0].hp -= 1;
    assert_eq!(drift(&original, &changed), Some(Drift::Actor));
    changed = fixture();
    changed.actors.as_mut().unwrap()[1].pos[0] += 1;
    assert_eq!(drift(&original, &changed), Some(Drift::Position));
    changed = fixture();
    changed.ram[0] ^= 1;
    assert_eq!(drift(&original, &changed), Some(Drift::Memory));
    assert!(actor(&[], MAIN, 0, 1).is_none());
}

#[test]
#[ignore = "explicit EU image and two private branches"]
fn private_start() {
    let [a, b] = std::thread::scope(|s| {
        ['A', 'B']
            .map(|branch| {
                let cached = s.spawn(move || run(branch, true));
                let interpreted = s.spawn(move || run(branch, false));
                (branch, cached, interpreted)
            })
            .map(|(branch, cached, interpreted)| {
                let (fast, observed) = cached.join().unwrap();
                let (slow, baseline) = interpreted.join().unwrap();
                assert_eq!(fast.len(), END);
                assert_eq!(slow.len(), END);
                if let Some(i) = fast.iter().zip(&slow).position(|(a, b)| a != b) {
                    panic!("branch {branch}, CPU divergence at frame {}", i + 1);
                }
                assert_eq!(
                    (observed.len(), baseline.len()),
                    (CHECKS.len(), CHECKS.len())
                );
                for (row, want) in observed.iter().zip(baseline.iter()) {
                    if let Some(reason) = drift(row, want) {
                        panic!("branch {branch}, {reason:?} mismatch at {}", row.frame);
                    }
                }
                progression(&observed);
                observed
            })
    });
    for (x, y) in a.iter().zip(&b) {
        if x.frame <= 8393 {
            assert_eq!(drift(x, y), None);
        }
        assert!(
            x.script.scenario == y.script.scenario
                && x.script.main == y.script.main
                && x.script.open == y.script.open
        );
    }
    let left = at(&a, FLOOR);
    let right = at(&b, FLOOR);
    assert!(
        left.script.species[0] == right.script.species[0]
            && left.script.names[0] == right.script.names[0]
    );
    assert!(
        left.script.species[1] != right.script.species[1]
            && left.script.names[1] != right.script.names[1]
    );
    assert!(left.actors.unwrap()[0].pos != right.actors.unwrap()[0].pos);
    println!(
        "branches=2 checkpoints={} matched_frames={} per_branch",
        CHECKS.len(),
        END
    );
}
