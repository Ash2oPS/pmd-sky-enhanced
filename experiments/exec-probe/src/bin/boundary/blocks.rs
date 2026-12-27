//! Handwritten predecoded blocks. An event inside a memory access can change
//! the data seen at retirement, but cannot replace the instruction in flight.
use super::model::*;

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Injection {
    None,
    EarlyIrq,
    StaleEntry,
    WrongTie,
    DoubleWrite,
}

#[derive(Clone, Copy)]
pub(super) enum Op {
    Load,
    Store,
    LoadEntry,
    LoadReturn,
    Add(u32),
    AddFlags(u32),
    SubFlags(u32),
    Bx(usize),
}
use Op::*;

const START: &[Op] = &[Load, Add(5), Store, LoadEntry, Bx(1)];
const RESUME: &[Op] = &[LoadReturn, LoadEntry, Bx(1)];
const FINISH: &[Op] = &[Load, Add(7), Store];
const FIRST: &[Op] = &[Load, AddFlags(23), Store, AddFlags(3), Store, Bx(2)];
const SECOND: &[Op] = &[Load, SubFlags(29), Store, SubFlags(17), Store, Bx(2)];

struct Cache {
    entry: Resident,
    ops: &'static [Op],
}

impl Cache {
    fn new(entry: Resident) -> Self {
        Self {
            entry,
            ops: match entry.bank {
                Bank::A => FIRST,
                Bank::B => SECOND,
            },
        }
    }
    fn resolve(&mut self, s: &State, injection: Injection) -> Result<&'static [Op], Fault> {
        let (base, stride, ops) = if s.pc.thumb {
            if self.entry != s.resident && injection != Injection::StaleEntry {
                *self = Self::new(s.resident);
            }
            (0x2000, 2, self.ops)
        } else {
            match s.pc.address {
                0x1000..=0x1010 => (0x1000, 4, START),
                0x1100..=0x1108 => (0x1100, 4, RESUME),
                0x1200..=0x1208 => (0x1200, 4, FINISH),
                _ => return Err(Fault::Missing(s.pc)),
            }
        };
        let offset = s.pc.address.checked_sub(base).ok_or(Fault::Missing(s.pc))?;
        let i = (offset / stride) as usize;
        if !offset.is_multiple_of(stride) || i >= ops.len() {
            return Err(Fault::Missing(s.pc));
        }
        Ok(&ops[i..])
    }
}

impl Op {
    pub(super) fn duration(self) -> u8 {
        match self {
            Load | Store | LoadEntry | LoadReturn => 2,
            _ => 1,
        }
    }
    pub(super) fn execute(self, s: &mut State, indirect: u32) -> Result<(), Fault> {
        let old = s.regs[0];
        match self {
            Load => s.regs[0] = s.data,
            Store => s.data = old,
            LoadEntry => s.regs[1] = indirect,
            LoadReturn => s.regs[2] = 0x1200,
            Add(v) => s.regs[0] = old.wrapping_add(v),
            AddFlags(v) | SubFlags(v) => {
                let (result, carry, overflow) = if matches!(self, AddFlags(_)) {
                    let (value, carry) = old.overflowing_add(v);
                    (value, carry, (old as i32).overflowing_add(v as i32).1)
                } else {
                    let (value, borrow) = old.overflowing_sub(v);
                    (value, !borrow, (old as i32).overflowing_sub(v as i32).1)
                };
                s.regs[0] = result;
                s.nzcv = [(result as i32) < 0, result == 0, carry, overflow];
            }
            Bx(reg) => {
                s.pc = Pc::exchange(s.regs[reg])?;
                return Ok(());
            }
        }
        s.pc.address += if s.pc.thumb { 2 } else { 4 };
        Ok(())
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
enum Action {
    Actor,
    Reload,
    Raise,
}

struct Agenda {
    actions: [(u8, Action); 3],
    cursor: usize,
}

impl Agenda {
    fn new(case: Case) -> Self {
        let mut actions = [
            (case.actor_at, Action::Actor),
            (case.reload_at, Action::Reload),
            (case.irq_at, Action::Raise),
        ];
        actions.sort_unstable();
        Self { actions, cursor: 0 }
    }
    fn next(&self) -> u8 {
        self.actions.get(self.cursor).map_or(NEVER, |entry| entry.0)
    }
    fn fire(&mut self, s: &mut State, trace: &mut impl Recorder, case: Case) -> Result<(), Fault> {
        while self.next() == s.tick {
            match self.actions[self.cursor].1 {
                Action::Actor => s.actor(trace),
                Action::Reload => s.reload(trace, case.replacement)?,
                Action::Raise => s.raise(trace),
            }
            self.cursor += 1;
        }
        Ok(())
    }
}

pub fn run(case: Case, trace: &mut impl Recorder, limit: usize, injection: Injection) -> Outcome {
    trace.reset();
    if limit == 0 {
        return Err(Fault::Deadline);
    }
    let mut s = State::new(case);
    // Prime the cache even when a reload will happen before the first branch.
    let mut cache = Cache::new(s.resident);
    let mut agenda = Agenda::new(case);
    agenda.fire(&mut s, trace, case)?;
    s.take(trace);
    while s.pc != Pc::STOP {
        let block = cache.resolve(&s, injection)?;
        for &op in block.iter().take(limit) {
            let at = s.pc;
            let source = at.thumb.then_some(cache.entry);
            let due = s.tick + op.duration();
            if due > LIMIT {
                return Err(Fault::Deadline);
            }
            let interrupted = agenda.next() <= due;
            // Events strictly before the commit see the old word. An IRQ
            // remains pending until this instruction's effects are visible.
            while agenda.next() < due {
                s.tick = agenda.next();
                agenda.fire(&mut s, trace, case)?;
                if injection == Injection::EarlyIrq {
                    s.take(trace);
                }
            }
            s.tick = due;
            if injection == Injection::WrongTie {
                agenda.fire(&mut s, trace, case)?;
            }
            op.execute(&mut s, case.indirect)?;
            let store = matches!(op, Store);
            let event = Event::Retire { at, source, store };
            s.record(trace, event);
            if store && injection == Injection::DoubleWrite {
                // A duplicated write can leave the final word unchanged.
                s.data = s.regs[0];
                s.record(trace, event);
            }
            if agenda.next() == due {
                agenda.fire(&mut s, trace, case)?;
            }
            s.take(trace);
            if interrupted || matches!(op, Bx(_)) {
                break;
            }
        }
    }
    Ok(s)
}
