//! Event-driven candidate. Writes to the synthetic instruction window are
//! published exclusively between generated calls. The resolved ticket is
//! checked again before the first observable effect of each call.
use super::templates::BLOCKS;
use crate::blocks::Op;
use crate::model::*;

pub(super) const CLEAN: u8 = 0;
pub(super) const DUPLICATE: u8 = 1;
pub(super) const STALE: u8 = 2;
pub(super) const OVERRUN: u8 = 3;

#[derive(Default, Debug)]
pub(super) struct Stats {
    pub blocks: u64,
    pub generated: u64,
    pub interpreted: u64,
    pub exact_exits: u64,
    pub split_exits: u64,
    pub interior_targets: u64,
    pub invalidations: u64,
    pub no_template: u64,
}

#[derive(Clone, Copy)]
struct Ticket {
    id: usize,
    source: Option<Resident>,
}

#[derive(Debug, PartialEq, Eq)]
enum Exit {
    Invalid,
    Deadline,
    Complete,
}

struct Driver<'a, R, const COUNT: bool, const FAULT: u8> {
    case: Case,
    edit: Edit,
    s: State,
    trace: &'a mut R,
    stats: &'a mut Stats,
    words: [u32; 6],
    entry: Option<Ticket>,
}

// This file contains executable Rust statements, not an instruction list.
include!(concat!(env!("OUT_DIR"), "/boundary.rs"));

fn overlay(bank: Bank) -> usize {
    match bank {
        Bank::A => 3,
        Bank::B => 4,
    }
}

fn arm_segment(address: u32) -> Option<usize> {
    match address {
        0x1000..=0x1010 => Some(0),
        0x1100..=0x1108 => Some(1),
        0x1200..=0x1208 => Some(2),
        _ => None,
    }
}

fn decode(thumb: bool, word: u32) -> Result<Op, Fault> {
    // Read the word actually visible in the selected region. No entry into
    // generated code at an unqualified interior address.
    match (thumb, word) {
        (true, 0x6838) | (false, 0xe597_0000) => Ok(Op::Load),
        (true, 0x6038) | (false, 0xe587_0000) => Ok(Op::Store),
        (true, 0x3000..=0x30ff) => Ok(Op::AddFlags(word & 255)),
        (true, 0x3800..=0x38ff) => Ok(Op::SubFlags(word & 255)),
        (true, 0x4710) => Ok(Op::Bx(2)),
        (false, 0xe12f_ff11) => Ok(Op::Bx(1)),
        (false, 0xe597_1004) => Ok(Op::LoadEntry),
        (false, 0xe597_2008) => Ok(Op::LoadReturn),
        (false, 0xe280_0005 | 0xe280_0007) => Ok(Op::Add(word & 255)),
        _ => Err(Fault::BadWord(word)),
    }
}

impl<'a, R: Recorder, const COUNT: bool, const FAULT: u8> Driver<'a, R, COUNT, FAULT> {
    fn new(case: Case, edit: Edit, trace: &'a mut R, stats: &'a mut Stats) -> Self {
        trace.reset();
        let s = State::new(case);
        let id = overlay(case.initial);
        Self {
            case,
            edit,
            s,
            trace,
            stats,
            words: BLOCKS[id].words.try_into().unwrap(),
            entry: Some(Ticket {
                id,
                source: Some(s.resident),
            }),
        }
    }

    fn valid(&self, ticket: Ticket) -> bool {
        let Some(block) = BLOCKS.get(ticket.id) else {
            return false;
        };
        let pc = self.s.pc;
        pc.address == block.base
            && pc.thumb == block.thumb
            && if pc.thumb {
                ticket.source == Some(self.s.resident)
                    && ticket.id == overlay(self.s.resident.bank)
                    && self.words == block.words
            } else {
                ticket.source.is_none()
            }
    }

    fn resolve(&mut self) -> Option<Ticket> {
        let pc = self.s.pc;
        if !pc.thumb {
            let id = arm_segment(pc.address)?;
            return (pc.address == BLOCKS[id].base).then_some(Ticket { id, source: None });
        }
        if pc.address != BLOCKS[3].base {
            return None;
        }
        if COUNT && self.entry.is_none() {
            self.stats.no_template += 1;
        }
        self.entry
    }

    fn retire(&mut self, at: Pc, source: Option<Resident>, store: bool) {
        let event = Event::Retire { at, source, store };
        self.s.record(self.trace, event);
        if FAULT == DUPLICATE && store {
            self.s.data = self.s.regs[0];
            self.s.record(self.trace, event);
        }
        if COUNT && !at.thumb && self.s.pc.thumb && self.s.pc.address == 0x2002 {
            self.stats.interior_targets += 1;
        }
    }

    fn replace(&mut self) -> Result<(), Fault> {
        let previous = self.entry.take();
        self.s.reload(self.trace, self.case.replacement)?;
        let id = overlay(self.s.resident.bank);
        self.words = BLOCKS[id].words.try_into().unwrap();
        match self.edit {
            Edit::Reload => {}
            Edit::Patch => self.words[3] = 0x3029,
            Edit::UnknownWord => self.words[3] = 0xde00,
        }
        if COUNT {
            self.stats.invalidations += 1;
        }
        self.entry = if FAULT == STALE {
            previous
        } else {
            (self.words == BLOCKS[id].words).then_some(Ticket {
                id,
                source: Some(self.s.resident),
            })
        };
        Ok(())
    }

    fn fire(&mut self) -> Result<(), Fault> {
        if self.s.tick == self.case.actor_at {
            self.s.actor(self.trace);
        }
        if self.s.tick == self.case.reload_at {
            self.replace()?;
        }
        if self.s.tick == self.case.irq_at {
            self.s.raise(self.trace);
        }
        Ok(())
    }

    fn next(&self) -> u8 {
        [self.case.actor_at, self.case.reload_at, self.case.irq_at]
            .into_iter()
            .filter(|&at| at > self.s.tick)
            .fold(LIMIT, u8::min)
    }

    fn fetch(&self) -> Result<Op, Fault> {
        let pc = self.s.pc;
        let (base, stride, words) = if pc.thumb {
            (BLOCKS[3].base, 2, self.words.as_slice())
        } else {
            let id = arm_segment(pc.address).ok_or(Fault::Missing(pc))?;
            (BLOCKS[id].base, 4, BLOCKS[id].words)
        };
        let offset = pc.address.checked_sub(base).ok_or(Fault::Missing(pc))?;
        if !offset.is_multiple_of(stride) {
            return Err(Fault::Missing(pc));
        }
        let word = *words
            .get((offset / stride) as usize)
            .ok_or(Fault::Missing(pc))?;
        decode(pc.thumb, word)
    }

    fn precise(&mut self) -> Result<(), Fault> {
        let at = self.s.pc;
        let source = at.thumb.then_some(self.s.resident);
        let op = self.fetch()?;
        let due = self.s.tick + op.duration();
        if due > LIMIT {
            return Err(Fault::Deadline);
        }
        // Keep only this instruction latched. Events can replace the source
        // before retirement, but the next instruction must be fetched anew.
        while self.next() < due {
            self.s.tick = self.next();
            self.fire()?;
        }
        self.s.tick = due;
        op.execute(&mut self.s, self.case.indirect)?;
        self.retire(at, source, matches!(op, Op::Store));
        if COUNT {
            self.stats.interpreted += 1;
        }
        Ok(())
    }

    fn execute<const ENABLED: bool>(mut self) -> Outcome {
        self.fire()?;
        self.s.take(self.trace);
        while self.s.pc != Pc::STOP {
            if self.s.tick == LIMIT {
                return Err(Fault::Deadline);
            }
            if ENABLED && let Some(ticket) = self.resolve() {
                let deadline = if FAULT == OVERRUN { LIMIT } else { self.next() };
                match self.generated(ticket, deadline)? {
                    Exit::Complete => {}
                    Exit::Invalid => self.precise()?,
                    Exit::Deadline if self.s.tick == deadline => {
                        if COUNT {
                            self.stats.exact_exits += 1;
                        }
                    }
                    Exit::Deadline => {
                        if COUNT {
                            self.stats.split_exits += 1;
                        }
                        self.precise()?;
                    }
                }
            } else {
                self.precise()?;
            }
            self.fire()?;
            self.s.take(self.trace);
        }
        Ok(self.s)
    }
}

pub(super) fn run<const ENABLED: bool, const COUNT: bool, const FAULT: u8>(
    case: Case,
    edit: Edit,
    trace: &mut impl Recorder,
    stats: &mut Stats,
) -> Outcome {
    Driver::<_, COUNT, FAULT>::new(case, edit, trace, stats).execute::<ENABLED>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_or_mismatched_ticket_is_rejected_before_any_effect() {
        for (replacement, edit) in [
            (Bank::A, Edit::Reload),
            (Bank::B, Edit::Reload),
            (Bank::A, Edit::Patch),
            (Bank::A, Edit::UnknownWord),
        ] {
            let mut rows = Trace::new();
            let mut stats = Stats::default();
            let mut d = Driver::<_, true, CLEAN>::new(
                Case {
                    replacement,
                    ..BASE
                },
                edit,
                &mut rows,
                &mut stats,
            );
            d.s.pc = Pc::exchange(0x2001).unwrap();
            let old = d.entry.unwrap();
            assert!(d.valid(old));
            d.replace().unwrap();
            let before = d.s;
            let events = d.trace.clone();
            assert_eq!(d.generated(old, LIMIT), Ok(Exit::Invalid));
            assert_eq!(d.s, before);
            assert_eq!(*d.trace, events);
            assert_eq!(d.stats.blocks, 0);
            let current = Ticket {
                id: overlay(d.s.resident.bank),
                source: Some(d.s.resident),
            };
            assert_eq!(d.valid(current), edit == Edit::Reload);
            if edit != Edit::Reload {
                assert_eq!(d.generated(current, LIMIT), Ok(Exit::Invalid));
                assert_eq!(d.s, before);
                assert_eq!(*d.trace, events);
            }
            d.s.pc.address += 2;
            let inside = d.s;
            assert_eq!(d.generated(current, LIMIT), Ok(Exit::Invalid));
            assert_eq!(d.s, inside);
            assert_eq!(*d.trace, events);
            assert_eq!(d.stats.blocks, 0);
        }
    }

    #[test]
    fn generated_prefix_stops_before_a_straddling_store() {
        for (until, expected_tick, steps) in [(0, 0, 0), (1, 0, 0), (2, 2, 1), (4, 3, 2)] {
            let mut rows = Trace::new();
            let mut stats = Stats::default();
            let mut d = Driver::<_, true, CLEAN>::new(BASE, Edit::Reload, &mut rows, &mut stats);
            let start = d.resolve().unwrap();
            assert_eq!(d.generated(start, until), Ok(Exit::Deadline));
            assert_eq!(
                (d.s.tick, d.s.data, d.trace.len()),
                (expected_tick, 0, steps)
            );
            assert_eq!(d.s.pc.address, 0x1000 + steps as u32 * 4);
            assert_eq!(d.stats.generated, steps as u64);
        }
    }
}
