//! Adapter for the same versioned comparison used by the ARM9 entry probe.
use super::blocks::{self, Injection};
use super::ir::Bus;
use super::model::{BASE, Bank, Case, Edit, Event, Observation, Recorder};
use super::reference;
use sky_core::trace::{self, Action, Actor, Cause, Counts, Difference, Mode, Stage, Trace, Unit};
use std::hint::black_box;
use std::time::Instant;

struct Rows(Vec<trace::Event>);
impl Rows {
    fn new() -> Self {
        Self(Vec::with_capacity(32))
    }
}

impl Recorder for Rows {
    fn reset(&mut self) {
        self.0.clear();
    }
    fn observe(&mut self, row: Observation) {
        let s = row.state;
        let mut event = trace::Event {
            at: s.tick.into(),
            actor: Actor::Scheduler,
            mode: Mode::External,
            pc: 0,
            generation: s.resident.generation.into(),
            stage: Stage::External,
            action: Action::Compute,
            sample: None,
        };
        event.action = match row.event {
            Event::Retire { at, source, bus } => {
                event.actor = Actor::Arm9;
                event.pc = at.address;
                event.mode = if at.thumb { Mode::Thumb } else { Mode::Arm };
                event.stage = Stage::Retired;
                // Preserve the generation latched at fetch, even if a reload
                // occurred while the instruction was already in flight.
                event.generation = source.map_or(1, |r| r.generation.into());
                if bus == Bus::WriteData {
                    event.sample = Some(s.data);
                    Action::Write {
                        address: 0,
                        width: 4,
                    }
                } else {
                    let access = match bus {
                        Bus::ReadData => Some((0, 0)),
                        Bus::ReadEntry => Some((4, 1)),
                        Bus::ReadReturn => Some((8, 2)),
                        Bus::Idle | Bus::WriteData => None,
                    };
                    if let Some((address, reg)) = access {
                        event.sample = Some(s.regs[reg]);
                        Action::Read { address, width: 4 }
                    } else if at.thumb != s.pc.thumb {
                        Action::Branch(s.pc.address)
                    } else {
                        event.sample = Some(s.regs[0]);
                        Action::Compute
                    }
                }
            }
            Event::Actor { observed } => {
                event.actor = Actor::Peer;
                event.sample = Some(observed);
                Action::ReadWrite
            }
            Event::Reload => {
                event.sample = Some(u32::from(s.resident.bank == Bank::B));
                Action::Replace
            }
            Event::IrqRaised => Action::Raise,
            Event::IrqTaken => Action::Take,
        };
        self.0.push(event);
    }
}

fn compare(expected: &[trace::Event], observed: &[trace::Event]) -> Result<(), Difference> {
    Trace::new(Unit::SyntheticTick, expected).compare(Trace::new(Unit::SyntheticTick, observed))
}

fn negative() {
    assert!(trace::verify_reader(compare));
    // Both genuine injected bugs preserve the final synthetic state.
    let mut a = Rows::new();
    let mut b = Rows::new();
    let stale = Case {
        reload_at: 17,
        replacement: Bank::A,
        ..BASE
    };
    for (case, injection, index, cause) in [
        (BASE, Injection::DoubleWrite, 3, Cause::Duplicate),
        (stale, Injection::StaleEntry, 15, Cause::StaleGeneration),
    ] {
        let expected = reference::run_with(case, Edit::Reload, &mut a).unwrap();
        let actual = blocks::run(case, &mut b, 6, injection).unwrap();
        assert_eq!(expected, actual);
        assert_eq!(compare(&a.0, &b.0), Err(Difference { index, cause }));
    }
}

fn scenarios() -> impl Iterator<Item = Case> {
    [1_u32, 3, 11].into_iter().flat_map(|hold| {
        (0..263_u32).map(move |start| {
            let interior = (start + hold) % 2 == 0;
            let ticks = if interior { 33 } else { 37 };
            Case {
                initial: if start % 3 == 0 { Bank::B } else { Bank::A },
                replacement: if hold == 3 { Bank::A } else { Bank::B },
                seed: start.rotate_left(26) ^ hold,
                indirect: if interior { 0x2003 } else { 0x2001 },
                actor_at: (start % ticks) as u8,
                reload_at: ((start + hold) % ticks) as u8,
                irq_at: ((start * hold + 1) % ticks) as u8,
            }
        })
    })
}

fn verify() -> (Counts, u64, u64, u64) {
    negative();
    let mut counts = Counts::default();
    let (mut ticks, mut arm, mut thumb) = (0, 0, 0);
    let mut a = Rows::new();
    let mut b = Rows::new();
    for case in scenarios() {
        let expected = reference::run_with(case, Edit::Reload, &mut a).unwrap();
        let actual = blocks::run(case, &mut b, 6, Injection::None).unwrap();
        assert_eq!(expected, actual);
        assert_eq!(
            reference::run_with(case, Edit::Reload, &mut ()),
            Ok(expected)
        );
        assert_eq!(blocks::run(case, &mut (), 6, Injection::None), Ok(expected));
        compare(&a.0, &b.0).unwrap();
        ticks += u64::from(actual.tick);
        for row in &b.0 {
            counts.record(row);
            arm += u64::from(row.mode == Mode::Arm);
            thumb += u64::from(row.mode == Mode::Thumb);
        }
    }
    assert_eq!(counts.retired, arm + thumb);
    (counts, ticks, arm, thumb)
}

fn timing(sink: &mut impl Recorder, ticks: u64) -> f64 {
    const REPEATS: u64 = 64;
    let mut elapsed = 0;
    let start = Instant::now();
    for _ in 0..REPEATS {
        for case in scenarios() {
            let result = blocks::run(black_box(case), sink, 6, Injection::None).unwrap();
            elapsed += u64::from(black_box(result).tick);
            black_box(&sink);
        }
    }
    let duration = start.elapsed();
    assert_eq!(elapsed, ticks * REPEATS);
    duration.as_secs_f64() * 1000.0 / REPEATS as f64
}

pub(super) fn campaign() {
    let (counts, ticks, arm, thumb) = verify();
    let mut times = [[0.0; 5]; 2];
    let mut rows = Rows::new();
    for pass in 0..6 {
        for offset in 0..2 {
            let mode = (pass + offset) % 2;
            let duration = if mode == 0 {
                timing(&mut (), ticks)
            } else {
                timing(&mut rows, ticks)
            };
            if pass > 0 {
                times[mode][pass - 1] = duration;
            }
        }
    }
    for line in &mut times {
        line.sort_by(f64::total_cmp);
    }
    println!(
        "version={} source=boundary cases=789 mutations=4 injections=2 equal=true {counts:?}",
        trace::VERSION
    );
    println!(
        "unit=synthetic_tick ticks={ticks} arm={arm} thumb={thumb} samples=5 warmups=1 untraced_ms={:.3} traced_ms={:.3}",
        times[0][2], times[1][2]
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn both_engines_all_schedules_and_first_differences() {
        let (counts, ticks, arm, thumb) = super::verify();
        // 393 interior starts skip one Thumb load on each of two passes.
        let interior = 3 * 131;
        assert_eq!(ticks, 789 * 36 - interior * 4);
        assert_eq!(arm, 789 * 11);
        assert_eq!(thumb, 789 * 12 - interior * 2);
        assert_eq!(counts.writes, 789 * 7);
        assert_eq!(counts.external, 789 * 4);
    }
}
