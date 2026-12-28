//! Private differential run beyond the independently admitted startup prefix.
//! Never serialize a trace, a cartridge byte or a CPU register.
use super::{boot_loop::difference, *};
use crate::hardware::{AuditEvent, Effect};
use sky_core::clock::{Clock, Presentation, Speed};
use std::time::{Duration, Instant};

struct Lane {
    machine: Machine,
    time: Clock,
    upper: Presentation,
    lower: Presentation,
    host_hz: u64,
    pulses: u64,
    opportunities: [u64; 2],
    elapsed: Duration,
}

impl Lane {
    fn new(machine: Machine, hz: u16) -> Self {
        let mut machine = machine;
        machine.set_translation(hz != 0);
        machine.hw.audit = Some(Vec::new());
        Self {
            machine,
            time: Clock::default(),
            upper: Presentation::new(hz.max(1)).unwrap(),
            lower: Presentation::new(60).unwrap(),
            host_hz: hz.into(),
            pulses: 0,
            opportunities: [0; 2],
            elapsed: Duration::ZERO,
        }
    }

    fn advance(&mut self, frame: u64) {
        if self.host_hz != 0 {
            // Use cumulative deadlines to avoid losing fractional nanoseconds.
            let deadline = |tick: u64| (tick * 1_000_000_000).div_ceil(self.host_hz);
            loop {
                assert!(self.pulses < 3 * frame, "presentation stalled");
                let delta = Duration::from_nanos(deadline(self.pulses + 1) - deadline(self.pulses));
                self.pulses += 1;
                self.opportunities[0] += self.upper.advance(delta);
                self.opportunities[1] += self.lower.advance(delta);
                if self.time.due(delta, Speed::Normal, 1) == 1 {
                    break;
                }
            }
        }
        assert_eq!(self.time.pending(), 0);
        self.machine.hw.audit.as_mut().unwrap().clear();
        let start = Instant::now();
        assert!(
            self.machine.frame(0, None, self.host_hz != 0).is_ok(),
            "stop at frame {frame}"
        );
        self.elapsed += start.elapsed();
        assert_eq!(self.machine.cycles(), 560_190 * frame);
        assert_eq!(self.machine.frames(), frame);
    }
}

fn journal(m: &Machine) -> &[AuditEvent] {
    m.hw.audit.as_deref().unwrap()
}

fn compare(a: &Machine, b: &Machine) {
    let frame = a.frames();
    assert_eq!(difference(journal(a), journal(b)), None, "frame {frame}");
    for (x, y) in a.cores().iter().zip(b.cores()) {
        assert!(
            x.regs == y.regs && x.cpsr == y.cpsr && x.calls == y.calls,
            "registers or services at {frame}"
        );
        assert_eq!(
            (
                x.flags,
                x.mask,
                x.master,
                x.sleep,
                x.instructions,
                x.interrupts
            ),
            (
                y.flags,
                y.mask,
                y.master,
                y.sleep,
                y.instructions,
                y.interrupts
            ),
            "frame {frame}"
        );
    }
    assert_eq!(
        (a.a.credit, a.b.credit, a.words_read()),
        (b.a.credit, b.b.credit, b.words_read())
    );
    assert!(
        a.hw.mem.bytes == b.hw.mem.bytes && a.hw.cp == b.hw.cp,
        "RAM or CP at {frame}"
    );
    assert!(
        a.hw.io.iter().zip(&b.hw.io).all(|(x, y)| x[..] == y[..]),
        "I/O at {frame}"
    );
    assert!(
        a.samples() == b.samples() && a.save() == b.save(),
        "sound or battery at {frame}"
    );
}

#[test]
fn busproof_presentation_order_is_not_inferred_from_final_state() {
    for hz in [60, 120] {
        let mut baseline = Lane::new(system(&[HALT], &[HALT], false), 0);
        let mut other = Lane::new(system(&[HALT], &[HALT], true), hz);
        for f in 1..=2 {
            baseline.advance(f);
            other.advance(f);
            compare(&baseline.machine, &other.machine);
        }
        let events = journal(&baseline.machine);
        let mut swapped = events.to_vec();
        swapped.swap(1, 2);
        assert_eq!(difference(events, &swapped), Some(1));
        assert_eq!(difference(events, &events[..7]), Some(7));
    }
}

#[test]
#[ignore = "explicit EU image and independent digest, three isolated machines"]
fn private_eu_presentation_parity() {
    let path = std::env::var_os("SKY_CONTROL_IMAGE").unwrap();
    let sha = std::env::var("SKY_CONTROL_SHA").unwrap();
    let mut lanes = [0, 60, 120].map(|hz| {
        let game = Cartridge::open(std::path::Path::new(&path), &sha).unwrap();
        Lane::new(Machine::new(game), hz)
    });
    let mut total = 0;
    let mut high = 0;
    let mut first_visible = None;
    let mut outside = 0;
    let mut raises = 0;
    for frame in 1..=66 {
        for lane in &mut lanes {
            lane.advance(frame);
        }
        let [headless, normal, fast] = lanes.each_ref().map(|lane| &lane.machine);
        compare(headless, normal);
        compare(headless, fast);
        let events = journal(headless);
        total += events.len();
        high = high.max(events.len());
        for &(_, cpu, effect) in events {
            match effect {
                Effect::Data {
                    address,
                    backing: None,
                    width,
                    write,
                    ..
                } if !(0x0400_0000..=0x0aff_ffff).contains(&address) => {
                    // This is where the strict prefix ends. A new fallback
                    // must fail even when both CPU paths return the same data.
                    assert_eq!(frame, 6);
                    let known_gap = match (cpu, address, width, write) {
                        (0, 0, 2, false) => outside == 0,
                        (0, 0, 2, true) => outside == 1,
                        (0, 0xffff_0020..=0xffff_00b8, 4, false) => {
                            outside == 2 + (address - 0xffff_0020) / 4
                        }
                        (1, 2, 2, false) => outside == 41,
                        _ => false,
                    };
                    assert!(known_gap, "unexpected unqualified access #{outside}");
                    outside += 1;
                }
                Effect::Service {
                    accepted: false, ..
                } => panic!("refused service at {frame}"),
                Effect::Raise(_) => raises += 1,
                _ => {}
            }
        }
        assert!(
            normal.screens() == fast.screens(),
            "native output at frame {frame}"
        );
        let (top, bottom) = normal.screens();
        if [top, bottom]
            .iter()
            .any(|pixels| pixels.iter().any(|c| *c != pixels[0]))
        {
            first_visible.get_or_insert(frame);
        }
    }
    assert_eq!(first_visible, Some(38));
    assert_eq!(
        (outside, raises, lanes[0].machine.words_read()),
        (42, 3229, 88_748)
    );
    assert_eq!(
        lanes.each_ref().map(|lane| lane.opportunities),
        [[0, 0], [67, 67], [133, 66]]
    );
    for lane in &lanes {
        let m = &lane.machine;
        println!(
            "hz={} frames={} offered={:?} events={total} max={high} outside={outside} requests={raises} visible={first_visible:?} words={} credits={:?} retired={:?} irq={:?} elapsed_us={}",
            lane.host_hz,
            m.frames(),
            lane.opportunities,
            m.words_read(),
            [m.a.credit, m.b.credit],
            m.cores().map(|c| c.instructions),
            m.cores().map(|c| c.interrupts),
            lane.elapsed.as_micros()
        );
    }
}
