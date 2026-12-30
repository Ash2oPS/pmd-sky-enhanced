//! Independent absolute deadlines. No host sleeps or display services.
use super::{Cadence, Pacer};

const SECOND: u64 = 1_000_000_000;
const HOUR: u64 = 3600 * SECOND;
const COST: u128 = 560_190_000_000_000;
const RATE: u128 = 33_513_982;
const ONE: u32 = 65_536;

fn deadline(frame: u64) -> u64 {
    (u128::from(frame) * COST).div_ceil(RATE) as u64
}

fn verify_at(p: &mut Pacer, elapsed: u64, done: &mut u64) {
    // Use total active time since origin. This oracle has no rolling phase.
    let scaled = u128::from(elapsed) * RATE;
    let expected = (scaled / COST) as u64;
    let pulse = p.poll(elapsed);
    assert_eq!(pulse.rephased, 0);
    assert_eq!(u64::from(pulse.pending), expected - *done);
    assert_eq!(pulse.steps, pulse.pending);
    if pulse.steps > 0 {
        assert_eq!(pulse.wait_ns, 0);
        let duplicate = p.poll(elapsed);
        assert_eq!(duplicate.steps, 0);
        assert_eq!(duplicate.pending, pulse.pending);
        for _ in 0..pulse.steps {
            assert_eq!(p.reserved_ns(), Some(deadline(*done + 1)));
            assert!(p.commit());
            *done += 1;
        }
    }
    assert_eq!(p.reserved_ns(), None);
    assert_eq!(*done, expected);
    assert!(!p.commit());
    let settled = p.poll(elapsed);
    assert_eq!(
        (settled.steps, settled.pending, settled.rephased),
        (0, 0, 0)
    );
    assert_eq!(settled.wait_ns, deadline(expected + 1) - elapsed);
    let absolute_q16 = scaled * u128::from(ONE) / COST;
    if expected >= 2 {
        let presented_q16 = u128::from(expected - 1) * u128::from(ONE) + u128::from(p.alpha_q16());
        assert_eq!(presented_q16 + u128::from(ONE), absolute_q16);
    } else {
        assert_eq!(p.alpha_q16(), ONE);
    }
}

#[test]
fn display_timestamps_follow_reserved_work_across_stalls_and_pause() {
    let start = 123_456_789;
    let mut guest = Pacer::new(start);
    assert_eq!(guest.reserved_ns(), None);
    let now = start + deadline(89) + 99;
    let after_stall = guest.poll(now);
    assert_eq!((after_stall.steps, after_stall.rephased), (2, 85));
    assert_eq!(guest.reserved_ns(), Some(start + deadline(86)));
    assert!(guest.commit());
    guest.pause(now);
    assert_eq!(guest.reserved_ns(), None);
    guest.resume(now + HOUR);
    for batch in [2, 1] {
        let pulse = guest.poll(now + HOUR);
        assert_eq!(pulse.steps, batch);
        for i in 0..batch {
            let n = 90 - u64::from(pulse.pending - i);
            assert_eq!(guest.reserved_ns(), Some(start + HOUR + deadline(n)));
            assert!(guest.commit());
        }
    }
    assert_eq!(guest.reserved_ns(), None);
}

#[test]
fn one_hour_at_four_fixed_rates_matches_absolute_deadlines_and_fraction() {
    for hz in [60_u16, 90, 120, 144] {
        let mut p = Pacer::new(0);
        let mut output = Cadence::new(0, hz).unwrap();
        let mut done = 0;
        let mut interpolated = 0;
        let mut previous = 0;
        let periods = 3600 * u64::from(hz);
        for i in 1..=periods {
            let at = (i * SECOND).div_ceil(u64::from(hz));
            let early = output.poll(at - 1);
            assert!(!early.present);
            assert_eq!(early.wait_ns, 1);
            let d = output.poll(at);
            assert!(d.present);
            assert_eq!(d.missed, 0);
            assert_eq!(d.wait_ns, ((i + 1) * SECOND).div_ceil(u64::from(hz)) - at);
            assert!(!output.poll(at).present);
            verify_at(&mut p, at, &mut done);
            if done >= 2 {
                let position = (done - 1) * u64::from(ONE) + u64::from(p.alpha_q16());
                assert!(position > previous);
                previous = position;
                interpolated += 1;
            }
        }
        assert_eq!(done, 215_373);
        assert_eq!(
            p.alpha_q16(),
            (534_330_u64 * u64::from(ONE) / 560_190) as u32
        );
        println!(
            "pacing hz={hz} opportunities={periods} with_history={interpolated} steps={done} alpha={}",
            p.alpha_q16()
        );
    }
}

#[test]
fn variable_refresh_callbacks_with_jitter_match_one_hour_and_ignore_predictions() {
    let mut p = Pacer::new(0);
    let mut now = 0;
    let mut done = 0;
    let mut calls = 0;
    let mut state = 0x8562_19ef_u32;
    while now < HOUR {
        // Irregular opportunities 5-30 ms apart, including callbacks arriving
        // after their deadline. Never credit the future presentation time.
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        now = (now + 5_000_000 + u64::from(state % 25_000_000)).min(HOUR);
        verify_at(&mut p, now, &mut done);
        calls += 1;
    }
    assert_eq!(done, 215_373);
    println!(
        "pacing vrr_callbacks={calls} steps={done} alpha={}",
        p.alpha_q16()
    );
}

#[test]
fn reservations_survive_repoll_and_pause_without_losing_inputs_or_time() {
    let mut guest = Pacer::new(0);
    let t = deadline(3) + 77;
    let first = guest.poll(t);
    assert_eq!((first.steps, first.pending), (2, 3));
    assert_eq!(guest.poll(t).steps, 0);
    assert!(guest.commit());
    let later = guest.poll(t + 101);
    assert_eq!((later.steps, later.pending), (0, 2));
    guest.pause(t + 333);
    guest.pause(t + SECOND);
    assert!(!guest.commit());
    let paused = guest.poll(t + 2 * SECOND);
    assert_eq!((paused.steps, paused.pending), (0, 2));
    assert_eq!(paused.wait_ns, i64::MAX as u64);
    guest.resume(t + HOUR);
    guest.resume(t + HOUR + 100);
    let resumed = guest.poll(t + HOUR + 200);
    assert_eq!((resumed.steps, resumed.pending), (2, 2));
    assert!(guest.commit());
    assert_eq!(guest.alpha_q16(), ONE);
    assert!(guest.commit());
    assert!(!guest.commit());
    let active = t + 333 + 200;
    assert_eq!(guest.poll(t + HOUR + 200).wait_ns, deadline(4) - active);
    assert_eq!(
        guest.alpha_q16(),
        ((u128::from(active) * RATE % COST) * u128::from(ONE) / COST) as u32
    );
}

#[test]
fn long_stall_rephases_only_wall_time_without_invalidating_an_offer() {
    let mut p = Pacer::new(0);
    assert_eq!(p.poll(deadline(1)).steps, 1);
    let stalled = p.poll(SECOND);
    assert_eq!(
        (stalled.steps, stalled.pending, stalled.rephased),
        (0, 4, 55)
    );
    assert!(p.commit());
    assert!(!p.commit());
    for steps in [2, 1, 0] {
        let more = p.poll(SECOND);
        assert_eq!(
            (more.pending, more.steps, more.rephased),
            (if steps == 2 { 3 } else { steps }, steps, 0)
        );
        for _ in 0..steps {
            assert!(p.commit());
        }
    }
    assert_eq!(p.poll(SECOND).wait_ns, deadline(60) - SECOND);
    p.pause(2 * SECOND);
    p.resume(3 * SECOND);
    let after_pause = p.poll(3 * SECOND);
    assert_eq!(
        (after_pause.steps, after_pause.pending, after_pause.rephased),
        (2, 4, 56)
    );
    assert_eq!(p.poll(3 * SECOND).rephased, 0);
}

#[test]
fn stale_samples_and_large_origins_do_not_mint_time_or_wrap_deadlines() {
    let base = u64::MAX - SECOND;
    let mut p = Pacer::new(base);
    let mut output = Cadence::new(base, 120).unwrap();
    assert_eq!(p.poll(0).wait_ns, deadline(1));
    let now = base + 9_000_000;
    let expected = p.poll(now);
    assert_eq!(p.poll(base), expected);
    assert_eq!(p.poll(now), expected);
    let first = output.poll(now);
    assert!(first.present);
    assert_eq!(output.poll(base).wait_ns, first.wait_ns);
    let stalled = p.poll(u64::MAX);
    assert_eq!((stalled.pending, stalled.rephased), (4, 55));
    let mut extreme = Pacer::new(0);
    let all = extreme.poll(u64::MAX);
    assert_eq!(
        u128::from(all.rephased) + 4,
        u128::from(u64::MAX) * RATE / COST
    );
    assert_eq!(extreme.poll(u64::MAX).steps, 0);
    let d = Cadence::new(0, 480).unwrap().poll(u64::MAX);
    assert_eq!(
        u128::from(d.missed) + 1,
        u128::from(u64::MAX) * 480 / u128::from(SECOND)
    );
}

#[test]
fn display_debt_is_coalesced_per_output_with_no_guest_clock_access() {
    for hz in [0, 481, u16::MAX] {
        assert!(Cadence::new(0, hz).is_none());
    }
    let mut primary = Cadence::new(0, 120).unwrap();
    let mut secondary = Cadence::new(0, 60).unwrap();
    let a = primary.poll(SECOND);
    let b = secondary.poll(SECOND);
    assert!(a.present && b.present);
    assert_eq!((a.missed, b.missed), (119, 59));
    assert_eq!((a.wait_ns, b.wait_ns), (8_333_334, 16_666_667));
    assert!(!secondary.poll(SECOND).present);
    secondary = Cadence::new(SECOND + 1, 90).unwrap();
    assert!(!secondary.poll(SECOND + 1).present);
    assert!(primary.poll(SECOND + 8_333_334).present);
    assert_eq!(secondary.poll(SECOND + 8_333_334).wait_ns, 2_777_779);
}

#[test]
fn arbitrary_stalls_and_partial_acknowledgements_balance_the_whole_ledger() {
    let mut p = Pacer::new(0);
    let mut now = 0;
    let mut active = 0;
    let mut issued = 0;
    let mut done = 0_u64;
    let mut excluded = 0;
    let mut seed = 0xc093_6528_u32;
    for i in 0..100_000 {
        seed = seed.wrapping_mul(22_695_477).wrapping_add(1);
        let dt = u64::from(seed % 27_000_000) + if i % 137 == 11 { 3 * SECOND } else { 0 };
        now += dt;
        active += dt;
        if i % 59 == 7 {
            p.pause(now);
            issued = 0;
            now += 11 * SECOND;
            p.resume(now);
        }
        let pulse = p.poll(now);
        excluded += pulse.rephased;
        let ideal = (u128::from(active) * RATE / COST) as u64;
        assert_eq!(ideal, done + u64::from(pulse.pending) + excluded);
        assert!(pulse.pending <= 4);
        if issued != 0 {
            assert_eq!(pulse.steps, 0);
        } else {
            assert_eq!(pulse.steps, pulse.pending.min(2));
        }
        issued += pulse.steps;
        assert!(issued <= pulse.pending);
        for _ in 0..issued.min((seed >> 30) as u8) {
            assert!(p.commit());
            done += 1;
            issued -= 1;
        }
    }
    let pending = p.poll(now).pending;
    assert_eq!(
        done + excluded + u64::from(pending),
        (u128::from(active) * RATE / COST) as u64
    );
    println!(
        "pacing samples=100000 completed={done} pending={pending} excluded={excluded} active_ns={active}"
    );
}

#[test]
fn a_million_polls_include_guest_reservations_and_two_independent_outputs() {
    use std::{hint::black_box, time::Instant};

    let mut p = Pacer::new(0);
    let mut top = Cadence::new(0, 120).unwrap();
    let mut bottom = Cadence::new(0, 60).unwrap();
    let mut presents = [0_u64; 2];
    let mut done = 0_u64;
    let mut sum = 0_u64;
    let begin = Instant::now();
    for i in 1..=1_000_000_u64 {
        let now = black_box((i * SECOND).div_ceil(120));
        let pulse = black_box(p.poll(now));
        for _ in 0..pulse.steps {
            done += u64::from(black_box(p.commit()));
        }
        presents[0] += u64::from(black_box(top.poll(now)).present);
        presents[1] += u64::from(black_box(bottom.poll(now)).present);
        sum += u64::from(black_box(p.alpha_q16()));
    }
    let elapsed = begin.elapsed();
    assert_eq!(presents, [1_000_000, 500_000]);
    assert_eq!(
        u128::from(done),
        (1_000_000 * u128::from(SECOND)).div_ceil(120) * RATE / COST
    );
    println!(
        "pacing polls=1000000 elapsed_ns={} guest={done} alpha_sum={sum} pacer_bytes={} output_bytes={}",
        elapsed.as_nanos(),
        std::mem::size_of::<Pacer>(),
        std::mem::size_of::<Cadence>()
    );
}

// Two synthetic HALT programs. The actual bus, video and sound clocks run.
fn idle_machine() -> crate::machine::Machine {
    use crate::boot::{Cartridge, MAIN, Segment};
    let mut bytes = vec![0; 1024];
    let mut idle = |offset, entry| {
        bytes[offset..offset + 4].copy_from_slice(&0xef06_0000_u32.to_le_bytes());
        Segment {
            source: offset..offset + 4,
            target: entry..entry + 4,
            entry,
        }
    };
    let arm9 = idle(0x200, MAIN + 0x1000);
    let arm7 = idle(0x204, MAIN + 0x2000);
    crate::machine::Machine::new(Cartridge {
        bytes: bytes.into_boxed_slice(),
        families: false,
        arm9,
        arm7,
        overlays: vec![],
        id: u32::from_le_bytes(*b"TEST"),
        fingerprint: [0; 32],
    })
}

#[test]
fn presentation_only_pulses_cannot_consume_guest_input_or_resubmit_pcm() {
    let mut baseline = None;
    for (hz, jitter) in [(60_u64, false), (120, false), (120, true)] {
        let mut m = idle_machine();
        let mut p = Pacer::new(0);
        let mut commands = 0;
        let mut samples = 0;
        let mut trace = Vec::new();
        let mut max_batch = 0;
        for i in 1..=hz {
            if jitter && (51..=55).contains(&i) {
                continue;
            }
            let now = (i * SECOND).div_ceil(hz);
            loop {
                let pulse = p.poll(now);
                max_batch = max_batch.max(pulse.steps);
                assert_eq!(pulse.rephased, 0);
                if pulse.steps == 0 {
                    assert_eq!(pulse.pending, 0);
                    break;
                }
                for _ in 0..pulse.steps {
                    // Exactly one input sample immediately before each step.
                    let keys: u16 = if commands % 3 == 0 {
                        0
                    } else {
                        1 << (commands % 10)
                    };
                    commands += 1;
                    m.frame(keys, None, false).unwrap();
                    assert!(p.commit());
                    let read = m.register9(0x130).unwrap() & 1023;
                    assert_eq!(read, u32::from(!keys) & 1023);
                    samples += m.samples().len() as u64 / 2;
                    trace.push((read, m.frames(), m.cycles(), samples));
                }
            }
        }
        assert_eq!(max_batch, if jitter { 2 } else { 1 });
        assert_eq!((commands, m.frames(), m.cycles()), (59, 59, 59 * 560_190));
        assert_eq!(samples, m.cycles() * 48_000 / 33_513_982);
        println!(
            "pacing_machine hz={hz} delayed={jitter} commands={commands} pcm_pairs={samples} cycles={}",
            m.cycles()
        );
        if let Some(first) = &baseline {
            assert_eq!(first, &trace);
        } else {
            baseline = Some(trace);
        }
    }
}
