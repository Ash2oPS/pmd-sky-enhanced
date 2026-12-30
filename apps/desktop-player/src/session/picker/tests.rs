//! Verifies the worker and both native surfaces using a hidden window.
//! No host keyboard injection, audio, live controller or user profile.
use super::*;
use sky_core::input::Phase;
use sky_nds::selection::{SLEEP_HEIGHT, SLEEP_Y};
use std::time::Duration;

#[test]
#[ignore = "verified EU image, temporary empty profile, no account or network"]
fn private_windows_updates() -> Result<()> {
    use sky_nds::{
        boot::Cartridge,
        selection::{Update, UpdateCommand, UpdateState},
    };
    use std::{env, fs};
    let target = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target")
        .canonicalize()?;
    let dir = tempfile::tempdir_in(&target)?;
    let output = tempfile::Builder::new()
        .prefix("update-desktop-qa-")
        .tempdir_in(&target)?
        .keep();
    println!("Desktop update captures: {}", output.display());
    let mut machine = Machine::new(Cartridge::open(
        Path::new(&env::var_os("SKY_MENU_IMAGE").ok_or("missing EU image")?),
        &env::var("SKY_MENU_SHA")?,
    )?);
    let mut frame = Frame::new(dir.path(), dir.path(), &machine);
    let mut inputs = InputState::default();
    let area = Arrangement::Single.fit(1920, 1080, false).first;
    let mut update = Update {
        current: sky_desktop::release()["version"].as_str().unwrap().into(),
        version: "0.1.1".into(),
        notes: [
            "Sauvegarde automatique en donjon.".into(),
            "Reprise au début de l'étage.".into(),
        ],
        state: UpdateState::Available,
        percent: 0,
    };
    frame.menu.set_update(update.clone());
    let mut client = None;
    for (i, key) in [112, 13, 13, 27, 27].into_iter().enumerate() {
        if i == 3 {
            update.percent = 62;
            update.state = UpdateState::Downloading;
            update.notes[1] = "Une très longue ligne de notes. ".repeat(30);
            frame.menu.set_update(update.clone());
        }
        assert!(frame.draw(&machine));
        Client::render(
            &frame,
            Arrangement::Single,
            false,
            (1920, 1080 + FOOTER_HEIGHT),
            &mut client,
        )?;
        let pixels = client.as_ref().unwrap().painter.pixels();
        assert_eq!(&pixels[..TOP_WIDTH * HEIGHT], &frame.top);
        fs::write(
            output.join(format!("{i}.bgra")),
            pixels
                .iter()
                .flat_map(|p| p.to_le_bytes())
                .collect::<Vec<_>>(),
        )?;
        let cmd = inputs.input(Event::MenuKey(key), area, &mut frame).unwrap();
        assert!(matches!(frame.input(cmd, &mut machine), Outcome::Stay));
        if i == 2 {
            assert_eq!(
                frame.menu.take_update_command(),
                Some(UpdateCommand::Download)
            );
        }
    }
    assert!(!frame.menu.in_options());
    assert_eq!((machine.frames(), machine.cycles()), (0, 0));
    Ok(())
}

#[test]
fn sheet_ramp_uses_the_host_clock_without_a_flash_on_immediate_confirmation() {
    let step = |ms| opacity(Duration::from_millis(ms));
    let at_open = ramp_value(199, true, step(0));
    let midway = ramp_value(199, true, step(55));
    assert_eq!(at_open, 199);
    assert!((200..255).contains(&midway));
    assert_eq!(ramp_value(199, true, step(110)), 255);
    assert_eq!(ramp_value(midway, false, step(0)), midway);
    assert!(ramp_value(midway, false, step(55)) < midway);
    assert_eq!(ramp_value(midway, false, step(110)), 0);
}

fn sleep_cycle(frame: &mut Frame) {
    let start = Instant::now();
    let top = frame.top.clone();
    let bottom = frame.bottom.clone();
    let mut advance = |ms, active| {
        frame.sleep.advance(
            &frame.menu,
            start + Duration::from_millis(ms),
            active,
            frame.single,
            &mut frame.top,
            &mut frame.bottom,
        )
    };
    assert!(!advance(0, true));
    assert!(!advance(500, true));
    assert!(advance(501, true));
    assert!(!advance(600, false));
    assert!(!advance(30_000, true));
    assert!(!advance(30_584, true));
    let (a, b) = if frame.single {
        assert!(bottom == frame.bottom);
        (&top, &frame.top)
    } else {
        assert!(top == frame.top);
        (&bottom, &frame.bottom)
    };
    let width = if frame.single {
        TOP_WIDTH
    } else {
        BOTTOM_WIDTH
    };
    let mut count = 0;
    for (i, (x, y)) in a.iter().zip(b).enumerate() {
        if x != y {
            let offset = (width - BOTTOM_WIDTH) / 2;
            assert!((SLEEP_Y..SLEEP_Y + SLEEP_HEIGHT).contains(&(i / width)));
            assert!((offset..offset + BOTTOM_WIDTH).contains(&(i % width)));
            count += 1;
        }
    }
    assert!(count > 0);
    assert!(frame.sleep.advance(
        &frame.menu,
        start + Duration::from_millis(30585),
        true,
        frame.single,
        &mut frame.top,
        &mut frame.bottom
    ));
    assert!(top == frame.top && bottom == frame.bottom);
}

fn portrait_change(frame: &mut Frame, machine: &Machine) {
    let start = Instant::now();
    let before = frame.top.clone();
    let lower = frame.bottom.clone();
    let step = |f: &mut Frame, ms| {
        f.faces
            .advance(&f.menu, start + Duration::from_millis(ms), true, &mut f.top)
    };
    assert!(!step(frame, 0));
    assert!(!step(frame, 551));
    assert!(frame.top == before);
    assert!(step(frame, 552));
    let pose = frame.menu.smile().unwrap();
    let mut expected = before.clone();
    for (dy, src) in pose.pixels.chunks_exact(pose.width).enumerate() {
        let at = (pose.y + dy) * TOP_WIDTH + pose.x;
        expected[at..at + pose.width].copy_from_slice(src);
    }
    assert!(expected != before && frame.top == expected && frame.bottom == lower);
    assert!(!step(frame, 1104));
    assert!(frame.top == expected);
    assert!(frame.draw(machine));
    assert!(step(frame, 1105));
    assert!(frame.top == expected);
}

#[test]
#[ignore = "verified EU image and normal prologue save on a new temporary profile"]
fn private_windows_sleep_and_pointer() -> Result<()> {
    use sky_nds::{boot::Cartridge, storage};
    use std::{env, fs, path::PathBuf};
    let input = |key| {
        env::var_os(key)
            .map(PathBuf::from)
            .ok_or("missing lab input")
    };
    let target = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target")
        .canonicalize()?;
    let dir = tempfile::tempdir_in(&target)?;
    let path = input("SKY_NORMAL_SAVE")?.canonicalize()?;
    assert!(
        path.starts_with(target)
            && path
                .ends_with("qa-slot/profiles/local/saves/normal1/g00000000000000000001/save.sav")
    );
    let save = storage::check_trial(&path)?;
    let mut m = Machine::new(Cartridge::open(
        &input("SKY_MENU_IMAGE")?,
        &env::var("SKY_MENU_SHA")?,
    )?);
    fs::write(dir.path().join("trial.sav"), save.raw())?;
    let mut frame = Frame::new(dir.path(), dir.path(), &m);
    assert!(frame.draw(&m));
    assert_eq!(frame.menu.sleep_ms(), Some([501, 585]));
    sleep_cycle(&mut frame);
    portrait_change(&mut frame, &m);
    frame.single = true;
    assert!(frame.draw(&m));
    assert!(frame.menu.sleep_ms().is_none());
    let mut events = InputState::default();
    let area = Arrangement::Single.fit(1920, 1080, false).first;
    let at = (1390, 780);
    let mouse = |phase| Event::Mouse(phase);
    events.input(mouse(Phase::Down(at)), area, &mut frame);
    events.input(mouse(Phase::Move((724, 781))), area, &mut frame);
    assert!(
        events
            .input(mouse(Phase::Up(at)), area, &mut frame)
            .is_none()
    );
    events.input(mouse(Phase::Down(at)), area, &mut frame);
    let detail = events
        .input(mouse(Phase::Up(at)), area, &mut frame)
        .unwrap();
    assert!(matches!(frame.input(detail, &mut m), Outcome::Stay));
    assert!(frame.draw(&m));
    sleep_cycle(&mut frame);
    frame.single = false;
    assert!(frame.draw(&m));
    assert!(frame.menu.target(1390, 780).is_none());
    assert_eq!((m.frames(), m.cycles(), m.revision()), (0, 0, 0));
    assert!(!dir.path().join("profiles").exists());
    assert!(fs::read(dir.path().join("trial.sav"))? == save.raw());
    Ok(())
}

fn receive(rx: &Receiver<Reply>) -> Box<Frame> {
    let Reply::Drawn(frame) = rx.recv_timeout(Duration::from_secs(30)).unwrap() else {
        panic!("premature session launch")
    };
    frame
}

pub(in crate::session) fn test_launch(home: &Path, machine: &mut Machine) -> Result<NativeStore> {
    let window = Window::new(false)?;
    let writer = thread::scope(|s| -> Result<_> {
        let (send, requests) = mpsc::sync_channel(1);
        let (post, replies) = mpsc::sync_channel(1);
        s.spawn(|| engine(home, machine, requests, post, None, home));
        let frame = receive(&replies);
        let mut client = None;
        for layout in [Arrangement::Stacked, Arrangement::Pair] {
            window.fit(layout.size(), 1, None)?;
            let size = window.size().ok_or("no client")?;
            Client::render(&frame, layout, false, size, &mut client)?;
            let view = client.as_ref().unwrap();
            window.present(size, view.painter.pixels())?;
            assert!(!window.active());
        }
        let area = client.unwrap().layout.first;
        let mut input = InputState::default();
        let mut frame = frame;
        let point = (
            area.left as i32 + area.width as i32 / 4,
            area.top as i32 + area.height as i32 / 2,
        );
        // A release after resize, lost focus or an abandoned contact must
        // never launch a session. The real confirmation is a fresh key.
        input.input(Event::Mouse(Phase::Down(point)), area, &mut frame);
        input.cancel();
        assert!(
            input
                .input(Event::Mouse(Phase::Up(point)), area, &mut frame)
                .is_none()
        );
        let next = input.input(Event::MenuKey(13), area, &mut frame);
        assert!(matches!(next, Some(Input::Confirm)));
        send.send(Request { frame, input: next })
            .map_err(|_| "worker stopped")?;
        let Reply::Exit(Some(store)) = replies.recv_timeout(Duration::from_secs(30))? else {
            return Err("wrong selector outcome".into());
        };
        Ok(store)
    })?;
    assert_eq!((machine.frames(), machine.cycles()), (0, 0));
    Ok(writer)
}
