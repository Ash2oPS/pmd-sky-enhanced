//! The installer is real. Only the native file chooser is replaced by a
//! read handle to a local synthetic marker pack in a fresh test directory.
use super::*;
mod zip;
use crate::session::{
    Displays, Result,
    options::tests::{click, dump, key, menu, output, pad, point, settle},
    tests::start,
};
use sky_art::render::{FACE, Form};
use std::{
    env, fs,
    time::{Duration, Instant},
};

#[test]
fn navigation_skips_unavailable_categories_and_discards_the_draft() {
    use Target::*;
    for (has_faces, has_motions, order) in [
        (false, false, &[3, 4, 5][..]),
        (true, false, &[1, 3, 4, 5]),
        (false, true, &[2, 3, 4, 5]),
        (true, true, &[1, 2, 3, 4, 5]),
    ] {
        let mut m = Menu::new(Snapshot {
            has_faces,
            has_motions,
            ..Snapshot::default()
        });
        m.action(Down);
        m.action(Apply);
        assert_eq!(m.sheet, Sheet::Visuals);
        for &index in order {
            assert_eq!(m.focus, index);
            if index < 3 {
                m.action(Previous);
            }
            m.action(Down);
        }
        assert_eq!(m.focus, order[0]);
        assert_eq!(m.faces, if has_faces { 2 } else { 0 });
        assert_eq!(m.sprites, has_motions);
        m.action(Cancel);
        m.action(Apply);
        assert_eq!((m.faces, m.sprites), (0, false));
        m.action(Up);
        assert_eq!(m.focus, 5);
        m.action(Up);
        assert_eq!(m.action(Apply), Action::Install(ArtFile::Zip));
        assert_eq!(m.action(Source), Action::Stay);
        assert_eq!((m.sheet, m.focus), (Sheet::Packs, 3));
        assert_eq!(m.action(Source), Action::Install(ArtFile::Pack));
        assert_eq!(m.action(Apply), Action::Update);
        m.action(Cancel);
        assert_eq!((m.sheet, m.focus), (Sheet::Visuals, 4));
    }
}

#[test]
fn background_update_invalidates_removed_categories_and_credit_pages() {
    let mut m = Menu::new(Snapshot {
        phase: Phase::Downloading,
        has_faces: true,
        has_motions: true,
        faces: 2,
        sprites: true,
        credit_lines: 200,
        ..Snapshot::default()
    });
    m.open(Sheet::Credits, 0);
    m.action(Target::Apply);
    assert_eq!(m.page, 1);
    for _ in 0..14 {
        m.action(Target::Next);
    }
    assert_eq!(m.page, 15);
    m.refresh(Snapshot {
        phase: Phase::Installed,
        has_motions: true,
        credit_lines: 3,
        sprites: true,
        ..Snapshot::default()
    });
    assert_eq!(m.page, 0);
    m.action(Target::Apply);
    assert_eq!((m.sheet, m.focus), (Sheet::Visuals, 5));
    m.action(Target::Down);
    assert_eq!((m.focus, m.faces, m.sprites), (2, 0, true));
}

#[test]
fn leaving_a_transfer_keeps_it_running_and_never_activates_a_download() {
    use Target::*;
    let mut m = Menu::new(Snapshot {
        phase: Phase::Downloading,
        percent: 64,
        ..Snapshot::default()
    });
    for command in [Down, Apply, Down, Apply] {
        assert_eq!(m.action(command), Action::Stay);
    }
    assert_eq!(m.sheet, Sheet::Transfer);
    assert_eq!(m.action(Apply), Action::Pause);
    for phase in [Phase::Paused, Phase::Interrupted] {
        m.refresh(Snapshot { phase, ..m.state });
        assert_eq!(m.action(Apply), Action::Resume);
        assert_eq!(m.action(Cancel), Action::Stay);
        assert_eq!(m.sheet, Sheet::Visuals);
        assert_eq!(m.action(Apply), Action::Stay);
    }
    m.action(Down);
    assert_eq!(m.action(Apply), Action::Cancel);
    m.refresh(Snapshot {
        phase: Phase::Verifying,
        ..m.state
    });
    assert_eq!(m.action(Apply), Action::Stay);
    assert_eq!(m.sheet, Sheet::Visuals);
    m.refresh(Snapshot {
        phase: Phase::Installed,
        has_motions: true,
        ..m.state
    });
    assert_eq!(m.focus, 2);
    assert!(!m.sprites);
    m.action(Next);
    assert_eq!(m.action(Apply), Action::Apply);
    m.pending = true;
    m.refresh(Snapshot {
        phase: Phase::Saving,
        ..m.state
    });
    assert_eq!(m.action(Next), Action::Stay);
    m.refresh(Snapshot {
        phase: Phase::Storage,
        ..m.state
    });
    assert!(m.sprites && m.setting_error && !m.pending && !m.state.sprites);
    assert_eq!(m.sheet, Sheet::Visuals);
}

fn pack(dir: &Path, machine: &Machine, shown: Option<(Form, u8)>) -> Result<File> {
    let forms = Forms::from_machine(machine);
    let mut ids: Vec<_> = (1..=554).filter_map(|kind| forms.resolve(kind)).collect();
    ids.sort_unstable();
    let mut portraits = b"SKYFACE1".to_vec();
    portraits.extend_from_slice(&1u32.to_le_bytes());
    let (Form(n, p), expression) = shown.unwrap_or((ids[0], 0));
    portraits.extend_from_slice(&n.to_le_bytes());
    portraits.extend_from_slice(&p.to_le_bytes());
    portraits.extend_from_slice(&[expression, 3, 0, 0, 17, 116, 10, 255]);
    portraits.resize(20 + FACE * 4, 0);
    let mut motions = b"SKYMOTN1".to_vec();
    motions.extend_from_slice(&(ids.len() as u32 * 2).to_le_bytes());
    for Form(n, p) in ids {
        for action in [0, 7] {
            motions.extend_from_slice(&n.to_le_bytes());
            motions.extend_from_slice(&p.to_le_bytes());
            motions.extend_from_slice(&[action, 2, 8, 1, 4, 0]);
            for _ in 0..8 {
                motions.extend_from_slice(&[1, 1, 0, 5, 194, 17, 222, 255]);
            }
        }
    }
    let src = dir.join("markers");
    fs::create_dir(&src)?;
    for (category, data) in [("faces", portraits), ("motions", motions)] {
        fs::write(src.join(format!("{category}.sky")), &data)?;
        let mut credits = data[..8].to_vec();
        credits.extend_from_slice(b" markers\nSynthetic test\nSingle opaque pixel\n");
        fs::write(src.join(format!("{category}.sky.credits.txt")), credits)?;
    }
    let path = dir.join("markers.skypack");
    sky_art::write_pack(&src, &path).expect("a bounded synthetic pack");
    Ok(File::open(path)?)
}

fn ui(d: &Displays) -> &Menu {
    &menu(d).visuals.menu
}

fn wait(d: &mut Displays, ready: impl Fn(&Menu) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        settle(d);
        if ready(ui(d)) {
            return;
        }
        assert!(Instant::now() < deadline, "stalled {:?}", ui(d).state);
        std::thread::yield_now();
    }
}

fn provide(d: &mut Displays, file: io::Result<Option<File>>) {
    let options = d.options.as_mut().unwrap();
    assert_eq!(
        options.visuals.command(
            Target::Apply,
            |kind| {
                assert_eq!(kind, ArtFile::Pack);
                file
            },
            || panic!("unexpected browser request")
        ),
        Outcome::Stay
    );
    options.redraw(Instant::now());
    settle(d);
}

#[test]
#[ignore = "verified EU image, normal route and hidden windows"]
fn private_options_visuals() -> Result<()> {
    let root = tempfile::tempdir()?;
    let dir = if env::var_os("SKY_DESKTOP_VISUALS").is_some() {
        output("SKY_DESKTOP_VISUALS")?
    } else {
        root.path().to_owned()
    };
    let (mut machine, mut d) = start(27_600)?;
    d.prepare(&machine, root.path())?;
    let before = (machine.frames(), machine.cycles(), machine.revision());
    for scan in [0x3b, 0x150] {
        key(&mut d, scan);
    }
    settle(&mut d);
    assert_eq!(ui(&d).focus, 5);
    dump(&dir, "options", 1240, menu(&d).panel.pixels())?;
    let open = point(d.views[0].as_ref().unwrap(), 220, 107);
    click(&mut d, 0, open);
    settle(&mut d);
    assert_eq!((ui(&d).sheet, ui(&d).focus), (Sheet::Visuals, 3));
    dump(&dir, "new", 1240, menu(&d).panel.pixels())?;

    // At 64 percent the percentage and bar are in exact agreement with
    // the UI design, independent of how fast the host copies the file.
    let mut progress = Menu::new(Snapshot {
        phase: Phase::Downloading,
        percent: 64,
        ..Snapshot::default()
    });
    progress.open(Sheet::Transfer, 2);
    let mut panel = Panel::new(&machine).unwrap();
    progress.draw(&mut panel, false, false, |_| None);
    dump(&dir, "busy", 1240, panel.pixels())?;
    progress.refresh(Snapshot {
        phase: Phase::Interrupted,
        ..progress.state
    });
    progress.draw(&mut panel, false, false, |_| None);
    dump(&dir, "offline", 1240, panel.pixels())?;

    key(&mut d, 0x3e);
    assert_eq!((ui(&d).sheet, ui(&d).focus), (Sheet::Packs, 3));
    provide(&mut d, Ok(None));
    assert_eq!(ui(&d).state.phase, Phase::Idle);
    provide(&mut d, Err(io::ErrorKind::PermissionDenied.into()));
    assert!(ui(&d).file_error);
    provide(&mut d, Ok(Some(pack(root.path(), &machine, None)?)));
    wait(&mut d, |m| m.state.phase == Phase::Installed);
    assert_eq!((ui(&d).focus, ui(&d).faces, ui(&d).sprites), (1, 0, false));
    key(&mut d, 0x14d);
    dump(&dir, "done", 1240, menu(&d).panel.pixels())?;
    assert_eq!(ui(&d).faces, 1);
    key(&mut d, 0x148);
    key(&mut d, 0x1c);
    assert_eq!(ui(&d).sheet, Sheet::Credits);
    assert!(ui(&d).pages() >= 2);
    let next = point(d.views[0].as_ref().unwrap(), 211, 142);
    click(&mut d, 0, next);
    assert_eq!(ui(&d).page, 1);
    dump(&dir, "credits", 1240, menu(&d).panel.pixels())?;
    key(&mut d, 0x01);
    key(&mut d, 0x01);
    key(&mut d, 0x1c);
    assert_eq!(ui(&d).faces, 0);
    let sprites = point(d.views[0].as_ref().unwrap(), 225, 65);
    click(&mut d, 0, sprites);
    assert!(ui(&d).sprites);
    key(&mut d, 0x1c);
    wait(&mut d, |m| m.sheet == Sheet::Main);
    assert!(ui(&d).state.sprites);
    key(&mut d, 0x01);
    settle(&mut d);
    assert!(!d.paused());
    assert_eq!(
        (machine.frames(), machine.cycles(), machine.revision()),
        before
    );

    let mut changed = 0;
    for _ in 0..128 {
        d.step(&mut machine, Instant::now())?;
        let (top, lower) = machine.screens();
        let shown = menu(&d).overlay((top, lower));
        assert!(shown.0 == top);
        if shown.1 != lower {
            changed += 1;
            assert!(shown.1.contains(&0xffde_11c2));
            d.draw((top, lower))?;
            assert!(
                d.views[0]
                    .as_ref()
                    .unwrap()
                    .painter
                    .pixels()
                    .contains(&0xffde_11c2)
            );
        }
    }
    assert!(
        changed != 0,
        "no visible sprite replacement in the native window"
    );
    println!("Desktop sprite marker present on {changed} of 128 steps");

    // Reload preferences, return to the originals with XInput and keep
    // the pack installed. No file is selected or fetched a second time.
    d.prepare(&machine, root.path())?;
    assert!(ui(&d).state.sprites);
    for bits in [0, 0xc0, 0, 2, 0, 0x1000, 0, 2, 0, 8, 0, 0x1000] {
        pad(&mut d, &machine, bits);
    }
    wait(&mut d, |m| m.sheet == Sheet::Main && !m.state.sprites);
    assert!(ui(&d).state.installed());
    key(&mut d, 0x01);
    settle(&mut d);
    assert!(!d.paused());
    d.step(&mut machine, Instant::now())?;
    assert!(menu(&d).visuals.drawing.is_none());
    let raw = machine.screens();
    let presented = menu(&d).overlay(raw);
    assert!(std::ptr::eq(presented.0, raw.0) && std::ptr::eq(presented.1, raw.1));
    d.prepare(&machine, root.path())?;
    assert!(ui(&d).state.installed() && !ui(&d).state.sprites);
    Ok(())
}

#[test]
#[ignore = "verified EU image, normal route and hidden windows"]
fn private_native_dialogue_keeps_existing_faces_except_in_pack_mode() -> Result<()> {
    use sky_nds::video::presentation::Surface;
    let root = tempfile::tempdir()?;
    let (mut machine, mut d) = start(5400)?;
    let mut stage = DisplayList::new();
    stage.observe_windows(true);
    let samples = crate::session::tests::load_inputs("SKY_NORMAL_INPUTS", 70050, 4095)?;
    // The prologue's first visible expression depends on the route and
    // fades can leave a valid request under a mask. Wait for a proven
    // native portrait with the button released, not a script timestamp.
    let mut portrait = None;
    for (i, sample) in samples.iter().enumerate().take(25700).skip(5400) {
        if (5700..23999).contains(&i) {
            machine.frame(sample.buttons, sample.point, false)?;
            continue;
        }
        machine.frame_present(
            sample.buttons,
            sample.point,
            &mut stage,
            Surface::native_art(),
        )?;
        if sample.buttons == 0
            && sample.point.is_none()
            && let Some(req) = stage
                .transcript()
                .windows()
                .iter()
                .filter(|w| w.replaceable)
                .find_map(|w| w.portrait)
            && machine.portrait(req.kind, req.expression, &mut [0; FACE])
        {
            portrait = Some(req);
            break;
        }
    }
    let request = portrait.expect("replaceable native dialogue portrait");
    println!(
        "Desktop dialogue marker at guest frame {}",
        machine.frames()
    );
    let form = Forms::from_machine(&machine).resolve(request.kind).unwrap();
    let file = pack(root.path(), &machine, Some((form, request.expression)))?;
    d.prepare(&machine, root.path())?;
    for scan in [0x3b, 0x150, 0x1c] {
        key(&mut d, scan);
    }
    key(&mut d, 0x3e);
    provide(&mut d, Ok(Some(file)));
    wait(&mut d, |m| m.state.phase == Phase::Installed);
    let before = machine.revision();
    for mode in [1, 2, 0] {
        if !d.paused() {
            for scan in [0x3b, 0x150, 0x1c] {
                key(&mut d, scan);
            }
        }
        key(&mut d, 0x14d);
        key(&mut d, 0x1c);
        wait(&mut d, |m| m.sheet == Sheet::Main);
        assert_eq!((ui(&d).state.faces, ui(&d).state.sprites), (mode, false));
        key(&mut d, 0x01);
        settle(&mut d);
        assert!(!d.paused());
        d.step(&mut machine, Instant::now())?;
        let native = machine.screens();
        let shown = menu(&d).overlay(native);
        let changed = native
            .0
            .iter()
            .chain(native.1)
            .zip(shown.0.iter().chain(shown.1))
            .filter(|(a, b)| a != b)
            .count();
        assert_eq!(changed, usize::from(mode == 2));
        d.draw(native)?;
        assert_eq!(
            d.views[0]
                .as_ref()
                .unwrap()
                .painter
                .pixels()
                .contains(&0xff0a_7411),
            mode == 2
        );
        assert_eq!(machine.revision(), before);
    }
    Ok(())
}
