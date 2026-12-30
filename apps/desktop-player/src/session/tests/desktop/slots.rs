//! Native input and save replay on disposable copies only. Nothing else
//! in a reference directory can be selected by these tests.
use super::*;
use sky_nds::{
    selection::{
        Input::{self, *},
        Menu, Outcome,
    },
    storage::{
        self,
        catalog::{Catalog, State},
    },
    summary::Interruption,
};

fn setup(key: &str, tail: &str) -> Result<(tempfile::TempDir, Machine)> {
    let source = path(key)?;
    let base = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target")
        .canonicalize()?;
    assert!(source.canonicalize()?.starts_with(&base));
    assert!(source.ends_with(tail));
    let image = storage::check_trial(&source)?;
    let game = Cartridge::open(&path("SKY_MENU_IMAGE")?, &env::var("SKY_MENU_SHA")?)?;
    let directory = tempfile::tempdir_in(base)?;
    let root = directory.path();
    // Exercise adoption too. Only this disposable marker can be removed.
    fs::write(root.join("trial-origin.sav"), image.raw())?;
    fs::hard_link(root.join("trial-origin.sav"), root.join("trial.sav"))?;
    assert_eq!(storage::seed_trial(root, &source, game.fingerprint)?, 1);
    storage::promote_trial(root, game.fingerprint, 1)?;
    Ok((directory, Machine::new(game)))
}

// Simulate updating the executable after a real historical save. Both
// generations must open byte for byte with the normal player.
fn upgrade(previous: Machine) -> Result<Machine> {
    let identity = previous.fingerprint();
    let current = Machine::new(previous.into_cartridge().for_player()?);
    assert_eq!(current.fingerprint(), identity);
    assert!((537..=551).all(|id| current.art_identity(id).is_some()));
    Ok(current)
}

fn steps(menu: &mut Menu, machine: &mut Machine, inputs: impl IntoIterator<Item = Input>) {
    for event in inputs {
        assert!(matches!(menu.handle(event, machine), Outcome::Stay));
        assert_eq!(
            (machine.frames(), machine.cycles(), machine.revision()),
            (0, 0, 0)
        );
    }
}

fn launch(menu: &mut Menu, m: &mut Machine, key: Input) -> NativeStore {
    let Outcome::Play(store) = menu.handle(key, m) else {
        panic!("did not open expected selection")
    };
    assert_eq!((m.frames(), m.cycles()), (0, 0));
    store
}

fn replay(m: &mut Machine, mut store: NativeStore, record: &str, frames: usize) -> Result<()> {
    let start = Instant::now();
    for (i, sample) in menu::load_inputs(record, frames, 4095)?
        .into_iter()
        .enumerate()
    {
        m.frame(sample.buttons, sample.point, i % 60 == 59)?;
        store.after_frame(m)?;
        if (i + 1).is_multiple_of(10000) {
            println!(
                "branch frame={} elapsed_ms={}",
                i + 1,
                start.elapsed().as_millis()
            )
        }
    }
    store.flush(m)?;
    assert!(!store.dirty() && m.save_idle());
    assert_eq!(store.generation(), 2);
    Ok(())
}

#[test]
#[ignore = "explicit verified lab saves and second mission, new temporary profile"]
fn private_switch_and_recover() -> Result<()> {
    let (dir, mut m) = setup(
        "SKY_NORMAL_SAVE",
        "qa-slot/profiles/local/saves/normal1/g00000000000000000001/save.sav",
    )?;
    let root = dir.path();
    let first = storage::check_trial(&path("SKY_NORMAL_SAVE")?)?;
    let second = storage::check_trial(&path("SKY_SECOND_SAVE")?)?;
    assert!(first.raw() != second.raw());
    let catalog = Catalog::new(root, m.fingerprint());
    let check = || -> Result<()> {
        let file = root.join("profiles/local/saves/main/g00000000000000000001/save.sav");
        assert!(fs::read(file)? == first.raw());
        assert!(
            !root
                .join("profiles/local/saves/main/g00000000000000000002")
                .exists()
        );
        Ok(())
    };
    let mut menu = Menu::new(root, &m);
    steps(
        &mut menu,
        &mut m,
        [
            Manage,
            Confirm,
            Rename("Écume".into()),
            Manage,
            Down,
            Confirm,
        ],
    );
    steps(&mut menu, &mut m, [Manage, Confirm, Rename("Écume".into())]);
    let list = catalog.list()?;
    assert_eq!(list.entries.len(), 2);
    assert_eq!(list.entries[0].name, list.entries[1].name);
    assert_eq!(list.entries[1].parent, Some(1));
    steps(&mut menu, &mut m, [Manage, Down, Down, Down, Confirm, Back]);
    assert!(catalog.list()?.entries.iter().all(|e| !e.archived));
    steps(&mut menu, &mut m, [Confirm, Right, Confirm]);
    assert!(catalog.list()?.entries[1].archived);
    steps(
        &mut menu,
        &mut m,
        [Manage, Down, Down, Down, Down, Confirm, Confirm],
    );
    let store = launch(&mut menu, &mut m, Confirm);
    assert_eq!(catalog.list()?.entries[1].state, State::Busy);
    assert!(m.save() == first.raw());
    check()?;
    replay(&mut m, store, "SKY_SECOND_INPUTS", 49397)?;
    assert!(m.save() == second.raw());
    check()?;
    m = upgrade(m)?;
    assert_eq!(catalog.list()?.selected, Some(2));
    let mut menu = Menu::new(root, &m);
    drop(launch(&mut menu, &mut m, Confirm));
    assert!(m.save() == second.raw());
    m = Machine::new(m.into_cartridge());
    let mut menu = Menu::new(root, &m);
    steps(&mut menu, &mut m, [Up]);
    drop(launch(&mut menu, &mut m, Confirm));
    assert!(m.save() == first.raw());
    assert_eq!(catalog.list()?.selected, Some(1));
    m = Machine::new(m.into_cartridge());
    let mut menu = Menu::new(root, &m);
    drop(launch(&mut menu, &mut m, New));
    assert!(m.save().iter().all(|&b| b == 255));
    assert_eq!(catalog.list()?.entries.len(), 2); // abandoned prologue
    m = Machine::new(m.into_cartridge());
    let mut menu = Menu::new(root, &m);
    steps(
        &mut menu,
        &mut m,
        [Down, Manage, Down, Down, Confirm, Right, Confirm],
    );
    drop(launch(&mut menu, &mut m, Confirm));
    assert!(m.save() == first.raw());
    assert_eq!(catalog.list()?.entries[2].parent, Some(2));
    let victim = root.join("profiles/local/saves/adventure-2/g00000000000000000002/save.sav");
    assert!(fs::read(&victim)? == second.raw());
    // Simulate a damaged payload on the temporary branch, retaining the
    // checksum and the previous generation. Recovery must be non-destructive.
    fs::write(&victim, b"test damage")?;
    m = Machine::new(m.into_cartridge());
    let mut menu = Menu::new(root, &m);
    steps(&mut menu, &mut m, [Up, Confirm, Confirm]);
    assert_eq!(catalog.list()?.entries.len(), 3);
    steps(&mut menu, &mut m, [Confirm, Right, Confirm]);
    drop(launch(&mut menu, &mut m, Confirm));
    assert!(m.save() == first.raw());
    let list = catalog.list()?;
    assert_eq!((list.entries.len(), list.selected), (4, Some(4)));
    assert_eq!(list.entries[1].state, State::Damaged);
    assert_eq!(list.entries[3].parent, Some(2));
    assert_eq!(fs::read(victim)?, b"test damage");
    check()?;
    dir.close()?;
    Ok(())
}

#[test]
#[ignore = "explicit verified lab interruption and matching native resume"]
fn private_interruption_is_consumed_only_by_play() -> Result<()> {
    let (dir, previous) = setup(
        "SKY_CUT_SAVE",
        "qa-slot/profiles/local/saves/cut1/g00000000000000000001/save.sav",
    )?;
    let mut m = upgrade(previous)?;
    let catalog = Catalog::new(dir.path(), m.fingerprint());
    let status = || {
        let entries = catalog.list().unwrap().entries;
        assert_eq!(entries.len(), 1);
        let head = entries[0].head.as_ref().unwrap();
        assert!(!head.can_copy);
        (head.generation, head.summary.as_ref().unwrap().interruption)
    };
    let mut menu = Menu::new(dir.path(), &m);
    steps(
        &mut menu,
        &mut m,
        [
            Manage,
            Down,
            Confirm,
            Back,
            Confirm,
            Back,
            Confirm,
            Scroll(2),
            Confirm,
        ],
    );
    assert_eq!(status(), (1, Interruption::Active));
    steps(&mut menu, &mut m, [Confirm, Right]);
    let store = launch(&mut menu, &mut m, Confirm);
    assert!(m.save() == storage::check_trial(&path("SKY_CUT_SAVE")?)?.raw());
    replay(&mut m, store, "SKY_NATIVE_INPUTS", 2651)?;
    assert_eq!(status(), (2, Interruption::Consumed));
    m = Machine::new(m.into_cartridge());
    let mut menu = Menu::new(dir.path(), &m);
    steps(&mut menu, &mut m, [Manage, Down, Confirm, Back]);
    drop(launch(&mut menu, &mut m, Confirm));
    assert_eq!(status(), (2, Interruption::Consumed));
    dir.close()?;
    Ok(())
}
