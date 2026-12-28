//! Deliberately vary ordering only in a test harness. Machine::interval
//! still schedules ARM9 first and limits production quanta to 32 bus clocks.

use super::*;

const SLOT_SIZES: [u32; 5] = [1, 2, 6, 32, 64];
const FIFO: u32 = 0x0400_0184;
const SEND: u32 = 0x0400_0188;
const FIFO_IRQ: u32 = 1 << 18;

fn pair_step(m: &mut Machine, n: u32, reverse: bool) {
    if reverse {
        m.b.run(&mut m.hw, n).unwrap();
        m.a.run(&mut m.hw, n).unwrap();
    } else {
        m.a.run(&mut m.hw, n).unwrap();
        m.b.run(&mut m.hw, n).unwrap();
    }
    m.hw.advance(n);
    assert!(m.hw.fault.is_none());
}

#[derive(PartialEq, Eq, Debug)]
struct TimerEdges {
    requested: [u64; 2],
    entered: [u64; 2],
    cleared: [u64; 2],
    instructions: [u64; 2],
}

fn timer_edges(n: u32, reverse: bool, translated: bool) -> TimerEdges {
    let mut m = system(&timer_program(true), &timer_program(false), translated);
    let mut requested = [None; 2];
    let mut entered = [None; 2];
    let mut cleared = [None; 2];
    while m.cycles() < 256 {
        let start = m.cycles();
        pair_step(&mut m, n, reverse);
        for p in 0..2 {
            if m.hw.irq_flags[p] & 8 != 0 {
                requested[p].get_or_insert(m.cycles());
            } else if requested[p].is_some() {
                cleared[p].get_or_insert(m.cycles());
            }
            if m.hw.irq_count[p] != 0 {
                entered[p].get_or_insert(start);
            }
        }
    }
    for c in m.cores() {
        assert!(c.sleep);
        assert_eq!((c.interrupts, c.regs[10], c.flags), (1, 1, 0));
    }
    TimerEdges {
        requested: requested.map(Option::unwrap),
        entered: entered.map(Option::unwrap),
        cleared: cleared.map(Option::unwrap),
        instructions: m.cores().map(|c| c.instructions),
    }
}

#[test]
fn timer_quantization_is_measured_instead_of_assuming_exact_irq_timing() {
    for step in SLOT_SIZES {
        let edges = timer_edges(step, false, false);
        for (reverse, compiled) in [(true, false), (false, true), (true, true)] {
            assert_eq!(timer_edges(step, reverse, compiled), edges);
        }
        let step = u64::from(step);
        // Model the current scheduler: a timer written in the current slice
        // is charged for all of that slice. The two stores start at 8 and 16.
        let expected = [8, 16].map(|start| (start / step + 64_u64.div_ceil(step)) * step);
        assert_eq!(edges.requested, expected);
        assert_eq!(edges.entered, edges.requested);
        let error = [
            edges.requested[0] as i64 - 72,
            edges.requested[1] as i64 - 80,
        ];
        println!(
            "timer_bus step={step} request={:?} error={error:?} ack_observed={:?} instructions={:?}",
            edges.requested, edges.cleared, edges.instructions
        );
    }
}

#[derive(PartialEq, Eq, Debug)]
struct FifoEdges {
    sent: u64,
    interrupt: u64,
    drained: u64,
    retired: [u64; 2],
}

fn fifo_edges(n: u32, reverse: bool, translated: bool) -> FifoEdges {
    let arm9 = [
        0xe3a0_7001, // resume after the interrupt
        HALT,
        0xe120_0070,
        0xe120_0070,
        0xe594_6000, // load FIFO into r6
        0xe585_8214, // acknowledge bit 18
        0xe12f_ff1e, // return from the synthetic handler
    ];
    let mut m = system(&arm9, &[0xe584_1188, HALT], translated);
    m.a.cpu.r[4] = 0x0410_0000;
    m.a.cpu.r[5] = 0x0400_0000;
    m.a.cpu.r[8] = FIFO_IRQ;
    m.b.cpu.r[1] = 0x23_45_67;
    m.b.cpu.r[4] = 0x0400_0000;
    m.hw.write::<true, 4>(0x0300_3ffc, NINE + 16, false);
    m.hw.write::<true, 2>(FIFO, 0x8400, false);
    m.hw.write::<false, 2>(FIFO, 0x8000, false);
    m.hw.write::<true, 4>(0x0400_0210, FIFO_IRQ, false);
    m.hw.write::<true, 4>(0x0400_0208, 1, false);
    m.hw.sleep[0] = true;
    let mut sent = None;
    let mut interrupt = None;
    let mut drained = None;
    while m.cycles() < 192 {
        let start = m.cycles();
        for p in if reverse { [1, 0] } else { [0, 1] } {
            if p == 0 {
                m.a.run(&mut m.hw, n).unwrap();
            } else {
                m.b.run(&mut m.hw, n).unwrap();
            }
            if m.hw.irq_flags[0] & FIFO_IRQ != 0 {
                sent.get_or_insert(start);
            }
            if m.hw.irq_count[0] != 0 {
                interrupt.get_or_insert(start);
            }
            if sent.is_some() && m.hw.io[0].w(0x184) & 0x100 != 0 {
                drained.get_or_insert(start);
            }
        }
        m.hw.advance(n);
    }
    let [a, b] = m.cores();
    assert!(a.sleep && b.sleep);
    assert_eq!(
        (a.regs[6], a.regs[7], a.flags, a.interrupts),
        (0x23_45_67, 1, 0, 1)
    );
    assert_eq!(m.hw.io[0].w(0x184), 0x8501);
    FifoEdges {
        sent: sent.unwrap(),
        interrupt: interrupt.unwrap(),
        drained: drained.unwrap(),
        retired: [a.instructions, b.instructions],
    }
}

#[test]
fn receiving_the_same_fifo_word_can_take_an_extra_quantum() {
    for n in SLOT_SIZES {
        let a = fifo_edges(n, false, true);
        let b = fifo_edges(n, true, true);
        assert_eq!(a, fifo_edges(n, false, false));
        assert_eq!(b, fifo_edges(n, true, false));
        assert_eq!(a.retired, b.retired);
        assert_eq!((a.sent, b.sent), (0, 0));
        assert_eq!((a.interrupt, b.interrupt), (u64::from(n), 0));
        assert_eq!(a.drained - b.drained, u64::from(n));
        println!(
            "fifo_bus step={n} arm9_first_entry={} arm7_first_entry={} arm9_first_read={} arm7_first_read={}",
            a.interrupt, b.interrupt, a.drained, b.drained
        );
    }
}

#[test]
fn fifo_full_and_empty_keep_the_documented_order_and_error_latches() {
    let mut m = system(&[HALT], &[HALT], true);
    m.hw.write::<true, 2>(FIFO, 0x8400, false);
    m.hw.write::<false, 2>(FIFO, 0x8000, false);
    for value in 1..=16 {
        m.hw.write::<false, 4>(SEND, value, false);
        assert_eq!(m.hw.irq_flags[0], if value == 1 { FIFO_IRQ } else { 0 });
        m.hw.write::<true, 4>(0x0400_0214, FIFO_IRQ, false);
    }
    m.hw.write::<false, 4>(SEND, 17, false);
    assert_eq!(m.hw.read::<false, 2>(FIFO, false) & 0x4002, 0x4002);
    m.hw.write::<false, 2>(FIFO, 0xc000, false);
    assert_eq!(m.hw.read::<false, 2>(FIFO, false) & 0x4000, 0);
    for value in 1..=16 {
        assert_eq!(m.hw.read::<true, 4>(0x0410_0000, false), value);
    }
    assert_eq!(m.hw.read::<true, 4>(0x0410_0000, false), 16);
    assert_eq!(m.hw.read::<true, 2>(FIFO, false) & 0x4100, 0x4100);
    m.hw.write::<true, 2>(FIFO, 0xc400, false);
    m.hw.write::<false, 4>(SEND, 16, false);
    assert_eq!(m.hw.irq_flags[0], FIFO_IRQ);
    assert_eq!(m.hw.read::<true, 4>(0x0410_0000, false), 16);
}

// Tiny reference for two sorted, finite sources. Times are half bus cycles.
// Only aligned main-RAM word stores and independent IRQ requests are modeled.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Action {
    Store(u32, u32),
    Request(u32),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Op {
    at: u64,
    source: usize,
    sequence: u32,
    action: Action,
}

#[derive(PartialEq, Eq, Debug)]
enum Ambiguity {
    Double(Op),
    Contention { at: u64, physical: u32 },
}

fn compare_streams(
    mut input: [&[Op]; 2],
    reference: &[Op],
    chunk: usize,
    reverse: bool,
) -> (usize, Option<Ambiguity>) {
    let mut pending = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    let mut published = 0;
    while !input.iter().all(|s| s.is_empty()) {
        for p in if reverse { [1, 0] } else { [0, 1] } {
            let (arrivals, rest) = input[p].split_at(input[p].len().min(chunk));
            pending.extend_from_slice(arrivals);
            input[p] = rest;
            // Do not publish a time until both producers have advanced past it.
            let frontier = input.iter().filter_map(|s| s.first().map(|op| op.at)).min();
            let ready = |op: &Op| frontier.is_none_or(|next| op.at < next);
            // The source is only a display key for commuting effects.
            pending.sort_by_key(|op| (op.at, op.source, op.sequence));
            while let Some(&first) = pending.first().filter(|op| ready(op)) {
                let size = pending.partition_point(|op| op.at == first.at);
                let mut writes = std::collections::BTreeMap::new();
                for &op in &pending[..size] {
                    if !seen.insert((op.source, op.sequence)) {
                        return (published, Some(Ambiguity::Double(op)));
                    }
                    if let Action::Store(address, _) = op.action {
                        assert!((MAIN..MAIN + 0x100_0000).contains(&address));
                        assert_eq!(address & 3, 0);
                        let physical = MAIN + (address - MAIN) % 0x40_0000;
                        if let Some(other) = writes.insert(physical, op.source)
                            && other != op.source
                        {
                            return (
                                published,
                                Some(Ambiguity::Contention {
                                    at: op.at,
                                    physical,
                                }),
                            );
                        }
                    }
                }
                assert_eq!(pending[..size], reference[published..published + size]);
                published += size;
                pending.drain(..size);
            }
            assert_eq!(published, reference.partition_point(ready));
        }
    }
    assert!(pending.is_empty());
    (published, None)
}

#[test]
fn last_half_cycle_is_a_valid_deadline_even_when_both_sources_end() {
    let tail = Op {
        at: u64::MAX,
        source: 0,
        sequence: 0,
        action: Action::Store(SHARED, 1),
    };
    let peer = Op { source: 1, ..tail };
    for reverse in [false, true] {
        assert_eq!(
            compare_streams([&[tail], &[]], &[tail], 1, reverse),
            (1, None)
        );
        assert_eq!(
            compare_streams([&[tail], &[peer]], &[], 1, reverse),
            (
                0,
                Some(Ambiguity::Contention {
                    at: u64::MAX,
                    physical: SHARED
                })
            )
        );
    }
}

#[test]
fn half_cycle_reference_rejects_the_first_collision_or_duplicate_before_publication() {
    use Action::{Request, Store};
    let op = |at, source, sequence, action| Op {
        at,
        source,
        sequence,
        action,
    };
    // Hand-ordered prefix. The two IRQ bits commute with each other and RAM.
    let mut ordered = vec![
        op(1, 0, 0, Store(SHARED + 4, 1)),
        op(2, 1, 0, Store(SHARED + 8, 2)),
        op(8, 0, 1, Request(8)),
        op(8, 0, 2, Store(SHARED, 0x99)),
        op(8, 1, 1, Request(FIFO_IRQ)),
        op(9, 1, 2, Store(SHARED + 0x40_0000, 0x77)),
    ];
    // Both producers cross even the largest chunk boundary.
    for i in 0..128 {
        ordered.push(op(
            10 + u64::from(i),
            (i % 2) as usize,
            3 + i / 2,
            Store(SHARED, i),
        ));
    }
    let stream = |p| {
        ordered
            .iter()
            .copied()
            .filter(|op| op.source == p)
            .collect::<Vec<_>>()
    };
    let a = stream(0);
    let b = stream(1);
    let mut conflict = b.clone();
    conflict[2].at = 8;
    let mut duplicate = a.clone();
    duplicate.insert(3, a[2]);
    for chunk in [1, 2, 6, 64] {
        for reverse in [false, true] {
            let replay = |sources| compare_streams(sources, &ordered, chunk, reverse);
            assert_eq!(replay([&a, &b]), (ordered.len(), None));
            assert_eq!(
                replay([&a, &conflict]),
                (
                    2,
                    Some(Ambiguity::Contention {
                        at: 8,
                        physical: SHARED
                    })
                )
            );
            assert_eq!(replay([&duplicate, &b]), (2, Some(Ambiguity::Double(a[2]))));
        }
    }
    println!(
        "half_cycles ordered={} first_conflict=8 first_duplicate=8 accepted_prefix=2 chunks=1,2,6,64",
        ordered.len()
    );
}

#[test]
fn actual_concurrent_stores_to_mirrors_reveal_the_scheduler_priority() {
    for step in SLOT_SIZES {
        for translate in [false, true] {
            for reverse in [false, true] {
                let program = [0xe584_1000, HALT]; // str r1,[r4]
                let mut m = system(&program, &program, translate);
                m.a.cpu.r[4] = SHARED;
                m.a.cpu.r[1] = 0x99;
                m.b.cpu.r[4] = SHARED + 0x40_0000;
                m.b.cpu.r[1] = 0x77;
                // Both flags become pending at t=4. Keep interrupt entry masked.
                m.hw.write::<true, 4>(0x0400_0100, 0x00c0_fffc, false);
                m.hw.write::<true, 2>(FIFO, 0x8400, false);
                m.hw.write::<false, 2>(FIFO, 0x8000, false);
                m.hw.advance(4);
                m.hw.write::<false, 4>(SEND, 42, false);
                assert_eq!(m.hw.irq_flags[0], FIFO_IRQ | 8);
                assert_eq!(m.cycles() * 2, 8);
                if !reverse && step <= 32 {
                    m.interval(step).unwrap();
                } else {
                    pair_step(&mut m, step, reverse);
                }
                let winner = if reverse { 0x99 } else { 0x77 };
                assert_eq!(m.peek::<true>(SHARED, 4), Some(winner));
                assert_eq!(m.peek::<false>(SHARED + 0x40_0000, 4), Some(winner));
                assert_eq!(m.hw.irq_flags[0], FIFO_IRQ | 8);
            }
        }
    }
}
