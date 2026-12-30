//! Disposable local machines. Catalogue writers target only fresh temporary
//! directories in the ignored laboratory tree.
use super::*;
use crate::{boot::Cartridge, storage, summary};
use sky_saves::{ChecksumProfile, ChecksumReport, RegionChecksum};
use std::{env, io::Read, path::PathBuf, time::Instant};

mod catalog;

const BASE: usize = 0x100000;

fn synthetic() -> Machine {
    let mut machine = crate::machine::tests::system(&[0xef06_0000], &[0xef06_0000], false);
    let cart = &mut machine.hw.cart;
    cart.bytes = vec![0; 0xb0000].into_boxed_slice();
    cart.arm9.source = 0..cart.bytes.len();
    cart.bytes[0xa11e8 + 12 * 7] = 1;
    let mem = &mut machine.hw.mem;
    let addr = MAIN + BASE as u32;
    mem.store::<4>(0xafad4, 14);
    mem.store::<4>(SCENE, addr);
    mem.store::<4>(SCENE + 4, addr);
    mem.store::<2>(BASE + PLACE, 0x0307);
    for i in 0..4 {
        let entity = ENTITY + i * 184;
        let ptr = addr + entity as u32;
        let info = INFO + i * 0x240;
        mem.store::<4>(BASE + entity, 1);
        mem.store::<2>(BASE + entity + 4, i as u32);
        mem.store::<2>(BASE + entity + 0x26, 50 + i as u32);
        mem.store::<4>(BASE + entity + 0xb4, addr + info as u32);
        mem.store::<4>(BASE + TABLE + 4 * i, ptr);
        mem.store::<4>(BASE + 0x40e0 + i * 20 + 12, ptr);
        mem.store::<2>(BASE + info + 4, 20 + i as u32);
        mem.store::<1>(BASE + info + 7, u32::from(i == 0));
        mem.store::<1>(BASE + info + 10, 4 + i as u32);
        mem.store::<2>(BASE + info + 12, i as u32);
        mem.store::<2>(BASE + info + 16, 11);
    }
    mem.store::<4>(BASE + 0xc4, addr + ENTITY as u32);
    mem.store::<4>(BASE + CAMERA + 16, addr + ENTITY as u32);
    mem.store::<1>(BASE + CAMERA + 0x20, 3);
    machine
}

#[test]
fn identity_survives_prompts_but_serialization_waits_for_control() {
    let mut machine = synthetic();
    assert!(ready(&machine));
    assert!(capture(&machine).is_none(), "missing cartridge writer");
    for at in [
        BASE + 6,
        BASE + 7,
        BASE + 8,
        BASE + CAMERA + 0x2d,
        BASE + CAMERA + 0x35,
        BASE + INFO + 0x4a,
        BASE + INFO + 0x240 + 7,
        0x2a921c + 0xb6,
    ] {
        machine.hw.mem.store::<1>(at, 1);
        assert_eq!(floor(&machine), Some((7, 3)));
        assert!(!ready(&machine));
        assert!(!interrupting(&machine));
        machine.hw.mem.store::<1>(at, 0);
    }
    machine.hw.mem.store::<1>(BASE + 7, 1);
    machine.hw.mem.store::<1>(BASE + 8, 1);
    assert!(interrupting(&machine));
    assert!(!ready(&machine));
    machine.hw.mem.store::<2>(BASE + 6, 0);
    machine.hw.mem.store::<1>(BASE + 8, 0);
    for at in [0xc4, CAMERA + 16, TABLE, ENTITY + 0xb4, 0x40e0 + 12] {
        let ptr = word(&machine.hw.mem.bytes, BASE + at);
        machine.hw.mem.store::<4>(BASE + at, ptr + 184);
        assert!(!ready(&machine));
        machine.hw.mem.store::<4>(BASE + at, ptr);
    }
    assert!(ready(&machine));
    machine.hw.mem.store::<4>(SCENE + 4, 0);
    assert!(floor(&machine).is_none());
    assert!(!ready(&machine));
}

#[test]
fn details_use_actual_floor_direction_and_only_attached_party_members() {
    let mut machine = synthetic();
    let panel = details(&machine).unwrap();
    assert_eq!(panel.floor, Some(3));
    assert_eq!(
        panel.party.map(|m| m.map(|member| member.kind)),
        [Some(21), Some(20), Some(22), Some(23)]
    );
    machine.hw.mem.store::<1>(BASE + PLACE, 1);
    machine.hw.mem.store::<1>(BASE + INFO + 2 * 0x240 + 6, 1);
    machine.hw.mem.store::<4>(BASE + TABLE + 12, 0);
    let panel = details(&machine).unwrap();
    assert_eq!(panel.floor, Some(-3));
    assert!(panel.party[2].is_none() && panel.party[3].is_none());
    for place in [0, 0x01ff, 0x6401, 0x0001] {
        machine.hw.mem.store::<2>(BASE + PLACE, place);
        assert!(floor(&machine).is_none());
        assert!(details(&machine).is_none());
    }
}

#[test]
fn roster_names_never_replace_a_new_level_or_unrelated_party_identity() {
    let mut machine = synthetic();
    let mem = &mut machine.hw.mem;
    mem.store::<4>(0xb138c, 0x022a_c720);
    let first = 0x2ac720 + 0x936c;
    mem.store::<4>(0x2ac720 + 0x984c, MAIN + first as u32);
    for (n, kind) in [20, 42].into_iter().enumerate() {
        let row = first + 104 * n;
        mem.store::<1>(row, 1);
        mem.store::<1>(row + 1, u32::from(n == 0));
        mem.store::<1>(row + 2, 1);
        mem.store::<2>(row + 10, n as u32);
        mem.store::<2>(row + 12, kind);
        mem.store::<1>(row + 94, u32::from(b'A'));
    }
    let panel = details(&machine).unwrap();
    let leader = panel.party[1].as_ref().unwrap();
    assert_eq!(leader.name.as_deref(), Some("A"));
    assert_eq!(leader.level, 4);
    assert_eq!(panel.party[0].as_ref().unwrap().name, None);
}

fn input(key: &str) -> PathBuf {
    env::var_os(key).expect("explicit laboratory input").into()
}

fn new_machine() -> Machine {
    Machine::new(
        Cartridge::open(&input("SKY_MENU_IMAGE"), &env::var("SKY_MENU_SHA").unwrap()).unwrap(),
    )
}

type Input = (u16, Option<(u8, u8)>);
fn replay(key: &str, len: usize) -> Vec<Input> {
    let mut steps = vec![(0, None); len];
    let mut spec = String::new();
    sky_inspect::open_read_only(input(key))
        .unwrap()
        .take(65536)
        .read_to_string(&mut spec)
        .unwrap();
    assert!(spec.len() < 65536 && len <= 100_000);
    for row in spec.split_ascii_whitespace() {
        let fields: Vec<_> = row
            .split(',')
            .map(|s| s.parse::<usize>().unwrap())
            .collect();
        assert!(matches!(fields.len(), 3 | 5));
        let (first, last, keys) = (fields[0], fields[1], fields[2]);
        assert!(first > 0 && last >= first && keys < 4096);
        let touch = (fields.len() == 5).then(|| {
            assert!(fields[3] < 256 && fields[4] < 192);
            (fields[3] as u8, fields[4] as u8)
        });
        for (k, t) in steps.iter_mut().take(last).skip(first - 1) {
            *k |= keys as u16;
            *t = touch.or(*t);
        }
    }
    steps
}

fn resume(machine: &mut Machine, image: &SaveImage) {
    assert!(machine.load_save(image.raw()));
    for (keys, touch) in replay("SKY_NATIVE_INPUTS", 2651) {
        machine.frame(keys, touch, false).unwrap();
    }
    assert!(machine.save_idle());
    assert!(ready(machine), "no input opportunity after restart");
}

fn verify(machine: &Machine, image: &SaveImage) {
    let profile = ChecksumProfile::EuropeanBaseRev0 {
        context_sha256: storage::context(machine.fingerprint()),
    };
    assert_eq!(
        image.compare_checksums(profile),
        ChecksumReport::Compared {
            first: RegionChecksum::Matches,
            second: RegionChecksum::Matches,
            quicksave: RegionChecksum::Matches,
        }
    );
    assert!(image.raw()[..0xb65c] == image.raw()[0xc800..0x17e5c]);
}

#[test]
#[ignore = "read-only C2SP cartridge, native interruption and resume inputs"]
fn private_native_floor_can_restart_twice() {
    let mut machine = new_machine();
    let original = storage::check_trial(&input("SKY_CUT_SAVE")).unwrap();
    resume(&mut machine, &original);
    let play = Play::observe(&machine);
    let before = machine.revision();
    let start = Instant::now();
    let (job, expected) = prepare(&machine).expect("private native inputs");
    let prepared = start.elapsed();
    let description = expected.clone();
    let worker = std::thread::spawn(move || serialize(job, &description));
    machine.frame(0, None, false).unwrap();
    let image = worker.join().unwrap().expect("private native floor writer");
    println!(
        "preparation {prepared:?}, image ready in {:?}",
        start.elapsed()
    );
    verify(&machine, &image);
    assert!(expected.matches_image(&image));
    assert_eq!(machine.revision(), before);
    assert!(image.raw() != original.raw());
    assert!(image.raw() != machine.save());
    let mut cart = machine.into_cartridge();
    for _ in 0..2 {
        let mut machine = Machine::new(cart);
        resume(&mut machine, &image);
        assert!(details(&machine).as_ref() == Some(&expected));
        play.compare(&machine);
        cart = machine.into_cartridge();
    }
}

#[test]
#[ignore = "read-only C2SP cartridge, native interruption and resume inputs"]
fn private_manual_quicksave_timing() {
    let mut machine = new_machine();
    let original = storage::check_trial(&input("SKY_CUT_SAVE")).unwrap();
    let temporary = catalog::scratch();
    let context = storage::context(machine.fingerprint());
    let catalog = storage::catalog::Catalog::new(temporary.path(), machine.fingerprint());
    let slot = || sky_saves::Slot::open(temporary.path(), "local", "main", context).unwrap();
    assert_eq!(slot().commit(&original).unwrap(), 1);
    let rows = catalog.list().unwrap();
    let mut store = catalog.open(Some(&rows.entries[0]), &mut machine).unwrap();
    for (keys, touch) in replay("SKY_NATIVE_INPUTS", 2651) {
        machine.frame(keys, touch, false).unwrap();
        store.after_frame(&machine).unwrap();
    }
    store.flush(&machine).unwrap();
    assert_eq!(store.generation(), 2);
    assert!(ready(&machine));
    let expected = details(&machine).unwrap();
    let revision = machine.revision();
    let mut first = None;
    let mut last = None;
    let mut write = None;
    for (count, keys, touch) in [
        (49, 0, None),
        (5, 1024, None),
        (45, 0, None),
        (5, 0, Some((45, 91))),
        (45, 0, None),
        (4, 1, None),
        (152, 0, None),
        (5, 64, None),
        (22, 0, None),
        (5, 1, None),
        (703, 0, None),
    ] {
        for _ in 0..count {
            machine.frame(keys, touch, false).unwrap();
            store.after_frame(&machine).unwrap();
            if interrupting(&machine) && details(&machine).as_ref() == Some(&expected) {
                assert!(!ready(&machine));
                first.get_or_insert(machine.frames());
                last = Some(machine.frames());
            }
            if write.is_none() && machine.revision() != revision {
                write = Some(machine.frames());
                assert!(details(&machine).is_none());
            }
        }
    }
    println!("confirmed at {first:?}, last data {last:?}, first write {write:?}");
    let file = SaveImage::parse(machine.save()).unwrap();
    verify(&machine, &file);
    assert!(expected.matches_image(&file));
    assert!(first.unwrap() <= last.unwrap() && last.unwrap() < write.unwrap());
    store.flush(&machine).unwrap();
    assert_eq!(store.generation(), 3);
    drop(store);
    assert!(slot().load(1).unwrap().raw() == original.raw());
    let rows = catalog.list().unwrap();
    let entry = &rows.entries[0];
    assert!(entry.automatic.is_none() && !entry.needs_choice());
    let head = entry.head.as_ref().unwrap();
    assert!(!head.can_copy);
    let stored = head.summary.as_ref().unwrap();
    assert_eq!(stored.interruption, summary::Interruption::Active);
    assert_eq!(stored.floor, expected.floor);
    assert!(stored.party == expected.party);
}

// Check persistent gameplay independently of rendering and live pointers.
#[derive(PartialEq, Eq)]
struct Actor {
    kind: u16,
    level: u8,
    hp: u16,
    max_hp: (u16, u16),
    experience: u32,
    belly: [u8; 8],
    position: u32,
    held: [u8; 6],
    moves: [(u16, u8); 4],
}

pub(in crate::machine) struct Play {
    terrain: Vec<u16>,
    actors: [Option<Actor>; 20],
    floor_items: Vec<(u32, [u8; 6])>,
    mission: [u8; 30],
    bag: [u8; 300],
    funds: [u32; 2],
    progress: Vec<u8>,
}

impl Play {
    pub(in crate::machine) fn observe(machine: &Machine) -> Self {
        let ram = &machine.hw.mem.bytes;
        let d = Scene::read(machine).unwrap().data;
        let script = &ram[0x2ab9ec..][..1024];
        let actors = std::array::from_fn(|i| {
            let at = ENTITY + i * 184;
            let info = INFO + i * 0x240;
            (word(d, at) == 1).then(|| Actor {
                kind: half(d, info + 4),
                level: d[info + 10],
                hp: half(d, info + 16),
                max_hp: (half(d, info + 0x12), half(d, info + 0x16)),
                experience: word(d, info + 0x20),
                belly: *d[info + 0x146..].first_chunk().unwrap(),
                position: word(d, at + 4),
                held: *d[info + 0x62..].first_chunk().unwrap(),
                moves: std::array::from_fn(|s| {
                    let p = info + 0x124 + 8 * s;
                    (half(d, p + 4), d[p + 6])
                }),
            })
        });
        let mut floor_items = (0..64)
            .filter_map(|i| {
                let at = ENTITY + (20 + i) * 184;
                (word(d, at) == 3)
                    .then(|| (word(d, at + 4), *d[0x3e40 + 6 * i..].first_chunk().unwrap()))
            })
            .collect::<Vec<_>>();
        floor_items.sort_unstable();
        Self {
            terrain: (0..1792).map(|i| half(d, 0x40e0 + 20 * i)).collect(),
            actors,
            floor_items,
            mission: *d[0x760..].first_chunk().unwrap(),
            bag: *ram[0x2a4164..].first_chunk().unwrap(),
            funds: [word(ram, 0x2a54f8), word(ram, 0x2a5504)],
            progress: [&script[188..190], &script[284..300], &script[407..503]].concat(),
        }
    }

    pub(in crate::machine) fn compare(&self, machine: &Machine) {
        let now = Self::observe(machine);
        assert!(
            self.actors[..4] == now.actors[..4],
            "party, positions, health, items or PP"
        );
        assert!(self.actors[4..] == now.actors[4..], "enemies");
        assert!(self.terrain == now.terrain, "terrain");
        assert!(self.floor_items == now.floor_items, "floor items");
        assert!(self.mission == now.mission, "mission");
        assert!(self.bag == now.bag, "bag");
        assert!(self.funds == now.funds, "funds");
        assert!(self.progress == now.progress, "progress");
    }
}

struct Point {
    place: (u8, u8),
    image: SaveImage,
    report: SaveDetails,
    play: Play,
}

#[derive(Default)]
pub(in crate::machine) struct Campaign(Vec<Point>);

impl Campaign {
    pub(in crate::machine) fn observe(&mut self, machine: &Machine) {
        let Some(place) = floor(machine) else {
            return;
        };
        if self.0.last().is_some_and(|p| p.place == place) || !ready(machine) {
            return;
        }
        let start = Instant::now();
        let (writer, report) = prepare(machine).expect("private inputs");
        let prepared = start.elapsed();
        let image = serialize(writer, &report).expect("native capture");
        println!(
            "entry {} at {}, preparation {prepared:?}, total {:?}",
            self.0.len() + 1,
            machine.frames(),
            start.elapsed()
        );
        verify(machine, &image);
        assert!(report.matches_image(&image));
        assert!(SaveDetails::decode(&report.encode()).as_ref() == Some(&report));
        let mut saved = summary::read_auto(image.raw());
        report.apply(&mut saved);
        assert_eq!(saved.location_message, Some(16566 + usize::from(place.0)));
        assert!(summary::place(machine, saved.location_message.unwrap()).is_some());
        assert_eq!(saved.floor.map(i16::unsigned_abs), Some(u16::from(place.1)));
        self.0.push(Point {
            place,
            image,
            report,
            play: Play::observe(machine),
        });
    }

    pub(in crate::machine) fn verify(self, mut cart: Cartridge, count: usize) {
        assert_eq!(self.0.len(), count);
        for (i, p) in self.0.into_iter().enumerate() {
            let mut m = Machine::new(cart);
            resume(&mut m, &p.image);
            assert!(floor(&m) == Some(p.place));
            assert!(details(&m).as_ref() == Some(&p.report));
            p.play.compare(&m);
            println!("entry {} verified", i + 1);
            cart = m.into_cartridge();
        }
    }
}

fn route(second: bool) {
    let mut machine = new_machine();
    let mut points = Campaign::default();
    let mut slot = (!second).then(|| catalog::FreshSlot::new(&mut machine));
    let (keys, frames) = if second {
        let image = storage::check_trial(&input("SKY_NORMAL_SAVE")).unwrap();
        assert!(machine.load_save(image.raw()));
        ("SKY_SECOND_INPUTS", 42000)
    } else {
        ("SKY_QOL_INPUT", 42500)
    };
    let before = machine.revision();
    for (keys, touch) in replay(keys, frames) {
        machine.frame(keys, touch, false).unwrap();
        if let Some(slot) = &mut slot {
            slot.observe(&machine);
        }
        points.observe(&machine);
    }
    assert_eq!(machine.revision(), before);
    let mut cart = machine.into_cartridge();
    if let Some(slot) = slot {
        assert!(
            points
                .0
                .iter()
                .map(|p| p.place)
                .eq([(1, 1), (1, 2), (1, 3), (1, 4), (2, 1)])
        );
        cart = slot.check(cart, &points.0[0]);
    }
    points.verify(cart, if second { 3 } else { 5 });
}

#[test]
#[ignore = "read-only C2SP cartridge, first dungeon and resume inputs"]
fn private_first_dungeon_and_arena() {
    route(false);
}

#[test]
#[ignore = "read-only C2SP cartridge, first normal save, second mission and resume inputs"]
fn private_second_dungeon() {
    route(true);
}
