//! Private five-frame J01 microbenchmark. Use tools/performance/startup.ps1:
//! it timestamps process startup and consumes all comparison keys in memory.
use sha2::{Digest, Sha256};
use sky_nds::FRAME_CYCLES;
use sky_nds::boot::{Cartridge, IMAGE_SIZE};
use sky_nds::cpu::translate::Engine;
use sky_nds::machine::Machine;
use sky_nds::memory::Stamp as Page;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

const FRAMES: usize = 5;
const LIMIT: usize = 8_192;

fn require(valid: bool) -> io::Result<()> {
    valid.then_some(()).ok_or(io::ErrorKind::InvalidData.into())
}

fn signal(marker: &str) -> io::Result<()> {
    let mut out = io::stdout().lock();
    writeln!(out, "{marker}")?;
    out.flush()?;
    let mut reply = [0; 1];
    io::stdin().read_exact(&mut reply)?;
    require(reply[0] == b'+')
}

// Neither host ticks nor translation metadata belong in the effect signature.
fn observe(machine: &Machine, state: &mut Sha256) {
    for n in [
        machine.frames(),
        machine.cycles(),
        machine.words_read(),
        machine.revision(),
    ] {
        state.update(n.to_le_bytes());
    }
    for core in machine.cores() {
        for n in core
            .regs
            .into_iter()
            .chain(core.calls)
            .chain([core.cpsr, core.mask, core.flags])
        {
            state.update(n.to_le_bytes());
        }
        state.update([core.sleep as u8, core.master as u8]);
        state.update(core.instructions.to_le_bytes());
        state.update(core.interrupts.to_le_bytes());
    }
    for v in machine.display_control() {
        state.update(v.to_le_bytes());
    }
    state.update((machine.samples().len() as u64).to_le_bytes());
    for v in machine.samples() {
        state.update(v.to_le_bytes());
    }
}

fn run(path: &Path, expected: &str, strict: bool, translate: bool, trace: bool) -> io::Result<()> {
    let start = Instant::now();
    let mut file = sky_inspect::open_read_only(path)?;
    require(file.metadata()?.len() == IMAGE_SIZE as u64)?;
    let mut bytes = vec![0; IMAGE_SIZE];
    file.read_exact(&mut bytes)?;
    require(file.read(&mut [0])? == 0)?;
    drop(file);
    let read = Instant::now();
    let cart = Cartridge::from_bytes(bytes, expected)?;
    let checked = Instant::now();
    let mut machine = Machine::new(cart);
    machine.set_precise_bus(strict);
    // The production diagnostic path also disables translation. Compare it to
    // the untraced interpreter, not to the default translated execution.
    machine.set_translation(translate);
    if trace {
        machine.trace_io(LIMIT, 0, FRAMES as u64);
    }
    let init = Instant::now();
    let mut state = Sha256::new();
    let mut times = [0u128; FRAMES];
    for (i, t) in times.iter_mut().enumerate() {
        let frame = Instant::now();
        machine
            .frame(0, None, false)
            .map_err(|_| io::ErrorKind::InvalidData)?;
        *t = frame.elapsed().as_micros();
        let n = (i + 1) as u64;
        require(
            machine.frames() == n
                && machine.cycles() == n * u64::from(FRAME_CYCLES)
                && machine.revision() == 0,
        )?;
        observe(&machine, &mut state);
    }
    let elapsed = start.elapsed().as_micros();
    // Keep the machine alive for the host's working-set and CPU sample.
    // Serialization and the trace checksum occur only after that measurement.
    signal("loop")?;
    state.update(machine.save());
    let rows = machine.events();
    require(rows.len() < LIMIT && (trace != rows.is_empty()))?;
    let mut accesses = Sha256::new();
    for e in rows {
        accesses.update(e.cycle.to_le_bytes());
        accesses.update([e.nine as u8, e.write as u8, e.width as u8]);
        for v in [e.pc, e.addr, e.value] {
            accesses.update(v.to_le_bytes());
        }
    }
    let [a, b] = machine.cores();
    if strict {
        require([a.instructions, b.instructions] == [2_476_303, 362_734])?;
    }
    let [x, y] = machine.translation_stats();
    require((x.specialized + y.specialized > 0) == translate)?;
    let mut out = io::stdout().lock();
    writeln!(
        out,
        "{elapsed} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {:x} {:x}",
        (read - start).as_micros(),
        (checked - read).as_micros(),
        (init - checked).as_micros(),
        times[0],
        times[1],
        times[2],
        times[3],
        times[4],
        a.instructions,
        b.instructions,
        a.interrupts,
        b.interrupts,
        machine.words_read(),
        rows.len(),
        rows.capacity() * size_of::<sky_nds::machine::IoEvent>(),
        x.specialized + y.specialized,
        x.compiled + y.compiled,
        state.finalize(),
        accesses.finalize()
    )
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [path, digest, bus, variant] = args.as_slice() else {
        return ExitCode::FAILURE;
    };
    let Some(expected) = digest.to_str() else {
        return ExitCode::FAILURE;
    };
    if expected.len() != 64
        || !expected.bytes().all(|v| v.is_ascii_hexdigit())
        || (bus != "1" && bus != "32")
        || (variant != "blocks" && variant != "interpreter" && variant != "trace")
    {
        return ExitCode::FAILURE;
    }
    for round in 0..4 {
        if round != 0 && signal("ready").is_err() {
            return ExitCode::FAILURE;
        }
        if run(
            path.as_ref(),
            expected,
            bus == "1",
            variant == "blocks",
            variant == "trace",
        )
        .is_err()
        {
            return ExitCode::FAILURE;
        }
    }
    // Match the default two-way layouts outside all measured intervals.
    let cache = Engine::<true, Page>::with_layout(16384, 2)
        .unwrap()
        .cache_bytes()
        + Engine::<false, Page>::with_layout(8192, 2)
            .unwrap()
            .cache_bytes();
    println!("cache={cache}");
    ExitCode::SUCCESS
}
