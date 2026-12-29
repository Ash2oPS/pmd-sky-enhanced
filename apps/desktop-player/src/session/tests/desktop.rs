//! Hidden client campaign using the production clock, controls, draw and
//! save boundaries. No desktop input injection or physical audio device.
use super::*;
use sha2::{Digest, Sha256};
use std::{io::Read, path::Path};
mod slots;

const END: usize = 70_050;
const RESUME: usize = 3050;
const NORMAL_SHOTS: &[usize] = &[
    1180, 1494, 4170, 5234, 6274, 6869, 8393, 9483, 10469, 13125, 17853, 20781, 24120, 26500,
    27401, 27912, 29078, 29382, 31450, 31566, 32331, 34352, 35006, 35905, 36497, 38369, 39369,
    40791, 42682, 49225, 50871, 54303, 57113, 61791, 63791, 68638, 68680, 68710, 68715, 68740,
    68785, 68820, 68889, 68955, 69010, 69032, 69078, 69124, 69250, 69490, 69846, 70050,
];
const RESUME_SHOTS: &[usize] = &[621, 809, 930, 1088, 1270, 1588, 1865, 2100, 2500, 3050];
const KEYS: [isize; 12] = [
    0x1c, 0x01, 0x0e, 0x39, 0x14d, 0x14b, 0x148, 0x150, 0x11, 0x10, 0x1e, 0x1f,
];

fn deliver(d: &mut Displays, previous: Sample, current: Sample) {
    for (i, key) in KEYS.into_iter().enumerate() {
        let bit = 1 << i;
        if (previous.buttons ^ current.buttons) & bit != 0 {
            d.input(0, Event::Key(key << 16, current.buttons & bit != 0));
        }
    }
    menu::pointer(d, previous, current);
}

fn inputs(resume: bool) -> Result<Vec<Sample>> {
    let (env, n) = if resume {
        ("SKY_NATIVE_INPUTS", RESUME)
    } else {
        ("SKY_NORMAL_INPUTS", END)
    };
    menu::load_inputs(env, n, 4095)
}

#[test]
fn desktop_scan_table_and_held_touch_survive_only_their_own_focus() -> Result<()> {
    let mut display = Displays::new(false)?;
    display.configure(Mode::Detached, 1)?;
    display.inputs.focus(true);
    let mut prev = Sample::default();
    for (i, _) in KEYS.iter().enumerate() {
        let current = Sample {
            buttons: 1 << i,
            point: Some((i as u8, 191)),
        };
        deliver(&mut display, prev, current);
        assert_eq!(display.inputs.sample(), current);
        prev = current;
    }
    // Drop the contact and all holds while the last button is still down.
    display.inputs.focus(false);
    deliver(&mut display, prev, Sample::default());
    display.inputs.focus(true);
    assert_eq!(display.inputs.sample(), Sample::default());
    Ok(())
}

#[test]
#[ignore = "explicit private normal route, no game or system input"]
fn private_desktop_input_edges() -> Result<()> {
    let mut display = Displays::new(false)?;
    display.configure(Mode::Landscape, 1)?;
    display.inputs.focus(true);
    let mut previous = Sample::default();
    let mut contacts = 0;
    for (i, current) in inputs(false)?.into_iter().enumerate() {
        deliver(&mut display, previous, current);
        assert!(
            display.inputs.sample() == current,
            "input mismatch at {}",
            i + 1
        );
        contacts += usize::from(previous.point.is_none() && current.point.is_some());
        previous = current;
    }
    println!("contacts={contacts}");
    assert_eq!(contacts, 22);
    Ok(())
}

#[derive(Default)]
struct SilentOutput {
    digest: Sha256,
    pairs: usize,
    batches: usize,
}

impl SilentOutput {
    // Consume every pair immediately. No queue, replay, file or OS endpoint.
    fn submit(&mut self, frame: usize, pcm: &[i16]) {
        assert_eq!(frame, self.batches + 1);
        assert!(pcm.len().is_multiple_of(2) && (2..=2048).contains(&pcm.len()));
        let mut bytes = [0; 4096];
        for (pair, sample) in bytes.as_chunks_mut::<2>().0.iter_mut().zip(pcm) {
            *pair = sample.to_le_bytes();
        }
        self.digest.update(&bytes[..2 * pcm.len()]);
        self.pairs += pcm.len() / 2;
        self.batches += 1;
    }
}

#[test]
fn silent_comparison_distinguishes_channel_and_batch_order() {
    let digest = |a: &[i16], b: &[i16]| {
        let mut output = SilentOutput::default();
        output.submit(1, a);
        output.submit(2, b);
        assert_eq!((output.batches, output.pairs), (2, 2));
        output.digest.finalize()
    };
    let reference = digest(&[1, 2], &[3, 4]);
    assert_ne!(reference, digest(&[2, 1], &[3, 4]));
    assert_ne!(reference, digest(&[3, 4], &[1, 2]));
}

#[derive(Default)]
struct Check {
    audio: SilentOutput,
    states: Sha256,
    pixels: Sha256,
    checkpoints: usize,
    floors: u32,
    initial_hp: Option<u32>,
    damage: bool,
    first_write: Option<usize>,
    last_write: usize,
}

impl Check {
    fn observe(&mut self, m: &Machine, frame: usize, changed: bool) {
        if changed {
            self.first_write.get_or_insert(frame);
            self.last_write = frame;
        }
        // Same dual-pointer and module guards as the first-floor witness.
        // Read only the fields needed to identify the route and first hit.
        if (27251..=42682).contains(&frame)
            && m.peek::<true>(0x020a_fad4, 4) == Some(14)
            && let Some(base) = m.peek::<true>(0x0235_4138, 4)
            && (0x0209_0000..0x022d_cb80).contains(&base)
            && m.peek::<true>(0x0235_413c, 4) == Some(base)
            && let Some(floor @ 1..=4) = m.peek::<true>(base + 0x749, 1)
        {
            self.floors |= 1 << (floor - 1);
            if matches!(frame, 27401 | 27857) {
                let info = base + 0x7f4;
                let actor = base + 0x12dcc;
                assert!(
                    floor == 1
                        && m.peek::<true>(actor, 4) == Some(1)
                        && m.peek::<true>(actor + 0xb4, 4) == Some(info)
                        && m.peek::<true>(info + 7, 1) == Some(1)
                );
                let hp = m.peek::<true>(info + 16, 2).unwrap();
                if frame == 27401 {
                    self.initial_hp = Some(hp);
                } else {
                    self.damage = hp != 0 && hp < self.initial_hp.unwrap();
                }
            }
        }
        if !frame.is_multiple_of(60) {
            return;
        }
        self.checkpoints += 1;
        self.states.update(m.cycles().to_le_bytes());
        self.states.update(m.words_read().to_le_bytes());
        for c in m.cores() {
            for value in c.regs.into_iter().chain([c.cpsr, c.mask, c.flags]) {
                self.states.update(value.to_le_bytes());
            }
            self.states.update([u8::from(c.sleep), u8::from(c.master)]);
            self.states.update(c.instructions.to_le_bytes());
            self.states.update(c.interrupts.to_le_bytes());
        }
        let mut bytes = [0; 4096];
        let (top, bottom) = m.screens();
        for pixels in [top, bottom] {
            for line in pixels.as_chunks::<1024>().0 {
                for (word, pixel) in bytes.as_chunks_mut::<4>().0.iter_mut().zip(line) {
                    *word = pixel.to_le_bytes();
                }
                self.pixels.update(bytes);
            }
        }
    }

    fn verify(self, m: &Machine, root: &Path, resume: bool) -> Result<()> {
        let mut log = String::new();
        fs::File::open(root.join(if resume { "resume.log" } else { "result.log" }))?
            .take(1 << 20)
            .read_to_string(&mut log)?;
        assert!(log.len() < 1 << 20);
        let expected = format!(
            "checks={} pixels={:x} audio={:x} states={:x} save={:x}",
            self.checkpoints,
            self.pixels.finalize(),
            self.audio.digest.finalize(),
            self.states.finalize(),
            Sha256::digest(m.save())
        );
        assert!(
            log.lines().any(|line| line == expected),
            "CLI output divergence"
        );
        assert_eq!(self.audio.batches, m.frames() as usize);
        assert_eq!(self.checkpoints, self.audio.batches / 60);
        println!(
            "snapshots={} stereo_pairs={} floors={} damage={} first_write={:?} last_write={}",
            self.checkpoints,
            self.audio.pairs,
            self.floors.count_ones(),
            self.damage,
            self.first_write,
            self.last_write
        );
        if resume {
            assert!(self.first_write.is_none() && m.revision() == 1);
        } else {
            assert!(self.damage && self.floors == 15);
            assert_eq!(
                (self.first_write, self.last_write, m.revision()),
                (Some(68734), 68884, 367)
            );
        }
        Ok(())
    }
}

fn path(key: &str) -> Result<PathBuf> {
    Ok(PathBuf::from(
        env::var_os(key).ok_or("missing private input")?,
    ))
}

fn journey(directory: &Path, reference: &[u8], pass: usize) -> Result<()> {
    let resume = pass != 0;
    let steps = inputs(resume)?;
    let shots = if resume { RESUME_SHOTS } else { NORMAL_SHOTS };
    let mut m = Machine::new(Cartridge::open(
        &path("SKY_MENU_IMAGE")?,
        &env::var("SKY_MENU_SHA")?,
    )?);
    // Exercise the same selector as the launch path, including the first
    // creation and both reopens. No input from the host enters this run.
    let mut store = picker::test_launch(directory, &mut m)?;
    assert_eq!(store.generation(), u64::from(resume));
    if resume {
        assert!(m.save() == reference);
    } else {
        assert!(m.save().iter().all(|&b| b == 255));
    }
    let mut d = Displays::new(false)?;
    d.configure([Mode::Landscape, Mode::Vertical, Mode::Detached][pass], 1)?;
    assert!(!d.active());
    d.inputs.focus(true);
    let mut pacer = Pacer::new(0);
    let mut now = 0;
    let mut previous = Sample::default();
    let mut check = Check::default();
    let mut costs = Vec::with_capacity(steps.len());
    let mut shown = Vec::with_capacity(steps.len());
    let mut compared = 0;
    let start = Instant::now();
    for (i, sample) in steps.into_iter().enumerate() {
        let frame = i + 1;
        if frame == 55 || frame == 68696 {
            // Cancel pending input and force a virtual focus loss before
            // resuming at the first key and before the save confirmation.
            pacer.pause(now);
            d.input(0, Event::Key(1 << 16, true));
            d.inputs.focus(false);
            now += 2_000_000_000;
            assert_eq!(pacer.poll(now).steps, 0);
            assert!(d.inputs.step(&mut m, true)?.is_none() && m.frames() == i as u64);
            d.inputs.focus(true);
            assert_eq!(d.inputs.sample(), Sample::default());
            pacer.resume(now);
            previous = Sample::default();
        }
        let idle = pacer.poll(now);
        assert_eq!((idle.steps, idle.pending, idle.rephased), (0, 0, 0));
        now += idle.wait_ns;
        assert_eq!(pacer.poll(now).steps, 1);
        assert_eq!(pacer.reserved_ns(), Some(now));
        let before = m.revision();
        let tick = Instant::now();
        deliver(&mut d, previous, sample);
        assert!(
            d.inputs.step(&mut m, true)? == Some(sample),
            "control drift at {frame}"
        );
        assert!(pacer.commit());
        store.after_frame(&m)?;
        check.audio.submit(frame, m.samples());
        let present = Instant::now();
        d.draw(m.screens())?;
        shown.push(present.elapsed().as_micros());
        costs.push(tick.elapsed().as_micros());
        assert_eq!(m.frames(), frame as u64);
        assert_eq!(m.cycles(), frame as u64 * u64::from(sky_nds::FRAME_CYCLES));
        check.observe(&m, frame, before != m.revision());
        if shots.binary_search(&frame).is_ok() {
            let image = menu::reference(frame)?;
            assert_eq!(
                menu::compare_frame(&image, m.screens()),
                None,
                "reference {frame}"
            );
            menu::check_clients(&d, &image, frame);
            compared += 1;
        }
        if frame.is_multiple_of(10000) {
            println!("frame={frame} elapsed_ms={}", start.elapsed().as_millis());
        }
        previous = sample;
    }
    let flush = Instant::now();
    store.flush(&m)?;
    let flushed = flush.elapsed();
    assert!(m.save_idle() && !store.dirty() && store.generation() == 1 && m.save() == reference);
    assert_eq!(compared, shots.len());
    let frames = path("SKY_MENU_FRAMES")?;
    check.verify(
        &m,
        frames.ancestors().nth(3).ok_or("capture root missing")?,
        resume,
    )?;
    println!(
        "pass={pass} captures={compared} elapsed_ms={} final_flush_us={}",
        start.elapsed().as_millis(),
        flushed.as_micros()
    );
    menu::report("desktop", &mut costs);
    menu::report("present", &mut shown);
    Ok(())
}

#[test]
#[ignore = "full private route, explicit reference, temporary saves, hidden windows"]
fn private_desktop_full_route() -> Result<()> {
    let reference = sky_nds::storage::check_trial(&path("SKY_NORMAL_SAVE")?)?;
    let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
    let directory = tempfile::tempdir_in(target)?;
    for pass in 0..3 {
        journey(directory.path(), reference.raw(), pass)?;
        let slot = directory.path().join("profiles/local/saves/main");
        let current = sky_nds::storage::check_trial(&slot.join("g00000000000000000001/save.sav"))?;
        assert!(
            current.raw() == reference.raw() && !slot.join("g00000000000000000002").try_exists()?
        );
    }
    directory.close()?;
    Ok(())
}

#[test]
#[ignore = "private normal reference, disposable slot, hidden windows only"]
fn private_desktop_resume_without_observers() -> Result<()> {
    let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
    let directory = tempfile::tempdir_in(target)?;
    let sample = inputs(true)?;
    let expected = menu::reference(RESUME)?;
    let source = path("SKY_NORMAL_SAVE")?;
    let image = sky_nds::storage::check_trial(&source)?;
    for mode in [Mode::Vertical, Mode::Detached] {
        let mut machine = Machine::new(Cartridge::open(
            &path("SKY_MENU_IMAGE")?,
            &env::var("SKY_MENU_SHA")?,
        )?);
        if mode == Mode::Vertical {
            sky_nds::storage::seed_trial(directory.path(), &source, machine.fingerprint())?;
        }
        let mut store = NativeStore::open(directory.path(), "trial", &mut machine)?;
        assert!(store.generation() == 1 && machine.save() == image.raw());
        let mut display = Displays::new(false)?;
        display.configure(mode, 1)?;
        display.inputs.focus(true);
        let mut previous = Sample::default();
        let mut clock = Pacer::new(0);
        let mut time = 0;
        // Only time the complete loop. Consume the PCM without hashing it.
        // No per-step clocks, inspectors, captures or observed state history.
        let start = Instant::now();
        for (i, &next) in sample.iter().enumerate() {
            if i == 54 {
                display.inputs.focus(false);
                clock.pause(time);
                time += 2_000_000_000;
                display.inputs.focus(true);
                clock.resume(time);
            }
            time += clock.poll(time).wait_ns;
            assert_eq!(clock.poll(time).steps, 1);
            deliver(&mut display, previous, next);
            display
                .inputs
                .step(&mut machine, true)?
                .ok_or("lost output")?;
            assert!(clock.commit());
            store.after_frame(&machine)?;
            std::hint::black_box(machine.samples());
            display.draw(machine.screens())?;
            previous = next;
        }
        let elapsed = start.elapsed();
        store.flush(&machine)?;
        assert!(store.generation() == 1 && !store.dirty() && machine.save() == image.raw());
        assert_eq!(machine.frames(), RESUME as u64);
        assert_eq!(menu::compare_frame(&expected, machine.screens()), None);
        menu::check_clients(&display, &expected, RESUME);
        println!(
            "baseline={mode:?} steps={RESUME} elapsed_ms={} mean_us={}",
            elapsed.as_millis(),
            elapsed.as_micros() / RESUME as u128
        );
    }
    directory.close()?;
    Ok(())
}
