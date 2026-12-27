//! Ordered, in-memory execution observations. No guest opcodes, register
//! dumps or output codec. The caller owns storage and the choice to observe.
pub mod witness;

pub const VERSION: u16 = 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Unit {
    RetiredInstructions,
    SyntheticTick,
    BusClock,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Actor {
    Arm9,
    Arm7,
    Scheduler,
    Peer,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Arm,
    Thumb,
    External,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    Retired,
    External,
    Waiting,
    Projected,
    Rejected,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Compute,
    Branch(u32),
    Read { address: u32, width: u8 },
    Write { address: u32, width: u8 },
    ReadWrite,
    Replace,
    Raise,
    Take,
    ControlRead(u8),
    ControlWrite(u8),
    Literal,
    ClearBits,
    SetBits,
    FlushInstructions,
    FlushData,
    Drain,
    Stop,
}

/// 'generation' identifies the fetched instruction, not the resident code
/// after retirement. For a replacement event it identifies the new mapping.
/// 'sample' is optional in-memory evidence (e.g. observed VCOUNT or IME).
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Event {
    pub at: u64,
    pub actor: Actor,
    pub mode: Mode,
    pub pc: u32,
    pub generation: u64,
    pub stage: Stage,
    pub action: Action,
    pub sample: Option<u32>,
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub retired: u64,
    pub reads: u64,
    pub writes: u64,
    pub external: u64,
    pub waits: u64,
    pub projected: u64,
    pub rejected: u64,
}

impl Counts {
    pub fn record(&mut self, row: &Event) {
        match row.stage {
            Stage::Retired => self.retired += 1,
            Stage::External => self.external += 1,
            Stage::Waiting => self.waits += 1,
            Stage::Projected => self.projected += 1,
            Stage::Rejected => self.rejected += 1,
        }
        if matches!(row.stage, Stage::Retired | Stage::External) {
            self.reads += u64::from(matches!(
                row.action,
                Action::Read { .. } | Action::ReadWrite
            ));
            self.writes += u64::from(matches!(
                row.action,
                Action::Write { .. } | Action::ReadWrite
            ));
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cause {
    Version,
    Unit,
    Duplicate,
    Reversed,
    Unfinished,
    StaleGeneration,
    Actor,
    Mode,
    Position,
    Deadline,
    Generation,
    Stage,
    Action,
    Sample,
    Truncated,
    Extra,
    Empty,
}

/// Zero-based first discrepancy. No input data is included in diagnostics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Difference {
    pub index: usize,
    pub cause: Cause,
}

#[derive(Clone, Copy)]
pub struct Trace<'a> {
    pub version: u16,
    pub unit: Unit,
    pub rows: &'a [Event],
}

impl<'a> Trace<'a> {
    pub fn new(unit: Unit, rows: &'a [Event]) -> Self {
        Self {
            version: VERSION,
            unit,
            rows,
        }
    }

    pub fn compare(self, candidate: Self) -> Result<(), Difference> {
        use Cause::*;
        let a = self.rows;
        let b = candidate.rows;
        let fail = |index, cause| Err(Difference { index, cause });
        if self.version != VERSION || candidate.version != VERSION {
            return fail(0, Version);
        }
        if self.unit != candidate.unit {
            return fail(0, Unit);
        }
        if a.is_empty() {
            return fail(0, Empty);
        }
        let index = a
            .iter()
            .zip(b)
            .position(|(x, y)| x != y)
            .unwrap_or(a.len().min(b.len()));
        if index == a.len() && index == b.len() {
            return Ok(());
        }
        if index == b.len() {
            return fail(index, Truncated);
        }
        let observed = b[index];
        if index > 0
            && b[index - 1] == observed
            && b.len() > a.len()
            && (index == a.len() || b.get(index + 1) == a.get(index))
        {
            return fail(index, Duplicate);
        }
        if index == a.len() {
            return fail(index, Extra);
        }
        let expected = a[index];
        let cause = if a.get(index + 1) == Some(&observed) && b.get(index + 1) == Some(&expected) {
            Reversed
        } else if expected.actor != observed.actor {
            Actor
        } else if expected.mode != observed.mode {
            Mode
        } else if expected.pc != observed.pc {
            Position
        } else if expected.stage == self::Stage::Retired && observed.stage != self::Stage::Retired {
            Unfinished
        } else if observed.generation < expected.generation {
            StaleGeneration
        } else if observed.generation != expected.generation {
            Generation
        } else if observed.at != expected.at {
            Deadline
        } else if observed.stage != expected.stage {
            Stage
        } else if observed.action != expected.action {
            Action
        } else {
            Sample
        };
        fail(index, cause)
    }
}

/// Conformance vector shared by the entry and boundary readers. Every
/// mutation leaves the final observation unchanged.
pub fn verify_reader(read: impl Fn(&[Event], &[Event]) -> Result<(), Difference>) -> bool {
    let first = Event {
        at: 1,
        actor: Actor::Arm9,
        mode: Mode::Arm,
        pc: 0x1000,
        generation: 1,
        stage: Stage::Retired,
        action: Action::Compute,
        sample: None,
    };
    let mut rows = [first; 6];
    rows[1] = Event {
        at: 2,
        pc: 0x1004,
        action: Action::Write {
            address: 16,
            width: 4,
        },
        ..first
    };
    rows[2] = Event {
        at: 2,
        actor: Actor::Peer,
        mode: Mode::External,
        pc: 0,
        stage: Stage::External,
        action: Action::ReadWrite,
        ..first
    };
    rows[3] = Event {
        actor: Actor::Scheduler,
        generation: 2,
        action: Action::Replace,
        ..rows[2]
    };
    rows[4] = Event {
        pc: 0x2000,
        at: 3,
        mode: Mode::Thumb,
        generation: 2,
        ..first
    };
    rows[5] = Event {
        pc: 0x2002,
        at: 4,
        action: Action::Branch(0x1008),
        ..rows[4]
    };
    let mut double = [first; 7];
    double[..2].copy_from_slice(&rows[..2]);
    double[2..].copy_from_slice(&rows[1..]);
    let mut reversed = rows;
    reversed.swap(2, 3);
    let mut unfinished = rows;
    unfinished[1].stage = Stage::Waiting;
    let mut stale = rows;
    stale[4].generation = 1;
    read(&rows, &rows).is_ok()
        && [
            (&double[..], 2, Cause::Duplicate),
            (&reversed[..], 2, Cause::Reversed),
            (&unfinished[..], 1, Cause::Unfinished),
            (&stale[..], 4, Cause::StaleGeneration),
        ]
        .into_iter()
        .all(|(mutant, index, cause)| read(&rows, mutant) == Err(Difference { index, cause }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_units_and_all_four_mutants() {
        for unit in [
            Unit::SyntheticTick,
            Unit::RetiredInstructions,
            Unit::BusClock,
        ] {
            assert!(verify_reader(
                |a, b| Trace::new(unit, a).compare(Trace::new(unit, b))
            ));
        }
    }

    #[test]
    fn faults_report_only_the_first_row_and_reject_incompatible_units() {
        let base = Event {
            at: 1,
            actor: Actor::Arm9,
            mode: Mode::Arm,
            pc: 0x8000,
            generation: 3,
            stage: Stage::Retired,
            action: Action::Read {
                address: 0,
                width: 4,
            },
            sample: Some(0),
        };
        let rows = [base; 3];
        let expected = Trace::new(Unit::BusClock, &rows);
        for (row, cause) in [
            (
                Event {
                    actor: Actor::Arm7,
                    ..base
                },
                Cause::Actor,
            ),
            (
                Event {
                    mode: Mode::Thumb,
                    ..base
                },
                Cause::Mode,
            ),
            (Event { pc: 3, ..base }, Cause::Position),
            (Event { at: 2, ..base }, Cause::Deadline),
            (
                Event {
                    generation: 4,
                    ..base
                },
                Cause::Generation,
            ),
            (
                Event {
                    action: Action::Read {
                        address: 0,
                        width: 2,
                    },
                    ..base
                },
                Cause::Action,
            ),
            (
                Event {
                    sample: None,
                    ..base
                },
                Cause::Sample,
            ),
        ] {
            let mutant = [base, row, Event { at: 99, ..base }];
            assert_eq!(
                expected.compare(Trace::new(Unit::BusClock, &mutant)),
                Err(Difference { index: 1, cause })
            );
        }
        let mut candidate = expected;
        candidate.version = 5;
        assert_eq!(
            expected.compare(candidate).unwrap_err().cause,
            Cause::Version
        );
        candidate = Trace::new(Unit::RetiredInstructions, &rows);
        assert_eq!(expected.compare(candidate).unwrap_err().cause, Cause::Unit);
        candidate = Trace::new(Unit::BusClock, &rows[..2]);
        assert_eq!(
            expected.compare(candidate),
            Err(Difference {
                index: 2,
                cause: Cause::Truncated
            })
        );
        let empty = Trace::new(Unit::BusClock, &[]);
        assert_eq!(empty.compare(empty).unwrap_err().cause, Cause::Empty);
    }
}
