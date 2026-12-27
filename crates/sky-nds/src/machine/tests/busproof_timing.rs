//! Independent observations of MMIO edges, guest-written logs and cycle debt.

use super::*;
use sky_core::clock::{Clock, Presentation, Speed};
use std::time::{Duration, Instant};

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

// On every DISPSTAT/VCOUNT change, log the new state, acknowledge the exact
// pending requests and sample KEYINPUT. Both programs run with IME=0.
fn event_logger(base: u32) -> [u32; 14] {
    [
        0xe3a0_4301, // mov r4,#0x04000000
        0xe59f_5028, // ldr r5,=log_base
        0xe3e0_0000, // mvn r0,#0
        0xe594_1004, // poll: ldr r1,[r4,#4]
        0xe151_0000, // cmp r1,r0
        0x1485_1004, // strne r1,[r5],#4
        0x1594_2214, // ldrne r2,[r4,#0x214]
        0x1485_2004, // strne r2,[r5],#4
        0x1584_2214, // strne r2,[r4,#0x214]
        0x1594_3130, // ldrne r3,[r4,#0x130]
        0x1485_3004, // strne r3,[r5],#4
        0x11a0_0001, // movne r0,r1
        0xeaff_fff5, // b poll
        base,
    ]
}

fn check_events<const ARM9: bool>(m: &Machine, tick: u32) {
    let (base, config, compare) = if ARM9 {
        (LOG9, 0x04b8, 260)
    } else {
        (LOG7, 0xc038, 192)
    };
    let keys = 0x3ff ^ (1 << tick);
    for event in 0..526 {
        let line = event / 2;
        let blank = event % 2 != 0;
        let status = config | state(line, blank, compare);
        let requests = if blank {
            2
        } else {
            u32::from(line == 192) | (u32::from(line == compare) << 2)
        };
        let addr = base + (tick * 526 + event) * 12;
        assert_eq!(
            [0, 4, 8].map(|off| m.peek::<ARM9>(addr + off, 4)),
            [Some(status), Some(requests), Some(keys)],
            "arm9={ARM9} tick={tick} event={event}"
        );
    }
}

#[derive(Clone, Copy, Debug)]
enum Graphics {
    EveryStep,
    Latest,
    Detached,
}

type CpuSample = ([u32; 16], u32, u64, i64);

fn clocked_run(speed: Speed, graphics: Graphics) -> Vec<[CpuSample; 2]> {
    let mut m = system(&event_logger(LOG9), &event_logger(LOG7), true);
    m.hw.write::<true, 2>(STATUS, 0x04b8, false);
    m.hw.write::<false, 2>(STATUS, 0xc038, false);
    for port in [0x0400_0000, 0x0400_1000] {
        m.hw.write::<true, 4>(port, 1 << 16, false);
    }
    let mut clock = Clock::default();
    let mut panels = [120, 60].map(|hz| Presentation::new(hz).unwrap());
    let attached = !matches!(graphics, Graphics::Detached);
    for panel in &mut panels {
        panel.attach(attached);
    }
    let mut opportunities = [0; 2];
    let mut checkpoints = Vec::new();
    let mut pixels = [u32::MAX; 2];
    let mut elapsed = Duration::ZERO;
    let mut rendered = 0;
    let mut batches = Vec::new();
    let fast = speed == Speed::Eightfold;
    // At 33,513,982 Hz, 17 ms covers one whole nominal step or eight fast
    // steps. Split every pulse and force the latter through a three-step cap.
    let pulses = if fast { 1 } else { 8 };
    for _ in 0..pulses {
        for ms in [1, 16] {
            let delta = Duration::from_millis(ms);
            let ready = panels.each_mut().map(|panel| panel.advance(delta));
            for i in 0..2 {
                opportunities[i] += ready[i];
            }
            let mut due = clock.due(delta, speed, 3);
            assert_eq!(
                due,
                if ms == 1 {
                    0
                } else if fast {
                    3
                } else {
                    1
                }
            );
            while due != 0 {
                batches.push((due, clock.pending()));
                for part in 1..=due {
                    let tick = m.frames() as u32;
                    assert!(tick < 8);
                    let render = match graphics {
                        Graphics::EveryStep => true,
                        Graphics::Latest => ready != [0, 0] && part == due && clock.pending() == 0,
                        Graphics::Detached => false,
                    };
                    // Distinct red and blue backdrops make a skipped render
                    // observable on each actual panel, even with no layers.
                    let shade = tick + 1;
                    m.hw.write::<true, 2>(0x0500_0000, shade, false);
                    m.hw.write::<true, 2>(0x0500_0400, shade << 10, false);
                    let start = Instant::now();
                    m.frame(1 << tick, None, render).unwrap();
                    elapsed += start.elapsed();
                    if render {
                        rendered += 1;
                        let intensity = (shade << 3) | (shade >> 2);
                        pixels = [0xff00_0000 | (intensity << 16), 0xff00_0000 | intensity];
                    }
                    let (top, bottom) = m.screens();
                    for (panel, expected) in [top, bottom].into_iter().zip(pixels) {
                        assert!(panel.iter().all(|&pixel| pixel == expected), "tick={tick}");
                    }
                    let end = (tick + 1) * 526 * 12;
                    assert_eq!(m.cycles(), u64::from(tick + 1) * FRAME);
                    assert_eq!((m.a.cpu.r[5], m.b.cpu.r[5]), (LOG9 + end, LOG7 + end));
                    assert_eq!(m.hw.irq_flags, [0; 2]);
                    check_events::<true>(&m, tick);
                    check_events::<false>(&m, tick);
                    checkpoints.push([
                        (m.a.cpu.r, m.a.cpu.cpsr, m.a.instructions, m.a.credit),
                        (m.b.cpu.r, m.b.cpu.cpsr, m.b.instructions, m.b.credit),
                    ]);
                }
                due = clock.due(Duration::ZERO, speed, 3);
            }
        }
    }
    assert_eq!((m.frames(), clock.pending()), (8, 0));
    if fast {
        assert_eq!(batches, [(3, 5), (3, 2), (2, 0)]);
    } else {
        assert_eq!(batches, [(1, 0); 8]);
    }
    let active = if attached { pulses } else { 0 };
    assert_eq!(opportunities, [active * 2, active]);
    assert_eq!(
        rendered,
        if matches!(graphics, Graphics::EveryStep) {
            8
        } else {
            active
        }
    );
    println!(
        "display_time speed={speed:?} mode={graphics:?} pulses={pulses} batches={} panels={opportunities:?} renders={rendered} cycles={} events_per_cpu=4208 ins={:?} credit={:?} ns_per_frame={}",
        batches.len(),
        m.cycles(),
        m.cores().map(|c| c.instructions),
        [m.a.credit, m.b.credit],
        elapsed.as_nanos() / 8,
    );
    checkpoints
}

#[test]
fn clock_speed_and_render_reduction_preserve_guest_events() {
    let reference = clocked_run(Speed::Normal, Graphics::EveryStep);
    for (speed, graphics) in [
        (Speed::Normal, Graphics::Latest),
        (Speed::Normal, Graphics::Detached),
        (Speed::Eightfold, Graphics::EveryStep),
        (Speed::Eightfold, Graphics::Latest),
        (Speed::Eightfold, Graphics::Detached),
    ] {
        let actual = clocked_run(speed, graphics);
        for (tick, expected) in reference.iter().enumerate() {
            assert_eq!(
                &actual[tick], expected,
                "{speed:?} {graphics:?} tick={tick}"
            );
        }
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
