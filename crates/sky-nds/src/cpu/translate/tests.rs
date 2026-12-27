use super::*;

// A tiny physical page mirrored at every 512 bytes, plus a separate data
// region. Fetch is pure. Reads and writes leave an ordered audit trail.
#[derive(Clone, Debug, Eq, PartialEq)]
struct Model {
    buf: [u8; 512],
    version: u64,
    mapping: u64,
    limit: u32,
    events: bool,
    tracing: bool,
    ports: Vec<(u32, u32, u32)>,
}
impl Default for Model {
    fn default() -> Self {
        Self {
            buf: [0; 512],
            version: 0,
            mapping: 0,
            limit: 0x100,
            events: false,
            tracing: true,
            ports: Vec::new(),
        }
    }
}
impl Model {
    fn load(&self, addr: u32, size: u32) -> u32 {
        assert_eq!(addr % size, 0);
        let at = (addr & 511) as usize;
        let mut v = [0; 4];
        v[..size as usize].copy_from_slice(&self.buf[at..at + size as usize]);
        u32::from_le_bytes(v)
    }
    fn put(&mut self, addr: u32, size: u32, data: u32) {
        assert_eq!(addr % size, 0);
        let at = (addr & 511) as usize;
        self.buf[at..at + size as usize].copy_from_slice(&data.to_le_bytes()[..size as usize]);
        if at < 256 {
            self.version += 1;
        }
    }
    fn read(&mut self, a: u32, w: u32) -> u32 {
        let v = self.load(a, w);
        if self.tracing {
            self.ports.push((w, a, v));
        }
        self.events |= a == 0x1f0;
        v
    }
    fn write(&mut self, a: u32, w: u32, v: u32) {
        if self.tracing {
            self.ports.push((8 + w, a, v));
        }
        self.put(a, w, v);
        self.events |= a == 0x1fc;
    }
}
impl Bus for Model {
    fn read8(&mut self, a: u32) -> u8 {
        self.read(a, 1) as u8
    }
    fn read16(&mut self, a: u32) -> u16 {
        self.read(a, 2) as u16
    }
    fn read32(&mut self, a: u32) -> u32 {
        self.read(a, 4)
    }
    fn write8(&mut self, a: u32, v: u8) {
        self.write(a, 1, v as u32);
    }
    fn write16(&mut self, a: u32, v: u16) {
        self.write(a, 2, v as u32);
    }
    fn write32(&mut self, a: u32, v: u32) {
        self.write(a, 4, v);
    }
    fn cp_read(&mut self, n: u8, m: u8, k: u8) -> u32 {
        self.ports
            .push((16, n as u32, ((m as u32) << 8) | k as u32));
        0xace0_0000
    }
    fn cp_write(&mut self, n: u8, m: u8, k: u8, value: u32) {
        self.ports
            .push((17, ((n as u32) << 16) | ((m as u32) << 8) | k as u32, value));
        self.mapping += 1;
    }
    fn swi(&mut self, n: u8, r: &mut [u32; 16]) -> bool {
        if n != 9 {
            return false;
        }
        self.ports.push((18, n as u32, r[0]));
        r[0] = r[0].rotate_left(1);
        true
    }
}
impl CodeBus for Model {
    type Stamp = (u64, u64);
    fn watch(&mut self, pc: u32) -> Option<Self::Stamp> {
        (pc < self.limit && self.version != u64::MAX).then_some((self.version, self.mapping))
    }
    fn valid(&self, s: Self::Stamp) -> bool {
        s == (self.version, self.mapping) && self.version != u64::MAX
    }
    fn fetch_code(&self, pc: u32, width: u8) -> Option<u32> {
        (pc < self.limit).then(|| self.load(pc, width as u32))
    }
    fn event_pending(&self) -> bool {
        self.events
    }
}

type TestEngine<const NINE: bool> = Engine<NINE, (u64, u64)>;

fn assert_state<const NINE: bool>(x: &Cpu<NINE>, y: &Cpu<NINE>, word: u32) {
    assert_eq!(x.r, y.r, "registers, word {word:08x}");
    assert_eq!(x.cpsr, y.cpsr, "flags, word {word:08x}");
    assert_eq!(x.halted, y.halted, "halt, word {word:08x}");
    assert_eq!(x.fiq, y.fiq, "FIQ, word {word:08x}");
    for (a, b) in x.banks.iter().zip(&y.banks) {
        assert_eq!(
            (a.sp, a.lr, a.spsr),
            (b.sp, b.lr, b.spsr),
            "bank, word {word:08x}"
        );
    }
}

fn one<const NINE: bool>(core: &mut TestEngine<NINE>, w: u32, thumb: bool, n: u32) -> bool {
    let pc = if thumb && n & 1 != 0 { 2 } else { 0 };
    let size = if thumb { 2 } else { 4 };
    let mut ram = Model {
        limit: pc + size,
        version: u64::from(n) * 64,
        ..Model::default()
    };
    ram.buf.fill(0xa6);
    ram.put(pc, size, w);
    let mut copy = ram.clone();
    let init = || {
        let mut p = Cpu::<NINE>::new(pc, 0x100, 0x120, 0x140);
        for (i, r) in p.r[..13].iter_mut().enumerate() {
            *r = w.wrapping_mul(0x73bc_1a81).rotate_left(3 * i as u32) ^ n;
        }
        p.cpsr |= (n << 28) | if thumb { T } else { 0 };
        p
    };
    let mut a = init();
    let mut b = init();
    let expected = a.step_decoded(&mut ram, w).map(|cycles| Run {
        cycles,
        instructions: 1,
    });
    let observed = core.run(&mut b, &mut copy, 1);
    assert_eq!(expected, observed, "word={w:08x}");
    assert_state(&a, &b, w);
    assert_eq!(ram, copy, "bus events for {w:08x}");
    expected.is_ok()
}

fn sweep<const NINE: bool>(thumb: bool) {
    let mut core = TestEngine::<NINE>::default();
    let mut accepted = 0;
    let count = if thumb { 65536 } else { 131072 };
    for n in 0_u32..count {
        let w = if thumb {
            n
        } else {
            let key = n & 0xfff;
            let fields = n.wrapping_mul(0xa511_7b0d).rotate_right(13) & 0x000f_ff0f;
            let cond = if n < 65536 { 14 } else { n >> 12 & 15 };
            (cond << 28) | ((key >> 4) << 20) | ((key & 15) << 4) | fields
        };
        accepted += u32::from(one(&mut core, w, thumb, n));
    }
    let stats = core.stats;
    assert_eq!(stats.specialized + stats.fallback, accepted as u64);
    assert!(stats.specialized > 20000 && stats.fallback > 1000);
    println!(
        "arm9={NINE} thumb={thumb} total={count} accepted={accepted} rejected={} {stats:?}",
        count - accepted
    );
}

#[test]
fn every_thumb_word_on_both_cores() {
    sweep::<false>(true);
    sweep::<true>(true);
}

#[test]
fn every_arm_dispatch_key_and_varied_conditions() {
    sweep::<false>(false);
    sweep::<true>(false);
}

fn reference<const NINE: bool>(
    p: &mut Cpu<NINE>,
    bus: &mut Model,
    budget: u32,
) -> Result<Run, Fault> {
    let mut run = Run::default();
    while run.cycles < budget && !p.halted && !bus.events {
        let Some(op) = bus.fetch_code(p.r[PC], if p.thumb() { 2 } else { 4 }) else {
            break;
        };
        run.cycles += p.step_decoded(bus, op)?;
        run.instructions += 1;
    }
    Ok(run)
}

fn paired<const NINE: bool>(
    cpu: &mut Cpu<NINE>,
    mem: &mut Model,
    core: &mut TestEngine<NINE>,
    budget: u32,
) -> Result<Run, Fault> {
    let mut other = Cpu::<NINE>::new(0, 0, 0, 0);
    other.r = cpu.r;
    other.cpsr = cpu.cpsr;
    other.fiq = cpu.fiq;
    other.halted = cpu.halted;
    for (x, y) in other.banks.iter_mut().zip(&cpu.banks) {
        x.sp = y.sp;
        x.lr = y.lr;
        x.spsr = y.spsr;
    }
    let mut mirror = mem.clone();
    let pc = cpu.r[PC];
    let expected = reference(&mut other, &mut mirror, budget);
    let actual = core.run(cpu, mem, budget);
    assert_eq!(expected, actual, "budget={budget} pc={pc:08x}");
    assert_state(&other, cpu, pc);
    assert_eq!(&mirror, mem, "bus events from {pc:08x}");
    actual
}

#[test]
fn edit_via_alias_during_block_cannot_leave_one_stale_effect() {
    let mut core = TestEngine::<true>::default();
    let mut p = Cpu::new(0, 0, 0, 0);
    let mut bus = Model {
        limit: 12,
        ..Model::default()
    };
    bus.put(0, 4, 0xe581_0000); // Store through a mirror of the next word.
    bus.put(4, 4, 0xe3a0_2007); // mov r2,#7 (must not run)
    bus.put(8, 4, 0xe282_2001);
    p.r[0] = 0xe3a0_202b;
    p.r[1] = 0x204;
    let run = paired(&mut p, &mut bus, &mut core, 100).unwrap();
    assert_eq!(
        run,
        Run {
            cycles: 4,
            instructions: 3
        }
    );
    assert_eq!((bus.ports.len(), p.r[2]), (1, 44));
    assert_eq!((core.stats.invalidations, core.stats.compiled), (1, 2));
    p.r[PC] = 0;
    p.r[0] = 0xe600_0010;
    let stop = paired(&mut p, &mut bus, &mut core, 100).unwrap_err();
    assert_eq!(stop.pc, 4);
    assert_eq!(core.stop_point(), (4, 1));
    assert_eq!((p.r[2], bus.ports.len()), (44, 2));
    assert_eq!(core.stats.invalidations, 3);
}

#[test]
fn budget_cutovers_interworking_and_exception_return() {
    let mut core = TestEngine::<true>::default();
    let mut bus = Model::default();
    bus.put(0, 4, 0xe3a0_2011); // mov r2,#17
    bus.put(4, 4, 0xe12f_ff32); // blx r2
    bus.put(8, 4, 0xeaff_fffc); // b 0
    bus.put(16, 2, 0x3001); // adds r0,#1
    bus.put(18, 2, 0x4770); // bx lr
    for budget in 0..=96 {
        let mut p = Cpu::new(0, 0x100, 0x120, 0x140);
        let work = paired(&mut p, &mut bus, &mut core, budget).unwrap();
        assert!((budget..=budget + 2).contains(&work.cycles));
        let next = p.r;
        let old = p.cpsr;
        p.irq();
        assert_eq!(core.run(&mut p, &mut bus, 30).unwrap(), Run::default());
        p.step_decoded(&mut bus, 0xe25e_f004).unwrap();
        assert_eq!((p.r, p.cpsr), (next, old));
        paired(&mut p, &mut bus, &mut core, 11).unwrap();
    }
    assert!(core.stats.compiled <= 5);
    assert_eq!(core.stats.fallback, 0);
    assert!(core.stats.blocks > 400);
}

#[test]
fn bus_event_stops_before_next_effect_and_restarts_once() {
    let mut core = TestEngine::<true>::default();
    let mut bus = Model {
        limit: 16,
        ..Model::default()
    };
    bus.put(0, 4, 0xe591_2000);
    bus.put(4, 4, 0xe580_2000);
    bus.put(8, 4, 0xe282_2001);
    bus.put(12, 4, 0xee07_0f90); // WFI ends execution in precise fallback.
    bus.put(0x1f0, 4, 72);
    let mut p = Cpu::new(0, 0, 0, 0);
    p.r[1] = 0x1f0;
    p.r[0] = 0x1fc;
    for (pc, cycles) in [(4, 3), (8, 2)] {
        let work = paired(&mut p, &mut bus, &mut core, 20).unwrap();
        assert_eq!(
            work,
            Run {
                cycles,
                instructions: 1
            }
        );
        assert_eq!(p.r[PC], pc);
        assert!(bus.events);
        assert_eq!(core.stop_point(), (pc - 4, 0));
        assert_eq!(
            paired(&mut p, &mut bus, &mut core, 20).unwrap(),
            Run::default()
        );
        assert_eq!(core.stop_point(), (pc, 0));
        bus.events = false;
    }
    let work = paired(&mut p, &mut bus, &mut core, 20).unwrap();
    assert_eq!(
        work,
        Run {
            cycles: 4,
            instructions: 2
        }
    );
    assert_eq!((p.r[2], p.halted), (73, true));
    assert_eq!(bus.ports.len(), 3);
    assert_eq!((core.stats.specialized, core.stats.fallback), (3, 1));
    assert_eq!(core.stop_point(), (12, 1));

    // The device event is raised by an indirect branch. The diagnostic
    // must still point at the ARM load after it has switched to Thumb.
    p.halted = false;
    p.r[PC] = 0;
    bus.put(0, 4, 0xe280_0001);
    bus.put(4, 4, 0xe591_f000);
    bus.put(0x1f0, 4, 0x71);
    paired(&mut p, &mut bus, &mut core, 20).unwrap();
    assert_eq!((p.r[PC], p.thumb()), (0x70, true));
    assert_eq!(core.stop_point(), (4, 1));
}

#[test]
fn mapping_and_page_guards_reject_cached_entry() {
    let mut core = TestEngine::<false>::default();
    let mut bus = Model {
        limit: 0x1004,
        ..Model::default()
    };
    bus.put(0xffc, 4, 0xe3a0_0004);
    bus.put(0x1000, 4, 0xe280_0005);
    let mut p = Cpu::new(0xffc, 0, 0, 0);
    paired(&mut p, &mut bus, &mut core, 100).unwrap();
    assert_eq!((p.r[0], p.r[PC], core.stats.compiled), (9, 0x1004, 2));
    bus.mapping += 1;
    p.r[PC] = 0xffc;
    paired(&mut p, &mut bus, &mut core, 2).unwrap();
    assert_eq!(core.stats.invalidations, 2);
    bus.version = u64::MAX;
    p.r[PC] = 0x1000;
    assert_eq!(core.run(&mut p, &mut bus, 2).unwrap(), Run::default());
    assert_eq!(core.stats.invalidations, 3);
    core.clear();
    assert_eq!(core.stats, Stats::default());
}

#[test]
fn same_address_different_modes_and_cache_collision() {
    let mut core = TestEngine::<true>::default();
    let mut bus = Model {
        limit: 0x20_0000,
        ..Model::default()
    };
    // At 0, the ARM operation writes a different register than the Thumb one.
    bus.put(0, 4, 0xe3a0_2001);
    let mut p = Cpu::new(0, 0, 0, 0);
    paired(&mut p, &mut bus, &mut core, 1).unwrap();
    assert_eq!((p.r[2], p.r[0]), (1, 0));
    p.cpsr |= T;
    p.r[PC] = 0;
    paired(&mut p, &mut bus, &mut core, 1).unwrap();
    assert_eq!(p.r[0], 1);
    p.cpsr &= !T;
    p.r[PC] = (4..bus.limit)
        .step_by(4)
        .find(|pc| core.base(*pc, false) == core.base(0, false))
        .unwrap();
    paired(&mut p, &mut bus, &mut core, 1).unwrap();
    assert_eq!(core.stats.evictions, 1);
    let mut p = Cpu::new(0, 0, 0, 0);
    paired(&mut p, &mut bus, &mut core, 1).unwrap();
    assert_eq!((p.r[2], core.stats.evictions), (1, 2));
}

#[test]
fn hot_loops_and_cost_per_instruction() {
    use std::hint::black_box;
    use std::time::Instant;
    let measure = std::env::var_os("SKY_CPU_BENCH").is_some();
    let samples = if measure { 19 } else { 1 };
    let rounds: u32 = if measure { 65536 } else { 1024 };
    let answer = (1..=rounds).rev().fold((0_u32, 0_u32), |(a, b), i| {
        let v = a.wrapping_add(i);
        (v, b ^ v)
    });
    let mut engine = TestEngine::<true>::default();
    for thumb in [false, true] {
        let (width, ops) = if thumb {
            (2, [0x680a, 0x1812, 0x600a, 0x4053, 0x3801, 0xd1f9])
        } else {
            (
                4,
                [
                    0xe591_2000,
                    0xe082_2000,
                    0xe581_2000,
                    0xe023_3002,
                    0xe250_0001,
                    0x1aff_fff9,
                ],
            )
        };
        let mut bus = Model {
            limit: width * 6,
            tracing: false,
            ..Model::default()
        };
        for (i, w) in ops.iter().enumerate() {
            bus.put((i as u32) * width, width, *w);
        }
        let mut batches = [Vec::new(), Vec::new()];
        engine.clear();
        for i in 0..samples {
            for j in 0..2 {
                let mode = (i + j) % 2;
                let mut p = Cpu::new(0, 0, 0, 0);
                if thumb {
                    p.cpsr |= T;
                }
                p.r[0] = black_box(rounds);
                p.r[1] = 0x100;
                bus.put(0x100, 4, 0);
                let budget = black_box(rounds * 11 - 2);
                let start = Instant::now();
                let result = if mode == 0 {
                    reference(&mut p, &mut bus, budget)
                } else {
                    engine.run(&mut p, &mut bus, budget)
                }
                .unwrap();
                let elapsed = start.elapsed().as_secs_f64() * 1e9 / f64::from(rounds * 6);
                assert_eq!(
                    result,
                    Run {
                        cycles: rounds * 11 - 2,
                        instructions: rounds * 6
                    }
                );
                assert_eq!((p.r[PC], p.r[0], p.thumb()), (width * 6, 0, thumb));
                assert_eq!((p.r[2], p.r[3]), answer);
                assert_eq!(bus.load(0x100, 4), answer.0);
                if i >= 2 {
                    batches[mode].push(elapsed);
                }
            }
        }
        let stats = engine.stats;
        assert_eq!(stats.compiled, 1);
        assert_eq!(stats.blocks, u64::from(rounds) * samples as u64);
        assert_eq!(stats.specialized, stats.blocks * 6);
        assert_eq!(stats.fallback + stats.evictions + stats.invalidations, 0);
        if measure {
            for (mode, values) in batches.iter_mut().enumerate() {
                values.sort_by(f64::total_cmp);
                println!(
                    "thumb={thumb} translated={} ns_per_instruction min={:.3} median={:.3} max={:.3} answer={answer:?}",
                    mode != 0,
                    values[0],
                    values[8],
                    values[16]
                );
            }
            println!(
                "cache_bytes={} {stats:?}",
                std::mem::size_of_val(&*engine.entries)
            );
        }
    }
}

#[test]
fn bounded_layouts_and_replacements() {
    for (entries, ways) in [
        (0, 1),
        (32, 1),
        (200, 1),
        (262144, 1),
        (64, 0),
        (64, 3),
        (64, 8),
    ] {
        assert!(TestEngine::<true>::with_layout(entries, ways).is_none());
    }
    let direct = TestEngine::<true>::with_capacity(64).unwrap();
    let pcs = (0..1_000_000_u32)
        .step_by(4)
        .filter(|pc| direct.base(*pc, false) == 0)
        .take(5)
        .collect::<Vec<_>>();
    assert_eq!(pcs.len(), 5);
    for ways in [1, 2, 4] {
        let mut engine = TestEngine::<true>::with_layout(64, ways).unwrap();
        assert_eq!((engine.capacity(), engine.ways()), (64, ways));
        assert_eq!(
            engine.cache_bytes(),
            direct.cache_bytes() + if ways == 1 { 0 } else { 64 / ways }
        );
        let mut p = Cpu::new(0, 0, 0, 0);
        let mut bus = Model {
            limit: pcs[4],
            ..Model::default()
        };
        for _ in 0..8 {
            for at in &pcs[..4] {
                p.r[PC] = *at;
                assert_eq!(paired(&mut p, &mut bus, &mut engine, 1).unwrap().cycles, 1);
            }
        }
        let compiled = if ways == 4 { 4 } else { 32 };
        assert_eq!(engine.stats.compiled, compiled);
        assert_eq!(engine.stats.evictions, compiled - ways as u64);
        let stats = engine.stats;
        p.r[PC] = pcs[4];
        assert_eq!(engine.run(&mut p, &mut bus, 1).unwrap(), Run::default());
        assert_eq!(engine.stats, stats); // Never evict on a failed lookup.
        bus.limit += 4;
        paired(&mut p, &mut bus, &mut engine, 1).unwrap();
        assert_eq!(engine.stats.evictions, stats.evictions + 1);
    }
}

#[test]
fn optional_profile_only_counts_retired_fallbacks() {
    let mut engine = TestEngine::<true>::default();
    let mut p = Cpu::new(0, 0, 0, 0);
    let mut bus = Model {
        limit: 12,
        ..Model::default()
    };
    assert!(engine.profile.is_none());
    engine.profile = Some(Fallbacks::default());
    bus.put(0, 4, 0xe10f_1000); // mrs r1,cpsr
    bus.put(4, 4, 0xef09_0000); // swi 9
    bus.put(8, 2, 0xdf09);
    bus.put(10, 2, 0xdf08); // refused
    paired(&mut p, &mut bus, &mut engine, 4).unwrap();
    p.cpsr |= T;
    paired(&mut p, &mut bus, &mut engine, 3).unwrap();
    paired(&mut p, &mut bus, &mut engine, 1).unwrap_err();
    let profile = engine.profile.unwrap();
    assert_eq!(
        (profile.arm[0], profile.arm[7], profile.thumb[27]),
        (1, 1, 1)
    );
    assert_eq!(
        profile.arm.iter().chain(profile.thumb.iter()).sum::<u64>(),
        engine.stats.fallback
    );
    engine.clear();
    assert_eq!(engine.profile, Some(Fallbacks::default()));
}

#[test]
fn list_writes_commit_before_fetch_or_event() {
    // STM writes through an alias onto both following operations.
    let mut engine = TestEngine::<true>::with_layout(64, 4).unwrap();
    let mut bus = Model {
        limit: 12,
        ..Default::default()
    };
    let mut p = Cpu::new(0, 0, 0, 0);
    bus.put(0, 4, 0xe8a1_000c);
    bus.put(4, 4, 0xe280_0001);
    bus.put(8, 4, 0xe280_0002);
    p.r[1] = 0x204;
    p.r[2] = 0xe280_0008;
    p.r[3] = 0xe280_0010;
    let run = paired(&mut p, &mut bus, &mut engine, 40).unwrap();
    assert_eq!(
        run,
        Run {
            cycles: 5,
            instructions: 3
        }
    );
    assert_eq!((p.r[0], p.r[1], engine.stats.invalidations), (24, 0x20c, 1));
    assert_eq!(bus.ports, [(12, 0x204, p.r[2]), (12, 0x208, p.r[3])]);
    // The first store raises an event. The second completes this instruction
    // and changes the executing page. Nothing else runs in the same budget.
    p.r[PC] = 0;
    p.r[1] = 0x1fc;
    bus.ports.clear();
    let run = paired(&mut p, &mut bus, &mut engine, 40).unwrap();
    assert_eq!(
        run,
        Run {
            cycles: 3,
            instructions: 1
        }
    );
    assert_eq!(bus.ports, [(12, 0x1fc, p.r[2]), (12, 0x200, p.r[3])]);
    assert!(bus.events);
    assert_eq!((p.r[PC], p.r[0], p.r[1]), (4, 24, 0x204));
    bus.events = false;
    p.r[PC] = 0;
    paired(&mut p, &mut bus, &mut engine, 1).unwrap();
    assert_eq!(
        (p.r[0], engine.stats.invalidations, engine.stats.fallback),
        (40, 2, 0)
    );
}

fn mixed_transfers<const NINE: bool>() {
    let mut engine = TestEngine::<NINE>::with_layout(64, 2).unwrap();
    let mut bus = Model {
        limit: 0x80,
        ..Default::default()
    };
    let mut p = Cpu::new(0, 0x100, 0x120, 0x140);
    // Folded PC + scaled register. Entry 2 of the table points at odd 0x41.
    bus.put(0, 4, 0xe79f_f100);
    bus.put(16, 4, 0x41);
    p.r[0] = 2;
    let run = paired(&mut p, &mut bus, &mut engine, 1).unwrap();
    assert_eq!((run.cycles, p.r[PC], p.thumb()), (5, 0x40, NINE));
    assert_eq!(bus.ports, [(4, 16, 0x41)]);
    // ARM stack return loads R4, R5, PC in order. Only ARM9 interworks.
    p.cpsr &= !T;
    bus.put(0x40, 4, 0xe8bd_8030);
    for (offset, value) in [(0, 0x134), (4, 7), (8, 0x61)] {
        bus.put(0x100 + offset, 4, value);
    }
    let run = paired(&mut p, &mut bus, &mut engine, 2).unwrap();
    assert_eq!(
        (run.cycles, p.r[PC], p.thumb(), p.r[SP]),
        (7, 0x60, NINE, 0x10c)
    );
    assert_eq!((p.r[4], p.r[5]), (0x134, 7));
    p.cpsr &= !T;
    bus.put(0x60, 4, 0xe174_20f7); // ldrsh r2,[r4,#-7]!
    bus.put(0x64, 4, 0xe644_3145); // strb r3,[r4],-r5,asr #2
    bus.put(0x68, 4, 0xe0d4_10b4); // ldrh r1,[r4],#4
    bus.put(0x6c, 4, 0xe184_10b5); // strh r1,[r4,r5]
    bus.put(0x12c, 2, 0x8189);
    p.r[3] = 0x12;
    let run = paired(&mut p, &mut bus, &mut engine, 10).unwrap();
    assert_eq!(
        run,
        Run {
            cycles: 10,
            instructions: 4
        }
    );
    assert_eq!(p.r[2], if NINE { 0xffff_8189 } else { 0xffff_ff81 });
    assert_eq!(
        (p.r[1], p.r[4], bus.load(0x136, 2)),
        (0x1289, 0x130, 0x1289)
    );
    // RRX uses C for the high bit without changing the flags.
    bus.put(0x70, 4, 0xe791_4062);
    p.cpsr |= C;
    p.r[1] = 0x130;
    p.r[2] = 8;
    paired(&mut p, &mut bus, &mut engine, 1).unwrap();
    assert_eq!(bus.ports.last(), Some(&(4, 0x8000_0134, 0x1289_0000)));
    assert_eq!(p.cpsr & C, C);
    assert_eq!(engine.stats.fallback, 0);
}

#[test]
fn scaled_pc_stack_interworking_and_signed_offsets() {
    mixed_transfers::<false>();
    mixed_transfers::<true>();
}

#[test]
fn transfer_matrix_covers_pre_post_sign_extension_and_writeback() {
    fn check<const NINE: bool>() {
        let mut engine = TestEngine::<NINE>::with_layout(64, 4).unwrap();
        let mut trial = 0;
        for control in 0..32_u32 {
            for rn in [1, 2, 15] {
                for rd in [0, 1, 2, 15] {
                    let group = 0xe000_0000 | (control << 20) | (rn << 16) | (rd << 12);
                    for tail in [
                        0x0400_009d,
                        0x0600_0022,
                        0x0600_0042,
                        0x0600_0062,
                        0x0600_0f82,
                        0x0600_000f,
                        0x0600_0012,
                        0xb2,
                        0xd2,
                        0xf2,
                        0x3b2,
                        0x3d2,
                        0x3f2,
                        0xbf,
                        0xdf,
                        0xff,
                        0x0800_0001,
                        0x0800_400e,
                        0x0800_8011,
                        0x0800_0000,
                        0x0800_ffff,
                    ] {
                        one(&mut engine, group | tail, false, trial);
                        trial += 1;
                    }
                }
            }
        }
        assert_eq!(trial, 8064);
    }
    check::<false>();
    check::<true>();
}

#[test]
fn timed_layouts_with_short_deadlines() {
    use std::hint::black_box;
    use std::time::Instant;
    let measure = std::env::var_os("SKY_CPU_BENCH").is_some();
    let mut bus = Model {
        limit: 8192 * 512,
        tracing: false,
        ..Default::default()
    };
    for (offset, op) in [
        (0, 0xe280_0001),
        (4, 0xe281_1003),
        (8, 0xe022_2000),
        (12, 0xeaff_fffb),
    ] {
        bus.put(offset, 4, op);
    }
    // Same physical loop, many virtual entry points. 7/8 of entries are
    // drawn from a smaller working set. Restart the PC at every call.
    let mut state = 0xade1_436b_u32;
    let mut trace = Vec::new();
    for _ in 0..if measure { 256 } else { 6 } {
        for mut remaining in [1606, 7, 517] {
            while remaining != 0 {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                let slots = if state & 7 == 0 { 8192 } else { 1024 };
                let address = ((state >> 8) % slots) * 512;
                let slice = remaining.min(32);
                remaining -= slice;
                trace.push((address, slice * 2));
            }
        }
    }
    let schedule = |mut e: Option<&mut TestEngine<true>>, bus: &mut Model| {
        let mut p = Cpu::<true>::new(0, 0, 0, 0);
        let mut debt = 0;
        let mut count = 0;
        for &(pc, cycles) in black_box(&trace) {
            p.r[PC] = pc;
            let budget = cycles - debt;
            let result = if let Some(engine) = &mut e {
                engine.run(&mut p, bus, budget)
            } else {
                reference(&mut p, bus, budget)
            }
            .unwrap();
            debt = result.cycles - budget;
            count += result.instructions;
        }
        (p.r, p.cpsr, debt, count)
    };
    let expected = schedule(None, &mut bus);
    let samples = if measure { 9 } else { 1 };
    for entries in [2048, 8192, 16384] {
        for ways in [1, 2, 4] {
            let mut engine = TestEngine::<true>::with_layout(entries, ways).unwrap();
            let mut costs = Vec::new();
            for sample in 0..samples {
                engine.clear();
                let start = Instant::now();
                let answer = schedule(Some(&mut engine), &mut bus);
                let elapsed = start.elapsed().as_secs_f64() * 1e9 / f64::from(answer.3);
                assert_eq!(answer, expected);
                assert_eq!(engine.stats.specialized, u64::from(answer.3));
                assert_eq!(engine.stats.fallback + engine.stats.invalidations, 0);
                if sample >= 2 {
                    costs.push(elapsed);
                }
            }
            if measure {
                costs.sort_by(f64::total_cmp);
                println!(
                    "entries={entries} ways={ways} bytes={} calls={} compiled={} evictions={} instructions={} ns_per_instruction={:.3}",
                    engine.cache_bytes(),
                    trace.len(),
                    engine.stats.compiled,
                    engine.stats.evictions,
                    engine.stats.specialized,
                    costs[3]
                );
            }
        }
    }
}
