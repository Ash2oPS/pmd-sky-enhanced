//! Synthetic boundaries. No game input, system events or network access.
#![forbid(unsafe_code)]

#[path = "boundary/blocks.rs"]
mod blocks;
#[path = "boundary/checks.rs"]
mod checks;
#[path = "boundary/translation/mod.rs"]
mod generated;
#[path = "boundary/ir.rs"]
mod ir;
#[path = "boundary/model.rs"]
mod model;
#[path = "boundary/reference.rs"]
mod reference;
#[path = "boundary/trace.rs"]
mod trace;

use model::{BASE, Bank, Case};
use std::hint::black_box;
use std::time::Instant;

const SCENARIOS: [Case; 8] = [
    BASE,
    Case {
        actor_at: 5,
        reload_at: 5,
        irq_at: 5,
        ..BASE
    },
    Case {
        actor_at: 1,
        reload_at: 12,
        irq_at: 9,
        ..BASE
    },
    Case {
        actor_at: 25,
        reload_at: 17,
        irq_at: 31,
        ..BASE
    },
    Case {
        seed: 0x7fff_fff0,
        actor_at: 10,
        reload_at: 14,
        irq_at: 11,
        ..BASE
    },
    Case {
        initial: Bank::B,
        seed: u32::MAX,
        actor_at: 16,
        reload_at: 29,
        irq_at: 19,
        ..BASE
    },
    Case {
        indirect: 0x2003,
        actor_at: 7,
        reload_at: 15,
        irq_at: 17,
        ..BASE
    },
    Case {
        indirect: 0x2003,
        actor_at: 32,
        reload_at: 0,
        irq_at: 32,
        ..BASE
    },
];

fn bench() {
    const REPEATS: usize = 24;
    const WARMUPS: usize = 2;
    const LOOPS: usize = 256;
    let mut trace = Vec::with_capacity(32);
    let mut times = [[0.0; REPEATS]; 2];
    for pass in 0..(REPEATS + WARMUPS) {
        for offset in 0..2 {
            let engine = (pass + offset) % 2;
            let start = Instant::now();
            for _ in 0..LOOPS {
                for case in black_box(SCENARIOS) {
                    let result = if engine == 0 {
                        reference::run(case, &mut trace)
                    } else {
                        blocks::run(case, &mut trace, 6, blocks::Injection::None)
                    };
                    black_box(result.unwrap());
                    black_box(&trace);
                }
            }
            let ns = start.elapsed().as_secs_f64() * 1e9;
            if pass >= WARMUPS {
                times[engine][pass - WARMUPS] = ns / ((SCENARIOS.len() * LOOPS) as f64);
            }
        }
    }
    println!(
        "traced_cases_per_sample={} warmups={WARMUPS} samples={REPEATS}",
        SCENARIOS.len() * LOOPS
    );
    for (name, mut row) in ["tick", "block"].into_iter().zip(times) {
        row.sort_by(f64::total_cmp);
        let mean = row.iter().sum::<f64>() / (REPEATS as f64);
        let median = (row[11] + row[12]) / 2.0;
        println!(
            "{name} ns_per_case mean={mean:.3} median={median:.3} p95={:.3}",
            row[22]
        );
    }
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    if let Some(flag) = args.next() {
        if flag == "--generated" && args.next().is_none() {
            generated::experiment();
            return;
        }
        if flag == "--trace" && args.next().is_none() {
            trace::campaign();
            return;
        }
        eprintln!("usage: boundary-probe [--generated|--trace]");
        std::process::exit(2);
    }
    checks::self_test(&SCENARIOS);
    let totals = checks::sweep();
    println!("{totals:?}");
    println!("negative_controls=5");
    bench();
}
