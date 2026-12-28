//! Event-driven candidate. Writes to the synthetic instruction window are
//! published exclusively between generated calls. The resolved ticket is
//! checked again before the first observable effect of each call.
use super::templates::BLOCKS;
use crate::ir::{Bus, Op};
use crate::model::*;

pub(super) const CLEAN: u8 = 0;
pub(super) const DUPLICATE: u8 = 1;
pub(super) const STALE: u8 = 2;
pub(super) const OVERRUN: u8 = 3;
pub(super) const EARLY_IRQ: u8 = 4;
pub(super) const WRONG_TIE: u8 = 5;
pub(super) const WRONG_BUS: u8 = 6;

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
    pub irq_barriers: u64,
    pub mode_barriers: u64,
}

#[derive(Clone, Copy)]
struct Ticket {
    id: usize,
    source: Option<Resident>,
    context: u8,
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
    // At most LIMIT instructions and one interrupt per synthetic run.
    context: u8,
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
            context: 0,
            entry: Some(Ticket {
                id,
                source: Some(s.resident),
                context: 0,
            }),
        }
    }

    fn valid(&self, ticket: Ticket) -> bool {
        let Some(block) = BLOCKS.get(ticket.id) else {
            return false;
        };
        let pc = self.s.pc;
        self.context == ticket.context
            && !self.s.pending
            && pc.address == block.base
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
            return (pc.address == BLOCKS[id].base).then_some(Ticket {
                id,
                source: None,
                context: self.context,
            });
        }
        if pc.address != BLOCKS[3].base {
            return None;
        }
        if COUNT && self.entry.is_none() {
            self.stats.no_template += 1;
        }
        self.entry.map(|template| Ticket {
            context: self.context,
            ..template
        })
    }

    fn take_irq(&mut self) {
        if self.s.pending {
            self.context += 1;
            if COUNT {
                self.stats.irq_barriers += 1;
            }
            self.s.take(self.trace);
        }
    }

    fn retire(&mut self, at: Pc, source: Option<Resident>, bus: Bus) {
        if at.thumb != self.s.pc.thumb {
            self.context += 1;
            if COUNT {
                self.stats.mode_barriers += 1;
            }
        }
        let bus = if FAULT == WRONG_BUS && bus == Bus::ReadData {
            Bus::ReadEntry
        } else {
            bus
        };
        let event = Event::Retire { at, source, bus };
        self.s.record(self.trace, event);
        if FAULT == DUPLICATE && bus == Bus::WriteData {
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
                context: self.context,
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
        Op::decode(pc.thumb, word).ok_or(Fault::BadWord(word))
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
            if FAULT == EARLY_IRQ {
                self.take_irq();
            }
        }
        self.s.tick = due;
        if FAULT == WRONG_TIE && self.case.actor_at == due {
            self.s.actor(self.trace);
            self.case.actor_at = NEVER;
        }
        op.execute(&mut self.s, self.case.indirect)?;
        self.retire(at, source, op.bus());
        if COUNT {
            self.stats.interpreted += 1;
        }
        Ok(())
    }

    fn execute<const ENABLED: bool>(mut self) -> Outcome {
        self.fire()?;
        self.take_irq();
        while self.s.pc != Pc::STOP {
            if self.s.tick == LIMIT {
                return Err(Fault::Deadline);
            }
            if ENABLED
                && !(FAULT == WRONG_TIE && self.case.actor_at != NEVER)
                && let Some(ticket) = self.resolve()
            {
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
            self.take_irq();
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
    fn irq_and_round_trip_to_thumb_revoke_even_an_identical_arm_entry() {
        let mut rows = Trace::new();
        let mut stats = Stats::default();
        let mut d = Driver::<_, true, CLEAN>::new(BASE, Edit::Reload, &mut rows, &mut stats);
        let before_irq = d.resolve().unwrap();
        d.s.raise(d.trace);
        assert!(!d.valid(before_irq));
        d.take_irq();
        let after_irq = d.s;
        assert_eq!(d.generated(before_irq, LIMIT), Ok(Exit::Invalid));
        assert_eq!(d.s, after_irq);
        assert_eq!(d.trace.len(), 2);

        let before_switch = d.resolve().unwrap();
        d.s.regs[2] = d.s.pc.address;
        assert_eq!(d.generated(before_switch, LIMIT), Ok(Exit::Complete));
        let thumb = d.resolve().unwrap();
        assert_eq!(d.generated(thumb, LIMIT), Ok(Exit::Complete));
        let after_switch = d.s;
        assert_eq!(after_switch.pc, after_irq.pc);
        assert_eq!(d.generated(before_switch, LIMIT), Ok(Exit::Invalid));
        assert_eq!(d.s, after_switch);
        assert_eq!(d.trace.len(), 13);
        assert_eq!(d.stats.mode_barriers, 2);
        let fresh = d.resolve().unwrap();
        assert!(d.valid(fresh));
    }

    #[test]
    fn decoding_rejects_the_wrong_mode_and_unqualified_words() {
        for block in BLOCKS {
            for &word in block.words {
                assert!(Op::decode(block.thumb, word).is_some());
                assert_eq!(Op::decode(!block.thumb, word), None);
            }
        }
        for word in [0x3000, 0x38ff, 0xde00, 0x10000 | 0x3017] {
            assert_eq!(Op::decode(true, word), None);
        }
    }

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
                context: d.context,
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
