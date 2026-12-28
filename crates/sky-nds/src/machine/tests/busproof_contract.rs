//! A hand-timed contract for two short programs. Do not derive the reference
//! from either decoder, the memory map, or a previous execution.
use super::*;
use std::time::Instant;

const CODE: [u32; 5] = [
    0xe3a0_4301, // mov r4, #0x04000000
    0xe584_0208, // str r0, [r4, #0x208]  (IME)
    0xe1d4_10b6, // ldrh r1, [r4, #6]    (VCOUNT)
    0xe584_1210, // str r1, [r4, #0x210]  (IE)
    HALT,
];

fn reference() -> [IoEvent; 6] {
    let event = |nine, cycle, pc, addr, value, width, write| IoEvent {
        nine,
        cycle,
        pc,
        addr,
        value,
        width,
        write,
    };
    // At a tie the simulation issues ARM9 first. Both operations commute.
    [
        event(true, 0, NINE + 4, 0x0400_0208, 0, 4, true),
        event(true, 1, NINE + 8, 0x0400_0006, 205, 2, false),
        event(false, 1, SEVEN + 4, 0x0400_0208, 0, 4, true),
        event(true, 3, NINE + 12, 0x0400_0210, 205, 4, true),
        event(false, 3, SEVEN + 8, 0x0400_0006, 205, 2, false),
        event(false, 6, SEVEN + 12, 0x0400_0210, 205, 4, true),
    ]
}

#[derive(Debug, PartialEq, Eq)]
enum Drift {
    Clock,
    Counter(usize),
    Debt(usize),
    Access(usize),
    Generation,
}

struct Observation<'a> {
    cycle: u64,
    retired: [u64; 2],
    debt: [i64; 2],
    events: Option<&'a [IoEvent]>,
    mapped: bool,
}

fn check(tick: u64, row: &Observation<'_>) -> Result<(), Drift> {
    if tick != row.cycle {
        return Err(Drift::Clock);
    }
    if !row.mapped {
        return Err(Drift::Generation);
    }
    // Local issue clocks are 0, 1, 3, 6 and 8. HALT is charged for three
    // clocks and any subsequent positive credit is discarded during sleep.
    let charged = [0, 1, 3, 6, 8, 11];
    for (p, budget) in [tick * 2, tick].into_iter().enumerate() {
        let count = charged[..5].partition_point(|&at| at < budget);
        if row.retired[p] != count as u64 {
            return Err(Drift::Counter(p));
        }
        if row.debt[p] != charged[count].saturating_sub(budget) as i64 {
            return Err(Drift::Debt(p));
        }
    }
    if let Some(actual) = row.events {
        let all = reference();
        let expected = &all[..all.partition_point(|op| op.cycle < tick)];
        if let Some(index) = actual.iter().zip(expected).position(|(a, b)| a != b) {
            return Err(Drift::Access(index));
        }
        if actual.len() != expected.len() {
            return Err(Drift::Access(actual.len().min(expected.len())));
        }
    }
    Ok(())
}

#[test]
fn both_clocks_and_accesses_match_at_each_deadline() {
    for (translate, traced) in [(false, true), (false, false), (true, false)] {
        let mut m = system(&CODE, &CODE, translate);
        m.set_precise_bus(true);
        m.hw.line_start(205);
        if traced {
            m.trace_io(16, 0, 0);
        }
        let a = m.hw.mem.watch::<true>(NINE).unwrap();
        let b = m.hw.mem.watch::<false>(SEVEN).unwrap();
        let mut elapsed = std::time::Duration::ZERO;
        for tick in 1..=12 {
            let start = Instant::now();
            m.interval(1).unwrap();
            elapsed += start.elapsed();
            let events = m.events().as_slices();
            assert!(events.1.is_empty());
            let row = Observation {
                cycle: m.cycles(),
                retired: m.cores().map(|core| core.instructions),
                debt: [-m.a.credit, -m.b.credit],
                events: traced.then_some(events.0),
                mapped: m.hw.mem.valid(a) && m.hw.mem.valid(b),
            };
            assert_eq!(
                check(tick, &row),
                Ok(()),
                "tick={tick} translated={translate} traced={traced}"
            );
        }
        for core in m.cores() {
            assert_eq!(
                (core.regs[1], core.mask, core.master, core.sleep),
                (205, 205, false, true)
            );
        }
        if translate {
            assert!(m.translation_stats().iter().all(|s| s.blocks > 0));
        }
        println!(
            "contract translated={translate} traced={traced} cycles=12 retired=5,5 io={} ns={}",
            m.events().len(),
            elapsed.as_nanos()
        );
    }
}

#[test]
fn first_error_is_visible_even_with_equal_final_counters() {
    let expected = reference();
    let row = Observation {
        cycle: 12,
        retired: [5, 5],
        debt: [0; 2],
        events: Some(&expected),
        mapped: true,
    };
    assert_eq!(check(12, &row), Ok(()));
    assert_eq!(check(11, &row), Err(Drift::Clock));
    assert_eq!(
        check(
            12,
            &Observation {
                mapped: false,
                ..row
            }
        ),
        Err(Drift::Generation)
    );
    for p in 0..2 {
        let mut short = Observation { ..row };
        short.retired[p] -= 1;
        assert_eq!(check(12, &short), Err(Drift::Counter(p)));
        let mut late = Observation { ..row };
        late.debt[p] = 1;
        assert_eq!(check(12, &late), Err(Drift::Debt(p)));
    }
    for fault in 0..10 {
        let mut ops = expected.to_vec();
        match fault {
            0 => ops[3].cycle += 1,
            1 => ops[3].nine = false,
            2 => ops[3].width = 2,
            3 => ops[3].value ^= 1,
            4 => ops[3].pc += 4,
            5 => ops[3].addr += 4,
            6 => ops[3].write = false,
            7 => ops.swap(3, 4),
            8 => ops.insert(3, ops[2]),
            _ => ops.truncate(3),
        }
        assert_eq!(
            check(
                12,
                &Observation {
                    events: Some(&ops),
                    ..row
                }
            ),
            Err(Drift::Access(3))
        );
    }
}
