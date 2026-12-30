//! Opt-in presentation checks. In-memory examples are display data and
//! cannot be selected as player saves. Output only to a new private report.
use super::*;
mod autosave;
mod sleep;
use crate::{
    boot::Cartridge,
    selection::{Input, Outcome},
    summary::Member,
};
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    time::Instant,
};

const TODAY: u64 = 1_798_502_400;
fn day(days_ago: u64, hour: u64, minute: u64) -> u64 {
    TODAY - days_ago * 86400 + hour * 3600 + minute * 60
}

fn sample(
    id: u64,
    name: &str,
    kinds: [u16; 2],
    levels: [u8; 2],
    place: u16,
    minutes: u32,
    when: u64,
) -> Entry {
    let normal = id != 3;
    let summary = Summary {
        interruption: if normal {
            Interruption::Normal
        } else {
            Interruption::Active
        },
        team: Some(name.into()),
        members: std::array::from_fn(|i| {
            Some(Member {
                kind: kinds[1 - i],
                name: (id == 3 && i == 0).then(|| "Évoli".to_owned()),
                level: levels[1 - i],
            })
        }),
        chapter: (id != 5).then_some(if id == 2 { 4 } else { 6 }),
        postgame: id == 5,
        location_message: match place {
            211 => Some(16533),
            225 => Some(16573),
            _ => None,
        },
        location: if place == 224 {
            Some("Carrefour")
        } else {
            None
        },
        map: Some(place),
        rest: Some(if id == 5 {
            summary::Rest::Sharpedo
        } else {
            summary::Rest::Guild
        }),
        play_minutes: Some(minutes),
        ..Default::default()
    };
    let version = Version {
        generation: 2,
        saved_at: Some(when),
        summary: Some(summary),
        can_copy: normal,
    };
    Entry::sample(id, name, State::Ready, Some(version), None)
}

fn examples() -> Vec<Entry> {
    let mut a = sample(1, "Aurore", [155, 25], [20, 21], 211, 754, day(0, 18, 42));
    a.recovery = sample(1, "Aurore", [155, 25], [20, 19], 224, 712, day(0, 17, 58)).head;
    vec![
        a,
        sample(2, "Écume", [37, 489], [13, 14], 224, 308, day(1, 20, 17)),
        sample(3, "Braise", [4, 133], [17, 17], 225, 501, day(3, 16, 8)),
    ]
}

fn lab() -> Machine {
    let input = env::var_os("SKY_MENU_IMAGE").expect("explicit EU image");
    let sha = env::var("SKY_MENU_SHA").expect("independent SHA-256");
    Machine::new(Cartridge::open(Path::new(&input), &sha).unwrap())
}

fn output() -> PathBuf {
    let folder = PathBuf::from(env::var_os("SKY_SLOT_OUTPUT").expect("new private output"));
    let project = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let parent = folder.parent().unwrap().canonicalize().unwrap();
    assert!(parent.starts_with(project.join("target")));
    fs::create_dir(&folder).unwrap();
    folder
}
fn dump(dir: &Path, name: &str, pixels: &[u32]) {
    assert!(pixels.iter().all(|v| v >> 24 == 255));
    let bytes: Vec<_> = pixels.iter().flat_map(|v| v.to_le_bytes()).collect();
    fs::File::create_new(dir.join(format!("{name}.bgra")))
        .unwrap()
        .write_all(&bytes)
        .unwrap();
}

struct Proof {
    dir: PathBuf,
    top: Vec<u32>,
    bottom: Vec<u32>,
}

impl Proof {
    fn new() -> Self {
        Self {
            dir: output(),
            top: vec![0; TOP_WIDTH * HEIGHT],
            bottom: vec![0; BOTTOM_WIDTH * HEIGHT],
        }
    }
    fn capture(&mut self, menu: &mut Menu, m: &Machine, label: &str, single: bool) {
        let now = Instant::now();
        assert!(menu.render(
            m,
            single,
            dates::Local::new(Some(day(0, 22, 10)), 0),
            &mut self.top,
            &mut self.bottom
        ));
        println!("{label} render_us={}", now.elapsed().as_micros());
        dump(&self.dir, &format!("{label}-top"), &self.top);
        if !single {
            dump(&self.dir, &format!("{label}-bottom"), &self.bottom);
        }
    }
}

#[test]
#[ignore = "explicit verified EU image, fresh private output directory"]
fn private_selection() {
    let root = tempfile::tempdir().unwrap();
    let mut m = lab();
    let mut proof = Proof::new();
    let begin = Instant::now();
    let mut menu = Menu::new(root.path(), &m);
    println!(
        "empty menu including resources, us={}",
        begin.elapsed().as_micros()
    );
    assert!(
        menu.art.font.is_some()
            && menu.art.day.is_some()
            && menu.art.night.is_some()
            && menu.art.beach.is_some()
    );
    assert!(menu.active.is_empty() && menu.unavailable.is_none());
    proof.capture(&mut menu, &m, "empty", false);
    assert!(menu.target(150, 550).is_some());
    menu.active = examples();
    proof.capture(&mut menu, &m, "home", false);
    assert!(menu.art.sleeping.is_some());
    let at = menu.target(198, 295);
    assert!(at.is_some() && at == menu.target(773, 264));
    assert_ne!(at, menu.target(194, 510));
    assert_eq!(menu.target(2000, 310), None);
    assert_eq!(menu.target(u32::MAX, u32::MAX), None);
    assert!(matches!(
        menu.handle(Input::Tap { x: 198, y: 520 }, &mut m),
        Outcome::Stay
    ));
    assert_eq!(menu.index, 1);
    proof.capture(&mut menu, &m, "second", false);
    assert!(menu.art.sleeping.is_some());
    menu.handle(Input::Up, &mut m);
    proof.capture(&mut menu, &m, "single", true);
    menu.handle(Input::Tap { x: 1320, y: 772 }, &mut m);
    assert_eq!(menu.page(), Page::Details);
    proof.capture(&mut menu, &m, "details", true);
    menu.handle(Input::Back, &mut m);
    menu.handle(Input::Manage, &mut m);
    proof.capture(&mut menu, &m, "manage", false);
    menu.handle(Input::Confirm, &mut m);
    assert_eq!(menu.editing(), Some("Aurore"));
    proof.capture(&mut menu, &m, "rename", false);
    assert!(menu.rename_at(402, 940));
    assert!(!menu.rename_at(1504, 940));
    menu.handle(Input::Back, &mut m);
    menu.handle(Input::Tap { x: 842, y: 393 }, &mut m);
    assert_eq!(menu.page(), Page::Manage); // no stale contact
    for _ in 0..3 {
        menu.handle(Input::Down, &mut m);
    }
    menu.handle(Input::Confirm, &mut m);
    proof.capture(&mut menu, &m, "safe", false);
    menu.handle(Input::Scroll(3), &mut m);
    assert_eq!(menu.choice(), 0);
    menu.handle(Input::Confirm, &mut m);
    assert_eq!((menu.page(), menu.choice()), (Page::Manage, 3));
    menu.handle(Input::Up, &mut m);
    menu.handle(Input::Confirm, &mut m);
    proof.capture(&mut menu, &m, "old", false);
    menu.handle(Input::Back, &mut m);
    menu.handle(Input::Back, &mut m);
    menu.handle(Input::Right, &mut m);
    proof.capture(&mut menu, &m, "pause", false);
    menu.handle(Input::Confirm, &mut m);
    proof.capture(&mut menu, &m, "once", false);
    assert_eq!(menu.page(), Page::Dialog(super::super::Dialog::Resume));
    menu.handle(Input::Confirm, &mut m);
    assert_eq!(menu.page(), Page::List);
    let previous = sample(7, "Nova", [1, 425], [11, 12], 224, 222, day(17, 14, 9));
    menu.active[1] = Entry::sample(7, "Nova", State::Damaged, None, previous.head);
    menu.select(1);
    proof.capture(&mut menu, &m, "damage", false);
    menu.handle(Input::Confirm, &mut m);
    proof.capture(&mut menu, &m, "recover", false);
    menu.handle(Input::Back, &mut m);
    menu.active = examples();
    menu.active.extend([
        sample(4, "Aurore", [155, 25], [17, 18], 224, 553, day(4, 10, 4)),
        sample(
            5,
            "Étoiles du crépuscule",
            [286, 152],
            [63, 62],
            211,
            6472,
            day(9, 19, 12),
        ),
        sample(6, "Brume", [158, 428], [11, 12], 224, 238, day(14, 12, 40)),
    ]);
    menu.active[5].state = State::Busy;
    for id in 7..=10 {
        menu.active
            .push(Entry::sample(id, "Test", State::Incompatible, None, None));
    }
    menu.index_names();
    menu.select(5);
    menu.select(4);
    proof.capture(&mut menu, &m, "list", false);
    assert_eq!((menu.index, menu.first), (4, 3));
    menu.active[4].name = "W".repeat(24);
    proof.capture(&mut menu, &m, "wide", false);
    menu.select(0);
    menu.active.truncate(1);
    menu.index_names();
    proof.capture(&mut menu, &m, "one", false);
    let mut timing = [0u128; 25];
    for dt in &mut timing {
        let now = Instant::now();
        assert!(menu.draw(&m, false, 0, &mut proof.top, &mut proof.bottom));
        *dt = now.elapsed().as_micros();
    }
    timing.sort_unstable();
    println!(
        "two-panel repaint microseconds, n=25 median={} p95={}",
        timing[12], timing[23]
    );
    assert!(!menu.draw(&m, false, 0, &mut [], &mut []));
    assert!(menu.targets.is_empty());
    assert_eq!((m.frames(), m.cycles(), m.revision()), (0, 0, 0));
    assert_eq!(root.path().read_dir().unwrap().count(), 0);
}
