//! Private, fresh-machine campaign. No saves, controller polling or audio.
use super::*;
use sky_nds::video::diamond::Mode as State;
use std::{io::Write, path::Path};

fn state(d: &Displays) -> Option<State> {
    d.moves.as_ref()?.overlay.map(|o| o.display.mode)
}

fn tick(d: &mut Displays, machine: &mut Machine, now: &mut Instant) -> Result<()> {
    d.step(machine, *now)?;
    *now += Duration::from_millis(100);
    d.draw_at(machine.screens(), *now)
}

fn check(d: &Displays, machine: &Machine, name: &str) -> Result<()> {
    let mut changed = 0;
    let mut bars = 0;
    let journal = sky_nds::machine::shortcuts::journal(machine);
    for (index, v) in d.views.iter().enumerate() {
        let Some(v) = v else { continue };
        let (w, h) = v.size;
        // Each of the three learned moves must retain both horizontal
        // strokes of both P glyphs after downsampling to a client pixel.
        bars += v
            .painter
            .pixels()
            .chunks_exact(w as usize)
            .flat_map(|row| row.split(|&color| color != 0xff44_efe6))
            .filter(|stroke| stroke.len() >= 3)
            .count();
        let mut plain = Painter::new(w, h)?;
        plain.draw(v.layout, machine.screens())?;
        for (i, (a, b)) in v.painter.pixels().iter().zip(plain.pixels()).enumerate() {
            if a != b {
                let pt = ((i % w as usize) as i32, (i / w as usize) as i32);
                let (role, (x, y)) = v.layout.hit(pt).expect("changed footer or gutter");
                if name == "small" {
                    assert_eq!(role, Role::Main);
                } else {
                    assert_eq!(role, Role::Info);
                    assert!(x > 140, "changed combat area at {name}");
                    assert!(y > 8, "overlaid HP");
                    assert!(!journal || y < 130, "overlaid log at {name}");
                }
                changed += 1;
            }
        }
        // Optional top-down BGRA dump, with the client's dimensions in the file name.
        if let Some(dir) = env::var_os("SKY_MOVES_CAPTURE_DIR") {
            let path = Path::new(&dir).join(format!("{name}-{index}-{w}x{h}.bgra"));
            let mut out = std::io::BufWriter::new(fs::File::create_new(path)?);
            for p in v.painter.pixels() {
                out.write_all(&p.to_le_bytes())?;
            }
            out.flush()?;
        }
    }
    assert!(changed > 0, "missing overlay on {name}");
    if state(d) == Some(State::Open) {
        assert_eq!(bars, 12, "incomplete PP caption on {name}");
    }
    println!(
        "{name}: frame={} changed={changed} journal={journal}",
        machine.frames()
    );
    Ok(())
}

fn measure(d: &mut Displays, machine: &Machine, now: Instant) -> Result<()> {
    let view = d.views[0].as_ref().unwrap();
    let mut painter = Painter::new(view.size.0, view.size.1)?;
    for enabled in [false, true] {
        let mut us = [0; 100];
        for sample in &mut us {
            let start = Instant::now();
            painter.draw(view.layout, machine.screens())?;
            if enabled {
                d.moves.as_mut().unwrap().draw(&mut painter, now);
            }
            std::hint::black_box(painter.pixels());
            *sample = start.elapsed().as_micros();
        }
        us.sort_unstable();
        println!(
            "composition_us overlay={enabled} p50={} p95={}",
            us[49], us[94]
        );
    }
    Ok(())
}

pub(in crate::session) fn start(at: usize) -> Result<(Machine, Displays)> {
    let cartridge = Cartridge::open(
        Path::new(&env::var_os("SKY_MENU_IMAGE").ok_or("missing image")?),
        &env::var("SKY_MENU_SHA")?,
    )?;
    let mut machine = Machine::new(cartridge);
    let mut d = Displays::new(false)?;
    d.focus(true);
    let input = menu::load_inputs("SKY_NORMAL_INPUTS", 70050, 4095)?;
    for sample in input.into_iter().take(at) {
        machine.frame(sample.buttons, sample.point, false)?;
    }
    Ok((machine, d))
}

#[test]
#[ignore = "explicit private EU image and normal commands, hidden windows only"]
fn private_floor_shortcuts() -> Result<()> {
    let (mut machine, mut d) = start(28276)?;
    let mut now = Instant::now();
    for _ in 0..180 {
        tick(&mut d, &mut machine, &mut now)?;
        if state(&d) == Some(State::Hint) {
            break;
        }
    }
    assert_eq!(state(&d), Some(State::Hint));
    assert!(!sky_nds::machine::shortcuts::journal(&machine));
    check(&d, &machine, "reminder")?;
    let scene = machine.peek::<true>(0x0235_4138, 4).unwrap();
    let pp = |m: &Machine| m.peek::<true>(scene + 0x7f4 + 0x124 + 6, 1).unwrap();
    let before = pp(&machine);
    for event in [Phase::Down((961, 359)), Phase::Up((961, 359))] {
        d.input(0, Event::Mouse(event));
    }
    tick(&mut d, &mut machine, &mut now)?;
    assert_eq!(state(&d), Some(State::Open));
    check(&d, &machine, "floor")?;
    measure(&mut d, &machine, now)?;
    // Swapping the screens discards a pending click and its old token.
    d.input(0, Event::Mouse(Phase::Down((968, 312))));
    d.swapped = true;
    d.refresh()?;
    d.input(0, Event::Mouse(Phase::Up((968, 312))));
    tick(&mut d, &mut machine, &mut now)?;
    assert_eq!(state(&d), None);
    assert_eq!(pp(&machine), before);
    d.input(0, Event::Key(0x36 << 16, true));
    tick(&mut d, &mut machine, &mut now)?;
    assert_eq!(state(&d), Some(State::Open));
    for event in [Phase::Down((456, 312)), Phase::Up((456, 312))] {
        d.input(0, Event::Mouse(event));
    }
    tick(&mut d, &mut machine, &mut now)?;
    assert_eq!(state(&d), Some(State::Selected(0)));
    for _ in 0..180 {
        tick(&mut d, &mut machine, &mut now)?;
        if pp(&machine) < before {
            break;
        }
    }
    assert_eq!(pp(&machine) + 1, before);
    Ok(())
}

#[test]
#[ignore = "explicit private EU image and normal commands, hidden windows only"]
fn private_beach_shortcuts() -> Result<()> {
    let (mut machine, mut d) = start(38380)?;
    let mut now = Instant::now();
    tick(&mut d, &mut machine, &mut now)?;
    assert_eq!(state(&d), None);
    let scene = machine.peek::<true>(0x0235_4138, 4).unwrap();
    let turn = |m: &Machine| m.peek::<true>(scene + 0x780, 2).unwrap();
    let pp = |m: &Machine| m.peek::<true>(scene + 0x7f4 + 0x124 + 6, 1).unwrap();
    let before = (turn(&machine), pp(&machine));
    assert!(sky_nds::machine::shortcuts::journal(&machine));
    // Keep the passive message intact. A drag off a slot invalidates the
    // click even when it returns to the same button on release.
    d.input(0, Event::Key(0x2a << 16, true));
    tick(&mut d, &mut machine, &mut now)?;
    assert_eq!(state(&d), Some(State::Open));
    check(&d, &machine, "click")?;
    for event in [
        Phase::Down((968, 83)),
        Phase::Move((844, 83)),
        Phase::Up((968, 83)),
    ] {
        d.input(0, Event::Mouse(event));
    }
    tick(&mut d, &mut machine, &mut now)?;
    assert_eq!(state(&d), Some(State::Open));
    for event in [Phase::Down((844, 83)), Phase::Up((844, 83))] {
        d.input(0, Event::Mouse(event));
    }
    tick(&mut d, &mut machine, &mut now)?;
    assert_eq!(state(&d), Some(State::Refused(3)));
    d.input(0, Event::Key(1 << 16, true));
    tick(&mut d, &mut machine, &mut now)?;
    assert_eq!(state(&d), None);
    d.input(0, Event::Key(1 << 16, false));
    d.input(0, Event::Key(0x2a << 16, false));
    for (name, mode, swapped, scale) in [
        ("keys", Mode::Landscape, false, 2),
        ("small", Mode::Landscape, true, 1),
        ("vertical", Mode::Vertical, false, 2),
        ("inverted", Mode::Vertical, true, 2),
        ("split", Mode::Detached, false, 2),
        ("other", Mode::Detached, true, 2),
    ] {
        d.swapped = swapped;
        d.configure(mode, scale)?;
        d.input(0, Event::Key(0x2a << 16, true));
        tick(&mut d, &mut machine, &mut now)?;
        assert_eq!(state(&d), Some(State::Open));
        check(&d, &machine, name)?;
        let position = |m: &Machine| m.peek::<true>(scene + 0x12dcc + 4, 4).unwrap();
        let direction = |m: &Machine| m.peek::<true>(scene + 0x7f4 + 0x4c, 1).unwrap();
        let pose = (position(&machine), direction(&machine));
        d.input(0, Event::Key(0x14b << 16, true));
        tick(&mut d, &mut machine, &mut now)?;
        assert_eq!((position(&machine), direction(&machine)), pose);
        d.input(0, Event::Key(0x2a << 16, false));
        tick(&mut d, &mut machine, &mut now)?;
        assert_eq!(state(&d), None);
        d.input(0, Event::Key(0x14b << 16, false));
    }
    d.swapped = false;
    d.configure(Mode::Landscape, 2)?;
    d.inputs.pad_rt(0, Some((0, 0, 0, 0)));
    d.inputs.pad_rt(0, Some((0, 0, 0, 220)));
    tick(&mut d, &mut machine, &mut now)?;
    assert_eq!(state(&d), Some(State::Open));
    check(&d, &machine, "pad")?;
    d.inputs.pad_rt(0, Some((0x8000, 0, 0, 220)));
    tick(&mut d, &mut machine, &mut now)?;
    assert_eq!(state(&d), Some(State::Refused(3)));
    d.focus(false);
    d.focus(true);
    tick(&mut d, &mut machine, &mut now)?;
    assert_eq!(state(&d), None);
    assert_eq!((turn(&machine), pp(&machine)), before);
    d.input(0, Event::Key(0x2a << 16, true));
    d.input(0, Event::Key(2 << 16, true));
    tick(&mut d, &mut machine, &mut now)?;
    assert_eq!(state(&d), Some(State::Selected(0)));
    check(&d, &machine, "chosen")?;
    for _ in 0..240 {
        tick(&mut d, &mut machine, &mut now)?;
        if pp(&machine) < before.1 {
            break;
        }
    }
    assert_eq!(pp(&machine) + 1, before.1);
    Ok(())
}
