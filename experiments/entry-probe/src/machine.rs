//! Deliberately small ARM-state model. No host memory, BIOS, system calls or
//! hardware writes. Uninitialized registers stay unknown until a valid write.
use sky_core::trace::{Action, Actor, Event, Mode, Stage};
use std::fmt;

pub const LINES: u32 = 263;
const IME: u32 = 0x0400_0208;
const VCOUNT: u32 = 0x0400_0006;
const MAX_STEPS: u32 = 12_000;
pub type Result<T> = std::result::Result<T, Fault>;

#[derive(Debug, PartialEq, Eq)]
pub enum Fault {
    Unmapped,
    UndefinedRegister,
    UndefinedFlag,
    Unsupported,
    VideoInput,
    Limit,
    Inconsistent,
}
impl fmt::Display for Fault {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "entry probe stopped: {self:?}")
    }
}
impl std::error::Error for Fault {}

pub struct Image<'a> {
    pub start: u32,
    pub window: &'a [u8],
}

impl Image<'_> {
    pub(super) fn fetch(&self, pc: u32) -> Result<u32> {
        if !pc.is_multiple_of(4) {
            return Err(Fault::Unmapped);
        }
        let index = pc.checked_sub(self.start).ok_or(Fault::Unmapped)? as usize;
        let bytes = self
            .window
            .get(index..)
            .and_then(|v| v.first_chunk::<4>())
            .ok_or(Fault::Unmapped)?;
        Ok(u32::from_le_bytes(*bytes))
    }
}

#[derive(Default)]
struct Registers {
    values: [Option<u32>; 15],
    zero: Option<bool>,
}
impl Registers {
    fn read(&self, id: usize) -> Result<u32> {
        self.values
            .get(id)
            .copied()
            .flatten()
            .ok_or(Fault::UndefinedRegister)
    }
    fn set(&mut self, id: usize, value: u32) -> Result<()> {
        *self.values.get_mut(id).ok_or(Fault::Unsupported)? = Some(value);
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Stop {
    pub pc: u32,
    pub link: Option<u32>,
    pub steps: u32,
    pub reads: u32,
    pub writes: u32,
    pub irq_enabled: Option<bool>,
    pub cp_crn: u32,
}

pub(super) fn immediate(code: u32) -> u32 {
    (code & 255).rotate_right(((code >> 8) & 15) * 2)
}

fn branch(pc: u32, code: u32) -> u32 {
    let displacement = ((code << 8) as i32) >> 6;
    pc.wrapping_add(8).wrapping_add_signed(displacement)
}

/// Polls are a controlled environment input, not a conversion to DS bus cycles.
/// The first CP15 read is an explicit observation boundary and is never retired.
pub fn run(image: &Image<'_>, video: impl FnMut(u32) -> u32) -> Result<Stop> {
    run_observed(image, video, |_| {})
}

pub(super) fn row(steps: u32, pc: u32, stage: Stage, action: Action, sample: Option<u32>) -> Event {
    Event {
        at: u64::from(steps),
        actor: Actor::Arm9,
        mode: Mode::Arm,
        pc,
        generation: 1,
        stage,
        action,
        sample,
    }
}

/// The instruction window is immutable for the lifetime of a run. Rejected
/// instructions and waiting observations do not advance the retirement count.
pub fn run_observed(
    image: &Image<'_>,
    mut video: impl FnMut(u32) -> u32,
    mut observe: impl FnMut(Event),
) -> Result<Stop> {
    let mut r = Registers::default();
    let mut pc = image.start;
    let (mut reads, mut writes, mut irq) = (0, 0, None);
    let mut steps = 0;
    let result = (|| {
        while steps < MAX_STEPS {
            let code = image.fetch(pc)?;
            let condition = match code >> 28 {
                0 => r.zero.ok_or(Fault::UndefinedFlag)?,
                1 => !r.zero.ok_or(Fault::UndefinedFlag)?,
                14 => true,
                _ => return Err(Fault::Unsupported),
            };
            let rn = ((code >> 16) & 15) as usize;
            let rd = ((code >> 12) & 15) as usize;
            let next = pc.wrapping_add(4);
            if code & 0x0e00_0000 == 0x0a00_0000 {
                let at = pc;
                if condition {
                    if code & (1 << 24) != 0 {
                        r.set(14, next)?;
                    }
                    pc = branch(pc, code);
                } else {
                    pc = next;
                }
                steps += 1;
                observe(row(steps, at, Stage::Retired, Action::Branch(pc), None));
                if pc <= at && code >> 28 != 14 {
                    observe(row(steps, at, Stage::Waiting, Action::Branch(pc), None));
                }
                continue;
            }
            // The narrow model only implements predication for direct branches.
            if code >> 28 != 14 {
                return Err(Fault::Unsupported);
            }
            let mut action = Action::Compute;
            let mut sample = None;
            match code & 0x0ff0_0000 {
                0x03a0_0000 if rn == 0 => r.set(rd, immediate(code))?,
                0x0350_0000 if rd == 0 => r.zero = Some(r.read(rn)? == immediate(code)),
                0x0580_0000 => {
                    let address = r.read(rn)?.wrapping_add(code & 0xfff);
                    if address != IME {
                        return Err(Fault::Unmapped);
                    }
                    let mask = r.read(rd)? & 1;
                    irq = Some(mask != 0);
                    action = Action::Write {
                        address: IME,
                        width: 4,
                    };
                    sample = Some(mask);
                    writes += 1;
                }
                0x01d0_0000 if code & 0xf0 == 0xb0 => {
                    let offset = (code >> 4) & 0xf0 | code & 15;
                    if r.read(rn)?.wrapping_add(offset) != VCOUNT {
                        return Err(Fault::Unmapped);
                    }
                    let value = video(reads);
                    if value >= LINES {
                        return Err(Fault::VideoInput);
                    }
                    r.set(rd, value)?;
                    action = Action::Read {
                        address: VCOUNT,
                        width: 2,
                    };
                    sample = Some(value);
                    reads += 1;
                }
                _ if code & 0x0f10_0f10 == 0x0e10_0f10 => {
                    observe(row(
                        steps,
                        pc,
                        Stage::Waiting,
                        Action::ControlRead(rn as u8),
                        None,
                    ));
                    return Ok(Stop {
                        pc,
                        link: r.values[14],
                        steps,
                        reads,
                        writes,
                        irq_enabled: irq,
                        cp_crn: rn as u32,
                    });
                }
                _ => return Err(Fault::Unsupported),
            }
            steps += 1;
            observe(row(steps, pc, Stage::Retired, action, sample));
            pc = next;
        }
        Err(Fault::Limit)
    })();
    if result.is_err() {
        observe(row(steps, pc, Stage::Rejected, Action::Stop, None));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bytes(words: &[u32]) -> Vec<u8> {
        words.iter().flat_map(|w| w.to_le_bytes()).collect()
    }
    fn test_run(words: &[u32]) -> Result<Stop> {
        run(
            &Image {
                start: 0x1000,
                window: &bytes(words),
            },
            |_| 3,
        )
    }

    #[test]
    fn rotate_and_sign_extension_are_arm_relative_to_pc_plus_eight() {
        assert_eq!(immediate(0x0000_0112), 0x8000_0004);
        assert_eq!(branch(0x1000, 2), 0x1010);
        assert_eq!(branch(0x1000, 0x00ff_fffd), 0xffc);
        assert_eq!(branch(0xffff_fffc, 0), 4);
    }

    #[test]
    fn call_sets_link_but_coprocessor_is_not_executed() {
        let result = test_run(&[0xeb00_0000, 0, 0xee12_4f10]).unwrap();
        assert_eq!(
            result,
            Stop {
                pc: 0x1008,
                link: Some(0x1004),
                steps: 1,
                reads: 0,
                writes: 0,
                irq_enabled: None,
                cp_crn: 2
            }
        );
    }

    #[test]
    fn invalid_inputs_cannot_escape_the_window_or_invent_state() {
        assert_eq!(test_run(&[]), Err(Fault::Unmapped));
        assert_eq!(test_run(&[0xeaff_fffd]), Err(Fault::Unmapped));
        assert_eq!(test_run(&[0x0a00_0000]), Err(Fault::UndefinedFlag));
        assert_eq!(test_run(&[0xe355_0000]), Err(Fault::UndefinedRegister));
        assert_eq!(test_run(&[0xe3a0_f002]), Err(Fault::Unsupported));
        assert_eq!(test_run(&[0xefff_ffff]), Err(Fault::Unsupported));
        assert_eq!(test_run(&[0xeaff_fffe]), Err(Fault::Limit));
        assert_eq!(test_run(&[0xe3a0_7002, 0xe587_7208]), Err(Fault::Unmapped));
    }
}
