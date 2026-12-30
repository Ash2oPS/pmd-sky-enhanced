use super::*;
mod attacks;
pub(super) use attacks::start;
mod desktop;
mod families;
mod menu;
pub(super) use menu::load_inputs;
use sky_core::input::{InputError, Phase};
use sky_desktop::controls::Sample;

fn combined(display: &Displays) -> &View {
    display.views[0].as_ref().unwrap()
}

fn contact(view: &View, role: Role) -> (i32, i32) {
    let pos = view.layout.viewport(role).unwrap();
    (
        i32::from(pos.left + 31 * pos.scale),
        i32::from(pos.top + 45 * pos.scale),
    )
}

#[test]
fn transition_is_bounded_in_both_directions() {
    assert_eq!(opacity(Duration::ZERO), 0);
    assert_eq!(opacity(Duration::from_millis(55)), 127);
    assert_eq!(opacity(Duration::from_millis(110)), 255);
    assert_eq!(opacity(Duration::MAX), 255);
}

#[test]
fn host_clock_and_hidden_presentation_follow_guest_deadlines() -> Result<()> {
    let mut display = Displays::new(false)?;
    let top = vec![0xffa0_3651; 256 * 192];
    let bottom = vec![0xff4b_78af; 256 * 192];
    let start = Instant::now();
    let wake = win::Wake::new();
    let mut pacer = Pacer::new(0);
    let mut late = Vec::with_capacity(90);
    let mut batches = 0;
    let mut rephased = 0;
    while late.len() < 90 {
        while win::next(&display.primary, display.secondary.as_ref()).is_some() {}
        let now = start.elapsed().as_nanos() as u64;
        assert!(now < 10_000_000_000);
        let pulse = pacer.poll(now);
        rephased += pulse.rephased;
        if pulse.steps == 0 {
            wake.wait(pulse.wait_ns);
            continue;
        }
        batches += 1;
        for _ in 0..pulse.steps {
            late.push(now.saturating_sub(pacer.reserved_ns().unwrap()) / 1000);
            assert!(pacer.commit());
        }
        display.draw((&top, &bottom))?;
    }
    late.sort_unstable();
    println!(
        "host periods={} batches={batches} elapsed_ms={} rephased={rephased} lateness_us p50={} p95={} max={}",
        late.len(),
        start.elapsed().as_millis(),
        late[44],
        late[85],
        late.last().unwrap()
    );
    Ok(())
}

#[test]
fn hidden_windows_keep_the_current_touch_target_and_cancel_stale_samples() -> Result<()> {
    let mut display = Displays::new(false)?;
    assert!(!display.active());
    display.inputs.focus(true);
    let expected = (31, 45);
    let top = vec![0xff00_55ee; 256 * 192];
    let bottom = vec![0xff99_3311; 256 * 192];
    for (mode, scale, swap) in [
        (Mode::Landscape, 2, false),
        (Mode::Landscape, 1, false),
        (Mode::Landscape, 1, true),
        (Mode::Vertical, 1, true),
        (Mode::Vertical, 1, false),
        (Mode::Detached, 1, false),
        (Mode::Detached, 1, true),
        (Mode::Landscape, 1, false),
        (Mode::Landscape, 2, false),
    ] {
        let old = combined(&display).token;
        display.swapped = swap;
        display.configure(mode, scale)?;
        let view = combined(&display);
        if view.token != old {
            assert_eq!(
                display.inputs.pointer(old, MOUSE, Phase::Down((4, 4))),
                Err(InputError::Stale)
            );
        }
        let target = usize::from(mode == Mode::Detached && !swap);
        let point = contact(display.views[target].as_ref().unwrap(), Role::Info);
        display.input(target, Event::Mouse(Phase::Down(point)));
        assert_eq!(display.inputs.sample().point, Some(expected));
        display.input(target, Event::Mouse(Phase::Up(point)));
        assert_eq!(display.inputs.sample().point, None);
        let other = usize::from(mode == Mode::Detached && swap);
        let point = contact(display.views[other].as_ref().unwrap(), Role::Main);
        display.input(other, Event::Mouse(Phase::Down(point)));
        assert_eq!(display.inputs.sample().point, None);
        display.input(other, Event::Mouse(Phase::Up(point)));
        let height = display.views[target].as_ref().unwrap().size.1;
        display.input(
            target,
            Event::Mouse(Phase::Down((10, i32::from(height) - 1))),
        );
        assert_eq!(display.inputs.sample(), Sample::default());
        let mut costs = [0u128; 60];
        for t in &mut costs {
            let start = Instant::now();
            display.draw((&top, &bottom))?;
            *t = start.elapsed().as_micros();
        }
        costs.sort_unstable();
        let size = combined(&display).size;
        println!(
            "mode={mode:?} swap={swap} size={size:?} outputs={} p50_us={} p95_us={} max_us={} over_budget={}",
            display.views.iter().flatten().count(),
            costs[29],
            costs[56],
            costs[59],
            costs.iter().filter(|&&t| t > 16666).count()
        );
        for v in display.views.iter().flatten() {
            for (role, color) in [(Role::Main, top[0]), (Role::Info, bottom[0])] {
                if let Some(at) = v.layout.viewport(role) {
                    let index = at.top as usize * v.size.0 as usize + at.left as usize;
                    assert_eq!(v.painter.pixels()[index], color);
                }
            }
        }
        display.input(0, Event::Key(0x1c << 16, true));
        display.inputs.focus(false);
        display.inputs.focus(true);
        assert_eq!(display.inputs.sample(), Sample::default());
    }
    assert!(display.secondary.is_none());
    Ok(())
}

#[test]
#[ignore = "explicit EU image and independent digest, hidden windows only"]
fn private_windows_follow_the_same_session_across_changes() -> Result<()> {
    let path = std::env::var_os("SKY_MENU_IMAGE").unwrap();
    let sha = std::env::var("SKY_MENU_SHA").unwrap();
    let mut machine = Machine::new(Cartridge::open(std::path::Path::new(&path), &sha)?);
    let mut display = Displays::new(false)?;
    display.inputs.focus(true);
    let mut total = Duration::ZERO;
    for i in 1u64..=1494 {
        match i {
            1181 => display.configure(Mode::Vertical, 1)?,
            1233 => display.configure(Mode::Detached, 1)?,
            1269 => {
                display.swapped = true;
                display.refresh()?;
            }
            1349 => display.configure(Mode::Landscape, 1)?,
            1450 => {
                display.swapped = false;
                display.configure(Mode::Landscape, 2)?;
            }
            _ => {}
        }
        let enter = (55..=891).contains(&i) && (i - 55) % 52 < 5 || (1279..=1282).contains(&i);
        let cancel = (1334..=1337).contains(&i) || (1442..=1446).contains(&i);
        display.input(0, Event::Key(0x1c << 16, enter));
        display.input(0, Event::Key(1 << 16, cancel));
        display.input(0, Event::Key(0x150 << 16, (1251..=1254).contains(&i)));
        if matches!(i, 1388 | 1393) {
            let view = combined(&display).layout.viewport(Role::Info).unwrap();
            let pt = (
                i32::from(view.left + 57 * view.scale),
                i32::from(view.top + 38 * view.scale),
            );
            display.input(
                0,
                Event::Mouse(if i == 1388 {
                    Phase::Down(pt)
                } else {
                    Phase::Up(pt)
                }),
            );
        }
        let render = i >= 1140;
        assert!(display.inputs.step(&mut machine, render)?.is_some());
        if render {
            let start = Instant::now();
            display.draw(machine.screens())?;
            total += start.elapsed();
        }
        if matches!(i, 1180 | 1268 | 1302 | 1348 | 1494) {
            let root = PathBuf::from(std::env::var_os("SKY_MENU_FRAMES").unwrap());
            let bytes = fs::read(root.join(format!("{i}.bmp")))?;
            assert_eq!(bytes.len(), 54 + 2 * 256 * 192 * 4);
            for (role, offset) in [(Role::Main, 0), (Role::Info, 256 * 192)] {
                let (v, at) = display
                    .views
                    .iter()
                    .flatten()
                    .find_map(|v| Some((v, v.layout.viewport(role)?)))
                    .unwrap();
                for y in 0..192 {
                    for x in 0..256 {
                        let j = 54 + 4 * (offset + y * 256 + x);
                        let expected = u32::from_le_bytes(bytes[j..j + 4].try_into().unwrap());
                        let row = at.top as usize + y * at.scale as usize;
                        let col = at.left as usize + x * at.scale as usize;
                        assert!(
                            v.painter.pixels()[row * v.size.0 as usize + col] == expected,
                            "pixel {i} {role:?} {x} {y}"
                        );
                    }
                }
            }
        }
    }
    assert_eq!(machine.frames(), 1494);
    assert_eq!(machine.revision(), 0);
    println!(
        "frames=1494 presentations=355 captures=5 elapsed_us={}",
        total.as_micros()
    );
    Ok(())
}
