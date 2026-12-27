//! Opt-in, local, read-only ARM9 entry experiment. Stores no code or register dump.
#![forbid(unsafe_code)]
mod control;
mod machine;
mod trace;
use machine::{Fault, Image, LINES, Stop, run};
use std::error::Error;
use std::io::{Read, Seek, SeekFrom};

const WINDOW: usize = 4096;

fn sweep(
    image: &Image<'_>,
    mut observe: impl FnMut(&Stop) -> machine::Result<()>,
) -> machine::Result<Stop> {
    let first = run(image, |_| 0)?;
    if first.steps != 6
        || first.writes != 1
        || first.irq_enabled != Some(false)
        || first.reads != 1
        || first.link.is_none()
        || first.cp_crn != 1
        || run(image, |_| 1) != Err(Fault::Limit)
    {
        return Err(Fault::Inconsistent);
    }
    for hold in [1, 3, 11] {
        let mut total = 0u64;
        let mut max_steps = 0;
        for start in 0..LINES {
            let stop = run(image, |poll| (start + poll / hold) % LINES)?;
            let expected_reads = 1 + (LINES - start) % LINES * hold;
            if stop.pc != first.pc
                || stop.link != first.link
                || stop.cp_crn != first.cp_crn
                || stop.irq_enabled != first.irq_enabled
                || stop.writes != first.writes
                || stop.reads != expected_reads
                || stop.steps != first.steps + 3 * (expected_reads - 1)
            {
                return Err(Fault::Inconsistent);
            }
            observe(&stop)?;
            total += u64::from(stop.steps);
            max_steps = max_steps.max(stop.steps);
        }
        println!(
            "lines={LINES} polls_per_line={hold} steps_min={} steps_max={max_steps} retired={total}",
            first.steps
        );
    }
    Ok(first)
}

fn sample(image: &Image<'_>) -> machine::Result<()> {
    let first = sweep(image, |_| Ok(()))?;
    println!(
        "fixed_nonzero=bounded fixed_zero=passes ime_disabled=true stop=cp15_read crn={} stop_pc={:#010x} link={:#010x}",
        first.cp_crn,
        first.pc,
        first.link.ok_or(Fault::Inconsistent)?
    );
    Ok(())
}

fn sample_control(image: &Image<'_>) -> machine::Result<()> {
    let mut baseline = None;
    let mut cases = 0u32;
    sweep(image, |stop| {
        let report = control::observe(image, stop)?;
        if baseline.as_ref().is_some_and(|first| first != &report) {
            return Err(Fault::Inconsistent);
        }
        baseline.get_or_insert(report);
        cases += 1;
        Ok(())
    })?;
    let report = baseline.ok_or(Fault::Inconsistent)?;
    println!("control_cases={cases} identical_abstract_traces=true {report}");
    Ok(())
}

fn execute() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1).peekable();
    if args.next_if(|arg| arg == "--witness").is_some() {
        let (Some(a), Some(b), None) = (args.next(), args.next(), args.next()) else {
            return Err("usage: entry-probe --witness <reference.json> <candidate.json>".into());
        };
        return trace::witness(&a, &b);
    }
    let trace = args.next_if(|arg| arg == "--trace").is_some();
    if trace && args.peek().is_none() {
        return trace::synthetic();
    }
    let control = !trace && args.next_if(|arg| arg == "--control").is_some();
    let path = args
        .next()
        .ok_or("usage: entry-probe [--control|--trace] <image.nds> <expected-sha256>")?;
    let hash = args
        .next()
        .ok_or("the independently verified local SHA-256 is required")?;
    if args.next().is_some() {
        return Err("unexpected argument".into());
    }
    let mut file = sky_inspect::open_read_only(path)?;
    let report = sky_inspect::inspect(&mut file)?;
    if !report
        .sha256
        .eq_ignore_ascii_case(hash.to_str().ok_or("invalid hash")?)
        || report.game_code != "C2SP"
        || report.revision != 0
        || !report
            .eu_tables
            .is_some_and(|s| s.known_cartridge_marker && s.inconsistent_scripts == 0)
    {
        return Err("unconfirmed EU profile or digest mismatch".into());
    }
    let p = report.arm9;
    let offset = p.entry.checked_sub(p.ram).ok_or("invalid program entry")? as usize;
    if !p.entry.is_multiple_of(4) || offset < 2048 || p.size.saturating_sub(offset) < WINDOW {
        return Err("entry outside supported window".into());
    }
    file.seek(SeekFrom::Start((p.offset + offset) as u64))?;
    let mut code = [0; WINDOW];
    file.read_exact(&mut code)?;
    let image = Image {
        start: p.entry,
        window: &code,
    };
    if trace {
        trace::private(&image)?;
    } else if control {
        sample_control(&image)?;
    } else {
        sample(&image)?;
    }
    Ok(())
}

fn main() -> std::process::ExitCode {
    match execute() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("entry-probe: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // Independent synthetic program with a different layout, condition,
    // comparison and observable state from the cartridge entry.
    #[test]
    fn synthetic_poll_waits_for_a_different_line_and_respects_the_cap() {
        let words: [u32; 9] = [
            0xe3a0_5301, // mov r5, #0x04000000
            0xe3a0_1001, // mov r1, #1
            0xe1d5_20b6, // ldrh r2, [r5, #6]
            0xe352_0007, // cmp r2, #7
            0x0a00_0000, // beq publish
            0xeaff_fffb, // b read
            0xe585_1208, // str r1, [r5, #0x208]
            0xe3a0_302a, // mov r3, #42
            0xee13_0f10, // mrc p15 (boundary)
        ];
        let bytes: Vec<_> = words.into_iter().flat_map(u32::to_le_bytes).collect();
        let image = Image {
            start: 0x1000,
            window: &bytes,
        };
        let reached = run(&image, |i| i % LINES).unwrap();
        assert_eq!(
            (
                reached.steps,
                reached.reads,
                reached.writes,
                reached.irq_enabled
            ),
            (35, 8, 1, Some(true))
        );
        assert_eq!(run(&image, |_| 6), Err(Fault::Limit));
        assert_eq!(run(&image, |_| 263), Err(Fault::VideoInput));
        // The EU experiment feeds a constant zero first. This other program
        // needs line seven, so that environment necessarily reaches the cap.
        assert_eq!(sample(&image), Err(Fault::Limit));
    }
}
