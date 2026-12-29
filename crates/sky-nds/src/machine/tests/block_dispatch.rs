//! A bounded comparison of the existing interpreter and block engine. No
//! code generation outside the in-memory cache, save, or display surface.
use super::*;
use crate::{
    cpu::{Bus, translate::CodeBus},
    hardware::AuditEvent,
};
use std::time::Instant;

fn first<T: PartialEq>(a: &[T], b: &[T]) -> Option<usize> {
    a.iter()
        .zip(b)
        .position(|(x, y)| x != y)
        .or_else(|| (a.len() != b.len()).then_some(a.len().min(b.len())))
}

fn dispatch(m: &mut Machine, translated: bool, budget: u32) -> (u32, u32) {
    let mut bus = Port::<true>(&mut m.hw);
    let cpu = &mut m.a.cpu;
    if translated {
        let work = m.a.engine.run(cpu, &mut bus, budget).unwrap();
        return (work.instructions, work.cycles);
    }
    let (mut steps, mut cost) = (0, 0);
    while cost < budget && !bus.event_pending() {
        let op = bus
            .fetch_code(cpu.r[15], if cpu.thumb() { 2 } else { 4 })
            .unwrap();
        cost += cpu.step_decoded(&mut bus, op).unwrap();
        steps += 1;
    }
    (steps, cost)
}

fn vector(thumb: bool, irq: bool, replace: bool, translated: bool) -> Vec<AuditEvent> {
    // mov r0,1 / str r0,[r1] / add r2,1 / str r2,[r3] / b .
    let arm = [
        0xe3a0_0001,
        0xe581_0000,
        0xe282_2001,
        0xe583_2000,
        0xeaff_fffe,
    ];
    let short = [0x6008_2001, 0x601a_3201, 0x0000_e7fe];
    let mut m = system(if thumb { &short } else { &arm }, &[HALT], translated);
    let stride = if thumb { 2 } else { 4 };
    let resume = NINE + 2 * stride;
    assert!(m.a.cpu.set_cpsr(if thumb { 0x3f } else { 31 }));
    // Warm the exact continuation, with no store or other external effect.
    m.a.cpu.r[15] = resume;
    assert_eq!(dispatch(&mut m, translated, 1), (1, 1));
    m.a.cpu.r[15] = NINE;
    m.a.cpu.r[2] = 0;
    m.a.cpu.r[1] = if irq { 0x0400_0208 } else { MAIN + 0x8000 };
    m.a.cpu.r[3] = MAIN + 0x9000;
    m.hw.irq_flags[0] = 1;
    m.hw.irq_mask[0] = 1;
    m.hw.audit = Some(Vec::new());
    let tag = m.hw.mem.watch::<true>(resume).unwrap();
    // IME becomes enabled after instruction two. A large budget must not
    // allow the already compiled third instruction to run before IRQ.
    assert_eq!(
        dispatch(&mut m, translated, if irq { 64 } else { 3 }),
        (2, 3)
    );
    assert_eq!((m.a.cpu.r[15], m.a.cpu.r[2]), (resume, 0));
    if irq {
        if translated {
            assert_eq!(m.a.engine.stop_point(), (NINE + stride, 1));
        }
        assert_eq!(dispatch(&mut m, translated, 64), (0, 0));
        m.a.cpu.irq();
        assert!(!m.a.cpu.thumb());
        let mut bus = Port::<true>(&mut m.hw);
        bus.write32(0x0400_0214, 1);
        m.a.cpu.step_decoded(&mut bus, 0xe25e_f004).unwrap(); // subs pc,lr,#4
        assert_eq!((m.a.cpu.r[15], m.a.cpu.thumb()), (resume, thumb));
    }
    if replace {
        let alias = resume + 0x400000;
        if thumb {
            m.hw.write::<false, 2>(alias, 0x3203, true);
        } else {
            m.hw.write::<false, 4>(alias, 0xe282_2003, true);
        }
    }
    assert_eq!(m.hw.mem.valid(tag), !replace);
    assert_eq!(dispatch(&mut m, translated, 3), (2, 3));
    let expected = if replace { 3 } else { 1 };
    assert_eq!(m.a.cpu.r[2], expected);
    assert_eq!(m.peek::<true>(MAIN + 0x9000, 4), Some(expected));
    if translated {
        assert_eq!(m.a.engine.stats.invalidations, u64::from(replace));
    }
    let events = m.hw.audit.unwrap();
    assert_eq!(events.len(), 2 + usize::from(irq) + usize::from(replace));
    events
}

#[test]
fn busproof_block_dispatch_stops_and_resolves_the_continuation() {
    for mode in [false, true] {
        for irq in [false, true] {
            for replace in [false, true] {
                let reference = vector(mode, irq, replace, false);
                let mut actual = vector(mode, irq, replace, true);
                assert_eq!(first(&reference, &actual), None);
                actual[1].0 += 1;
                assert_eq!(first(&reference, &actual), Some(1));
                assert_eq!(first(&reference, &reference[..1]), Some(1));
            }
        }
    }
}

fn open(translated: bool, audit: bool) -> Machine {
    let path = std::env::var_os("SKY_DISPATCH_IMAGE").unwrap();
    let digest = std::env::var("SKY_DISPATCH_SHA").unwrap();
    let mut m = Machine::new(Cartridge::open(std::path::Path::new(&path), &digest).unwrap());
    m.set_translation(translated);
    if audit {
        m.hw.audit = Some(Vec::new());
    }
    m
}

// Compare the first five qualified frames, before external firmware reads.
// The active scheduling path slices at 32 bus clocks or an earlier edge.
#[test]
#[ignore = "explicit verified C2SP image, five initial frames only"]
fn private_dispatch() {
    let mut baseline = open(false, true);
    let mut blocks = open(true, true);
    for frame in 1..=5 {
        for m in [&mut baseline, &mut blocks] {
            m.hw.audit.as_mut().unwrap().clear();
            assert!(m.frame(0, None, false).is_ok());
            assert_eq!((m.cycles(), m.revision()), (560190 * frame, 0));
        }
        let a = &baseline.hw;
        let b = &blocks.hw;
        assert_eq!(
            first(a.audit.as_ref().unwrap(), b.audit.as_ref().unwrap()),
            None,
            "event in frame {frame}"
        );
        assert_eq!(
            first(&a.mem.bytes, &b.mem.bytes),
            None,
            "RAM in frame {frame}"
        );
        assert_eq!(
            first(baseline.samples(), blocks.samples()),
            None,
            "PCM in frame {frame}"
        );
        for (i, (x, y)) in baseline.cores().into_iter().zip(blocks.cores()).enumerate() {
            assert_eq!(first(&x.regs, &y.regs), None, "frame {frame}, CPU {i}");
            assert!(
                x.cpsr == y.cpsr
                    && x.instructions == y.instructions
                    && x.interrupts == y.interrupts
                    && x.calls == y.calls
                    && x.sleep == y.sleep
                    && x.flags == y.flags
                    && x.mask == y.mask
                    && x.master == y.master
            );
        }
        assert_eq!(
            (baseline.a.credit, baseline.b.credit),
            (blocks.a.credit, blocks.b.credit)
        );
        assert!(
            a.cp == b.cp
                && a.mem.control == b.mem.control
                && a.mem.dtcm == b.mem.dtcm
                && a.mem.itcm == b.mem.itcm
        );
        println!(
            "equal frame={frame} events={}",
            a.audit.as_ref().unwrap().len()
        );
    }
    drop((baseline, blocks));
    let reverse = std::env::var_os("SKY_DISPATCH_REVERSE").is_some();
    for translated in [reverse, !reverse] {
        let mut m = open(translated, false);
        let mut elapsed = 0;
        for frame in 1..=5 {
            let start = Instant::now();
            let step = m.frame(0, None, false);
            let ns = start.elapsed().as_nanos();
            elapsed += ns;
            assert!(step.is_ok());
            let counts = m.cores().map(|s| s.instructions);
            let stats = m.translation_stats();
            println!(
                "blocks={translated} frame={frame} ns={ns} retired={counts:?} used={:?} fallback={:?} compiled={:?} invalidated={:?} debt={:?}",
                stats.map(|s| s.specialized),
                stats.map(|s| s.fallback),
                stats.map(|s| s.compiled),
                stats.map(|s| s.invalidations),
                [-m.a.credit, -m.b.credit]
            );
        }
        // Normalize to the same nominal 32-clock units in both modes,
        // including units that may have been grouped while idle.
        let slices = 5 * 263 * (1606_u128.div_ceil(32) + 1 + 517_u128.div_ceil(32));
        println!(
            "total blocks={translated} ns={elapsed} nominal_slices={slices} ns_per_nominal_slice={} cache_bytes={}",
            elapsed / slices,
            m.a.engine.cache_bytes() + m.b.engine.cache_bytes()
        );
    }
}
