//! Synthetic, deterministic workload. No game code or assets.
use sky_core::clock::{Clock, Presentation, Speed};
use std::hint::black_box;
use std::time::{Duration, Instant};

const TICKS: usize = 60_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct State {
    rng: u64,
    tick: u32,
    cell: i32,
    hp: u16,
    inventory: u16,
    floor: u32,
    events: u32,
    last_save: u64,
}

impl State {
    fn new() -> Self {
        Self {
            rng: 70_019,
            tick: 0,
            cell: 0,
            hp: 100,
            inventory: 0,
            floor: 1,
            events: 0,
            last_save: 0,
        }
    }

    fn step(&mut self, input: i8) {
        self.tick += 1;
        self.rng = self.rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        self.cell = (self.cell + i32::from(input)).rem_euclid(256);
        self.hp = self.hp.saturating_sub((self.rng >> 62) as u16);
        if self.hp == 0 {
            self.events += 1;
            self.hp = 100;
        }
        if self.tick.is_multiple_of(31) {
            self.inventory ^= self.rng as u16;
        }
        if self.tick.is_multiple_of(409) {
            self.floor += 1;
            self.cell = 0;
        }
        if self.tick.is_multiple_of(311) {
            self.last_save = self.rng ^ u64::from(self.inventory) ^ u64::from(self.tick);
        }
    }
}

fn input(tick: u32) -> i8 {
    match tick % 23 {
        0..=6 => -1,
        7..=16 => 1,
        _ => 0,
    }
}

#[derive(Default, Debug)]
struct Session {
    wakes: u32,
    top: u32,
    bottom: u32,
    max_pending: u128,
    audio_peak: u32,
}

fn replay(reference: &[State], fixed: Option<Speed>) -> (Session, State) {
    let mut clock = Clock::default();
    let mut top = Presentation::new(120).unwrap();
    let mut bottom = Presentation::new(60).unwrap();
    let mut audio = 0u32;
    let mut state = State::new();
    let mut stats = Session::default();
    let mut previous = Speed::Normal;
    while (state.tick as usize) < reference.len() {
        let w = stats.wakes;
        let speed = fixed.unwrap_or_else(|| Speed::ALL[(w as usize / 17) % Speed::ALL.len()]);
        if speed != previous {
            audio = 0;
            previous = speed;
        }
        let idle = w % 701;
        if idle == 81 {
            clock.pause(true);
            audio = 0;
        }
        if idle == 85 {
            clock.pause(false);
        }
        if idle == 431 {
            bottom.attach(false);
        }
        if idle == 440 {
            bottom.attach(true);
        }
        let elapsed = Duration::from_micros(if w.is_multiple_of(419) {
            90_000
        } else {
            7000 + u64::from((w * 71) % 3100)
        });
        let n = clock.due(elapsed, speed, 12);
        stats.max_pending = stats.max_pending.max(clock.pending());
        for _ in 0..n {
            if state.tick as usize == reference.len() {
                break;
            }
            state.step(input(state.tick));
            assert_eq!(
                state,
                reference[state.tick as usize - 1],
                "replay tick {}",
                state.tick
            );
            if speed == Speed::Normal {
                audio = (audio + 802).min(2400);
                stats.audio_peak = stats.audio_peak.max(audio);
            }
        }
        audio = audio.saturating_sub((elapsed.as_micros() * 48 / 1000) as u32);
        if !(81..85).contains(&idle) {
            stats.top += u32::from(top.advance(elapsed) != 0);
            stats.bottom += u32::from(bottom.advance(elapsed) != 0);
        }
        stats.wakes += 1;
        assert!(
            stats.wakes <= reference.len() as u32 * 4 + 8,
            "clock stalled"
        );
    }
    (stats, state)
}

fn reference(len: usize) -> Vec<State> {
    let mut direct = State::new();
    (0..len)
        .map(|_| {
            direct.step(input(direct.tick));
            direct
        })
        .collect()
}

fn bench() {
    // Timings include input lookup, state evolution and explicit black boxes.
    const SAMPLES: usize = 4000;
    const BATCH: u128 = 4096;
    let mut durations = Vec::with_capacity(SAMPLES);
    let mut state = State::new();
    for i in 0..SAMPLES + 100 {
        let start = Instant::now();
        for _ in 0..BATCH {
            state.step(black_box(input(state.tick)));
        }
        black_box(state);
        let ns = start.elapsed().as_nanos();
        if i >= 100 {
            durations.push(ns);
        }
    }
    durations.sort_unstable();
    let quantile = |per_mille: usize| {
        durations[(per_mille * SAMPLES).div_ceil(1000) - 1] as f64 / BATCH as f64
    };
    println!(
        "synthetic_cpu_ns_per_tick batch={BATCH} n={SAMPLES} mean={:.3} p50={:.3} p95={:.3} p99={:.3} p999={:.3}",
        durations.iter().sum::<u128>() as f64 / (BATCH * SAMPLES as u128) as f64,
        quantile(500),
        quantile(950),
        quantile(990),
        quantile(999)
    );
}

fn main() {
    let expected = reference(TICKS);
    for mode in Speed::ALL.into_iter().map(Some).chain([None]) {
        let (timing, state) = replay(&expected, mode);
        println!(
            "mode={mode:?} matched={} end_rng={:016x} {timing:?}",
            state.tick, state.rng
        );
    }
    bench();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_rates_match_every_step_including_pauses_and_reconnects() {
        let oracle = reference(12_000);
        for mode in Speed::ALL.into_iter().map(Some).chain([None]) {
            let (session, final_state) = replay(&oracle, mode);
            assert_eq!(final_state, *oracle.last().unwrap());
            assert!(session.bottom < session.top);
            assert!(session.audio_peak <= 2400);
        }
    }

    #[test]
    #[should_panic(expected = "replay tick 103")]
    fn comparison_catches_transient_divergence() {
        let mut oracle = reference(150);
        oracle[102].inventory ^= 1;
        replay(&oracle, Some(Speed::Eightfold));
    }
}
