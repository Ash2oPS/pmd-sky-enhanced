//! One ARM9 only. The interpreter and cached engine each meet a separate
//! word reader and a scalar model at every retirement and every bus event.
use super::*;
use crate::cpu::{Bus, translate::CodeBus};
use sky_core::trace::{Action, Actor, Event, Mode, Stage, Trace, Unit};

mod oracle;
use oracle::{Oracle, word};

const IME: u32 = 0x0400_0208;
const VCOUNT: u32 = 0x0400_0006;
const LINE: u64 = 2130;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Access {
    None,
    Read(u32, u8, u32),
    Write(u32, u32),
    Cp([u8; 3], bool, u32),
}

impl Access {
    fn event(self, pc: u32, next: u32, at: u64, generation: u64) -> Event {
        let (action, sample) = match self {
            Self::None if next != pc + 4 => (Action::Branch(next), None),
            Self::None => (Action::Compute, None),
            Self::Read(address, width, v) => (Action::Read { address, width }, Some(v)),
            Self::Write(address, v) => (Action::Write { address, width: 4 }, Some(v)),
            Self::Cp([n, _, _], true, v) => (Action::ControlRead(n), Some(v)),
            Self::Cp([n, _, _], false, v) => (Action::ControlWrite(n), Some(v)),
        };
        Event {
            at,
            actor: Actor::Arm9,
            mode: Mode::Arm,
            pc,
            generation,
            stage: Stage::Retired,
            action,
            sample,
        }
    }
}

// One predicted transfer at most. Reject an unexpected address, width,
// selector, duplicate or wrong value before a write reaches the real bus.
struct Checked<'a> {
    port: Port<'a, true>,
    expected: Access,
    seen: Access,
}

impl Checked<'_> {
    fn record(&mut self, access: Access) {
        assert!(self.seen == Access::None && self.expected == access);
        self.seen = access;
    }
}

impl CodeBus for Checked<'_> {
    type Stamp = Stamp;
    fn watch(&mut self, pc: u32) -> Option<Stamp> {
        self.port.watch(pc)
    }
    fn valid(&self, s: Stamp) -> bool {
        self.port.valid(s)
    }
    fn fetch_code(&self, pc: u32, width: u8) -> Option<u32> {
        self.port.fetch_code(pc, width)
    }
    fn event_pending(&self) -> bool {
        self.port.event_pending()
    }
}

impl Bus for Checked<'_> {
    fn read8(&mut self, _: u32) -> u8 {
        unreachable!()
    }
    fn write8(&mut self, _: u32, _: u8) {
        unreachable!()
    }
    fn write16(&mut self, _: u32, _: u16) {
        unreachable!()
    }
    fn swi(&mut self, _: u8, _: &mut [u32; 16]) -> bool {
        unreachable!()
    }
    fn read16(&mut self, a: u32) -> u16 {
        assert!(a == VCOUNT);
        let v = self.port.read16(a);
        self.record(Access::Read(a, 2, v.into()));
        v
    }
    fn read32(&mut self, a: u32) -> u32 {
        assert!(matches!(self.expected,Access::Read(addr,4,_) if addr==a));
        let v = self.port.read32(a);
        self.record(Access::Read(a, 4, v));
        v
    }
    fn write32(&mut self, a: u32, v: u32) {
        self.record(Access::Write(a, v));
        self.port.write32(a, v);
        if a == IME {
            assert!(!self.port.0.master[0]);
        } else {
            assert!(self.port.0.mem.peek::<true>(a, 4) == Some(v));
        }
    }
    fn cp_read(&mut self, n: u8, m: u8, k: u8) -> u32 {
        let v = self.port.cp_read(n, m, k);
        self.record(Access::Cp([n, m, k], true, v));
        v
    }
    fn cp_write(&mut self, n: u8, m: u8, k: u8, v: u32) {
        self.record(Access::Cp([n, m, k], false, v));
        self.port.cp_write(n, m, k, v);
        if n != 7 {
            assert!(self.port.cp_read(n, m, k) == v);
        }
    }
}

fn video(hw: &mut Hardware, origin: u32, until: u64) {
    while hw.cycle < until {
        hw.advance(1);
        let line = ((hw.cycle / LINE + u64::from(origin)) % 263) as usize;
        match hw.cycle % LINE {
            0 => hw.line_start(line),
            1606 => hw.hblank(0, line),
            1613 => hw.hblank(1, line),
            _ => {}
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Summary {
    steps: usize,
    reads: u32,
    writes: u32,
    control: u32,
    cycles: u64,
}

fn verify(mut m: Machine, origin: u32, translated: bool, synthetic: bool) -> Summary {
    let now = std::time::Instant::now();
    let mut model = Oracle::new(m.hw.cart.arm9.entry);
    let mut cycles = 0;
    let mut reads = 0;
    let mut generation = 1;
    let first = m.hw.mem.offset::<true>(0x0300_0000, false, false).unwrap();
    // Sentinel only in the synthetic experiment. The private run uses the
    // pristine direct boot state, including its initial zeroed data TCM.
    if synthetic {
        m.hw.mem.bytes[first..first + 16384].fill(0xa5);
    }
    m.hw.render = false;
    m.hw.line_start(origin as usize);
    assert!(
        m.hw.mem.share == 3
            && m.hw.delay == [0; 2]
            && m.hw.master == [false; 2]
            && m.hw.irq_flags == [0; 2]
    );
    for step in 0..50_000 {
        let cpu = &mut m.a.cpu;
        assert!(
            cpu.r == model.r && cpu.cpsr == model.status && !cpu.halted,
            "registers at {step}"
        );
        assert!(
            m.hw.mem.control == model.control
                && m.hw.mem.dtcm == model.dtcm
                && m.hw.mem.itcm == model.itcm
        );
        assert!(cycles == model.cycles && m.hw.fault.is_none() && m.hw.delay == [0; 2]);
        video(&mut m.hw, origin, cycles / 2);
        let line = (origin + (model.cycles / 4260) as u32) % 263;
        let pc = cpu.r[15];
        let op = word(&m.hw.cart, pc).expect("fetch outside ARM9 program");
        let port = Port::<true>(&mut m.hw);
        assert!(port.fetch_code(pc, 4) == Some(op));
        let at = model.cycles / 2;
        let Some(expected) = model.step(&port.0.cart, line) else {
            // The first store outside the completed data TCM is not issued.
            assert!(
                op >> 20 == 0xe8a
                    && (op & 0xffff).count_ones() == 1
                    && model.stores == 4096
                    && cpu.r[((op >> 16) & 15) as usize].wrapping_sub(model.dtcm & !0x3fff)
                        >= 16384,
                "unexpected stop after {step} operations, {} control transfers, {} stores",
                model.coprocessor,
                model.stores
            );
            assert!(
                port.0.mem.bytes[first..first + 16384]
                    .iter()
                    .all(|&b| b == 0)
            );
            assert_eq!(model.coprocessor, if synthetic { 0 } else { 22 });
            assert_eq!(m.a.engine.stats.specialized > 0, translated);
            let result = Summary {
                steps: step,
                reads,
                writes: model.stores,
                control: model.coprocessor,
                cycles,
            };
            println!(
                "synthetic={synthetic} translated={translated} start_line={origin} {result:?} elapsed_us={}",
                now.elapsed().as_micros()
            );
            return result;
        };
        if let Access::Write(address, _) = expected
            && address != IME
        {
            let backing = first + 4 * (model.stores as usize - 1);
            assert!(port.0.mem.offset::<true>(address, false, false) == Some(backing));
            assert!(port.0.mem.offset::<true>(address, false, true) != Some(backing));
        }
        let mut bus = Checked {
            port,
            expected,
            seen: Access::None,
        };
        let stamp = bus.watch(pc).unwrap();
        let cost = if translated {
            let r = m.a.engine.run(cpu, &mut bus, 1).unwrap();
            assert_eq!(r.instructions, 1);
            r.cycles
        } else {
            cpu.step_decoded(&mut bus, op).unwrap()
        };
        let actual = bus.seen.event(pc, cpu.r[15], bus.port.0.cycle, generation);
        let wanted = expected.event(pc, model.r[15], at, generation);
        Trace::new(Unit::BusClock, &[wanted])
            .compare(Trace::new(Unit::BusClock, &[actual]))
            .unwrap_or_else(|d| panic!("step {step}: {:?}", d.cause));
        let remap = matches!(expected, Access::Cp([1 | 9, _, _], false, _));
        assert_eq!(bus.valid(stamp), !remap);
        generation += u64::from(remap);
        reads += u32::from(matches!(expected, Access::Read(VCOUNT, 2, _)));
        cycles += u64::from(cost);
    }
    panic!("ARM9 initialization budget reached")
}

// Original test: start one line before wrap, wait for zero, fill the
// existing data TCM one word at a time, then attempt one extra store.
const PROGRAM: [u32; 12] = [
    0xe3a0_5301, // mov r5,#0x04000000
    0xe1d5_30b6, // ldrh r3,[r5,#6]
    0xe353_0000, // cmp r3,#0
    0x1aff_fffc, // bne poll
    0xe3a0_4403, // mov r4,#0x03000000
    0xe3a0_6901, // mov r6,#0x4000
    0xe084_6006, // add r6,r4,r6
    0xe3a0_7000, // mov r7,#0
    0xe8a4_0080, // stmia r4!,{r7}
    0xe154_0006, // cmp r4,r6
    0xbaff_fffc, // blt store
    0xe8a4_0080, // rejected
];

#[test]
fn busproof_arm9_unsupported_effects_stop_before_retirement() {
    // Unknown CP selector, unqualified cache command, service, unaligned
    // literal and out-of-order data TCM store, respectively.
    for op in [0xee11_0f30, 0xee07_0f15, HALT, 0xe59f_0001, 0xe8a4_0080] {
        let m = system(&[op, 0, 0, 0], &[HALT], false);
        let mut oracle = Oracle::new(NINE);
        oracle.r[4] = 0x0300_0004;
        let initial = oracle.r;
        assert!(oracle.step(&m.hw.cart, 0).is_none());
        assert!(
            oracle.r == initial
                && oracle.cycles == 0
                && oracle.stores == 0
                && oracle.coprocessor == 0
        );
    }
}

#[test]
fn busproof_arm9_initialization_observes_video_and_stops_before_overrun() {
    for line in [0, 262] {
        let run = |cached| verify(system(&PROGRAM, &[HALT], cached), line, cached, true);
        let expected = run(false);
        assert_eq!(expected.reads, if line == 0 { 1 } else { 610 });
        assert_eq!(expected, run(true));
    }
}

#[test]
#[ignore = "explicit local image and SHA-256"]
fn private_eu_blocks() {
    let path = std::env::var_os("SKY_CONTROL_IMAGE").unwrap();
    let sha = std::env::var("SKY_CONTROL_SHA").unwrap();
    for line in [0, 262] {
        let run = |cached| {
            verify(
                Machine::new(Cartridge::open(std::path::Path::new(&path), &sha).unwrap()),
                line,
                cached,
                false,
            )
        };
        let expected = run(false);
        assert_eq!(expected, run(true));
        assert_eq!(expected.reads, if line == 0 { 1 } else { 610 });
    }
}
