//! Optional, bounded data-flow analysis at the first CP15 read.
//! No privileged operations, protection model, cache contents or host effects.
//! ARM DDI 0201D, sections 2.3.5 and 2.3.10. See EXP-0017 for assumptions.
use crate::machine::{Fault, Image, Stop, immediate};
use std::fmt;

const LIMIT: usize = 16;
const PROTECTION: u32 = 1;
const CACHES: u32 = (1 << 2) | (1 << 12);
const LOCAL_MEMORY: u32 = 0xf << 16;
const SYNTHETIC_FIELDS: u32 = (1 << 14) | (1 << 15);
const DOCUMENTED: u32 =
    PROTECTION | CACHES | LOCAL_MEMORY | SYNTHETIC_FIELDS | (1 << 7) | (1 << 13);
const WITHOUT_RD: u32 = 0xffff_0fff;
const READ_C1: u32 = 0xee11_0f10;
const WRITE_C1: u32 = 0xee01_0f10;
const FLUSH_I: u32 = 0xee07_0f15;
const FLUSH_D: u32 = 0xee07_0f16;
const DRAIN: u32 = 0xee07_0f9a;

/// Each output bit is either the very same input bit, a zero or a one.
/// This expresses a relation, never a concrete initial control register.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Change {
    keep: u32,
    ones: u32,
}

impl Change {
    const IDENTITY: Self = Self {
        keep: u32::MAX,
        ones: 0,
    };

    fn then(self, next: Self) -> Self {
        Self {
            keep: self.keep & next.keep,
            ones: (self.ones & next.keep) | next.ones,
        }
    }

    fn require_local_fields(self) -> Result<(), Boundary> {
        let forced = !self.keep;
        if forced & !DOCUMENTED != 0 {
            Err(Boundary::ReservedField)
        } else if forced & PROTECTION != 0 {
            Err(Boundary::ProtectionControl)
        } else if forced & !SYNTHETIC_FIELDS != 0 {
            Err(Boundary::UnmodelledControl)
        } else {
            Ok(())
        }
    }
}

#[derive(Clone, Copy)]
enum Value {
    Constant(u32),
    Read { generation: usize, change: Change },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Event {
    Read,
    LoadLiteral,
    Move,
    Clear,
    Set,
    Write,
    FlushInstructions,
    FlushData,
    Drain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Boundary {
    Limit,
    OutsideWindow,
    Unsupported,
    UnknownRegister,
    ExpectedConstant,
    MissingRead,
    StaleRead,
    ReservedField,
    ProtectionControl,
    UnmodelledControl,
    UnverifiedEnvironment,
    NonzeroOperand,
}

/// Equality includes the operation order and the full symbolic relations.
/// The CLI only exposes aggregate counts and the first rejected operation class.
#[derive(PartialEq, Eq)]
pub(super) struct Report {
    events: Vec<Event>,
    accepted: Change,
    rejected: Option<Change>,
    boundary: Boundary,
}

impl Report {
    pub(super) fn record(&self, stop: &Stop, mut observe: impl FnMut(sky_core::trace::Event)) {
        use sky_core::trace::{Action, Stage};
        let mut pc = stop.pc;
        for event in &self.events {
            let action = match event {
                Event::Read => Action::ControlRead(1),
                Event::LoadLiteral => Action::Literal,
                Event::Move => Action::Compute,
                Event::Clear => Action::ClearBits,
                Event::Set => Action::SetBits,
                Event::Write => Action::ControlWrite(1),
                Event::FlushInstructions => Action::FlushInstructions,
                Event::FlushData => Action::FlushData,
                Event::Drain => Action::Drain,
            };
            observe(crate::machine::row(
                stop.steps,
                pc,
                Stage::Projected,
                action,
                None,
            ));
            pc = pc.wrapping_add(4);
        }
        let action = if self.rejected.is_some() {
            Action::ControlWrite(1)
        } else {
            Action::Stop
        };
        observe(crate::machine::row(
            stop.steps,
            pc,
            Stage::Rejected,
            action,
            None,
        ));
    }
}

impl fmt::Display for Report {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let count = |op| self.events.iter().filter(|&&e| e == op).count();
        write!(
            out,
            "abstract_steps={} reads_c1={} literals={} masks={} writes_c1={} sync={} stop={:?}",
            self.events.len(),
            count(Event::Read),
            count(Event::LoadLiteral),
            count(Event::Clear) + count(Event::Set),
            count(Event::Write),
            count(Event::FlushInstructions) + count(Event::FlushData) + count(Event::Drain),
            self.boundary
        )?;
        if let Some(change) = self.rejected {
            let forced = !change.keep;
            write!(
                out,
                " forced_zero={} forced_one={} preserved={} reserved_forced={} protection_forced={} cache_forced={} tcm_forced={}",
                (forced & !change.ones).count_ones(),
                change.ones.count_ones(),
                change.keep.count_ones(),
                (forced & !DOCUMENTED).count_ones(),
                (forced & PROTECTION).count_ones(),
                (forced & CACHES).count_ones(),
                (forced & LOCAL_MEMORY).count_ones(),
            )?;
        }
        Ok(())
    }
}

#[derive(Default)]
struct Registers {
    // All incoming general registers are deliberately unavailable here.
    values: [Option<Value>; 15],
    latest: Option<usize>,
}

impl Registers {
    fn get(&self, id: usize) -> Result<Value, Boundary> {
        self.values
            .get(id)
            .copied()
            .flatten()
            .ok_or(Boundary::UnknownRegister)
    }

    fn constant(&self, id: usize) -> Result<u32, Boundary> {
        match self.get(id)? {
            Value::Constant(v) => Ok(v),
            Value::Read { .. } => Err(Boundary::ExpectedConstant),
        }
    }

    fn read_origin(&self, id: usize) -> Result<(usize, Change), Boundary> {
        let Value::Read { generation, change } = self.get(id)? else {
            return Err(Boundary::MissingRead);
        };
        if self.latest != Some(generation) {
            return Err(Boundary::StaleRead);
        }
        Ok((generation, change))
    }
}

#[derive(Clone, Copy)]
enum Context {
    Unknown,
    // Synthetic witnesses only. No pending access, cache line or PC load.
    #[cfg(test)]
    Isolated,
}

impl Context {
    fn require_isolated(self) -> Result<(), Boundary> {
        match self {
            Self::Unknown => Err(Boundary::UnverifiedEnvironment),
            #[cfg(test)]
            Self::Isolated => Ok(()),
        }
    }
}

struct Probe {
    context: Context,
    registers: Registers,
    report: Report,
}

impl Probe {
    fn step(&mut self, image: &Image<'_>, pc: u32) -> Result<Event, Boundary> {
        let code = image.fetch(pc).map_err(|_| Boundary::OutsideWindow)?;
        let rd = ((code >> 12) & 15) as usize;
        let rn = ((code >> 16) & 15) as usize;
        if rd == 15 {
            return Err(Boundary::Unsupported);
        }
        let r = &mut self.registers;
        match code & WITHOUT_RD {
            READ_C1 => {
                let generation = self.report.events.len();
                r.latest = Some(generation);
                r.values[rd] = Some(Value::Read {
                    generation,
                    change: Change::IDENTITY,
                });
                Ok(Event::Read)
            }
            WRITE_C1 => {
                let (_, change) = r.read_origin(rd)?;
                if let Err(why) = change
                    .require_local_fields()
                    .and_then(|_| self.context.require_isolated())
                {
                    self.report.rejected = Some(change);
                    return Err(why);
                }
                self.report.accepted = self.report.accepted.then(change);
                r.latest = None;
                Ok(Event::Write)
            }
            op @ (FLUSH_I | FLUSH_D | DRAIN) => {
                // Deliberately stricter than the architectural drain operation.
                if r.constant(rd)? != 0 {
                    return Err(Boundary::NonzeroOperand);
                }
                self.context.require_isolated()?;
                Ok(match op {
                    FLUSH_I => Event::FlushInstructions,
                    FLUSH_D => Event::FlushData,
                    _ => Event::Drain,
                })
            }
            // LDR word, immediate offset from PC, no writeback, ARM state.
            _ if code & 0xff7f_0000 == 0xe51f_0000 => {
                let base = pc.checked_add(8).ok_or(Boundary::OutsideWindow)?;
                let offset = code & 0xfff;
                let address = if code & (1 << 23) != 0 {
                    base.checked_add(offset)
                } else {
                    base.checked_sub(offset)
                }
                .ok_or(Boundary::OutsideWindow)?;
                let value = image.fetch(address).map_err(|_| Boundary::OutsideWindow)?;
                r.values[rd] = Some(Value::Constant(value));
                Ok(Event::LoadLiteral)
            }
            _ if code & 0xffff_0000 == 0xe3a0_0000 => {
                r.values[rd] = Some(Value::Constant(immediate(code)));
                Ok(Event::Move)
            }
            _ => {
                // BIC with unshifted register or rotated immediate, ORR immediate.
                // No condition codes, shifts or updates to the flags are accepted.
                let (event, mask) = match code & 0xfff0_0000 {
                    0xe1c0_0000 if code & 0xff0 == 0 => {
                        (Event::Clear, r.constant((code & 15) as usize)?)
                    }
                    0xe3c0_0000 => (Event::Clear, immediate(code)),
                    0xe380_0000 => (Event::Set, immediate(code)),
                    _ => return Err(Boundary::Unsupported),
                };
                let (generation, change) = r.read_origin(rn)?;
                let transform = Change {
                    keep: !mask,
                    ones: if event == Event::Set { mask } else { 0 },
                };
                r.values[rd] = Some(Value::Read {
                    generation,
                    change: change.then(transform),
                });
                Ok(event)
            }
        }
    }
}

fn analyze(image: &Image<'_>, mut pc: u32, context: Context) -> Report {
    let mut probe = Probe {
        context,
        registers: Registers::default(),
        report: Report {
            events: Vec::with_capacity(LIMIT),
            accepted: Change::IDENTITY,
            rejected: None,
            boundary: Boundary::Limit,
        },
    };
    for _ in 0..LIMIT {
        match probe.step(image, pc) {
            Err(reason) => {
                probe.report.boundary = reason;
                break;
            }
            Ok(event) => probe.report.events.push(event),
        }
        let Some(next) = pc.checked_add(4) else {
            probe.report.boundary = Boundary::OutsideWindow;
            break;
        };
        pc = next;
    }
    probe.report
}

/// A straight-line projection, conditional on the read returning successfully.
/// No write or synchronization can be accepted in the cartridge context.
pub(super) fn observe(image: &Image<'_>, stop: &Stop) -> Result<Report, Fault> {
    if stop.cp_crn != 1 || image.fetch(stop.pc)? & WITHOUT_RD != READ_C1 {
        return Err(Fault::Unsupported);
    }
    let report = analyze(image, stop.pc, Context::Unknown);
    if report.events.first() != Some(&Event::Read) {
        return Err(Fault::Unsupported);
    }
    Ok(report)
}

#[cfg(test)]
mod tests;
