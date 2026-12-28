//! Contract shared by the two synthetic schedulers, with no host clock.
pub const NEVER: u8 = u8::MAX;
pub const LIMIT: u8 = 48;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Bank {
    A,
    B,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Edit {
    Reload,
    Patch,
    UnknownWord,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Resident {
    pub bank: Bank,
    pub generation: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Pc {
    pub address: u32,
    pub thumb: bool,
}

impl Pc {
    pub const STOP: Self = Self {
        address: 0x120c,
        thumb: false,
    };

    pub fn exchange(raw: u32) -> Result<Self, Fault> {
        // Bit zero selects Thumb. Restrict ARM destinations to aligned words.
        if raw & 3 == 2 {
            return Err(Fault::Alignment(raw));
        }
        Ok(Self {
            address: raw & !1,
            thumb: raw & 1 != 0,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Case {
    pub initial: Bank,
    pub replacement: Bank,
    pub seed: u32,
    pub indirect: u32,
    pub actor_at: u8,
    pub reload_at: u8,
    pub irq_at: u8,
}

pub const BASE: Case = Case {
    initial: Bank::A,
    replacement: Bank::B,
    seed: 0,
    indirect: 0x2001,
    actor_at: NEVER,
    reload_at: NEVER,
    irq_at: NEVER,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Fault {
    Alignment(u32),
    Missing(Pc),
    BadWord(u32),
    Deadline,
    Generation,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct State {
    pub tick: u8,
    pub pc: Pc,
    pub resident: Resident,
    pub regs: [u32; 3], // R0..R2. R7 is the fixed base zero.
    pub nzcv: [bool; 4],
    pub data: u32,
    pub pending: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Event {
    Retire {
        at: Pc,
        source: Option<Resident>,
        bus: crate::ir::Bus,
    },
    Actor {
        observed: u32,
    },
    Reload,
    IrqRaised,
    IrqTaken,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Observation {
    pub event: Event,
    pub state: State,
}

pub type Trace = Vec<Observation>;
pub type Outcome = Result<State, Fault>;

// A monomorphized sink avoids allocating or retaining snapshots in timing runs.
pub trait Recorder {
    fn reset(&mut self);
    fn observe(&mut self, row: Observation);
}

impl Recorder for Trace {
    fn reset(&mut self) {
        self.clear();
    }

    fn observe(&mut self, row: Observation) {
        self.push(row);
    }
}

impl Recorder for () {
    fn reset(&mut self) {}
    fn observe(&mut self, _: Observation) {}
}

impl State {
    pub fn new(case: Case) -> Self {
        Self {
            tick: 0,
            pc: Pc {
                address: 0x1000,
                thumb: false,
            },
            resident: Resident {
                bank: case.initial,
                generation: 1,
            },
            regs: [0, 0, 0x1100],
            nzcv: [false; 4],
            data: case.seed,
            pending: false,
        }
    }

    pub fn record(self, trace: &mut impl Recorder, event: Event) {
        trace.observe(Observation { event, state: self });
    }

    // One deterministic second actor. A read and write occur at the same tick.
    pub fn actor(&mut self, trace: &mut impl Recorder) {
        let observed = self.data;
        self.data = observed.rotate_left(3) ^ 0xa5a5_a5a5;
        self.record(trace, Event::Actor { observed });
    }

    pub fn reload(&mut self, trace: &mut impl Recorder, next: Bank) -> Result<(), Fault> {
        let generation = self
            .resident
            .generation
            .checked_add(1)
            .ok_or(Fault::Generation)?;
        self.resident = Resident {
            bank: next,
            generation,
        };
        self.record(trace, Event::Reload);
        Ok(())
    }

    pub fn raise(&mut self, trace: &mut impl Recorder) {
        self.pending = true;
        self.record(trace, Event::IrqRaised);
    }

    // Zero-duration abstract handler. Resume PC, mode, registers and flags
    // are observable in the trace and kept unchanged by this service.
    pub fn take(&mut self, trace: &mut impl Recorder) {
        if self.pending {
            self.pending = false;
            self.data = self.data.wrapping_add(16);
            self.record(trace, Event::IrqTaken);
        }
    }
}
