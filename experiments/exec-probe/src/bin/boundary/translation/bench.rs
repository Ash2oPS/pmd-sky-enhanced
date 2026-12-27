//! Match traced/untraced paths on equal workloads. Timing is per whole case.
use super::{CLEAN, Scenario, Stats, agree, driver, edited};
use crate::model::*;
use crate::reference;
use std::hint::black_box;
use std::time::Instant;

const SAMPLES: usize = 24;
const WARM: usize = 3;
const LOOPS: usize = 512;
const VARIANTS: usize = 6;

fn direct(indirect: u32) -> [Scenario; 8] {
    std::array::from_fn(|i| {
        let case = Case {
            initial: if i % 2 == 0 { Bank::A } else { Bank::B },
            seed: [0, 0x7fff_fff0, 0x8000_0011, 0xffff_fff8][i / 2],
            indirect,
            ..BASE
        };
        (case, Edit::Reload)
    })
}

fn mixed() -> [Scenario; 8] {
    [
        (BASE, Edit::Reload),
        (
            Case {
                actor_at: 4,
                irq_at: 12,
                ..BASE
            },
            Edit::Reload,
        ),
        (
            Case {
                actor_at: 11,
                irq_at: 11,
                reload_at: 11,
                ..BASE
            },
            Edit::Reload,
        ),
        (
            Case {
                indirect: 0x2003,
                irq_at: 19,
                ..BASE
            },
            Edit::Reload,
        ),
        (
            Case {
                actor_at: 26,
                irq_at: 31,
                reload_at: 17,
                ..BASE
            },
            Edit::Reload,
        ),
        edited(0, Edit::Patch),
        edited(12, Edit::Patch),
        (
            Case {
                initial: Bank::B,
                seed: u32::MAX,
                actor_at: 17,
                irq_at: 24,
                reload_at: 15,
                ..BASE
            },
            Edit::Patch,
        ),
    ]
}

#[inline(never)]
fn batch<const MODE: u8>(scenarios: &[Scenario], trace: &mut impl Recorder) -> (u64, f64) {
    let mut counter = Stats::default();
    let mut sum = 0u64;
    let start = Instant::now();
    for _ in 0..LOOPS {
        for &(case, edit) in black_box(scenarios) {
            let state = match MODE {
                0 => reference::run_with(case, edit, trace),
                1 => driver::run::<false, false, CLEAN>(case, edit, trace, &mut counter),
                2 => driver::run::<true, false, CLEAN>(case, edit, trace, &mut counter),
                _ => unreachable!(),
            }
            .unwrap();
            sum += u64::from(black_box(state).data);
            black_box(&*trace);
        }
    }
    let ns = start.elapsed().as_secs_f64() * 1.0e9 / (LOOPS * scenarios.len()) as f64;
    (sum, ns)
}

fn profile(name: &str, cases: &[Scenario]) {
    let (mut oracle, mut trial) = (Trace::with_capacity(32), Trace::with_capacity(32));
    let mut stats = Stats::default();
    let mut expected = 0;
    for &scenario in cases {
        let state = agree(scenario, &mut oracle, &mut trial, &mut stats).unwrap();
        expected += u64::from(state.data);
    }
    expected *= LOOPS as u64;
    println!("profile={name} batch_sum={expected} per_round={stats:?}");
    let mut times = [[0.0; SAMPLES]; VARIANTS];
    for pass in 0..(WARM + SAMPLES) {
        for offset in 0..VARIANTS {
            let position = (pass + offset) % VARIANTS;
            let (sum, elapsed) = match position {
                0 => batch::<0>(cases, &mut ()),
                1 => batch::<1>(cases, &mut ()),
                2 => batch::<2>(cases, &mut ()),
                3 => batch::<0>(cases, &mut trial),
                4 => batch::<1>(cases, &mut trial),
                _ => batch::<2>(cases, &mut trial),
            };
            assert_eq!(sum, expected, "{name} variant {position}");
            if pass >= WARM {
                times[position][pass - WARM] = elapsed;
            }
        }
    }
    for (i, mut row) in times.into_iter().enumerate() {
        let engine = ["tick", "precise", "generated"][i % 3];
        let traced = i >= 3;
        row.sort_by(f64::total_cmp);
        let mean = row.iter().sum::<f64>() / SAMPLES as f64;
        let median = (row[11] + row[12]) / 2.0;
        println!(
            "profile={name} engine={engine} traced={traced} mean_ns={mean:.3} median_ns={median:.3} p95_ns={:.3}",
            row[22]
        );
    }
}

pub(super) fn measure() {
    println!(
        "host={}-{} debug_assertions={} cases_per_sample={} warmups={WARM} samples={SAMPLES}",
        std::env::consts::ARCH,
        std::env::consts::OS,
        cfg!(debug_assertions),
        8 * LOOPS
    );
    profile("direct", &direct(0x2001));
    profile("interior", &direct(0x2003));
    profile("mixed", &mixed());
}
