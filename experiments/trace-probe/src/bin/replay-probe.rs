//! A new synthetic session. No slot API, host clock input or machine snapshot.
use sky_core::replay::{
    Action, Context, Error, External, FORMAT, Origin, Phase, Recorder, Replay, Stamp,
};
use std::hint::black_box;
use std::time::Instant;

const CONTEXT: Context = Context {
    engine: 1,
    profile: [4; 32],
    content: [9; 32],
    origin: Origin::Fresh,
    seed: 70_019,
};

// Independently worked observations: score (top bytes), repeat period, keys.
// Four presses, one external random bonus of five, then two presses worth two.
const LOG: [(u64, Action, u64); 6] = [
    (0, Action::Buttons(1), 0x0001_0001),
    (
        4,
        Action::Response {
            request: 1,
            result: External::Entropy(19),
        },
        0x0901_0001,
    ),
    (4, Action::Cancel, 0x0901_0000),
    (4, Action::RepeatTicks(3), 0x0903_0000),
    (5, Action::Buttons(2), 0x0903_0002),
    (11, Action::Buttons(0), 0x0d03_0000),
];

fn capture(rows: &[(u64, Action, u64)]) -> Vec<u8> {
    let mut writer = Recorder::new(CONTEXT, rows.len()).unwrap();
    for (rank, &(tick, action, effect)) in rows.iter().enumerate() {
        writer
            .push(
                Stamp {
                    tick,
                    phase: Phase::Before,
                    rank: rank as u32,
                },
                action,
                effect,
            )
            .unwrap();
    }
    writer.finish(12, 0x0d03_0000).unwrap()
}

fn run(bytes: &[u8], context: Context) -> Result<(), Error> {
    let replay = Replay::open(bytes, context)?;
    let mut held = 0u16;
    let mut period = 1u8;
    let mut score = 0u64;
    let mut tick = 0;
    let mut replied = false;
    replay.verify(|at, action| {
        if at.tick > 12 || (action == Action::End) != (at.phase == Phase::After) {
            return None;
        }
        while tick < at.tick {
            tick += 1u64;
            if tick.is_multiple_of(u64::from(period)) {
                score += u64::from(held);
            }
        }
        if !replied && tick >= 4 {
            let Action::Response {
                request: 1,
                result: External::Entropy(value),
            } = action
            else {
                return None;
            };
            if tick != 4 {
                return None;
            }
            let draw = (context.seed as u32)
                .wrapping_mul(1_664_525)
                .wrapping_add(1_013_904_223)
                .wrapping_add(value);
            score += u64::from(draw >> 28);
            replied = true;
        } else {
            match action {
                Action::Buttons(mask) => held = mask,
                Action::Cancel => held = 0,
                Action::RepeatTicks(n) => period = n,
                Action::End if tick == 12 && replied => {}
                _ => return None,
            }
        }
        Some(score << 24 | u64::from(period) << 16 | u64::from(held))
    })
}

fn check() {
    let bytes = capture(&LOG);
    assert_eq!(bytes.len(), 374);
    run(&bytes, CONTEXT).unwrap();
    let mut swapped = LOG;
    swapped.swap(2, 3);
    swapped[2].2 = 0x0903_0001;
    swapped[3].2 = 0x0903_0000;
    let other = capture(&swapped);
    run(&other, CONTEXT).unwrap();
    let at = Stamp {
        tick: 4,
        phase: Phase::Before,
        rank: 2,
    };
    let original = Replay::open(&bytes, CONTEXT).unwrap();
    assert_eq!(
        original.compare(&Replay::open(&other, CONTEXT).unwrap()),
        Err(Error::Input(at))
    );
    let mut altered = LOG;
    altered[2].2 ^= 1;
    assert_eq!(run(&capture(&altered), CONTEXT), Err(Error::Effect(at)));
    let mut missing = LOG.to_vec();
    missing.remove(1);
    assert_eq!(
        run(&capture(&missing), CONTEXT),
        Err(Error::Input(Stamp { rank: 1, ..at }))
    );
    assert_eq!(
        run(
            &bytes,
            Context {
                profile: [3; 32],
                ..CONTEXT
            }
        ),
        Err(Error::Profile)
    );
    assert_eq!(
        run(
            &bytes,
            Context {
                engine: 2,
                ..CONTEXT
            }
        ),
        Err(Error::Version)
    );
    let mut foreign = bytes;
    foreign[0] ^= 1;
    assert_eq!(run(&foreign, CONTEXT), Err(Error::Signature));
}

fn main() {
    check();
    let bytes = capture(&LOG);
    const N: u32 = 10_000;
    let mut record = [0.0; 9];
    let mut verify = record;
    for pass in 0..=record.len() {
        for i in 0..2 {
            let writing = (pass + i) % 2 == 0;
            let start = Instant::now();
            if writing {
                for _ in 0..N {
                    black_box(capture(black_box(&LOG)));
                }
            } else {
                for _ in 0..N {
                    run(black_box(&bytes), black_box(CONTEXT)).unwrap();
                }
            }
            let ns = start.elapsed().as_secs_f64() * 1e9 / f64::from(N);
            if pass != 0 {
                let samples = if writing { &mut record } else { &mut verify };
                samples[pass - 1] = ns;
            }
        }
    }
    record.sort_by(f64::total_cmp);
    verify.sort_by(f64::total_cmp);
    println!(
        "format={FORMAT} engine={} bytes={} actions={} end=12 first_reordered=4/before/2 negatives=6 record_ns={:.2} verify_ns={:.2}",
        CONTEXT.engine,
        bytes.len(),
        LOG.len(),
        record[4],
        verify[4]
    );
}

#[test]
fn independent_effects_and_first_divergence() {
    check();
}
