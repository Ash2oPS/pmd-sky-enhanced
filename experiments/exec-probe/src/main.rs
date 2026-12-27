//! Synthetic execution experiment. No file, network, or game input.
mod backends;
mod checks;
mod dispatch;
mod isa;

use backends::{State, native};
use dispatch::{Engine, Program};
use isa::{IMAGES, MAX_BATCH};
use std::hint::black_box;
use std::time::Instant;

const ROUNDS: usize = 512;
const BLOCKS: usize = ROUNDS * IMAGES.len() * MAX_BATCH as usize;
const WARMUPS: usize = 2;
// Multiple of six so each case occurs equally often at each position.
const REPEATS: usize = 24;

#[inline(never)]
fn rust_control(value: u32) -> u32 {
    value.rotate_left(5).wrapping_add(17)
}

fn control(native_call: bool) -> (u32, f64) {
    let mut value = black_box(0x230f_baad);
    let start = Instant::now();
    for _ in 0..BLOCKS {
        value = if native_call {
            native::control(black_box(value))
        } else {
            rust_control(black_box(value))
        };
    }
    (
        black_box(value),
        start.elapsed().as_secs_f64() * 1e9 / BLOCKS as f64,
    )
}

fn measure(programs: &[Program], engine: Engine, batch: u32) -> (State, f64) {
    let mut state = black_box(checks::initial_state());
    let start = Instant::now();
    for _ in 0..ROUNDS {
        for program in programs {
            for _ in 0..MAX_BATCH / batch {
                program
                    .run(engine, black_box(&mut state), black_box(batch))
                    .unwrap();
            }
        }
    }
    (
        black_box(state),
        start.elapsed().as_secs_f64() * 1e9 / BLOCKS as f64,
    )
}

fn report(label: &str, values: &mut [f64]) {
    values.sort_by(f64::total_cmp);
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    let median = (values[(values.len() - 1) / 2] + values[values.len() / 2]) / 2.0;
    let p95 = values[(95 * values.len()).div_ceil(100) - 1];
    println!("{label} mean_ns={mean:.3} median_ns={median:.3} p95_ns={p95:.3}");
}

fn main() {
    checks::known_answers();
    checks::reject_invalid_inputs();
    checks::overlay_changes();
    checks::differential();
    println!(
        "self_check=pass images={} instructions_per_block={} differential_comparisons={}",
        IMAGES.len(),
        IMAGES[0].words.len(),
        2 * IMAGES.len() * checks::TRIALS as usize
    );

    let programs = IMAGES.map(|image| Program::load(image).unwrap());
    let expected = measure(&programs, Engine::Interpreter, MAX_BATCH).0;
    let control_expected = control(false).0;
    let cases = [
        (Engine::Interpreter, 1),
        (Engine::Rust, 1),
        (Engine::C, 1),
        (Engine::Interpreter, MAX_BATCH),
        (Engine::Rust, MAX_BATCH),
        (Engine::C, MAX_BATCH),
    ];
    let mut results = [[0.0; REPEATS]; 6];
    let mut controls = [[0.0; REPEATS]; 2];

    for pass in 0..WARMUPS + REPEATS {
        // Rotate measurement order to limit first/last position bias.
        for offset in 0..cases.len() {
            let i = (pass + offset) % cases.len();
            let (engine, batch) = cases[i];
            let (actual, ns) = measure(&programs, engine, batch);
            assert_eq!(actual, expected, "{engine:?} batch={batch}");
            if pass >= WARMUPS {
                results[i][pass - WARMUPS] = ns;
            }
        }
        for offset in 0..2 {
            let i = (pass + offset) % 2;
            let (result, ns) = control(i == 1);
            assert_eq!(result, control_expected);
            if pass >= WARMUPS {
                controls[i][pass - WARMUPS] = ns;
            }
        }
    }

    println!(
        "host={}-{} debug_assertions={} blocks_or_calls={BLOCKS} warmups={WARMUPS} samples={REPEATS}",
        std::env::consts::ARCH,
        std::env::consts::OS,
        cfg!(debug_assertions)
    );
    for ((engine, batch), values) in cases.into_iter().zip(&mut results) {
        report(
            &format!("unit=block engine={engine:?} batch={batch}"),
            values,
        );
    }
    report("unit=control engine=Rust batch=1", &mut controls[0]);
    report("unit=control engine=C batch=1", &mut controls[1]);
}
