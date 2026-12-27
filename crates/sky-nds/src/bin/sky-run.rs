//! Private, opt-in player/verification driver. Never log the input path.
use sha2::{Digest, Sha256};
use sky_nds::boot::Cartridge;
use sky_nds::machine::Machine;
use std::{env, path::Path, process::ExitCode};
#[path = "sky-run/presentation.rs"]
mod presentation;

struct Verification {
    step: u64,
    times: Vec<u32>,
    pixels: Sha256,
    sound: Sha256,
    state: Sha256,
    count: u64,
}
impl Verification {
    fn new(step: u64, frames: u64) -> Self {
        Self {
            step,
            times: Vec::with_capacity(frames.min(1_000_000) as usize),
            pixels: Sha256::new(),
            sound: Sha256::new(),
            state: Sha256::new(),
            count: 0,
        }
    }
    fn record(&mut self, m: &Machine, ns: u32) {
        if self.times.len() < 1_000_000 {
            self.times.push(ns);
        }
        // Hash outputs at reproducible boundaries. No game bytes are exported.
        let mut block = [0u8; 4096];
        for segment in m.samples().chunks(2048) {
            for (dst, s) in block.as_chunks_mut::<2>().0.iter_mut().zip(segment) {
                *dst = s.to_le_bytes();
            }
            self.sound.update(&block[..segment.len() * 2]);
        }
        if !m.frames().is_multiple_of(self.step) {
            return;
        }
        self.count += 1;
        self.state.update(m.cycles().to_le_bytes());
        self.state.update(m.words_read().to_le_bytes());
        for core in m.cores() {
            for v in core.regs {
                self.state.update(v.to_le_bytes());
            }
            for v in [core.cpsr, core.mask, core.flags] {
                self.state.update(v.to_le_bytes());
            }
            self.state.update([core.sleep as u8, core.master as u8]);
            self.state.update(core.instructions.to_le_bytes());
            self.state.update(core.interrupts.to_le_bytes());
        }
        let (top, bottom) = m.screens();
        for pixels in [top, bottom] {
            for segment in pixels.chunks(1024) {
                for (dst, v) in block.as_chunks_mut::<4>().0.iter_mut().zip(segment) {
                    *dst = v.to_le_bytes();
                }
                self.pixels.update(&block[..segment.len() * 4]);
            }
        }
    }
    fn report(mut self, m: &Machine) {
        if self.times.is_empty() {
            return;
        }
        self.times.sort_unstable();
        let n = self.times.len();
        let p = |k: usize| self.times[(k * n).div_ceil(100) - 1] / 1000;
        let late = self.times.iter().filter(|v| **v > 16_666_667).count();
        println!(
            "timing_us n={n} p50={} p95={} p99={} max={} over_60hz={late}",
            p(50),
            p(95),
            p(99),
            p(100)
        );
        println!(
            "checks={} pixels={:x} audio={:x} states={:x} save={:x}",
            self.count,
            self.pixels.finalize(),
            self.sound.finalize(),
            self.state.finalize(),
            Sha256::digest(m.save())
        );
    }
}

fn snapshot(machine: &Machine, index: u64) -> std::io::Result<()> {
    let (a, b) = machine.screens();
    bitmap(
        &format!("{index}.bmp"),
        256,
        384,
        a.iter().chain(b).copied(),
    )
}

fn bitmap(
    name: &str,
    width: u32,
    height: u32,
    data: impl Iterator<Item = u32>,
) -> std::io::Result<()> {
    use std::io::Write;
    let dest = Path::new("target/evidence/frames");
    std::fs::create_dir_all(dest)?;
    let bytes = width * height * 4;
    let mut buffer = Vec::<u8>::with_capacity(bytes as usize + 54);
    buffer.extend_from_slice(b"BM");
    for v in [
        54 + bytes,
        0u32,
        54,
        40,
        width,
        (-(height as i32)) as u32,
        0x200001,
        0,
        bytes,
        0,
        0,
        0,
        0,
    ] {
        buffer.extend_from_slice(&v.to_le_bytes());
    }
    for px in data {
        buffer.extend_from_slice(&px.to_le_bytes());
    }
    std::fs::File::create(dest.join(name))?.write_all(&buffer)
}

#[derive(Clone, Copy, Debug, Default)]
struct Input {
    first: u64,
    last: u64,
    keys: u16,
    point: Option<(u8, u8)>,
}
fn inputs() -> Result<Vec<Input>, Box<dyn std::error::Error>> {
    let mut result = Vec::new();
    let mut spec = env::var("SKY_INPUT").unwrap_or_default();
    if let Some(path) = env::var_os("SKY_REPLAY") {
        spec = std::fs::read_to_string(path)?;
    }
    parse_steps(&spec, &mut result)?;
    Ok(result)
}
fn parse_steps(spec: &str, result: &mut Vec<Input>) -> Result<(), Box<dyn std::error::Error>> {
    for part in spec.split_ascii_whitespace() {
        let m: Vec<_> = part.split(',').collect();
        if !matches!(m.len(), 3 | 5) {
            return Err("expected first,last,keys[,x,y]".into());
        }
        let point = if m.len() == 5 {
            Some((m[3].parse()?, m[4].parse()?))
        } else {
            None
        };
        let step = Input {
            first: m[0].parse()?,
            last: m[1].parse()?,
            keys: m[2].parse()?,
            point,
        };
        if step.first == 0
            || step.last < step.first
            || step.keys > 4095
            || step.point.is_some_and(|p| p.1 >= 192)
        {
            return Err("invalid replay entry".into());
        }
        result.push(step);
    }
    Ok(())
}

fn live(machine: &mut Machine, video: bool) -> Result<(), Box<dyn std::error::Error>> {
    use std::io::BufRead;
    println!("ready={}", machine.frames());
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        if line.trim() == "quit" {
            break;
        }
        let mut words = line.split_ascii_whitespace();
        let Some(end) = words.next() else { continue };
        let mut steps = Vec::new();
        parse_steps(&words.collect::<Vec<_>>().join(" "), &mut steps)?;
        let targets = end
            .split('/')
            .map(str::parse)
            .collect::<Result<Vec<u64>, _>>()?;
        for at in targets {
            if at < machine.frames() || at - machine.frames() > 18000 {
                return Err("invalid horizon".into());
            }
            for i in machine.frames() + 1..=at {
                let mut keys = 0;
                let mut touch = None;
                for step in &steps {
                    if (step.first..=step.last).contains(&i) {
                        keys |= step.keys;
                        touch = step.point.or(touch);
                    }
                }
                machine.frame(keys, touch, video || i == at)?;
            }
            snapshot(machine, at)?;
        }
        println!("ready={} rev={}", machine.frames(), machine.revision());
        if machine.revision() != 0 {
            let image = sky_saves::SaveImage::parse(machine.save())?;
            println!(
                "{:?}",
                image.compare_checksums(sky_saves::ChecksumProfile::EuropeanBaseRev0 {
                    context_sha256: machine.fingerprint()
                })
            );
        }
    }
    Ok(())
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.len() == 2 && args[0] == "--check-trial" {
        sky_nds::storage::check_trial(Path::new(&args[1]))?;
        println!("Raw trial records and control page verified.");
        return Ok(());
    }
    if args.len() < 2 {
        return Err("usage: sky-run <image> <local digest>".into());
    }
    let expected = args[1].to_str().ok_or("bad digest")?;
    let game = if args[0] == "-" {
        use std::io::Read;
        let mut bytes = vec![0; sky_nds::boot::IMAGE_SIZE];
        std::io::stdin().lock().read_exact(&mut bytes)?;
        Cartridge::from_bytes(bytes, expected)?
    } else {
        Cartridge::open(Path::new(&args[0]), expected)?
    };
    let bases: std::collections::BTreeSet<_> =
        game.overlays.iter().map(|o| o.target.start).collect();
    println!(
        "image=EU revision=0 overlays={} vacant={} bases={} entry9={:08x} entry7={:08x}",
        game.overlays.len(),
        game.overlays.iter().filter(|o| o.vacant).count(),
        bases.len(),
        game.arm9.entry,
        game.arm7.entry
    );
    if let Some(raw) = args.get(2) {
        let frames = raw.to_str().ok_or("frames")?.parse::<u64>()?;
        use sky_nds::sound::AudioProfile;
        let profile = match env::var("SKY_AUDIO_PROFILE").as_deref() {
            Ok("original") => AudioProfile::Original,
            Ok("enhanced+") => AudioProfile::EnhancedPlus,
            Ok("enhanced") | Err(env::VarError::NotPresent) => AudioProfile::Enhanced,
            _ => return Err("SKY_AUDIO_PROFILE must be original, enhanced or enhanced+".into()),
        };
        let mut machine = Machine::with_audio_profile(game, profile);
        let mut storage = if let Some(path) = env::var_os("SKY_TRIAL") {
            if env::var_os("SKY_SLOT").is_some() || env::var_os("SKY_LOAD_PROBE").is_some() {
                return Err("select only one source".into());
            }
            let root = Path::new("target/evidence/qa-slot");
            std::fs::create_dir_all(root)?;
            let head = sky_nds::storage::seed_trial(root, Path::new(&path), machine.fingerprint())?;
            let store = sky_nds::storage::NativeStore::open(root, "trial", &mut machine)?;
            if store.generation() != head {
                return Err("trial changed".into());
            }
            println!("opened_generation={head}");
            Some(store)
        } else if let Ok(slot) = env::var("SKY_SLOT") {
            let root = Path::new("target/evidence/qa-slot");
            std::fs::create_dir_all(root)?;
            let store = sky_nds::storage::NativeStore::open(root, &slot, &mut machine)?;
            println!("opened_generation={}", store.generation());
            Some(store)
        } else {
            None
        };
        if env::var_os("SKY_LOAD_PROBE").is_some() {
            let path = Path::new("target/evidence/native-probe.sav");
            if storage.is_some()
                || std::fs::metadata(path)?.len() != 131072
                || !machine.load_save(&std::fs::read(path)?)
            {
                return Err("invalid isolated native probe".into());
            }
        }
        let var = |name: &str, d: u64| {
            env::var(name)
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(d)
        };
        machine.trace_io(
            var("SKY_LOG", 0) as usize,
            var("SKY_FROM", 0),
            var("SKY_UNTIL", u64::MAX),
        );
        let period = var("SKY_PERIOD", 60).max(1);
        machine.set_translation(var("SKY_RECOMPILE", 1) != 0);
        if let Ok(cache) = env::var("SKY_CACHE") {
            let size = machine
                .configure_cache(
                    cache.parse()?,
                    var("SKY_WAYS", 1) as usize,
                    var("SKY_PROFILE", 0) != 0,
                )
                .ok_or("invalid cache layout")?;
            println!("cache_bytes={size}");
        }
        let shots = env::var("SKY_SHOTS")
            .unwrap_or_default()
            .split_whitespace()
            .map(str::parse)
            .collect::<Result<std::collections::BTreeSet<u64>, _>>()?;
        let events = inputs()?;
        let video = var("SKY_VIDEO", 1) != 0;
        let audit = var("SKY_AUDIT", 0) != 0;
        let full_from = var("SKY_RENDER_FROM", u64::MAX);
        let full_until = var("SKY_RENDER_UNTIL", u64::MAX);
        let mut wide = presentation::Probe::read()?;
        let wide_from = var("SKY_WIDE_FROM", 0);
        let step = var("SKY_VERIFY", 0);
        let mut verify = (step != 0).then(|| Verification::new(step, frames));
        let mut revision = machine.revision();
        let start = std::time::Instant::now();
        let mut status = Ok(());
        let mut audio_frames = 0u64;
        let mut peak = 0u16;
        let mut nonzero = 0u64;
        for i in 1..=frames {
            let mut keys = 0;
            let mut touch = None;
            for step in &events {
                if (step.first..=step.last).contains(&i) {
                    keys |= step.keys;
                    touch = step.point.or(touch);
                }
            }
            let capture = shots.contains(&i);
            let begin = std::time::Instant::now();
            let render = video
                || capture
                || (step != 0 && i.is_multiple_of(step))
                || (full_from..=full_until).contains(&i);
            let expand = wide.is_some()
                && i >= wide_from
                && (render || shots.contains(&i.saturating_add(1)));
            status = if let Some(camera) = wide.as_mut().filter(|_| expand) {
                camera.step(&mut machine, keys, touch)
            } else {
                machine.frame(keys, touch, render)
            };
            if let Some(store) = &mut storage {
                store.after_frame(&machine)?;
            }
            if let Some(check) = verify.as_mut() {
                check.record(
                    &machine,
                    begin.elapsed().as_nanos().min(u32::MAX as u128) as u32,
                );
            }
            if audit && machine.revision() != revision {
                revision = machine.revision();
                if let Ok(image) = sky_saves::SaveImage::parse(machine.save()) {
                    let checks =
                        image.compare_checksums(sky_saves::ChecksumProfile::EuropeanBaseRev0 {
                            context_sha256: machine.fingerprint(),
                        });
                    println!(
                        "native frame={i} revision={revision} {checks:?} write={:?}",
                        machine.completed_write()
                    );
                }
            }
            audio_frames += (machine.samples().len() / 2) as u64;
            for &sample in machine.samples() {
                peak = peak.max(sample.unsigned_abs());
                nonzero += u64::from(sample != 0);
            }
            if capture {
                snapshot(&machine, i)?;
                if let Some(camera) = wide.as_ref().filter(|_| expand) {
                    camera.capture(&machine, i)?;
                }
            }
            if status.is_err() || i == frames || i % period == 0 {
                let [a, b] = machine.cores();
                println!(
                    "frame={i} ms={} r9={:08x} r7={:08x} wake={:?} ins={:?} irq={:?} cart={} save={} video={:08x?}",
                    start.elapsed().as_millis(),
                    a.regs[15],
                    b.regs[15],
                    [!a.sleep, !b.sleep],
                    [a.instructions, b.instructions],
                    [a.interrupts, b.interrupts],
                    machine.words_read(),
                    machine.revision(),
                    machine.display_control()
                );
            }
            if status.is_err() {
                break;
            }
        }
        println!("recompiled={:?}", machine.translation_stats());
        if let Some(check) = verify {
            check.report(&machine);
        }
        if let Some(camera) = wide {
            camera.report();
        }
        if let Some(store) = &mut storage {
            store.flush(&machine)?;
            println!(
                "closed_generation={} dirty={}",
                store.generation(),
                store.dirty()
            );
        }
        if audit && machine.revision() != 0 && storage.is_none() && status.is_ok() {
            std::fs::create_dir_all("target/evidence")?;
            use std::io::Write;
            let mut file = std::fs::File::create_new("target/evidence/native-probe.sav")?;
            file.write_all(machine.save())?;
            file.sync_all()?;
        }
        let gx: Vec<_> = machine
            .geometry_writes()
            .iter()
            .enumerate()
            .filter(|(_, count)| **count != 0)
            .map(|(i, count)| (0x400 + 4 * i, *count))
            .collect();
        println!(
            "gx_counts={gx:x?} regs={:08x?}",
            [8, 12, 0x60, 0x64, 0x240, 0x244, 0x248, 0x350, 0x354, 0x580]
                .map(|off| machine.register9(off).unwrap())
        );
        println!("audio_frames={audio_frames} peak={peak} nonzero={nonzero}");
        if machine.fallback_profiles()[0].is_some() {
            println!("profile={:?}", machine.fallback_profiles());
        }
        for (i, s) in machine.cores().iter().enumerate() {
            let calls: Vec<_> = s
                .calls
                .iter()
                .enumerate()
                .filter(|(_, count)| **count != 0)
                .collect();
            println!(
                "c{} regs={:08x?} cpsr={:08x} irq={}:{:08x}/{:08x} bios={calls:?}",
                9 - 2 * i,
                s.regs,
                s.cpsr,
                s.master,
                s.flags,
                s.mask
            );
        }
        for e in machine.events() {
            println!(
                "{} {} {:08x} {}{} {:08x} {:08x}",
                e.cycle,
                if e.nine { 9 } else { 7 },
                e.pc,
                if e.write { "W" } else { "R" },
                e.width,
                e.addr,
                e.value
            );
        }
        status?;
        if var("SKY_LIVE", 0) == 1 && storage.is_none() {
            live(&mut machine, video)?;
        }
    }
    Ok(())
}
fn main() -> ExitCode {
    if let Err(e) = run() {
        eprintln!("sky-run: {e}");
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
