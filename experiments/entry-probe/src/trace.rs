//! One comparison campaign. File access is explicit and read-only. Report
//! counts and the first failing index, never a private PC, value or opcode.
use crate::control;
use crate::machine::{Fault, Image, LINES, Stop, run, run_observed};
use sky_core::trace::witness::{MAX_BYTES, Witness};
use sky_core::trace::{self, Action, Counts, Difference, Event, Stage, Trace, Unit};
use std::ffi::OsStr;
use std::hint::black_box;
use std::io::Read;
use std::time::Instant;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub(super) fn witness(reference: &OsStr, candidate: &OsStr) -> Result<()> {
    fn read(path: &OsStr) -> Result<Witness> {
        let file = sky_inspect::open_read_only(path)?;
        let mut bytes = Vec::new();
        file.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes)?;
        Witness::import(&bytes).map_err(|why| format!("witness rejected: {why:?}").into())
    }
    let a = read(reference)?;
    let b = read(candidate)?;
    a.compare(&b)
        .map_err(|why| format!("witness mismatch: {why:?}"))?;
    println!(
        "version={} handoff_readings=5 equal=true same_source={}",
        trace::VERSION,
        a.same_source(&b)
    );
    Ok(())
}

fn compare(a: &[Event], b: &[Event]) -> std::result::Result<(), Difference> {
    Trace::new(Unit::RetiredInstructions, a).compare(Trace::new(Unit::RetiredInstructions, b))
}

const HOLDS: [u32; 3] = [1, 3, 11];
const MAX_ROWS: usize = 12_000;
const VCOUNT: Action = Action::Read {
    address: 0x0400_0006,
    width: 2,
};
const IME: Action = Action::Write {
    address: 0x0400_0208,
    width: 4,
};

fn collect(image: &Image<'_>, poll: impl FnMut(u32) -> u32, out: &mut Vec<Event>) -> Result<Stop> {
    out.clear();
    let stop = run_observed(image, poll, |r| out.push(r))?;
    control::observe(image, &stop)?.record(&stop, |r| out.push(r));
    Ok(stop)
}

/// Only the one-poll shape is observed. Generate every repetition from
/// the prescribed VCOUNT schedule, independently of branches in the tested run.
struct Pattern {
    once: Vec<Event>,
    poll: usize,
    target: u32,
    end: Stop,
}
impl Pattern {
    fn measure(image: &Image<'_>, target: u32, steps: u32) -> Result<Self> {
        let mut once = Vec::with_capacity(32);
        let end = collect(image, |_| target, &mut once)?;
        let poll = once
            .iter()
            .position(|row| row.action == VCOUNT)
            .ok_or("missing video read")?;
        if end.steps != steps
            || end.reads != 1
            || end.writes != 1
            || end.irq_enabled != Some(false)
            || end.link.is_none()
            || end.cp_crn != 1
            || poll + 4 != steps as usize
            || once.len() != steps as usize + 5
            || once[poll].sample != Some(target)
            || once[poll + 1].action != Action::Compute
            || once[poll + 2].action != Action::Branch(once[poll].pc.wrapping_add(12))
            || once[poll + 3].action != Action::Branch(end.pc)
            || !once[..poll]
                .iter()
                .any(|e| e.action == IME && e.sample == Some(0))
            || once[steps as usize].stage != Stage::Waiting
            || once[steps as usize].action != Action::ControlRead(1)
            || !once[steps as usize + 1..once.len() - 1]
                .iter()
                .all(|e| e.stage == Stage::Projected)
            || once
                .last()
                .is_none_or(|e| e.stage != Stage::Rejected || e.action != Action::ControlWrite(1))
            || run(image, |_| (target + 1) % LINES) != Err(Fault::Limit)
        {
            return Err(Fault::Inconsistent.into());
        }
        Ok(Self {
            once,
            poll,
            target,
            end,
        })
    }

    fn expected(&self, start: u32, hold: u32, out: &mut Vec<Event>) -> u32 {
        out.clear();
        let p = self.poll;
        out.extend_from_slice(&self.once[..p]);
        let miss = (self.target + LINES - start) % LINES * hold;
        for i in 0..miss {
            let at = self.once[p].at + u64::from(3 * i);
            out.push(Event {
                at,
                sample: Some((start + i / hold) % LINES),
                ..self.once[p]
            });
            out.push(Event {
                at: at + 1,
                ..self.once[p + 1]
            });
            let branch = Event {
                at: at + 2,
                action: Action::Branch(self.once[p].pc),
                ..self.once[p + 2]
            };
            out.push(branch);
            out.push(Event {
                stage: Stage::Waiting,
                ..branch
            });
        }
        out.extend(self.once[p..].iter().map(|r| Event {
            at: r.at + u64::from(3 * miss),
            ..*r
        }));
        miss
    }
}

fn verify(image: &Image<'_>, pattern: &Pattern) -> Result<Counts> {
    if !trace::verify_reader(compare) {
        return Err("trace conformance failed".into());
    }
    let mut expected = Vec::with_capacity(MAX_ROWS);
    let mut actual = Vec::with_capacity(MAX_ROWS);
    let mut counts = Counts::default();
    for hold in HOLDS {
        for start in 0..LINES {
            let poll = |i| (start + i / hold) % LINES;
            let miss = pattern.expected(start, hold, &mut expected);
            let stop = collect(image, poll, &mut actual)?;
            compare(&expected, &actual)
                .map_err(|d| format!("start={start} hold={hold} first={d:?}"))?;
            if run(image, poll)? != stop
                || stop.steps != pattern.end.steps + 3 * miss
                || stop.reads != miss + 1
                || stop.writes != 1
                || stop.link != pattern.end.link
                || stop.pc != pattern.end.pc
                || stop.irq_enabled != Some(false)
                || stop.cp_crn != 1
            {
                return Err(Fault::Inconsistent.into());
            }
            for row in &actual {
                counts.record(row);
            }
        }
    }
    Ok(counts)
}

fn timing<const RECORD: bool>(image: &Image<'_>, rows: &mut Vec<Event>) -> Result<(u64, f64)> {
    let mut retired = 0;
    let start_time = Instant::now();
    for hold in HOLDS {
        for start in 0..LINES {
            let poll = |i| (start + i / hold) % LINES;
            let stop = if RECORD {
                let stop = collect(image, poll, rows)?;
                black_box(&rows);
                stop
            } else {
                let stop = run(image, poll)?;
                black_box(control::observe(image, &stop)?);
                stop
            };
            retired += u64::from(black_box(stop).steps);
        }
    }
    Ok((retired, start_time.elapsed().as_secs_f64() * 1000.0))
}

fn campaign(image: &Image<'_>, target: u32, steps: u32, source: &str) -> Result<()> {
    let pattern = Pattern::measure(image, target, steps)?;
    let counts = verify(image, &pattern)?;
    let mut rows = Vec::with_capacity(MAX_ROWS);
    let mut ms = [[0.0; 5]; 2];
    for pass in 0..6 {
        for offset in 0..2 {
            let mode = (pass + offset) % 2;
            let (n, duration) = if mode == 0 {
                timing::<false>(image, &mut rows)
            } else {
                timing::<true>(image, &mut rows)
            }?;
            if n != counts.retired {
                return Err(Fault::Inconsistent.into());
            }
            if pass > 0 {
                ms[mode][pass - 1] = duration;
            }
        }
    }
    for times in &mut ms {
        times.sort_by(f64::total_cmp);
    }
    println!(
        "version={} source={source} cases=789 mutations=4 equal=true {counts:?}",
        trace::VERSION
    );
    println!(
        "unit=retired_instructions samples=5 warmups=1 untraced_ms={:.3} traced_ms={:.3}",
        ms[0][2], ms[1][2]
    );
    Ok(())
}

// Original fixture. It waits for line 7, uses distinct registers, sets an
// ignored IME bit, then projects two immediate operations on unknown c1.
const PROGRAM: [u32; 12] = [
    0xe3a0_5301,
    0xe3a0_8002,
    0xe585_8208,
    0xe1d5_20b6,
    0xe352_0007,
    0x1aff_fffc,
    0xeb00_0000,
    0,
    0xee11_7f10,
    0xe3c7_6901,
    0xe386_6902,
    0xee01_6f10,
];

pub(super) fn synthetic() -> Result<()> {
    let bytes: Vec<_> = PROGRAM.into_iter().flat_map(u32::to_le_bytes).collect();
    campaign(
        &Image {
            start: 0x3000,
            window: &bytes,
        },
        7,
        7,
        "synthetic",
    )
}

pub(super) fn private(image: &Image<'_>) -> Result<()> {
    campaign(image, 0, 6, "verified_local")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_start_lines_and_holds_match_with_or_without_observation() {
        let bytes: Vec<_> = PROGRAM.into_iter().flat_map(u32::to_le_bytes).collect();
        let image = Image {
            start: 0x3000,
            window: &bytes,
        };
        let shape = Pattern::measure(&image, 7, 7).unwrap();
        let counts = verify(&image, &shape).unwrap();
        let misses = 263 * 131 * 15;
        assert_eq!(
            counts,
            Counts {
                retired: 789 * 7 + 3 * misses,
                reads: 789 + misses,
                writes: 789,
                external: 0,
                waits: 789 + misses,
                projected: 789 * 3,
                rejected: 789
            }
        );
    }

    #[test]
    fn a_refusal_has_no_retirement_or_invented_access() {
        let bytes: Vec<_> = PROGRAM.into_iter().flat_map(u32::to_le_bytes).collect();
        let image = Image {
            start: 0x3000,
            window: &bytes,
        };
        let mut rows = Vec::new();
        let result = run_observed(&image, |_| LINES, |r| rows.push(r));
        assert_eq!(result, Err(Fault::VideoInput));
        let end = rows.last().unwrap();
        assert_eq!(
            (end.pc, end.at, end.stage, end.action),
            (0x300c, 3, Stage::Rejected, Action::Stop)
        );
        assert_eq!(rows.len(), 4);
    }
}
