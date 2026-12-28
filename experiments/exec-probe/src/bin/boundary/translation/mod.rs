//! Optional generated-block experiment. No input from files, devices or clocks
//! enters the simulated state. Timing follows the correctness sweep.
mod bench;
mod driver;
mod templates;

use crate::checks::first_difference;
use crate::model::*;
use crate::reference;
use driver::{CLEAN, DUPLICATE, OVERRUN, STALE, Stats};

type Scenario = (Case, Edit);

fn agree(scenario: Scenario, oracle: &mut Trace, trial: &mut Trace, stats: &mut Stats) -> Outcome {
    let (case, edit) = scenario;
    let expected = reference::run_with(case, edit, oracle);
    for mode in ["precise", "generated", "counted"] {
        let actual = match mode {
            "precise" => driver::run::<false, false, CLEAN>(case, edit, trial, stats),
            "generated" => driver::run::<true, false, CLEAN>(case, edit, trial, stats),
            _ => driver::run::<true, true, CLEAN>(case, edit, trial, stats),
        };
        if let Some(i) = first_difference(oracle, trial) {
            panic!(
                "{scenario:?}, {mode}, at {i}: expected {:?}, got {:?}",
                oracle.get(i),
                trial.get(i)
            );
        }
        assert_eq!(expected, actual, "{scenario:?}, {mode}");
    }
    assert_eq!(expected, reference::run_with(case, edit, &mut ()));
    assert_eq!(
        expected,
        driver::run::<true, false, CLEAN>(case, edit, &mut (), stats)
    );
    assert_eq!(
        expected,
        driver::run::<false, false, CLEAN>(case, edit, &mut (), stats)
    );
    expected
}

fn edited(at: u8, edit: Edit) -> Scenario {
    (
        Case {
            replacement: Bank::A,
            reload_at: at,
            ..BASE
        },
        edit,
    )
}

fn answers() {
    let mut oracle = Trace::new();
    let mut trial = Trace::new();
    let mut stats = Stats::default();
    let regular = agree((BASE, Edit::Reload), &mut oracle, &mut trial, &mut stats).unwrap();
    assert_eq!((regular.tick, regular.data, stats.blocks), (36, 64, 5));
    assert_eq!((stats.generated, stats.interpreted), (23, 0));
    let interior = (
        Case {
            indirect: 0x2003,
            ..BASE
        },
        Edit::Reload,
    );
    stats = Stats::default();
    let inside = agree(interior, &mut oracle, &mut trial, &mut stats).unwrap();
    assert_eq!(
        (inside.tick, inside.data, stats.interior_targets),
        (32, 64, 2)
    );
    assert_eq!((stats.generated, stats.interpreted), (11, 10));

    for (at, expected) in [(12, 140), (13, 140), (14, 102), (17, 102), (28, 64)] {
        stats = Stats::default();
        let state = agree(edited(at, Edit::Patch), &mut oracle, &mut trial, &mut stats).unwrap();
        assert_eq!(state.data, expected, "patch at {at}");
        assert_eq!(stats.invalidations, 1);
        if at == 12 {
            assert_eq!(stats.split_exits, 1);
            assert_eq!(stats.no_template, 1);
            let store = trial.iter().find(|row| row.state.tick == 13).unwrap();
            assert!(matches!(
                store.event,
                Event::Retire {
                    source: Some(Resident { generation: 1, .. }),
                    bus: crate::ir::Bus::WriteData,
                    ..
                }
            ));
            assert_eq!((store.state.resident.generation, store.state.data), (2, 28));
        }
    }

    stats = Stats::default();
    let simultaneous = Case {
        irq_at: 11,
        actor_at: 11,
        reload_at: 11,
        ..BASE
    };
    agree(
        (simultaneous, Edit::Reload),
        &mut oracle,
        &mut trial,
        &mut stats,
    )
    .unwrap();
    assert_eq!(stats.exact_exits, 1);
    let at = trial.iter().position(|row| row.state.tick == 11).unwrap();
    assert!(matches!(trial[at].event, Event::Retire { .. }));
    assert_eq!(trial[at + 1].event, Event::Actor { observed: 5 });
    assert_eq!(trial[at + 2].event, Event::Reload);
    assert_eq!(trial[at + 3].event, Event::IrqRaised);
    assert_eq!(trial[at + 4].event, Event::IrqTaken);

    let fault = agree(
        edited(12, Edit::UnknownWord),
        &mut oracle,
        &mut trial,
        &mut stats,
    );
    assert_eq!(fault, Err(Fault::BadWord(0xde00)));
    let last = trial.last().unwrap().state;
    assert_eq!((last.tick, last.pc.address, last.data), (13, 0x2006, 28));
    for indirect in [0x2000, 0x2002, 0x200d, 0x1000, u32::MAX] {
        let case = Case { indirect, ..BASE };
        assert!(agree((case, Edit::Reload), &mut oracle, &mut trial, &mut stats).is_err());
    }
}

fn detect<const FAULT: u8>(scenario: Scenario, first: usize, equal_exit: bool) {
    let (case, edit) = scenario;
    let (mut oracle, mut broken) = (Trace::new(), Trace::new());
    let expected = reference::run_with(case, edit, &mut oracle);
    let mutant = driver::run::<true, false, FAULT>(case, edit, &mut broken, &mut Stats::default());
    assert_eq!(
        first_difference(&oracle, &broken),
        Some(first),
        "{scenario:?}"
    );
    assert_eq!(expected == mutant, equal_exit, "{scenario:?}");
}

fn negatives() {
    detect::<{ driver::EARLY_IRQ }>((Case { irq_at: 1, ..BASE }, Edit::Reload), 1, false);
    detect::<{ driver::WRONG_TIE }>(
        (
            Case {
                actor_at: 5,
                ..BASE
            },
            Edit::Reload,
        ),
        2,
        false,
    );
    detect::<{ driver::WRONG_BUS }>((BASE, Edit::Reload), 0, true);
    detect::<DUPLICATE>((BASE, Edit::Reload), 3, true);
    detect::<OVERRUN>(
        (
            Case {
                actor_at: 4,
                ..BASE
            },
            Edit::Reload,
        ),
        2,
        true,
    );
    detect::<STALE>(
        (
            Case {
                reload_at: 17,
                ..BASE
            },
            Edit::Reload,
        ),
        15,
        false,
    );
    detect::<STALE>(edited(17, Edit::Reload), 15, true);
    detect::<STALE>(edited(17, Edit::Patch), 15, false);
    detect::<STALE>(edited(17, Edit::UnknownWord), 15, false);
}

fn sweep() {
    let (mut oracle, mut trial) = (Trace::with_capacity(32), Trace::with_capacity(32));
    let mut stats = Stats::default();
    let mut cases = 0u64;
    let mut stores = 0u64;
    let mut retired = 0u64;
    let mut ticks = 0u64;
    let mut thumb = 0u64;
    let mut sums = [0u64; 2];
    for (initial, replacement, seed, edit) in [
        (Bank::A, Bank::B, 0, Edit::Reload),
        (Bank::B, Bank::A, 0xffff_fff8, Edit::Reload),
        (Bank::A, Bank::A, 0x7fff_fff0, Edit::Reload),
        (Bank::B, Bank::B, 0x8000_0011, Edit::Reload),
        (Bank::A, Bank::A, 0, Edit::Patch),
        (Bank::B, Bank::B, 0xffff_fff8, Edit::Patch),
    ] {
        for (indirect, duration, count) in [(0x2001, 36, 23), (0x2003, 32, 21)] {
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
                        let stop =
                            agree((case, edit), &mut oracle, &mut trial, &mut stats).unwrap();
                        assert_eq!(stop.tick, duration);
                        ticks += u64::from(stop.tick);
                        thumb += oracle
                            .iter()
                            .filter(|row| {
                                matches!(
                                    row.event,
                                    Event::Retire {
                                        at: Pc { thumb: true, .. },
                                        ..
                                    }
                                )
                            })
                            .count() as u64;
                        retired += count;
                        cases += 1;
                        sums[usize::from(edit == Edit::Patch)] += u64::from(stop.data);
                        stores += oracle
                            .iter()
                            .filter(|row| {
                                matches!(
                                    row.event,
                                    Event::Retire {
                                        bus: crate::ir::Bus::WriteData,
                                        ..
                                    }
                                )
                            })
                            .count() as u64;
                    }
                }
            }
        }
    }
    assert_eq!(cases, 565_056);
    assert_eq!(stores, 6 * cases);
    assert_eq!(retired, stats.generated + stats.interpreted);
    assert_eq!((ticks, thumb), (19_398_720, 6_309_024));
    assert_eq!(stats.mode_barriers, 4 * cases);
    assert_eq!(stats.irq_barriers, 549_456);
    // Independent event timeline. See EXP-0020 for the counting rules.
    assert_eq!(sums, [831_725_968_340_420, 323_084_627_234_960]);
    assert_eq!(stats.blocks, 2_261_216);
    assert_eq!(stats.generated, 7_085_088);
    assert_eq!(stats.interpreted, 5_439_552);
    assert_eq!(stats.exact_exits, 499_292);
    assert_eq!(stats.split_exits, 403_032);
    assert_eq!(stats.invalidations, 549_456);
    assert_eq!(stats.no_template, 92_416);
    assert_eq!(stats.interior_targets, 2 * 6 * 34u64.pow(3));
    println!(
        "cases={cases} retired={retired} stores={stores} reload_sum={} patch_sum={} negative_controls=9",
        sums[0], sums[1]
    );
    println!(
        "ir_version={} ticks={ticks} arm={} thumb={thumb}",
        crate::ir::VERSION,
        retired - thumb
    );
    println!("{stats:?}");
}

pub(super) fn experiment() {
    answers();
    negatives();
    sweep();
    bench::measure();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_shared_bus_error_needs_the_independent_witness() {
        let (mut oracle, mut precise, mut generated) = (Trace::new(), Trace::new(), Trace::new());
        let mut stats = Stats::default();
        let expected = reference::run(BASE, &mut oracle);
        assert_eq!(
            expected,
            driver::run::<false, false, { driver::WRONG_BUS }>(
                BASE,
                Edit::Reload,
                &mut precise,
                &mut stats
            )
        );
        assert_eq!(
            expected,
            driver::run::<true, false, { driver::WRONG_BUS }>(
                BASE,
                Edit::Reload,
                &mut generated,
                &mut stats
            )
        );
        assert_eq!(precise, generated);
        assert_eq!(first_difference(&oracle, &precise), Some(0));
    }

    #[test]
    fn exact_and_crossed_deadlines_resume_at_the_next_effect() {
        answers();
    }
    #[test]
    fn duplicated_writes_overruns_and_stale_entries_are_visible() {
        negatives();
    }
    #[test]
    fn every_edit_time_and_target_matches_with_and_without_tracing() {
        let (mut oracle, mut trial) = (Trace::new(), Trace::new());
        let mut stats = Stats::default();
        for indirect in [0x2001, 0x2003] {
            for at in (0..=36).chain([NEVER]) {
                for edit in [Edit::Reload, Edit::Patch, Edit::UnknownWord] {
                    let scenario = (
                        Case {
                            indirect,
                            actor_at: at,
                            reload_at: at,
                            irq_at: at,
                            ..BASE
                        },
                        edit,
                    );
                    let _outcome = agree(scenario, &mut oracle, &mut trial, &mut stats);
                }
            }
        }
        assert!(stats.split_exits > 0 && stats.exact_exits > 0 && stats.no_template > 0);
    }
}
