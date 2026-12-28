//! Direct boot only. Compare the real interpreter and memory bus with a
//! four-step scalar oracle. A model witness cannot qualify a firmware handoff.
use super::*;
use sky_core::trace::witness::{Field, Reject, Witness};

#[derive(Debug, PartialEq, Eq)]
enum StopAt {
    MissingHandoff,
    Handoff(Reject),
    Mapping,
    Pending,
    Program,
    Before(usize),
    After(usize),
}

// Versioned contract for Machine::new, NOT an observed reset value.
const CONTROL: u32 = 0x0005_2078;
const DTCM: u32 = 0x0300_000a;
const ITCM: u32 = 0x20;
const STACK: u32 = 0x0300_2f7c;

fn witness(pc: u32, status: u32, sp: u32, control: u32, dtcm: u32) -> Result<Witness, StopAt> {
    let json = format!(
        r#"{{
        "version":1,"source":{{"kind":"simulator","revision":"direct-1"}},
        "phase":"before_entry","line":0,"complete":true,
        "readings":[
          {{"index":0,"field":"entry_pc","value":{pc}}},
          {{"index":1,"field":"cpsr","value":{status}}},
          {{"index":2,"field":"system_sp","value":{sp}}},
          {{"index":3,"field":"control","value":{control}}},
          {{"index":4,"field":"data_tcm","value":{dtcm}}}
        ]}}"#
    );
    Witness::import(json.as_bytes()).map_err(StopAt::Handoff)
}

fn direct(m: &Machine) -> Witness {
    witness(m.hw.cart.arm9.entry, 31, STACK, CONTROL, DTCM).unwrap()
}

fn ready(m: &Machine) -> bool {
    let h = &m.hw;
    h.cycle == 0
        && h.frame == 0
        && !m.a.cpu.halted
        && h.fault.is_none()
        && h.delay == [0; 2]
        && h.sleep == [false; 2]
        && h.master == [false; 2]
        && h.irq_flags == [0; 2]
        && h.irq_mask == [0; 2]
        && h.wait_mask == [0; 2]
        && m.register9(4) == Some(0)
}

// Compare against immutable storage, not another read through the CPU bus.
fn word(m: &Machine, at: u32) -> Result<u32, StopAt> {
    let p = &m.hw.cart.arm9;
    if at & 3 != 0 || !p.target.contains(&at) {
        return Err(StopAt::Program);
    }
    let off = p.source.start + (at - p.target.start) as usize;
    let original = crate::boot::word(&m.hw.cart.bytes, off);
    if m.peek::<true>(at, 4) != Some(original) {
        return Err(StopAt::Mapping);
    }
    Ok(original)
}

fn handoff(m: &Machine, reference: Option<&Witness>) -> Result<(), StopAt> {
    let reference = reference.ok_or(StopAt::MissingHandoff)?;
    let c = &m.a.cpu;
    let mem = &m.hw.mem;
    if !ready(m) {
        return Err(StopAt::Pending);
    }
    let actual = witness(c.r[15], c.cpsr, c.r[13], mem.control, mem.dtcm)?;
    if !reference.same_source(&actual) {
        return Err(StopAt::Handoff(Reject::Origin));
    }
    reference.compare(&actual).map_err(StopAt::Handoff)?;
    // A matching pair of arbitrary observations is not proof of this profile.
    direct(m).compare(&actual).map_err(StopAt::Handoff)?;
    if mem.itcm != ITCM || mem.share != 3 {
        return Err(StopAt::Mapping);
    }
    Ok(())
}

#[derive(Clone, PartialEq, Eq)]
struct State {
    regs: [u32; 16],
    status: u32,
    control: u32,
    dtcm: u32,
    itcm: u32,
    local: bool,
}

impl State {
    fn sample(m: &Machine) -> Result<Self, StopAt> {
        if !ready(m) {
            return Err(StopAt::Pending);
        }
        let mem = &m.hw.mem;
        let local = mem.control & (1 << 16) != 0;
        // The instruction region spans 32 MiB starting at zero. DTCM
        // spans 16 KiB, hiding an area otherwise assigned to ARM7.
        for (addr, fetch) in [
            (0, true),
            (MAIN - 4, true),
            (0x0300_0000, false),
            (STACK, false),
            (0x0300_3ffc, false),
        ] {
            if mem.offset::<true>(addr, fetch, false).is_some() != local {
                return Err(StopAt::Mapping);
            }
        }
        if mem.offset::<true>(MAIN, true, false) != Some(0)
            || mem.offset::<true>(0x0300_4000, false, false).is_some()
            || mem.offset::<true>(STACK, true, false).is_some()
            || mem.offset::<true>(STACK, false, true).is_some()
        {
            return Err(StopAt::Mapping);
        }
        Ok(Self {
            regs: m.a.cpu.r,
            status: m.a.cpu.cpsr,
            control: mem.control,
            dtcm: mem.dtcm,
            itcm: mem.itcm,
            local,
        })
    }
}

// Decode only an unconditional MRC, positive literal LDR, unshifted BIC,
// and dependent MCR. Require all operands and all four words before stepping.
fn reference(m: &Machine) -> Result<[State; 5], StopAt> {
    let mut s = State::sample(m)?;
    let pc = s.regs[15];
    let read = word(m, pc)?;
    let load = word(m, pc + 4)?;
    let clear = word(m, pc + 8)?;
    let write = word(m, pc + 12)?;
    let reg = |op: u32| (op >> 12) & 15;
    let src = reg(read);
    let literal = reg(load);
    let dst = reg(clear);
    if s.status & 0xff != 31
        || s.control != CONTROL
        || s.itcm != ITCM
        || s.dtcm != DTCM
        || s.regs[13] != STACK
        || [src, literal, dst].into_iter().any(|r| r >= 13)
        || src == literal
        || read & !0xf000 != 0xee11_0f10
        || load >> 16 != 0xe59f
        || clear != 0xe1c0_0000 | (src << 16) | (dst << 12) | literal
        || write != 0xee01_0f10 | (dst << 12)
    {
        return Err(StopAt::Program);
    }
    let mask = word(m, pc + 12 + (load & 4095))?;
    // Only the two enables can change. No cache, protection or load
    // mode transition, no reserved bit forced and no outstanding bus job.
    let allowed = [0, 2, 12, 15, 16, 17, 18, 19]
        .into_iter()
        .fold(0, |v, bit| v | (1 << bit));
    if mask & !allowed != 0 || mask & CONTROL != ((1 << 16) | (1 << 18)) {
        return Err(StopAt::Program);
    }
    let mut trace = std::array::from_fn(|_| s.clone());
    for (i, next) in trace[1..].iter_mut().enumerate() {
        s.regs[15] += 4;
        match i {
            0 => s.regs[src as usize] = CONTROL,
            1 => s.regs[literal as usize] = mask,
            2 => s.regs[dst as usize] = CONTROL - (1 << 16) - (1 << 18),
            _ => {
                s.control = s.regs[dst as usize];
                s.local = false;
            }
        }
        *next = s.clone();
    }
    Ok(trace)
}

fn compare(m: &mut Machine, expected: &[State; 5]) -> Result<u32, StopAt> {
    let stamp =
        m.hw.mem
            .watch::<true>(m.a.cpu.r[15])
            .ok_or(StopAt::Mapping)?;
    let mut cycles = 0;
    for i in 0..4 {
        if State::sample(m)? != expected[i] || !m.hw.mem.valid(stamp) {
            return Err(StopAt::Before(i));
        }
        cycles +=
            m.a.cpu
                .step(&mut Port::<true>(&mut m.hw))
                .map_err(|_| StopAt::After(i))?;
        if State::sample(m)? != expected[i + 1] || m.hw.mem.valid(stamp) != (i < 3) {
            return Err(StopAt::After(i));
        }
    }
    Ok(cycles)
}

// Original fixture. The three roles use distinct registers. There are no
// forced bits other than the two enables in the direct boot model.
fn fixture(mask: u32) -> Machine {
    system(
        &[0xee11_7f10, 0xe59f_9004, 0xe1c7_6009, 0xee01_6f10, mask],
        &[HALT],
        false,
    )
}

#[test]
fn direct_model_compares_every_transition_and_detects_a_mutated_read() {
    for mutate in 0..=5 {
        let mut m = fixture(0x50000);
        handoff(&m, Some(&direct(&m))).unwrap();
        let mut trace = reference(&m).unwrap();
        if mutate < trace.len() {
            trace[mutate].regs[7] ^= 1 << 18;
        }
        let result = compare(&mut m, &trace);
        assert_eq!(
            result,
            match mutate {
                0 => Err(StopAt::Before(0)),
                5 => Ok(10),
                n => Err(StopAt::After(n - 1)),
            }
        );
    }
}

#[test]
fn incomplete_or_divergent_context_never_retires_a_control_access() {
    let mut m = fixture(0x50000);
    let w = direct(&m);
    let before = State::sample(&m).unwrap();
    assert_eq!(handoff(&m, None), Err(StopAt::MissingHandoff));
    let foreign = Witness::import(include_bytes!(
        "../../../../sky-core/src/trace/witness/synthetic.json"
    ))
    .unwrap();
    assert_eq!(
        handoff(&m, Some(&foreign)),
        Err(StopAt::Handoff(Reject::Origin))
    );
    m.hw.mem.control ^= 1 << 14;
    assert_eq!(
        handoff(&m, Some(&w)),
        Err(StopAt::Handoff(Reject::Difference {
            index: 3,
            field: Field::Control
        }))
    );
    m.hw.mem.control = CONTROL;
    m.hw.mem.itcm ^= 2;
    assert_eq!(handoff(&m, Some(&w)), Err(StopAt::Mapping));
    m.hw.mem.itcm = ITCM;
    m.hw.mem.dtcm ^= 2;
    assert_eq!(
        handoff(&m, Some(&w)),
        Err(StopAt::Handoff(Reject::Difference {
            index: 4,
            field: Field::DataTcm
        }))
    );
    m.hw.mem.dtcm = DTCM;
    m.hw.delay[0] = 1;
    assert_eq!(handoff(&m, Some(&w)), Err(StopAt::Pending));
    m.hw.delay[0] = 0;
    assert!(State::sample(&m).unwrap() == before);
}

#[test]
fn malformed_projection_never_reaches_the_cpu() {
    for mask in [0x10000, 0x40000, 0x50002, 0x52000, 0x50080] {
        let m = fixture(mask);
        handoff(&m, Some(&direct(&m))).unwrap();
        let before = State::sample(&m).unwrap();
        assert!(matches!(reference(&m), Err(StopAt::Program)));
        assert!(State::sample(&m).unwrap() == before);
    }
    let mut m = fixture(0x50000);
    handoff(&m, Some(&direct(&m))).unwrap();
    m.hw.write::<true, 4>(NINE + 16, 0x50001, false);
    assert!(matches!(reference(&m), Err(StopAt::Mapping)));
}

#[test]
#[ignore = "explicit local EU image and independently recorded SHA-256"]
fn private_direct_boot_control() {
    let path = std::env::var_os("SKY_CONTROL_IMAGE").unwrap();
    let digest = std::env::var("SKY_CONTROL_SHA").unwrap();
    let cart = Cartridge::open(std::path::Path::new(&path), &digest).unwrap();
    let mut m = Machine::new(cart);
    handoff(&m, Some(&direct(&m))).unwrap();
    // EXP-0015 shortest prefix, VCOUNT fixed at zero. Do not execute a
    // coprocessor instruction or a service in this preliminary pass.
    for (shift, class) in [
        (20, 0xe3a),
        (20, 0xe58),
        (20, 0xe1d),
        (20, 0xe35),
        (24, 0x1a),
        (24, 0xeb),
    ] {
        let op = word(&m, m.a.cpu.r[15]).unwrap();
        assert!(op >> shift == class);
        assert!(m.a.cpu.step(&mut Port::<true>(&mut m.hw)).is_ok());
    }
    let trace = reference(&m).unwrap();
    let now = std::time::Instant::now();
    let cycles = compare(&mut m, &trace).unwrap();
    assert_eq!(cycles, 10);
    println!(
        "scope=direct-only steps=4 transitions=4 cycles={cycles} elapsed_ns={} hardware=unknown",
        now.elapsed().as_nanos()
    );
}
