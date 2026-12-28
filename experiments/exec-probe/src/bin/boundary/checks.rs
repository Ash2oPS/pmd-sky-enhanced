use super::blocks::{self, Injection};
use super::model::*;
use super::reference;

pub(super) fn first_difference(left: &Trace, right: &Trace) -> Option<usize> {
    left.iter()
        .zip(right)
        .position(|(a, b)| a != b)
        .or_else(|| (left.len() != right.len()).then_some(left.len().min(right.len())))
}

fn compare(case: Case, limit: usize, oracle: &mut Trace, trial: &mut Trace) -> Outcome {
    let a = reference::run(case, oracle);
    let b = blocks::run(case, trial, limit, Injection::None);
    if let Some(i) = first_difference(oracle, trial) {
        panic!(
            "{case:?}, limit {limit}, event {i}, expected {:?}, got {:?}",
            oracle.get(i),
            trial.get(i)
        );
    }
    assert_eq!(a, b, "exit for {case:?}");
    a
}

fn hand_checks() {
    let (mut reference, mut candidate) = (Vec::new(), Vec::new());
    let mut run = |case| {
        let state = compare(case, 6, &mut reference, &mut candidate).unwrap();
        (state, reference.clone())
    };
    let (normal, trace) = run(BASE);
    assert_eq!((normal.data, normal.tick, trace.len()), (64, 36, 23));
    assert_eq!(
        trace[4].state.pc,
        Pc {
            address: 0x2000,
            thumb: true
        }
    );
    assert_eq!(
        trace[10].state.pc,
        Pc {
            address: 0x1100,
            thumb: false
        }
    );
    let (inside, trace) = run(Case {
        indirect: 0x2003,
        ..BASE
    });
    assert_eq!((inside.tick, inside.data, trace.len()), (32, 64, 21));
    assert_eq!(
        trace[4].state.pc,
        Pc {
            address: 0x2002,
            thumb: true
        }
    );

    // The IRQ raised during the first load is delivered after it. The next
    // store eventually overwrites the handler's data, so final RAM is not enough.
    let (irq, trace) = run(Case { irq_at: 1, ..BASE });
    assert_eq!(irq, normal);
    assert_eq!((trace[0].event, trace[0].state.tick), (Event::IrqRaised, 1));
    let taken = trace[2];
    assert_eq!(
        (
            taken.event,
            taken.state.tick,
            taken.state.regs[0],
            taken.state.data
        ),
        (Event::IrqTaken, 2, 0, 16)
    );

    let (_, trace) = run(Case {
        actor_at: 5,
        reload_at: 5,
        irq_at: 5,
        ..BASE
    });
    assert!(matches!(
        trace[2].event,
        Event::Retire {
            bus: crate::ir::Bus::WriteData,
            ..
        }
    ));
    assert_eq!(trace[3].event, Event::Actor { observed: 5 });
    assert_eq!(trace[4].event, Event::Reload);
    assert_eq!(trace[5].event, Event::IrqRaised);
    assert_eq!(
        (trace[6].event, trace[6].state.data),
        (Event::IrqTaken, 0xa5a5_a59d)
    );
    let (before, trace) = run(Case {
        actor_at: 4,
        ..BASE
    });
    assert_eq!(trace[2].event, Event::Actor { observed: 0 });
    assert_eq!(before, normal);

    // Replacing A during its first store leaves that store latched, while
    // the next fetched adjustment is B's subtraction of 17.
    let (swapped, trace) = run(Case {
        reload_at: 12,
        ..BASE
    });
    assert_eq!(swapped.data, (-28_i32) as u32);
    let store = trace.iter().find(|row| row.state.tick == 13).unwrap();
    assert!(matches!(
        store.event,
        Event::Retire {
            source: Some(Resident {
                bank: Bank::A,
                generation: 1
            }),
            bus: crate::ir::Bus::WriteData,
            ..
        }
    ));
    assert_eq!(
        store.state.resident,
        Resident {
            bank: Bank::B,
            generation: 2
        }
    );
    assert_eq!(store.state.data, 28);
    assert_eq!(
        run(Case {
            reload_at: 17,
            ..BASE
        })
        .0
        .data,
        (-8_i32) as u32
    );

    let (_, trace) = run(Case {
        seed: 0x7fff_fff0,
        irq_at: 11,
        ..BASE
    });
    let saved = trace
        .iter()
        .find(|row| row.event == Event::IrqTaken)
        .unwrap()
        .state;
    assert_eq!(
        saved.pc,
        Pc {
            address: 0x2004,
            thumb: true
        }
    );
    assert_eq!(saved.nzcv, [true, false, false, true]);
}

fn fault_checks() {
    let (mut a, mut b) = (Vec::new(), Vec::new());
    for (indirect, expected) in [
        (
            0x2000,
            Fault::Missing(Pc {
                address: 0x2000,
                thumb: false,
            }),
        ),
        (0x2002, Fault::Alignment(0x2002)),
        (
            0x200d,
            Fault::Missing(Pc {
                address: 0x200c,
                thumb: true,
            }),
        ),
        (0x1000, Fault::Deadline),
    ] {
        let outcome = compare(Case { indirect, ..BASE }, 6, &mut a, &mut b);
        assert_eq!(outcome, Err(expected));
    }
    assert_eq!(
        blocks::run(Case { irq_at: 0, ..BASE }, &mut b, 0, Injection::None),
        Err(Fault::Deadline)
    );
    assert!(b.is_empty());
    let mut exhausted = State::new(BASE);
    exhausted.resident.generation = u8::MAX;
    let original = exhausted;
    assert_eq!(exhausted.reload(&mut b, Bank::B), Err(Fault::Generation));
    assert_eq!(exhausted, original);
    assert!(b.is_empty());
}

fn mutation_checks() {
    let (mut oracle, mut broken) = (Vec::new(), Vec::new());
    for (injection, case, first, equal_exit) in [
        (Injection::EarlyIrq, Case { irq_at: 1, ..BASE }, 1, false),
        (
            Injection::WrongTie,
            Case {
                actor_at: 5,
                ..BASE
            },
            2,
            false,
        ),
        (Injection::DoubleWrite, BASE, 3, true),
        (
            Injection::StaleEntry,
            Case {
                reload_at: 17,
                ..BASE
            },
            15,
            false,
        ),
        (
            Injection::StaleEntry,
            Case {
                reload_at: 17,
                replacement: Bank::A,
                ..BASE
            },
            15,
            true,
        ),
    ] {
        let a = reference::run(case, &mut oracle).unwrap();
        let b = blocks::run(case, &mut broken, 6, injection).unwrap();
        assert_eq!(first_difference(&oracle, &broken), Some(first));
        assert_eq!(a == b, equal_exit);
    }
}

pub fn self_test(benchmark_cases: &[Case]) {
    hand_checks();
    fault_checks();
    mutation_checks();
    let (mut oracle, mut trial) = (Vec::new(), Vec::new());
    for &case in benchmark_cases {
        compare(case, 6, &mut oracle, &mut trial).unwrap();
    }
}

#[derive(Default, Debug)]
pub struct Totals {
    pub cases: u64,
    pub retired: u64,
    pub stores: u64,
    pub branches: u64,
    pub irq: u64,
    pub delayed: u64,
    pub reads: u64,
    pub reloads: u64,
    pub observed_sum: u64,
    pub final_sum: u64,
}

impl Totals {
    fn check(&mut self, case: Case, stop: State, trace: &Trace) {
        self.cases += 1;
        self.final_sum += u64::from(stop.data);
        assert!(!stop.pending);
        for row in trace {
            match row.event {
                Event::Retire { at, bus, .. } => {
                    self.retired += 1;
                    self.stores += u64::from(bus == crate::ir::Bus::WriteData);
                    self.branches += u64::from(at.thumb != row.state.pc.thumb);
                }
                Event::Actor { observed } => {
                    self.reads += 1;
                    self.observed_sum += u64::from(observed);
                }
                Event::IrqTaken => {
                    self.irq += 1;
                    let delay = row.state.tick.checked_sub(case.irq_at).unwrap();
                    assert!(delay <= 1);
                    self.delayed += u64::from(delay != 0);
                }
                Event::Reload => self.reloads += 1,
                Event::IrqRaised => assert_eq!(row.state.tick, case.irq_at),
            }
        }
    }
}

pub fn sweep() -> Totals {
    let (mut a, mut b) = (Vec::with_capacity(32), Vec::with_capacity(32));
    let mut total = Totals::default();
    for (initial, replacement, seed) in [
        (Bank::A, Bank::B, 0),
        (Bank::B, Bank::A, 0xffff_fff8),
        (Bank::A, Bank::A, 0x7fff_fff0),
        (Bank::B, Bank::B, 0x8000_0011),
    ] {
        for (indirect, duration) in [(0x2001, 36), (0x2003, 32)] {
            let times = (0..=duration).chain([NEVER]);
            for actor_at in times.clone() {
                for reload_at in times.clone() {
                    for irq_at in times.clone() {
                        let case = Case {
                            initial,
                            replacement,
                            seed,
                            indirect,
                            actor_at,
                            reload_at,
                            irq_at,
                        };
                        let stop = compare(case, 6, &mut a, &mut b).unwrap();
                        assert_eq!(stop.tick, duration);
                        total.check(case, stop, &a);
                    }
                }
            }
        }
    }
    assert_eq!(total.cases, 376_704);
    assert_eq!(total.retired, 8_349_760);
    assert_eq!(total.stores, total.cases * 6);
    assert_eq!(total.branches, total.cases * 4);
    assert_eq!(
        (total.irq, total.reads, total.reloads),
        (366_304, 366_304, 366_304)
    );
    assert_eq!(total.delayed, 125_952);
    // Independent event timeline evaluated without either execution engine.
    assert_eq!(total.observed_sum, 793_516_681_946_904);
    assert_eq!(total.final_sum, 831_725_968_340_420);
    total
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_timeline() {
        hand_checks();
    }
    #[test]
    fn invalid_targets_and_limits() {
        fault_checks();
    }
    #[test]
    fn injected_failures_leave_distinct_traces() {
        mutation_checks();
    }
    #[test]
    fn slicing_does_not_change_effects() {
        let (mut a, mut b) = (Vec::new(), Vec::new());
        for tick in 0..=36 {
            for limit in 1..=6 {
                let case = Case {
                    actor_at: tick,
                    reload_at: tick,
                    irq_at: tick,
                    ..BASE
                };
                compare(case, limit, &mut a, &mut b).unwrap();
            }
        }
    }
}
