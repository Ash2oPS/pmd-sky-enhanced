//! A bounded direct-boot comparison before external firmware reads.
//! All traces are local, ordered, and discarded after one frame.
use super::*;
use crate::{
    cpu::Bus,
    hardware::{AuditEvent, Effect},
};
use sky_core::clock::{Clock, Speed};
use std::time::{Duration, Instant};
mod reference;
use reference::Reference;

pub(super) fn difference(want: &[AuditEvent], got: &[AuditEvent]) -> Option<usize> {
    want.iter()
        .zip(got)
        .position(|(a, b)| a != b)
        .or_else(|| (want.len() != got.len()).then_some(want.len().min(got.len())))
}

fn check_panels(m: &Machine) {
    // Both output modes must be zero throughout this experiment.
    assert!(m.display_control()[..2] == [0, 0]);
    let (a, b) = m.screens();
    for screen in [a, b] {
        assert!(screen.len() == 256 * 192 && screen.iter().all(|&x| x == u32::MAX));
    }
}

fn replay(mut m: Machine, frames: u64, hz: u64, traced: bool) -> Vec<[u64; 2]> {
    let mut reference = Reference::new(&m);
    m.set_precise_bus(true);
    m.hw.audit = traced.then(Vec::new);
    let mut counts: Vec<[u64; 2]> = Vec::new();
    let mut elapsed = Duration::ZERO;
    let mut clock = Clock::default();
    let mut sample = 0;
    let mut time = 0;
    for frame in 0..frames {
        if let Some(rate) = std::num::NonZeroU64::new(hz) {
            loop {
                sample += 1;
                assert!(sample <= 3 * frames + 1);
                let next = sample * 1_000_000_000 / rate;
                let due = clock.due(Duration::from_nanos(next - time), Speed::Normal, 1);
                time = next;
                if due != 0 {
                    break;
                }
                check_panels(&m);
            }
        }
        let start = Instant::now();
        assert!(m.frame(0, None, hz != 0).is_ok());
        elapsed += start.elapsed();
        assert_eq!((m.frames(), m.cycles()), (frame + 1, (frame + 1) * 560190));
        reference.frame(frame);
        if let Some(rows) = m.hw.audit.as_mut() {
            if let Some(index) = difference(&reference.bus.events, rows) {
                panic!("frame {frame}, first event mismatch at {index}");
            }
            rows.clear();
        }
        reference.check(&m);
        check_panels(&m);
        let state = reference.instructions;
        if let Some([a, b]) = counts.last() {
            assert!(state[0] > *a && state[1] > *b);
        }
        counts.push(state);
        if hz == 0 && traced {
            println!(
                "frame={} events={} instructions={state:?} debt={:?} cp15={} waits={} sync_writes={}",
                frame + 1,
                reference.bus.events.len(),
                [-m.a.credit, -m.b.credit],
                reference.bus.controls,
                reference.bus.services,
                reference.bus.sync
            );
        }
    }
    assert!(m.translation_stats().iter().all(|s| s.specialized > 0));
    if frames == 5 {
        assert_eq!(
            (
                reference.bus.controls,
                reference.bus.services,
                reference.bus.sync
            ),
            (144_499, 1940, 1940)
        );
    }
    println!(
        "hz={hz} samples={sample} traced={traced} engine_us={}",
        elapsed.as_micros()
    );
    counts
}

#[test]
fn busproof_frame_rejects_an_unknown_operation_or_lost_event() {
    let m = system(&[HALT], &[HALT], false);
    let mut r = Reference::new(&m);
    assert!(r.bus.external(0xffff_0000, 4, None).is_none());
    assert!(r.bus.external(0x0400_0006, 4, None).is_none());
    assert!(r.bus.control([0, 5, 0], Some(0)).is_none());
    assert!(r.bus.control([7, 5, 1], Some(0xffff_0000)).is_none());
    assert!(!r.bus.swi(3, &mut [0; 16]));
    assert!(r.bus.events.is_empty());
    let events = [
        (0, 0, Effect::Line(0)),
        (1606, 0, Effect::Blank(0)),
        (1613, 1, Effect::Blank(0)),
    ];
    for wrong in [
        (1606, 1, Effect::Blank(0)),
        (1607, 0, Effect::Blank(0)),
        (1606, 0, Effect::Raise(0)),
    ] {
        let mut changed = events;
        changed[1] = wrong;
        assert_eq!(difference(&events, &changed), Some(1));
    }
    assert_eq!(difference(&events, &events[..2]), Some(2));
    assert_eq!(difference(&events[..2], &events), Some(2));
    // The production debug ring may evict. The test trace must retain
    // both accesses and expose an unknown address, even for a zero reply.
    let mut m = system(&[HALT], &[HALT], false);
    m.trace_io(1, 0, 0);
    m.hw.audit = Some(Vec::new());
    for _ in 0..2 {
        m.hw.read::<true, 4>(0xffff_0000, false);
    }
    assert_eq!(m.events().len(), 1);
    let rows = m.hw.audit.unwrap();
    assert_eq!(rows.len(), 2);
    assert!(matches!(
        rows[0].2,
        Effect::Data {
            backing: None,
            address: 0xffff_0000,
            ..
        }
    ));
}

#[test]
fn busproof_dual_frame_order_and_memory_are_independent_of_host_refresh() {
    // ARM9 samples video lines into RAM while ARM7 exercises short BIOS waits.
    let arm9 = [
        0xe3a0_3301,
        0xe3a0_2402,
        0xe1d3_10b6,
        0xe582_1080,
        0xeaff_fffc,
    ];
    let arm7 = [0xe3a0_0a01, 0xef03_0000, 0xeaff_fffc];
    let run = |hz| replay(system(&arm9, &arm7, true), 2, hz, true);
    let reference = run(0);
    for hz in [60, 120] {
        assert_eq!(reference, run(hz));
    }
}

#[test]
#[ignore = "explicit EU image and independent digest"]
fn private_loop() {
    let path = std::env::var_os("SKY_CONTROL_IMAGE").unwrap();
    let sha = std::env::var("SKY_CONTROL_SHA").unwrap();
    let run = |hz, traced| {
        let cart = Cartridge::open(std::path::Path::new(&path), &sha).unwrap();
        replay(Machine::new(cart), 5, hz, traced)
    };
    let expected = run(0, true);
    for (hz, traced) in [(0, false), (60, true), (120, true)] {
        assert_eq!(expected, run(hz, traced));
    }
}
