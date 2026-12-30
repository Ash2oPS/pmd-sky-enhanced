//! Slot-free menu campaign. All input is delivered to this process's hidden
//! views. No system input, controller polling, audio endpoint or real slot.
use super::*;
use sha2::{Digest, Sha256};
use std::io::Read;
mod regression;

const STEPS: usize = 3690;
const PIXELS: usize = 256 * 192;

#[derive(Clone, Default, PartialEq, Eq)]
pub(super) struct Logic {
    cycles: u64,
    words: u64,
    cores: [[u32; 16]; 2],
    cpsr: [u32; 2],
    retired: [u64; 2],
    interrupts: [u64; 2],
    irq: [(u32, u32, bool, bool); 2],
    audio: u64,
}

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Effect {
    pub frame: usize,
    pub sample: Sample,
    pub logic: Logic,
    pub pixels: [u64; 2],
}

pub(super) struct Run {
    content: [u8; 32],
    pub effects: Vec<Effect>,
}

// Explicit little-endian observations for the replay format's 64-bit fields.
// The 125 reference pairs still require exact equality of every pixel.
fn short_hash(hash: Sha256) -> u64 {
    u64::from_le_bytes(*hash.finalize().first_chunk::<8>().unwrap())
}

fn fingerprint(pixels: &[u32]) -> u64 {
    let mut hash = Sha256::new();
    let mut buffer = [0; 4096];
    for row in pixels.chunks(1024) {
        for (dst, pixel) in buffer.as_chunks_mut::<4>().0.iter_mut().zip(row) {
            *dst = pixel.to_le_bytes();
        }
        hash.update(&buffer[..row.len() * 4]);
    }
    short_hash(hash)
}

fn audio_fingerprint(samples: &[i16]) -> u64 {
    let mut hash = Sha256::new();
    for sample in samples {
        hash.update(sample.to_le_bytes());
    }
    short_hash(hash)
}

pub(super) fn checkpoint(frame: usize) -> bool {
    matches!(frame, 1180 | 1268 | 1302 | 1348 | 1494)
        || ((1506..=2694).contains(&frame) && (frame - 1506).is_multiple_of(12))
        || ((2734..=3690).contains(&frame) && matches!(frame % 100, 34 | 90))
}

pub(super) fn reference(frame: usize) -> Result<Vec<u32>> {
    let root = PathBuf::from(env::var_os("SKY_MENU_FRAMES").ok_or("missing capture folder")?);
    let mut file = fs::File::open(root.join(format!("{frame}.bmp")))?;
    let mut header = [0; 54];
    file.read_exact(&mut header)?;
    let word = |i: usize| i32::from_le_bytes(header[i..i + 4].try_into().unwrap());
    if file.metadata()?.len() != 54 + 8 * PIXELS as u64
        || &header[..2] != b"BM"
        || word(10) != 54
        || word(14) != 40
        || word(18) != 256
        || word(22) != -384
        || word(26) != 0x200001
        || word(30) != 0
    {
        return Err("unsupported capture format".into());
    }
    let mut bytes = vec![0; 8 * PIXELS];
    file.read_exact(&mut bytes)?;
    Ok(bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b))
        .collect())
}

pub(super) fn compare_frame(expected: &[u32], actual: Screens<'_>) -> Option<(usize, usize)> {
    assert_eq!(
        (expected.len(), actual.0.len(), actual.1.len()),
        (2 * PIXELS, PIXELS, PIXELS)
    );
    expected
        .iter()
        .zip(actual.0.iter().chain(actual.1))
        .position(|(a, b)| a != b)
        .map(|p| (p / PIXELS, p % PIXELS))
}

fn commands() -> Result<Vec<Sample>> {
    load_inputs("SKY_MENU_INPUTS", STEPS, 0xc3)
}

pub(in crate::session) fn load_inputs(
    name: &str,
    steps: usize,
    allowed: usize,
) -> Result<Vec<Sample>> {
    let mut data = String::new();
    fs::File::open(env::var_os(name).ok_or("missing input file")?)?
        .take(65536)
        .read_to_string(&mut data)?;
    assert!(data.len() < 65536);
    let mut samples = vec![Sample::default(); steps];
    for spec in data.split_ascii_whitespace() {
        let fields = spec
            .split(',')
            .map(str::parse::<usize>)
            .collect::<std::result::Result<Vec<_>, _>>()?;
        assert!(matches!(fields.len(), 3 | 5));
        let (start, end, keys) = (fields[0], fields[1], fields[2]);
        assert!(start > 0 && start <= end && end <= steps && keys & !allowed == 0);
        for sample in &mut samples[start - 1..end] {
            sample.buttons |= keys as u16;
            if fields.len() == 5 {
                assert!(fields[3] < 256 && fields[4] < 192);
                sample.point = Some((fields[3] as u8, fields[4] as u8));
            }
        }
    }
    Ok(samples)
}

fn deliver(d: &mut Displays, frame: usize, prev: Sample, next: Sample) {
    for (bit, scan) in [(1, 0x1c), (2, 1), (128, 0x150)] {
        if (next.buttons ^ prev.buttons) & bit != 0 && (bit != 128 || frame < 1495) {
            d.input(0, Event::Key(scan << 16, next.buttons & bit != 0));
        }
    }
    // The first down arrow is a keyboard scan code. Drive the 100-switch
    // sequence with synthetic XInput reports, including neutral releases.
    let pad = if frame < 1495 {
        0
    } else {
        (next.buttons >> 6) & 3
    };
    d.inputs.pad(0, Some((pad, 0, 0)));
    pointer(d, prev, next);
}

pub(super) fn pointer(d: &mut Displays, prev: Sample, next: Sample) {
    if prev.point != next.point {
        let (view, pos) = d
            .views
            .iter()
            .enumerate()
            .find_map(|(i, v)| Some((i, v.as_ref()?.layout.viewport(Role::Info)?)))
            .unwrap();
        let (x, y) = next.point.or(prev.point).unwrap();
        let location = (
            i32::from(pos.left + pos.scale * u16::from(x)),
            i32::from(pos.top + pos.scale * u16::from(y)),
        );
        let phase = match (prev.point, next.point) {
            (None, _) => Phase::Down(location),
            (_, None) => Phase::Up(location),
            _ => Phase::Move(location),
        };
        d.input(view, Event::Mouse(phase));
    }
}

pub(super) fn check_clients(display: &Displays, reference: &[u32], frame: usize) {
    for (role, start) in [(Role::Main, 0), (Role::Info, PIXELS)] {
        let (v, at) = display
            .views
            .iter()
            .flatten()
            .find_map(|v| Some((v, v.layout.viewport(role)?)))
            .unwrap();
        assert_eq!(at.scale, 1);
        for y in 0..192 {
            let first = (usize::from(at.top) + y) * usize::from(v.size.0) + usize::from(at.left);
            let row = start + y * 256;
            assert!(
                v.painter.pixels()[first..first + 256] == reference[row..row + 256],
                "client mismatch at step {frame}, panel {role:?}, row {y}"
            );
        }
    }
}

pub(super) fn report(name: &str, times: &mut [u128]) {
    times.sort_unstable();
    let n = times.len();
    println!(
        "{name} steps={n} p50_us={} p95_us={} max_us={} over_budget={}",
        times[(n - 1) / 2],
        times[(95 * n).div_ceil(100) - 1],
        times[n - 1],
        times.iter().filter(|&&v| v > 16666).count()
    );
}

pub(super) fn run(outputs: usize) -> Result<Run> {
    drive(outputs, true)
}

fn drive(outputs: usize, observe: bool) -> Result<Run> {
    let path = PathBuf::from(env::var_os("SKY_MENU_IMAGE").ok_or("missing source")?);
    let digest = env::var("SKY_MENU_SHA")?;
    let steps = commands()?;
    let start = Instant::now();
    let mut machine = Machine::new(Cartridge::open(&path, &digest)?);
    let loaded = start.elapsed();
    let mut displays = match outputs {
        0 => None,
        1 | 2 => {
            let mut d = Displays::new(false)?;
            d.configure(
                if outputs == 1 {
                    Mode::Landscape
                } else {
                    Mode::Detached
                },
                1,
            )?;
            assert!(!d.active());
            d.inputs.focus(true);
            Some(d)
        }
        _ => return Err("invalid output count".into()),
    };
    let mut effects = Vec::with_capacity(STEPS);
    let mut costs = Vec::with_capacity(STEPS);
    let mut draws = Vec::with_capacity(STEPS);
    let mut total = Vec::with_capacity(STEPS);
    let mut checks = 0;
    let mut prev = Sample::default();
    let mut transitions = 0;
    let mut menu_start = start;
    for (i, sample) in steps.into_iter().enumerate() {
        let frame = i + 1;
        if frame == 1180 {
            menu_start = Instant::now();
        }
        if let Some(d) = &mut displays {
            if frame == 1251 {
                d.inputs.focus(false);
                assert!(d.inputs.step(&mut machine, true)?.is_none());
                assert_eq!(machine.frames(), i as u64);
                d.inputs.focus(true);
            }
            deliver(d, frame, prev, sample);
        }
        let tick = Instant::now();
        if let Some(d) = &mut displays {
            assert!(
                d.inputs.step(&mut machine, true)? == Some(sample),
                "control mismatch at {frame}"
            );
        } else {
            machine.frame(sample.buttons, sample.point, true)?;
        }
        let simulated = tick.elapsed();
        if let Some(d) = &mut displays {
            d.draw(machine.screens())?;
        }
        let elapsed = tick.elapsed();
        costs.push(simulated.as_micros());
        draws.push((elapsed - simulated).as_micros());
        total.push(elapsed.as_micros());
        prev = sample;
        // The baseline keeps only timing samples and one final observation.
        if !observe && frame < STEPS {
            continue;
        }
        assert_eq!(machine.frames(), frame as u64);
        assert_eq!(
            machine.cycles(),
            frame as u64 * u64::from(sky_nds::FRAME_CYCLES)
        );
        assert_eq!(machine.revision(), 0);
        if observe && checkpoint(frame) {
            let expected = reference(frame)?;
            assert_eq!(
                regression::pixel_drift(&expected, machine.screens()),
                None,
                "capture {frame}"
            );
            if let Some(d) = &displays {
                check_clients(d, &expected, frame);
            }
            checks += 1;
        }
        let (top, bottom) = machine.screens();
        let cores = machine.cores();
        let effect = Effect {
            frame,
            sample,
            pixels: [fingerprint(top), fingerprint(bottom)],
            logic: Logic {
                cycles: machine.cycles(),
                words: machine.words_read(),
                cores: cores.map(|c| c.regs),
                cpsr: cores.map(|c| c.cpsr),
                retired: cores.map(|c| c.instructions),
                interrupts: cores.map(|c| c.interrupts),
                irq: cores.map(|c| (c.mask, c.flags, c.master, c.sleep)),
                audio: audio_fingerprint(machine.samples()),
            },
        };
        if effects
            .last()
            .is_some_and(|last: &Effect| last.pixels != effect.pixels)
        {
            transitions += 1;
        }
        effects.push(effect);
    }
    let menu_time = menu_start.elapsed();
    println!(
        "outputs={outputs} observed={observe} menu_elapsed_ms={} campaign_ms={}",
        menu_time.as_millis(),
        start.elapsed().as_millis()
    );
    if !observe {
        report("menu_idle_observer", &mut total[1179..]);
        return Ok(Run {
            content: machine.fingerprint(),
            effects,
        });
    }
    assert_eq!(checks, 125);
    let image = |f: usize| effects[f - 1].pixels;
    assert!(image(1180) != image(1268) && image(1302) != image(1348) && image(1348) == image(1494));
    for i in 0..100 {
        assert!(
            image(1506 + 12 * i) == image(if i % 2 == 0 { 1180 } else { 1494 }),
            "selection {i}"
        );
    }
    for i in 0..10 {
        assert!(
            image(2734 + 100 * i) == image(2734) && image(2734) != image(1494),
            "open {i}"
        );
        assert!(image(2790 + 100 * i) == image(1494), "return {i}");
    }
    println!(
        "outputs={outputs} load_ms={} campaign_ms={} checks={checks} transitions={transitions} cycles={} cart_words={} interrupts={:?}",
        loaded.as_millis(),
        start.elapsed().as_millis(),
        machine.cycles(),
        machine.words_read(),
        machine.cores().map(|c| c.interrupts)
    );
    report("guest", &mut costs);
    report("draw", &mut draws);
    report("menu", &mut total[1179..]);
    report("startup", &mut total[..1179]);
    Ok(Run {
        content: machine.fingerprint(),
        effects,
    })
}

#[test]
fn menu_checkpoints_and_single_pixel_counterexample() {
    assert_eq!((1..=STEPS).filter(|&i| checkpoint(i)).count(), 125);
    let expected = vec![0xff12_3456; 2 * PIXELS];
    for (panel, index) in [(0, 0), (1, PIXELS - 1)] {
        let mut current = expected.clone();
        current[panel * PIXELS + index] ^= 1;
        assert_eq!(
            compare_frame(&expected, current.split_at(PIXELS)),
            Some((panel, index))
        );
    }
}

#[test]
#[ignore = "private EU image, menu inputs, raw reference pairs and hidden Windows views"]
fn private_menu_three_cold_starts() -> Result<()> {
    let first = run(1)?;
    for outputs in [2, 1] {
        let next = run(outputs)?;
        assert_eq!(first.effects.len(), next.effects.len());
        for (reference, current) in first.effects.iter().zip(&next.effects) {
            assert!(
                reference == current,
                "first divergent step {}",
                reference.frame
            );
        }
    }
    Ok(())
}
