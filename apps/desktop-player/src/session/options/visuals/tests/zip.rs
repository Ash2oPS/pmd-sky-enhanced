//! The native launch and picker are replaced at the system boundary only.
//! The menu, its input paths and the asynchronous installer are the real ones.
use super::*;

#[test]
fn import_state_survives_back_and_keeps_cancellation_explicit() {
    use Target::*;
    let mut m = Menu::new(Snapshot::default());
    m.action(Down);
    m.action(Apply);
    assert_eq!(m.action(Apply), Action::Browse);
    assert_eq!(m.action(Down), Action::Stay);
    assert_eq!(m.action(Apply), Action::Install(ArtFile::Zip));
    m.refresh(Snapshot {
        phase: Phase::Importing,
        percent: 64,
        ..m.state
    });
    m.progress();
    assert_eq!((m.sheet, m.focus), (Sheet::Transfer, 3));
    assert_eq!(m.action(Up), Action::Stay);
    assert_eq!(m.action(Apply), Action::Cancel);
    assert_eq!(m.action(Cancel), Action::Stay);
    assert_eq!((m.sheet, m.focus), (Sheet::Visuals, 4));
    assert_eq!(m.action(Apply), Action::Stay);
    assert_eq!(m.sheet, Sheet::Transfer);
    m.refresh(Snapshot {
        phase: Phase::InvalidZip,
        ..m.state
    });
    assert_eq!((m.sheet, m.focus), (Sheet::Visuals, 4));
    assert_eq!(m.note().unwrap()[0], "Ce ZIP est incomplet ou illisible.");
    m.refresh(Snapshot {
        phase: Phase::Storage,
        ..m.state
    });
    assert_eq!(m.note().unwrap()[0], "Vérifie l'espace disponible.");
    m.refresh(Snapshot {
        phase: Phase::Importing,
        ..m.state
    });
    m.progress();
    m.action(Cancel);
    m.action(Cancel);
    assert_eq!(m.sheet, Sheet::Main);
    m.refresh(Snapshot {
        phase: Phase::Imported,
        has_faces: true,
        has_motions: true,
        faces: 2,
        sprites: true,
        ..m.state
    });
    assert_eq!(m.sheet, Sheet::Main);
    m.action(Apply);
    assert_eq!((m.focus, m.faces, m.sprites, m.fresh), (1, 2, true, true));
    m.action(Previous);
    assert_eq!((m.faces, m.fresh), (1, false));
    m.action(Cancel);
    m.action(Apply);
    assert_eq!(m.faces, 2);
}

#[test]
fn replacing_a_pack_keeps_the_active_choices_read_only_until_ready() {
    use Target::*;
    let mut m = Menu::new(Snapshot {
        phase: Phase::Importing,
        has_faces: true,
        has_motions: true,
        faces: 1,
        sprites: true,
        ..Snapshot::default()
    });
    m.action(Down);
    m.action(Apply);
    assert_eq!((m.sheet, m.focus), (Sheet::Visuals, 4));
    for sheet in [Sheet::Visuals, Sheet::Packs] {
        assert_eq!(m.sheet, sheet);
        for index in 1..=2 {
            assert_eq!(
                m.action(Row {
                    index,
                    previous: false
                }),
                Action::Stay
            );
        }
        assert_eq!((m.faces, m.sprites), (1, true));
        m.action(Source);
    }
    m.refresh(Snapshot {
        phase: Phase::Imported,
        faces: 2,
        ..m.state
    });
    assert_eq!(
        (m.sheet, m.focus, m.faces, m.fresh),
        (Sheet::Visuals, 1, 2, true)
    );
    assert_eq!(m.action(Apply), Action::Apply);
    assert!(!m.fresh);
}

#[test]
fn picker_accepts_only_the_requested_class_of_regular_file() -> Result<()> {
    let dir = tempfile::tempdir()?;
    for (name, kind) in [
        ("témoin.ZIP", ArtFile::Zip),
        ("a.skypack", ArtFile::Pack),
        ("b.skysource", ArtFile::Pack),
    ] {
        let path = dir.path().join(name);
        fs::write(&path, b"synthetic")?;
        for reader in [ArtFile::Zip, ArtFile::Pack] {
            assert_eq!(reader.open(&path).is_ok(), reader == kind);
        }
    }
    let folder = dir.path().join("folder.zip");
    fs::create_dir(&folder)?;
    assert!(ArtFile::Zip.open(&folder).is_err());
    Ok(())
}

fn inject(
    d: &mut Displays,
    choose: impl FnOnce(ArtFile) -> io::Result<Option<File>>,
    browse: impl FnOnce() -> io::Result<()>,
) {
    let options = d.options.as_mut().unwrap();
    assert_eq!(
        options.visuals.command(Target::Apply, choose, browse),
        Outcome::Stay
    );
    options.redraw(Instant::now());
    settle(d);
}

#[test]
#[ignore = "verified EU image, synthetic marker ZIP, fresh output below target and hidden views"]
fn private_zip_pause_flow() -> Result<()> {
    use crate::session::player_cartridge;
    let captures = output("SKY_ZIP_VISUALS")?;
    let source = env::var_os("SKY_ZIP_SOURCE").ok_or("missing source")?;
    let marker = env::var_os("SKY_ZIP_MARKERS").ok_or("missing marker")?;
    let marker = Path::new(&marker).canonicalize()?;
    let base = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target")
        .canonicalize()?;
    assert!(marker.starts_with(&base));
    let sandbox = tempfile::tempdir_in(base)?;
    let mut machine = Machine::new(player_cartridge(Path::new(&source))?);
    let mut d = Displays::new(false)?;
    d.focus(true);
    d.prepare(&machine, sandbox.path())?;
    assert!(!d.active());
    for scan in [0x3b, 0x150, 0x1c] {
        key(&mut d, scan);
    }
    settle(&mut d);
    assert_eq!((ui(&d).sheet, ui(&d).focus), (Sheet::Visuals, 3));
    dump(&captures, "open", 1240, menu(&d).panel.pixels())?;

    // Check both keyboard shortcuts, the help area, the three-button bar,
    // the classic sheet's credits, a gamepad X and its held-button guard.
    for scan in [0x3e, 0x2d] {
        key(&mut d, scan);
        assert_eq!((ui(&d).sheet, ui(&d).focus), (Sheet::Packs, 3));
        key(&mut d, 0x150);
        key(&mut d, 0x1c);
        assert_eq!(ui(&d).sheet, Sheet::Credits);
        key(&mut d, 0x01);
        assert_eq!((ui(&d).sheet, ui(&d).focus), (Sheet::Packs, 4));
        key(&mut d, 0x01);
        assert_eq!((ui(&d).sheet, ui(&d).focus), (Sheet::Visuals, 3));
    }
    let tap = |d: &mut Displays, x, y| {
        let pt = point(d.views[0].as_ref().unwrap(), x, y);
        click(d, 0, pt);
    };
    for (x, y) in [(125, 176), (100, 141)] {
        tap(&mut d, x, y);
        assert_eq!((ui(&d).sheet, ui(&d).focus), (Sheet::Packs, 3));
        tap(&mut d, 210, 176);
        assert_eq!(ui(&d).sheet, Sheet::Visuals);
    }
    for bits in [0, 0x4000, 0x4000] {
        assert!(pad(&mut d, &machine, bits));
    }
    assert_eq!(ui(&d).sheet, Sheet::Packs);
    for bits in [0, 0x2000, 0] {
        assert!(pad(&mut d, &machine, bits));
    }
    assert_eq!(ui(&d).sheet, Sheet::Visuals);
    tap(&mut d, 146, 106);
    assert_eq!(ui(&d).sheet, Sheet::Credits);
    tap(&mut d, 210, 176);
    assert_eq!(ui(&d).focus, 5);
    key(&mut d, 0x150);
    inject(
        &mut d,
        |_| panic!("unexpected picker"),
        || Err(io::Error::other("no browser")),
    );
    assert!(ui(&d).browser_error && ui(&d).focus == 3);
    inject(&mut d, |_| panic!("unexpected picker"), || Ok(()));
    d.focus(false);
    d.focus(true);
    settle(&mut d);
    assert_eq!((ui(&d).state.phase, ui(&d).focus), (Phase::Idle, 4));
    dump(&captures, "zip", 1240, menu(&d).panel.pixels())?;
    let no_launch = || panic!("unexpected browser request");
    inject(
        &mut d,
        |kind| {
            assert_eq!(kind, ArtFile::Zip);
            Ok(None)
        },
        no_launch,
    );
    assert_eq!(ui(&d).state.phase, Phase::Idle);
    inject(
        &mut d,
        |_| Err(io::ErrorKind::PermissionDenied.into()),
        no_launch,
    );
    assert!(ui(&d).file_error);

    // Keep the 64 percent comparison deterministic on fast and slow hosts.
    let mut progress = Menu::new(Snapshot {
        phase: Phase::Importing,
        percent: 64,
        ..Snapshot::default()
    });
    progress.progress();
    let mut panel = Panel::new(&machine).unwrap();
    progress.draw(&mut panel, false, false, |_| None);
    dump(&captures, "busy", 1240, panel.pixels())?;
    progress.refresh(Snapshot {
        phase: Phase::InvalidZip,
        ..progress.state
    });
    progress.draw(&mut panel, false, false, |_| None);
    dump(&captures, "error", 1240, panel.pixels())?;

    let file = ArtFile::Zip.open(&marker)?;
    inject(
        &mut d,
        |kind| {
            assert_eq!(kind, ArtFile::Zip);
            Ok(Some(file))
        },
        no_launch,
    );
    wait(&mut d, |m| m.state.phase != Phase::Importing);
    assert_eq!(ui(&d).state.phase, Phase::Imported);
    assert_eq!((ui(&d).sheet, ui(&d).focus), (Sheet::Visuals, 1));
    assert_eq!((ui(&d).faces, ui(&d).sprites), (2, true));
    dump(&captures, "done", 1240, menu(&d).panel.pixels())?;
    assert!(ui(&d).state.credit_lines > 0);
    assert_eq!(
        (machine.frames(), machine.cycles(), machine.revision()),
        (0, 0, 0)
    );
    tap(&mut d, 60, 176);
    assert_eq!(ui(&d).sheet, Sheet::Main);
    key(&mut d, 0x01);
    settle(&mut d);
    assert!(!d.paused());
    d.step(&mut machine, Instant::now())?;
    assert_eq!(machine.frames(), 1);
    assert!(menu(&d).visuals.drawing.is_some());
    d.prepare(&machine, sandbox.path())?;
    assert_eq!((ui(&d).faces, ui(&d).sprites), (2, true));
    Ok(())
}
