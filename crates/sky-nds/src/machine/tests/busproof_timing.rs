//! Independent observations of MMIO edges, guest-written logs and cycle debt.

use super::*;

const STATUS: u32 = 0x0400_0004;
const IF: u32 = 0x0400_0214;
const LINE: u64 = 2130;
const FRAME: u64 = 263 * LINE;
const LOG9: u32 = MAIN + 0x10000;
const LOG7: u32 = MAIN + 0x20000;

fn state(line: u32, blank: bool, compare: u32) -> u32 {
    (line << 16)
        | (u32::from(line == compare) << 2)
        | (u32::from(blank) << 1)
        | u32::from((192..=261).contains(&line))
}

fn read_edge(m: &mut Machine, line: u32, phase: u32) {
    let v9 = m.hw.read::<true, 4>(STATUS, false);
    let v7 = m.hw.read::<false, 4>(STATUS, false);
    assert_eq!(v9 & 0xffff_0007, state(line, phase >= 1606, 260));
    assert_eq!(v7 & 0xffff_0007, state(line, phase >= 1613, 192));
    assert_eq!(m.hw.read::<true, 2>(STATUS + 2, false), line);
    assert_eq!(m.hw.read::<false, 2>(STATUS + 2, false), line);
    assert_eq!(m.hw.read::<true, 1>(STATUS + 3, false), line / 256);
    assert_eq!(m.hw.read::<false, 1>(STATUS + 2, false), line % 256);
}

#[test]
fn every_line_is_sampled_before_at_and_after_each_display_edge() {
    let mut m = system(&[HALT], &[HALT], true);
    m.hw.render = false;
    m.hw.write::<true, 2>(STATUS, 0x04b8, false); // Compare 260, all three IRQs
    m.hw.write::<false, 2>(STATUS, 0xc038, false); // Compare 192
    let mut flags = [[0_u32; 3]; 2];
    let mut samples = 0;
    for absolute_line in 0..=263_u32 {
        let line = absolute_line % 263;
        let begin = LINE * u64::from(absolute_line);
        assert_eq!(m.cycles(), begin);
        m.hw.line_start(line as usize);
        let mut previous = 0;
        for phase in [0, 1, 1605, 1606, 1607, 1612, 1613, 1614, 2129] {
            m.interval(phase - previous).unwrap();
            previous = phase;
            if phase == 1606 {
                m.hw.hblank(0, line as usize);
            } else if phase == 1613 {
                m.hw.hblank(1, line as usize);
            }
            assert_eq!(m.cycles(), begin + u64::from(phase));
            read_edge(&mut m, line, phase);
            samples += 1;
            for (p, cpu_flags) in flags.iter_mut().enumerate() {
                let vblank = phase == 0 && line == 192;
                let hblank = phase == [1606, 1613][p];
                let match_line = phase == 0 && line == [260, 192][p];
                let bits =
                    u32::from(vblank) | (u32::from(hblank) << 1) | (u32::from(match_line) << 2);
                assert_eq!(m.hw.irq_flags[p], bits);
                for (i, counter) in cpu_flags.iter_mut().enumerate() {
                    *counter += (bits >> i) & 1;
                }
            }
            m.hw.write::<true, 4>(IF, 7, false);
            m.hw.write::<false, 4>(IF, 7, false);
            if absolute_line == 263 && phase == 1 {
                break;
            }
        }
        if absolute_line != 263 {
            m.interval(1).unwrap();
        }
    }
    assert_eq!(flags, [[1, 263, 1]; 2]);
    assert_eq!(m.cycles(), FRAME + 1);
    assert_eq!(samples, 2369);
    println!(
        "video_edges samples={samples} cycles={} per_cpu_vblank_hblank_compare={flags:?}",
        m.cycles()
    );
}

fn logger(base: u32) -> [u32; 9] {
    [
        0xe3a0_4301, // mov r4,#0x04000000
        0xe59f_5014, // ldr r5,=log_base
        0xe3e0_0000, // mvn r0,#0
        0xe594_1004, // sample DISPSTAT and VCOUNT atomically
        0xe151_0000, // compare to last state
        0x1485_1004, // append on change only
        0x11a0_0001, // remember last state
        0xeaff_fffa, // poll again
        base,
    ]
}

#[test]
fn guest_logs_for_eight_frames_match_with_full_and_decimated_presentation() {
    let mut baseline = None;
    for group in [1, 8] {
        let mut m = system(&logger(LOG9), &logger(LOG7), true);
        let started = std::time::Instant::now();
        for _ in 0..8 / group {
            for part in 0..group {
                m.frame(0, None, part + 1 == group).unwrap();
            }
        }
        let elapsed = started.elapsed();
        assert_eq!((m.frames(), m.cycles()), (8, FRAME * 8));
        let words = 8 * 263 * 2;
        for i in 0..words {
            let expected = state(i / 2 % 263, i % 2 == 1, 0);
            assert_eq!(
                m.peek::<true>(LOG9 + i * 4, 4),
                Some(expected),
                "arm9 word {i}"
            );
            assert_eq!(
                m.peek::<false>(LOG7 + i * 4, 4),
                Some(expected),
                "arm7 word {i}"
            );
        }
        assert_eq!(m.a.cpu.r[5], LOG9 + words * 4);
        assert_eq!(m.b.cpu.r[5], LOG7 + words * 4);
        let counts = m.cores().map(|c| c.instructions);
        let debt = [m.a.credit, m.b.credit];
        let final_state = (m.a.cpu.r, m.b.cpu.r, counts, debt);
        if let Some(first) = baseline {
            assert_eq!(first, final_state);
        } else {
            baseline = Some(final_state);
        }
        println!(
            "presentation group={group} words_per_cpu={words} counts={counts:?} credit={debt:?} ns_per_frame={}",
            elapsed.as_nanos() / 8
        );
    }
}

#[test]
fn a_frozen_counter_is_detected_with_a_bounded_observation_window() {
    let mut m = system(&logger(LOG9), &logger(LOG7), true);
    m.hw.line_start(205);
    // No scan events are delivered to this negative control.
    for _ in 0..3 {
        m.interval(LINE as u32).unwrap();
        assert_eq!(m.hw.read::<true, 2>(STATUS + 2, false), 205);
        assert_eq!(m.hw.read::<false, 2>(STATUS + 2, false), 205);
    }
    assert_eq!(m.cycles(), 3 * LINE);
    assert_eq!((m.a.cpu.r[5], m.b.cpu.r[5]), (LOG9 + 4, LOG7 + 4));
    assert_eq!(m.peek::<true>(LOG9, 4), Some(state(205, false, 0)));
    // The guest write used for hardware link synchronization is not modeled.
    m.hw.write::<true, 2>(STATUS + 2, 210, false);
    assert_eq!(m.hw.read::<true, 2>(STATUS + 2, false), 205);
    m.hw.line_start(206);
    m.interval(32).unwrap();
    assert_eq!((m.a.cpu.r[5], m.b.cpu.r[5]), (LOG9 + 8, LOG7 + 8));
}

#[test]
fn branch_cost_remainders_survive_every_slice_and_both_producer_orders() {
    for step in [1, 2, 6, 32, 64] {
        for reverse in [false, true] {
            for translate in [false, true] {
                let mut m = system(&[0xeaff_fffe], &[0xeaff_fffe], translate);
                while m.cycles() < 1013 {
                    let n = step.min(1013 - m.cycles() as u32);
                    if reverse {
                        m.b.run(&mut m.hw, n).unwrap();
                        m.a.run(&mut m.hw, n).unwrap();
                    } else {
                        m.a.run(&mut m.hw, n).unwrap();
                        m.b.run(&mut m.hw, n).unwrap();
                    }
                    m.hw.advance(n);
                    // The loop consists solely of a taken branch, cost 3 local clocks.
                    let t = m.cycles() as i64;
                    assert_eq!(2 * t, 3 * m.a.instructions as i64 + m.a.credit);
                    assert_eq!(t, 3 * m.b.instructions as i64 + m.b.credit);
                    assert!((-2..=0).contains(&m.a.credit));
                    assert!((-2..=0).contains(&m.b.credit));
                }
                assert_eq!((m.a.instructions, m.b.instructions), (676, 338));
                assert_eq!((m.a.credit, m.b.credit), (-2, -1));
            }
        }
    }
}
