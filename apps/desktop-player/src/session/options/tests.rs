//! No foreground window, input injection, host audio or real slot.
use super::*;
use crate::session::{
    Mode,
    tests::{load_inputs, start},
};
use sky_core::input::Role;
use sky_desktop::controls::Sample;
use std::{env, time::Duration};

#[test]
fn preference_is_opt_in_bounded_and_never_uses_a_stale_temporary_file() -> Result<()> {
    let root = tempfile::tempdir()?;
    let path = root.path().join("desktop-options.v1");
    assert!(!read(&path));
    fs::write(&path, [LIVE, b"0"].concat())?;
    assert!(!read(&path));
    save(&path, true)?;
    assert!(read(&path));
    let stale = path.with_extension(format!("pending-{}", std::process::id()));
    fs::write(&stale, b"another writer")?;
    assert!(save(&path, false).is_err());
    assert_eq!(fs::read(&stale)?, b"another writer");
    assert!(read(&path));
    fs::remove_file(stale)?;
    save(&path, false)?;
    assert_eq!(fs::read(&path)?, CLASSIC);
    assert!(!read(&path));
    Ok(())
}

#[test]
fn pause_fade_changes_direction_from_the_last_painted_opacity() {
    let start = Instant::now();
    let open = Fade {
        start,
        from: 0,
        opening: true,
    };
    let now = start + Duration::from_millis(32);
    let from = open.alpha(now);
    assert_eq!(open.alpha(start), 0);
    assert!((1..255).contains(&from));
    assert_eq!(open.alpha(start + Duration::from_millis(95)), 255);
    let close = Fade {
        start: now,
        from,
        opening: false,
    };
    assert_eq!(close.alpha(now), from);
    assert_eq!(close.alpha(now + Duration::from_millis(85)), 0);
}

pub(super) fn menu(d: &Displays) -> &Options {
    d.options.as_ref().unwrap()
}

pub(super) fn key(d: &mut Displays, scan: isize) {
    for down in [true, false] {
        d.input(0, Event::Key(scan << 16, down));
    }
}

pub(super) fn settle(d: &mut Displays) {
    d.update_options(Instant::now() + Duration::from_millis(180));
}

pub(super) fn point(v: &View, x: i32, y: i32) -> (i32, i32) {
    let area = v.layout.viewport(Role::Main).unwrap();
    let s = i32::from(area.scale);
    (i32::from(area.left) + x * s, i32::from(area.top) + y * s)
}

pub(super) fn click(d: &mut Displays, index: usize, pt: (i32, i32)) {
    for phase in [Phase::Down(pt), Phase::Up(pt)] {
        d.input(index, Event::Mouse(phase));
    }
}

pub(super) fn output(key: &str) -> Result<PathBuf> {
    let dir = PathBuf::from(env::var_os(key).ok_or("missing output")?);
    let project = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    assert!(
        dir.parent()
            .unwrap()
            .canonicalize()?
            .starts_with(project.join("target"))
    );
    fs::create_dir(&dir)?;
    Ok(dir)
}

pub(super) fn dump(dir: &Path, label: &str, w: usize, data: &[u32]) -> Result<()> {
    let h = data.len() / w;
    let mut file = fs::File::create_new(dir.join(format!("{label}-{w}x{h}.bgra")))?;
    let mut row = vec![0; 4 * w];
    for line in data.chunks_exact(w) {
        for (dst, pixel) in row.as_chunks_mut::<4>().0.iter_mut().zip(line) {
            *dst = pixel.to_le_bytes();
        }
        file.write_all(&row)?;
    }
    Ok(())
}

#[test]
#[ignore = "verified EU image, normal inputs and new private output under target"]
fn private_options_host() -> Result<()> {
    let dir = output("SKY_DESKTOP_OPTIONS")?;
    let root = tempfile::tempdir()?;
    let (mut machine, mut d) = start(0)?;
    d.prepare(&machine, root.path())?;
    assert!(!d.active());
    assert!(!d.paused() && !menu(&d).applied);
    d.input(0, Event::Key(0x1c << 16, true));
    key(&mut d, 0x3b);
    settle(&mut d);
    assert!(d.paused() && menu(&d).alpha == 255);
    assert_eq!(d.inputs.sample(), Sample::default());
    dump(&dir, "classic", 1240, menu(&d).panel.pixels())?;
    key(&mut d, 0x14d);
    d.input(0, Event::Key(0x14d << 16 | 1 << 30, true));
    d.input(0, Event::Key(0x1c << 16 | 1 << 30, true));
    assert!(menu(&d).draft && !menu(&d).applied);
    dump(&dir, "live", 1240, menu(&d).panel.pixels())?;
    let panel = menu(&d).panel.pixels().as_ptr();
    key(&mut d, 0x01);
    settle(&mut d);
    assert!(!d.paused() && !menu(&d).applied);
    assert!(!menu(&d).path.exists());
    for mode in [Mode::Landscape, Mode::Vertical, Mode::Detached] {
        for scale in [1, 2] {
            for swapped in [false, true] {
                d.swapped = swapped;
                d.configure(mode, scale)?;
                let i = usize::from(mode == Mode::Detached && swapped);
                let v = d.views[i].as_ref().unwrap();
                let change = point(v, 222, 93);
                let apply = point(v, 68, 176);
                let cancel = point(v, 184, 176);
                let status = point(v, 220, 43);
                let open = (21, i32::from(v.size.1) - 12);
                d.input(i, Event::Mouse(Phase::Down(open)));
                d.focus(false);
                d.focus(true);
                d.input(i, Event::Mouse(Phase::Up(open)));
                assert!(!d.paused());
                click(&mut d, i, open);
                settle(&mut d);
                assert!(d.paused() && !menu(&d).draft);
                click(&mut d, i, status);
                assert!(!menu(&d).draft);
                click(&mut d, i, change);
                assert!(menu(&d).draft);
                assert_eq!(menu(&d).panel.pixels().as_ptr(), panel);
                if mode == Mode::Detached {
                    let hidden = d.views[i].take();
                    d.input(1 - i, Event::Key(0x1c << 16, true));
                    d.views[i] = hidden;
                    assert!(!menu(&d).applied);
                }
                d.draw(machine.screens())?;
                for (j, view) in d.views.iter().enumerate() {
                    if let Some(view) = view {
                        let label = format!("{mode:?}-{scale}-{swapped}-{j}");
                        let mut plain = Painter::new(view.size.0, view.size.1)?;
                        plain.draw(view.layout, machine.screens())?;
                        let w = usize::from(view.size.0);
                        let mut changed = 0;
                        for (offset, (&a, &b)) in
                            view.painter.pixels().iter().zip(plain.pixels()).enumerate()
                        {
                            if a != b {
                                assert_eq!(
                                    view.layout
                                        .hit(((offset % w) as i32, (offset / w) as i32))
                                        .unwrap()
                                        .0,
                                    Role::Main
                                );
                                changed += 1;
                            }
                        }
                        assert_eq!(changed != 0, i == j);
                        dump(&dir, &label, w, view.painter.pixels())?;
                    }
                }
                for phase in [Phase::Down(apply), Phase::Move(cancel), Phase::Up(apply)] {
                    d.input(i, Event::Mouse(phase));
                }
                assert!(d.paused() && !menu(&d).applied);
                d.input(i, Event::Mouse(Phase::Down(apply)));
                d.swapped = !swapped;
                d.refresh()?;
                d.input(i, Event::Mouse(Phase::Up(apply)));
                assert!(!menu(&d).applied);
                d.swapped = swapped;
                d.refresh()?;
                click(&mut d, i, cancel);
                settle(&mut d);
                assert!(!d.paused() && !menu(&d).applied);
                assert_eq!(d.inputs.sample(), Sample::default());
            }
        }
    }
    key(&mut d, 0x3b);
    key(&mut d, 0x14b);
    key(&mut d, 0x1c);
    settle(&mut d);
    assert!(menu(&d).applied && !d.paused());
    d.prepare(&machine, root.path())?;
    assert!(menu(&d).applied);
    let fault = tempfile::tempdir()?;
    d.prepare(&machine, fault.path())?;
    fs::create_dir(&menu(&d).path)?;
    for scan in [0x3b, 0x14d, 0x1c] {
        key(&mut d, scan)
    }
    assert!(menu(&d).failed && d.paused() && !menu(&d).applied);
    dump(&dir, "readonly", 1240, menu(&d).panel.pixels())?;
    key(&mut d, 0x1c);
    settle(&mut d);
    assert!(!d.paused() && menu(&d).applied && menu(&d).path.is_dir());
    assert_eq!((machine.frames(), machine.revision()), (0, 0));

    // Load the preference before boot. Cancelling a change at the native
    // title screen must not turn into a second Back and exit to the picker.
    d.swapped = false;
    d.configure(Mode::Landscape, 2)?;
    d.prepare(&machine, root.path())?;
    assert!(menu(&d).applied);
    for sample in load_inputs("SKY_NORMAL_INPUTS", 70050, 4095)?
        .into_iter()
        .take(1180)
    {
        assert!(sample.buttons <= 1 && sample.point.is_none());
        d.input(0, Event::Key(0x1c << 16, sample.buttons == 1));
        d.step(&mut machine, Instant::now())?;
    }
    assert!(machine.at_main_menu());
    for scan in [0x3b, 0x14d, 0x01] {
        key(&mut d, scan);
    }
    settle(&mut d);
    assert!(!d.paused() && menu(&d).applied && !d.inputs.back_pressed());
    assert_eq!(d.inputs.sample(), Sample::default());
    d.step(&mut machine, Instant::now())?;
    assert!(machine.at_main_menu());
    assert_eq!(machine.revision(), 0);
    Ok(())
}

pub(super) fn pad(d: &mut Displays, m: &Machine, bits: u16) -> bool {
    d.inputs.pad(0, Some((bits, 0, 0)));
    d.pad_options(m, Instant::now())
}

#[test]
#[ignore = "verified EU image, normal inputs and hidden Windows views"]
fn private_options_dungeon() -> Result<()> {
    let root = tempfile::tempdir()?;
    let (mut m, mut d) = start(38380)?;
    d.prepare(&m, root.path())?;
    d.step(&mut m, Instant::now())?;
    assert!(d.moves.as_ref().unwrap().controller.in_dungeon(&m));
    let before = (m.frames(), m.cycles(), m.revision());
    assert!(!pad(&mut d, &m, 0));
    assert!(!pad(&mut d, &m, 0x40));
    assert!(pad(&mut d, &m, 0xc0 | 0x1000));
    settle(&mut d);
    for _ in 0..8 {
        assert!(pad(&mut d, &m, 0xc0 | 0x1000));
        assert!(menu(&d).fade.as_ref().unwrap().opening);
    }
    assert!(pad(&mut d, &m, 0));
    for _ in 0..8 {
        assert!(pad(&mut d, &m, 8));
        assert!(menu(&d).draft && !menu(&d).applied);
    }
    d.focus(false);
    d.focus(true);
    assert!(pad(&mut d, &m, 0x1000));
    assert!(!menu(&d).applied);
    assert!(pad(&mut d, &m, 0));
    assert!(pad(&mut d, &m, 0x1000));
    assert!(menu(&d).applied);
    // Disconnect before the closing fade ends. The session stays paused.
    d.inputs.pad(0, None);
    assert!(d.pad_options(&m, Instant::now()));
    settle(&mut d);
    assert!(d.paused());
    assert!(pad(&mut d, &m, 0));
    assert!(pad(&mut d, &m, 0x2000));
    settle(&mut d);
    assert!(!d.paused());
    assert!(!pad(&mut d, &m, 0x2000));
    assert_eq!(d.inputs.sample(), Sample::default());
    assert!(!pad(&mut d, &m, 0));
    // A real-time attack was sampled but not committed when the pad left.
    d.inputs.pad(0, Some((0x1000, 0, 0)));
    d.inputs.pad(0, None);
    assert!(d.pad_options(&m, Instant::now()));
    settle(&mut d);
    d.draw(m.screens())?;
    assert!(d.paused() && menu(&d).applied);
    assert_eq!(d.inputs.sample(), Sample::default());
    assert_eq!((m.frames(), m.cycles(), m.revision()), before);
    key(&mut d, 0x14b);
    key(&mut d, 0x1c);
    settle(&mut d);
    assert!(!d.paused() && !menu(&d).applied);
    d.inputs.pad(0, Some((0, 0, 0)));
    d.inputs.pad(0, Some((0x1000, 0, 0)));
    d.inputs.pad(0, None);
    assert!(!d.pad_options(&m, Instant::now()));
    assert_eq!(d.inputs.sample(), Sample::default());
    d.step(&mut m, Instant::now())?;
    assert_eq!(m.frames(), before.0 + 1);
    assert_eq!(m.revision(), 0);
    Ok(())
}

// All observations are private and read-only. Compare actor motion and PP
// independently of the floor clock, which can run on a different schedule.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Floor {
    positions: [Option<u32>; 20],
    pp: [[u32; 4]; 2],
}

fn floor(m: &Machine) -> Floor {
    let read = |addr, width| m.peek::<true>(addr, width).unwrap();
    let ptr = read(0x0235_4138, 4);
    assert_eq!(ptr, read(0x0235_413c, 4));
    Floor {
        positions: std::array::from_fn(|i| {
            let e = ptr + 0x12dcc + i as u32 * 184;
            (read(e, 4) == 1).then(|| read(e + 4, 4))
        }),
        pp: std::array::from_fn(|i| {
            std::array::from_fn(|j| {
                read(ptr + 0x7f4 + i as u32 * 0x240 + 0x124 + j as u32 * 8 + 6, 1)
            })
        }),
    }
}

fn show(d: &mut Displays, m: &Machine, dir: &Path, name: &str) -> Result<()> {
    d.draw_at(m.screens(), Instant::now() + Duration::from_millis(150))?;
    let v = d.views[0].as_ref().unwrap();
    dump(dir, name, usize::from(v.size.0), v.painter.pixels())
}

#[test]
#[ignore = "verified EU image, lab interruption, initial inputs and a fresh output directory"]
fn private_options_resume() -> Result<()> {
    use sky_nds::{boot::Cartridge, storage::check_trial, video::diamond::Mode as Overlay};
    let dir = output("SKY_DESKTOP_OPTIONS_SCENE")?;
    let root = tempfile::tempdir()?;
    let trial = PathBuf::from(env::var_os("SKY_CUT_SAVE").ok_or("missing lab save")?);
    let target = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target")
        .canonicalize()?;
    assert!(trial.canonicalize()?.starts_with(target));
    let image = check_trial(&trial)?;
    let game = Cartridge::open(
        Path::new(&env::var_os("SKY_MENU_IMAGE").ok_or("missing image")?),
        &env::var("SKY_MENU_SHA")?,
    )?;
    let mut m = Machine::new(game);
    assert!(m.load_save(image.raw()));
    let mut d = Displays::new(false)?;
    d.prepare(&m, root.path())?;
    d.focus(true);
    for sample in load_inputs("SKY_NATIVE_INPUTS", 2651, 4095)? {
        m.frame(sample.buttons, sample.point, false)?;
    }
    assert!(d.moves.as_ref().unwrap().controller.in_dungeon(&m));
    let revision = m.revision();
    d.step(&mut m, Instant::now())?;
    let before = floor(&m);
    // Start the tactical choice just before frame 2794. On this trial a
    // native idle prompt would otherwise replace the open diamond there.
    for _ in 0..100 {
        d.step(&mut m, Instant::now())?;
    }
    assert!(floor(&m) == before);
    key(&mut d, 0x3b);
    let opened = menu(&d).fade.as_ref().unwrap().start;
    for (ms, stage) in [(0, "before"), (40, "opening"), (95, "classic-scene")] {
        d.update_options(opened + Duration::from_millis(ms));
        show(&mut d, &m, &dir, stage)?;
    }
    let v = d.views[0].as_ref().unwrap();
    let change = point(v, 222, 93);
    let apply = point(v, 68, 176);
    click(&mut d, 0, change);
    show(&mut d, &m, &dir, "live-scene")?;
    click(&mut d, 0, apply);
    let closing = menu(&d).fade.as_ref().unwrap().start;
    for (ms, stage) in [(30, "closing"), (85, "closed")] {
        d.update_options(closing + Duration::from_millis(ms));
        show(&mut d, &m, &dir, stage)?;
    }
    assert!(!d.paused() && menu(&d).applied);
    assert_eq!(d.inputs.sample(), Sample::default());
    d.input(0, Event::Key(0x2a << 16, true));
    for _ in 0..120 {
        d.step(&mut m, Instant::now())?;
    }
    assert_eq!(
        d.moves.as_ref().unwrap().overlay.map(|o| o.display.mode),
        Some(Overlay::Open)
    );
    assert!(floor(&m) == before);
    show(&mut d, &m, &dir, "tactical")?;
    d.input(0, Event::Key(0x2a << 16, false));
    d.step(&mut m, Instant::now())?;
    assert!(d.moves.as_ref().unwrap().overlay.is_none());
    key(&mut d, 0x1e);
    for _ in 0..120 {
        d.step(&mut m, Instant::now())?;
    }
    assert!(floor(&m) == before);
    show(&mut d, &m, &dir, "native")?;
    key(&mut d, 0x01);
    let start = m.frames();
    let mut moved = false;
    for _ in 0..240 {
        d.step(&mut m, Instant::now())?;
        let next = floor(&m);
        assert_eq!(next.pp[0], before.pp[0]);
        assert!(next.positions[0] == before.positions[0]);
        if (1..20).any(
            |i| matches!((before.positions[i], next.positions[i]), (Some(a), Some(b)) if a != b),
        ) {
            moved = true;
            break;
        }
    }
    println!("movement after {} guest frames", m.frames() - start);
    show(&mut d, &m, &dir, "resumed")?;
    assert!(moved, "no autonomous actor moved");
    // Switch back even if an actor has already committed a movement.
    for scan in [0x3b, 0x14b, 0x1c] {
        key(&mut d, scan);
    }
    settle(&mut d);
    assert!(!d.paused() && !menu(&d).applied);
    for _ in 0..120 {
        d.step(&mut m, Instant::now())?;
    }
    let stopped = floor(&m);
    for _ in 0..180 {
        d.step(&mut m, Instant::now())?;
        assert!(floor(&m) == stopped);
    }
    // Re-enable from XInput, then choose a move in the very same session.
    // Confirming the sheet and holding RT + A must cost exactly one PP.
    assert!(!pad(&mut d, &m, 0));
    for buttons in [0xc0, 0, 4, 0, 0x1000] {
        assert!(pad(&mut d, &m, buttons));
    }
    settle(&mut d);
    assert!(!d.paused() && menu(&d).applied);
    assert!(!pad(&mut d, &m, 0));
    let press = |d: &mut Displays, m: &mut Machine, bits| -> Result<()> {
        d.inputs.pad_rt(0, Some((bits, 0, 0, 225)));
        assert!(!d.pad_options(m, Instant::now()));
        d.step(m, Instant::now())
    };
    press(&mut d, &mut m, 0)?;
    press(&mut d, &mut m, 0x8000)?;
    assert_eq!(
        d.moves.as_ref().unwrap().overlay.map(|o| o.display.mode),
        Some(Overlay::Refused(3))
    );
    for _ in 0..70 {
        press(&mut d, &mut m, 0)?;
        assert!(floor(&m) == stopped);
    }
    show(&mut d, &m, &dir, "gamepad")?;
    press(&mut d, &mut m, 0x1000)?;
    assert_eq!(
        d.moves.as_ref().unwrap().overlay.map(|o| o.display.mode),
        Some(Overlay::Selected(0))
    );
    for _ in 0..240 {
        press(&mut d, &mut m, 0x1000)?;
    }
    let mut expected = stopped.pp[0];
    expected[0] -= 1;
    assert_eq!(floor(&m).pp[0], expected);
    assert_eq!(m.revision(), revision);
    assert!(check_trial(&trial)?.raw() == image.raw());
    Ok(())
}
