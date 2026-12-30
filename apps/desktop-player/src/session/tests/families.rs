//! Exercise the real two-screen path with an offline test pack. This probe
//! does not open a window or touch any of the player's save directories.
use super::{Cartridge, Machine, Result, load_inputs};
use sky_art::{
    Manager, Phase,
    render::{Bundle, Forms},
};
use sky_nds::video::presentation::DisplayList;
use std::{
    env, fs,
    path::PathBuf,
    time::{Duration, Instant},
};

fn wait_for(manager: &Manager, wanted: Phase) {
    let start = Instant::now();
    loop {
        let phase = manager.snapshot().phase;
        if phase == wanted {
            break;
        }
        assert!(
            start.elapsed() < Duration::from_secs(8),
            "last phase {phase:?}"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
#[ignore = "requires a verified image, the Grenousse route and a local marker pack"]
fn private_family_art_during_quiz_and_first_floor() -> Result<()> {
    let source = PathBuf::from(env::var_os("SKY_FAMILIES_SOURCE").unwrap());
    assert!(source.is_absolute());
    let cart = Cartridge::open(
        &source.join("game.nds"),
        fs::read_to_string(source.join("game.sha256"))?.trim(),
    )?
    .with_families()?;
    let mut m = Machine::new(cart);
    let forms = Forms::from_machine(&m);
    let dir = tempfile::tempdir()?;
    let manager = Manager::new(dir.path(), forms.clone());
    wait_for(&manager, Phase::Idle);
    let pack = PathBuf::from(env::var_os("SKY_FAMILIES_MARKERS").unwrap());
    assert!(pack.is_absolute());
    manager.install(fs::File::open(pack)?);
    wait_for(&manager, Phase::Installed);
    assert!(manager.apply(1, true));
    wait_for(&manager, Phase::Idle);
    let active = manager.active(&mut 0).unwrap();
    assert!(active.faces == 1 && active.sprites);
    let mut stage = DisplayList::new();
    let mut art = Bundle::apply(
        active.bundle.as_ref(),
        &forms,
        active.faces,
        active.sprites,
        &mut stage,
    );
    let mut hero_smile = false;
    let mut visible = 0;
    let mut replaced = 0;
    let mut motion = 0;
    let mut seen = std::collections::BTreeSet::new();
    let catalog = sky_nds::storage::catalog::Catalog::new(dir.path(), m.fingerprint());
    let mut slot = catalog.open(None, &mut m)?;
    let input = load_inputs("SKY_FAMILIES_ART_ROUTE", 30000, 4095)?;
    for (i, sample) in input.iter().take(27400).enumerate() {
        if !(3800..9000).contains(&i) && !(24800..27400).contains(&i) {
            m.frame(sample.buttons, sample.point, false)?;
            slot.after_frame(&m)?;
            continue;
        }
        art.frame(&mut m, sample.buttons, sample.point, &mut stage, None)?;
        slot.after_frame(&m)?;
        let screens = art.screens(&m);
        for w in stage.transcript().windows() {
            if let Some(req) = w.portrait {
                seen.insert((req.kind, w.replaceable));
                if req.kind == 543 && w.replaceable && i < 9000 {
                    visible += 1;
                    let image = if w.top { screens.0 } else { screens.1 };
                    let [x, y, _, _] = w.content;
                    hero_smile |= req.expression == 1 && !req.allow_default;
                    if image
                        [(y as usize + 20) * 256 + x as usize + if req.mirrored { 20 } else { 19 }]
                        == 0xff3c0000
                    {
                        replaced += 1;
                    }
                }
            }
        }
        if i >= 24800 && stage.stats().costumes != 0 && screens.1 != m.screens().1 {
            motion += 1;
        }
    }
    println!("windows={seen:?} hero_frames={visible} marked={replaced} dungeon_poses={motion}");
    assert!(hero_smile && visible > 0 && replaced == visible && motion > 0);
    slot.flush(&m)?;
    drop(slot);
    drop(art);
    drop(manager);
    let list = catalog.list()?;
    assert_eq!(list.entries.len(), 1);
    assert!(list.entries[0].automatic.is_some());
    let fresh = Machine::new(m.into_cartridge());
    use sky_nds::selection::{BOTTOM_WIDTH, HEIGHT, TOP_WIDTH};
    let mut top = vec![0; TOP_WIDTH * HEIGHT];
    let mut bottom = vec![0; BOTTOM_WIDTH * HEIGHT];
    let mut menu = sky_art::render::player_menu(dir.path(), &fresh);
    for single in [false, true] {
        assert!(menu.draw(&fresh, single, 0, &mut top, &mut bottom));
        let ink = top.iter().filter(|&&p| p == 0xff3c0000).count();
        println!("save preview single={single} marker pixels={ink}");
        assert!(matches!(ink, 9 | 16));
        if let Some(smile) = menu.smile() {
            assert!(smile.pixels.contains(&0xff3c0000));
        }
    }
    assert_eq!(fresh.frames(), 0);
    Ok(())
}
