//! Standalone MMIO checks. All programs and register values are synthetic.
use super::*;
use crate::cpu::Bus;
use std::hint::black_box;

const DISP: u32 = 0x0400_0004;
const TM: u32 = 0x0400_0100;
const IME: u32 = 0x0400_0208;
const IE: u32 = 0x0400_0210;
const IF: u32 = 0x0400_0214;
const LINE: u32 = 2130;
const PERIOD: u32 = 65536 - LINE;

fn sample<const ARM9: bool>(m: &mut Machine, tick: u32) {
    let rows = tick / LINE;
    let line = rows % 263;
    let phase = tick % LINE;
    let (blank, compare, config) = if ARM9 {
        (1606, 260, 0x04b8)
    } else {
        (1613, 192, 0xc038)
    };
    let flags = u32::from((192..=261).contains(&line))
        | (u32::from(phase >= blank) << 1)
        | (u32::from(line == compare) << 2);
    let irq = if phase == 0 {
        8 | (u32::from(rows.is_multiple_of(2)) << 4)
            | u32::from(line == 192)
            | (u32::from(line == compare) << 2)
    } else {
        u32::from(phase == blank) << 1
    };
    let count = PERIOD + phase;
    let expected = [
        (DISP, 4, (line << 16) | config | flags),
        (DISP + 2, 2, line),
        (DISP + 2, 1, line & 255),
        (DISP + 3, 1, line >> 8),
        (TM, 4, 0xc0_0000 | count),
        (TM, 2, count),
        (TM + 1, 1, count >> 8),
        (TM + 4, 2, 65534 + rows % 2),
        (IF, 4, irq),
        (IF, 2, irq),
        (IF, 1, irq),
    ];
    let mut port = Port::<ARM9>(&mut m.hw);
    for (address, width, value) in expected {
        let got = match width {
            1 => u32::from(port.read8(address)),
            2 => u32::from(port.read16(address)),
            _ => port.read32(address),
        };
        assert_eq!(
            got, value,
            "cycle={tick} arm9={ARM9} register={address:x}/{width}"
        );
    }
    port.write8(IF, irq as u8);
    if m.hw.diag_limit != 0 {
        let events = m.events();
        let at = events.len() - expected.len() - 1;
        for (i, (addr, width, value)) in expected.into_iter().chain([(IF, 1, irq)]).enumerate() {
            let e = &events[at + i];
            assert_eq!(
                (e.cycle, e.nine, e.addr, e.width, e.value, e.write),
                (
                    u64::from(tick),
                    ARM9,
                    addr,
                    width,
                    value,
                    i == expected.len()
                ),
                "event {}",
                at + i
            );
        }
    }
}

#[test]
fn trace_both_clocks_across_every_line_start_without_rendering() {
    let accesses = 263 * 9 * 2 * 12;
    for traced in [false, true] {
        let mut m = system(&[HALT], &[HALT], true);
        m.set_precise_bus(true);
        m.hw.render = false;
        m.hw.write::<true, 2>(DISP, 0x04b8, false);
        m.hw.write::<false, 2>(DISP, 0xc038, false);
        for (addr, value) in [(TM + 4, 0xc4_fffe), (TM, 0xc0_0000 | PERIOD)] {
            m.hw.write::<true, 4>(addr, value, false);
            m.hw.write::<false, 4>(addr, value, false);
        }
        m.hw.line_start(0);
        if traced {
            m.trace_io(accesses + 1, 0, 1);
        }
        let started = std::time::Instant::now();
        // Probe the last cycle, rollover and first cycle of the following line,
        // including 262 -> 0. TM0 wraps at each line and clocks TM1.
        for row in 0..263 {
            for phase in [1605, 1606, 1607, 1612, 1613, 1614, 2129, 2130, 2131] {
                let tick = row * LINE + phase;
                m.interval(tick - m.cycles() as u32).unwrap();
                match phase {
                    1606 => m.hw.hblank(0, row as usize),
                    1613 => m.hw.hblank(1, row as usize),
                    2130 => m.hw.line_start(((row + 1) % 263) as usize),
                    _ => {}
                }
                sample::<true>(&mut m, tick);
                sample::<false>(&mut m, tick);
            }
        }
        assert_eq!(m.hw.irq_flags, [0; 2]);
        assert_eq!(m.cycles(), 560191);
        assert_eq!(m.events().len(), if traced { accesses } else { 0 });
        println!(
            "edges traced={traced} accesses={accesses} event_bytes={} elapsed_us={}",
            m.events().capacity() * size_of::<IoEvent>(),
            started.elapsed().as_micros()
        );
    }
}

#[test]
fn guest_timer_enable_and_acknowledgement_are_timed_by_issue_clock() {
    for (precise, traced) in [(true, true), (true, false), (false, true)] {
        let mut m = system(&timer_program(true), &timer_program(false), true);
        m.set_precise_bus(true);
        m.set_precise_bus(precise);
        if traced {
            m.trace_io(64, 0, 0);
        }
        // Observe the actual scheduler with requests larger than one bus clock.
        let deadline = if precise { [72, 80] } else { [64, 64] };
        if precise {
            m.interval(71).unwrap();
            assert_eq!(m.hw.irq_flags, [0, 0]);
            m.interval(1).unwrap();
            assert_eq!(m.hw.irq_flags, [8, 0]);
            assert_eq!(m.hw.irq_count, [0, 0]);
            m.interval(7).unwrap();
            assert_eq!(m.hw.irq_flags, [8, 0]);
            assert_eq!(m.hw.irq_count, [1, 0]);
            m.interval(1).unwrap();
            assert_eq!(m.hw.irq_flags, [0, 8]);
            assert_eq!(m.hw.irq_count, [1, 0]);
        } else {
            m.interval(64).unwrap();
            assert_eq!(m.hw.irq_flags, [8, 8]);
        }
        m.interval(256 - m.cycles() as u32).unwrap();
        for (i, cpu) in m.cores().iter().enumerate() {
            assert!(cpu.sleep);
            assert_eq!((cpu.interrupts, cpu.flags, cpu.regs[10]), (1, 0, 1));
            assert_eq!(cpu.instructions, [21, 23][i]);
            if traced {
                let writes: Vec<_> = m
                    .events()
                    .iter()
                    .filter(|e| e.nine == (i == 0) && e.write)
                    .map(|e| (e.cycle, e.addr, e.width, e.value))
                    .collect();
                assert_eq!(writes.len(), 5);
                assert_eq!(
                    writes.iter().map(|x| (x.1, x.2, x.3)).collect::<Vec<_>>(),
                    [
                        (IE, 4, 8),
                        (IME, 4, 1),
                        (TM, 4, 0xc0_ffc0),
                        (TM, 4, 0),
                        (IF, 4, 8)
                    ]
                );
                assert_eq!(writes[2].0 + 64, deadline[i]);
                assert_eq!(writes[4].0, if precise { [79, 95][i] } else { 64 });
            }
        }
    }
}

fn timer_sleeper() -> Machine {
    // ARM7 wakes on IE & IF with IME clear.
    let arm7 = [
        HALT,
        0xe594_0004, // ldr r0, [r4,#4]
        0xe594_1100, // ldr r1, [r4,#0x100]
        0xe594_2214, // ldr r2, [r4,#0x214]
        0xe584_2214, // str r2, [r4,#0x214]
        0xeaff_fff9, // b halt
    ];
    let mut m = system(&[HALT], &arm7, true);
    m.b.cpu.r[4] = 0x0400_0000;
    m.hw.write::<false, 2>(IE, 8, false);
    m.hw.write::<false, 4>(TM, 0xc0_0000 | PERIOD, false);
    m
}

#[test]
fn sleeping_guest_reads_the_line_and_timer_at_each_frame_scheduled_wakeup() {
    let mut m = timer_sleeper();
    m.set_precise_bus(true);
    m.trace_io(2101, 0, 1);
    for _ in 0..2 {
        m.frame(0, None, false).unwrap();
    }
    // The final pending request belongs to clock zero of the third frame.
    assert_eq!(m.hw.irq_flags, [0, 8]);
    assert_eq!(m.cycles(), 1120380);
    assert_eq!(m.events().len(), 525 * 4);
    for row in 1..=525 {
        let line = row % 263;
        let stat =
            line << 16 | u32::from((192..=261).contains(&line)) | (u32::from(line == 0) << 2);
        for (index, (addr, value)) in [
            (DISP, stat),
            (TM, 0xc0_0000 | (PERIOD + 3)),
            (IF, 8),
            (IF, 8),
        ]
        .into_iter()
        .enumerate()
        {
            let e = m.events()[(row as usize - 1) * 4 + index];
            assert_eq!(
                e,
                IoEvent {
                    nine: false,
                    cycle: u64::from(row * LINE) + 3 * index as u64,
                    pc: SEVEN + 4 * (index as u32 + 1),
                    addr,
                    value,
                    width: 4,
                    write: index == 3,
                }
            );
        }
    }
}

#[test]
fn idle_spans_keep_timer_cascades_wakeups_and_transfers_on_the_same_quantum() {
    let mut grouped = timer_sleeper();
    let mut fixed = timer_sleeper();
    for m in [&mut grouped, &mut fixed] {
        m.hw.audit = Some(Vec::new());
        m.trace_io(8192, 0, 1);
        m.hw.write::<false, 4>(TM + 4, 0xc4_fffe, false);
        m.hw.write::<true, 4>(TM, 0xc1_fff3, false);
        m.hw.write::<false, 4>(0x0400_0500, 0x807f, false);
        m.hw.write::<false, 4>(0x0400_0488, 0xff7f, false);
        m.hw.write::<false, 4>(0x0400_0480, 0xe240_0040, false);
        // The card request and serial transfer complete in the same quantum.
        m.hw.write::<true, 2>(0x0400_01a0, 0xc000, false);
        m.hw.write::<true, 4>(0x0400_01a4, 1 << 31, false);
        m.hw.write::<false, 4>(0x0400_01c0, 0xc000, false);
        assert_eq!(m.hw.idle_span(1606, 32), 32);
    }
    for step in [1606, 7, 517, 31, 32, 33, 99].into_iter().cycle().take(350) {
        grouped.interval(step).unwrap();
        let mut left = step;
        while left > 0 {
            let n = left.min(32);
            fixed.interval(n).unwrap();
            left -= n;
        }
        assert_eq!(grouped.cycles(), fixed.cycles());
        assert_eq!(grouped.hw.irq_flags, fixed.hw.irq_flags);
        assert_eq!(grouped.b.cpu.r, fixed.b.cpu.r);
        assert_eq!(grouped.b.credit, fixed.b.credit);
        assert!(grouped.hw.audit == fixed.hw.audit);
    }
    assert_eq!(grouped.events(), fixed.events());
    assert_eq!(grouped.samples(), fixed.samples());
    assert!(grouped.samples().iter().any(|&v| v != 0));
    assert!(grouped.b.instructions > 100);
}

#[test]
fn idle_spans_match_a_fixed_step_timer_loop_without_tracing() {
    let rows = if cfg!(debug_assertions) {
        263
    } else {
        263 * 50
    };
    let mut fixed = timer_sleeper();
    let mut grouped = timer_sleeper();
    let started = std::time::Instant::now();
    for _ in 0..rows {
        for mut left in [1606_u32, 7, 517] {
            while left != 0 {
                let n = left.min(32);
                fixed.a.run(&mut fixed.hw, n).unwrap();
                fixed.b.run(&mut fixed.hw, n).unwrap();
                fixed.hw.advance(n);
                assert!(fixed.hw.fault.is_none());
                left -= n;
            }
        }
    }
    let fixed_us = started.elapsed().as_micros();
    let started = std::time::Instant::now();
    for _ in 0..rows {
        for step in [1606, 7, 517] {
            grouped.interval(step).unwrap();
        }
    }
    let grouped_us = started.elapsed().as_micros();
    assert_eq!(grouped.cycles(), fixed.cycles());
    assert_eq!(grouped.b.cpu.r, fixed.b.cpu.r);
    assert_eq!(grouped.b.instructions, fixed.b.instructions);
    assert_eq!(grouped.hw.irq_flags, fixed.hw.irq_flags);
    assert_eq!(grouped.samples(), fixed.samples());
    println!("idle rows={rows} fixed_us={fixed_us} grouped_us={grouped_us}");
}

#[test]
fn idle_span_stops_on_a_pending_prescaler_change_debt_or_fault() {
    let mut m = system(&[HALT], &[HALT], true);
    m.interval(32).unwrap();
    assert!(m.a.idle(&m.hw) && m.b.idle(&m.hw));
    assert_eq!(m.hw.idle_span(1606, 32), 1606);
    m.hw.write::<true, 4>(TM, 0xc3_ffff, false);
    m.interval(769).unwrap();
    assert_eq!(m.hw.idle_span(1606, 32), 256);
    m.hw.write::<true, 1>(TM + 2, 0xc0, false);
    assert_eq!(m.hw.idle_span(1606, 32), 32);
    m.interval(32).unwrap();
    assert_eq!(m.hw.irq_flags, [8, 0]);
    m.a.credit = -1;
    assert!(!m.a.idle(&m.hw));
    m.a.credit = 0;
    m.hw.write::<true, 4>(TM, 0, false);
    assert_eq!(m.hw.idle_span(1606, 32), 1606);
    m.hw.fault = Some(DeviceFault::InvalidDma);
    assert_eq!(m.interval(1606).unwrap_err().cycle, 32 + 769 + 32 + 32);
}

#[test]
fn repeated_register_reads_leave_code_pages_and_deadlines_unchanged() {
    let mut m = system(&[HALT], &[HALT], true);
    let stamp = m.hw.mem.watch::<true>(NINE).unwrap();
    m.hw.line_start(262);
    m.hw.write::<true, 4>(TM, 0xc0_fffc, false);
    m.hw.advance(3);
    for traced in [false, true] {
        m.trace_io(if traced { 1024 } else { 0 }, 0, 0);
        let started = std::time::Instant::now();
        let mut sum = 0u64;
        let mut port = Port::<true>(&mut m.hw);
        for i in 0..1_000_000 {
            let address = black_box([DISP + 2, TM, IF, IME][i % 4]);
            sum += u64::from(port.read16(address));
        }
        let ns = started.elapsed().as_nanos();
        assert_eq!(sum, (262 + 65535) * 250000u64);
        assert_eq!(m.cycles(), 3);
        assert!(m.hw.mem.valid(stamp));
        assert_eq!(m.events().len(), if traced { 1024 } else { 0 });
        println!(
            "reads=1000000 traced={traced} elapsed_ns={ns} ring_bytes={}",
            m.events().capacity() * size_of::<IoEvent>()
        );
    }
    m.hw.advance(1);
    assert_eq!(m.hw.irq_flags, [8, 0]);
    m.hw.write::<true, 1>(IF, 8, false);
    assert_eq!(m.hw.irq_flags, [0, 0]);
    assert!(m.hw.mem.valid(stamp));
}

#[test]
fn first_counter_has_no_predecessor_and_reload_is_not_the_current_count() {
    let mut m = system(&[HALT], &[HALT], true);
    for (select, divisor) in [1, 64, 256, 1024].into_iter().enumerate() {
        let control = 0xc0 | select as u8;
        m.hw.write::<true, 4>(TM, 0xfffc, false);
        m.hw.write::<true, 1>(TM + 2, u32::from(control | 4), false);
        m.interval(divisor * 3).unwrap();
        let mut port = Port::<true>(&mut m.hw);
        assert_eq!(port.read16(TM), 0xffff);
        assert_eq!(port.read8(TM + 2), control);
        port.write8(TM, 0xfa);
        assert_eq!(port.read16(TM), 0xffff);
        m.interval(divisor - 1).unwrap();
        assert_eq!(m.hw.read::<true, 4>(IF, false), 0);
        m.interval(1).unwrap();
        let mut port = Port::<true>(&mut m.hw);
        assert_eq!(port.read16(TM), 0xfffa);
        assert_eq!(port.read32(IF), 8);
        port.write8(IF + 1, 0xff);
        assert_eq!(port.read8(IF), 8);
        port.write8(IF, 8);
        assert_eq!(port.read32(IF), 0);
        assert_eq!(m.hw.read::<false, 4>(TM, false), 0);
    }
}
