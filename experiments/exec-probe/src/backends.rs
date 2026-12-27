//! The reference uses widened arithmetic. Generated Rust uses overflow
//! intrinsics, and generated C uses independent unsigned bit identities.
use crate::isa::{C, Condition, Instruction, MAX_BATCH, N, Op, RAM_WORDS, V, Z};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct State {
    pub regs: [u32; 8],
    pub flags: u32,
    pub ram: [u32; RAM_WORDS],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Fault {
    Address(u32),
    Batch,
    InvalidBank,
    StaleEntry,
    Unsupported(usize),
}

pub fn interpret(state: &mut State, instructions: &[Instruction], count: u32) -> Result<(), Fault> {
    for _ in 0..count {
        for &Instruction {
            condition,
            op,
            reg,
            base,
            imm,
        } in instructions
        {
            let execute = match condition {
                Condition::Always => true,
                Condition::NonZero => state.flags & Z == 0,
                Condition::Carry => state.flags & C != 0,
                Condition::NoCarry => state.flags & C == 0,
                Condition::Overflow => state.flags & V != 0,
            };
            if !execute {
                continue;
            }
            let left = state.regs[base];
            match op {
                Op::AddFlags | Op::SubFlags => {
                    let right = if op == Op::AddFlags {
                        i64::from(imm)
                    } else {
                        -i64::from(imm)
                    };
                    let wide = i64::from(left) + right;
                    let signed = i64::from(left as i32) + right;
                    let carry = if op == Op::AddFlags {
                        wide > i64::from(u32::MAX)
                    } else {
                        wide >= 0
                    };
                    let result = wide as u32;
                    state.regs[reg] = result;
                    state.flags = (result & N)
                        | (u32::from(result == 0) * Z)
                        | (u32::from(carry) * C)
                        | (u32::from(i32::try_from(signed).is_err()) * V);
                }
                Op::Load | Op::Store => {
                    let addr = left.wrapping_add(imm);
                    if !addr.is_multiple_of(4) {
                        return Err(Fault::Address(addr));
                    }
                    let word = state
                        .ram
                        .get_mut((addr / 4) as usize)
                        .ok_or(Fault::Address(addr))?;
                    if op == Op::Load {
                        state.regs[reg] = *word
                    } else {
                        *word = state.regs[reg]
                    }
                }
            }
        }
    }
    Ok(())
}

pub mod generated {
    use super::{C, Fault, N, RAM_WORDS, State, V, Z};

    fn flags(value: u32, carry: bool, overflow: bool) -> u32 {
        (value & N)
            | (((value == 0) as u32) << 30)
            | ((carry as u32) << 29)
            | ((overflow as u32) << 28)
    }

    fn add(s: &mut State, reg: usize, base: usize, imm: u32) {
        let left = s.regs[base];
        let (result, carry) = left.overflowing_add(imm);
        let (_, overflow) = (left as i32).overflowing_add(imm as i32);
        s.regs[reg] = result;
        s.flags = flags(result, carry, overflow);
    }

    fn sub(s: &mut State, reg: usize, base: usize, imm: u32) {
        let left = s.regs[base];
        let (result, borrow) = left.overflowing_sub(imm);
        let (_, overflow) = (left as i32).overflowing_sub(imm as i32);
        s.regs[reg] = result;
        s.flags = flags(result, !borrow, overflow);
    }

    fn index(s: &State, base: usize, offset: u32) -> Result<usize, Fault> {
        let addr = s.regs[base].wrapping_add(offset);
        if addr & 3 != 0 || addr >= (RAM_WORDS * 4) as u32 {
            Err(Fault::Address(addr))
        } else {
            Ok((addr >> 2) as usize)
        }
    }

    fn load(s: &mut State, reg: usize, base: usize, offset: u32) -> Result<(), Fault> {
        s.regs[reg] = s.ram[index(s, base, offset)?];
        Ok(())
    }

    fn store(s: &mut State, reg: usize, base: usize, offset: u32) -> Result<(), Fault> {
        let i = index(s, base, offset)?;
        s.ram[i] = s.regs[reg];
        Ok(())
    }

    include!(concat!(env!("OUT_DIR"), "/blocks.rs"));
}

#[allow(unsafe_code)]
pub mod native {
    use super::{Fault, RAM_WORDS, State};
    use std::mem::{align_of, offset_of, size_of};

    const _: () = {
        assert!(offset_of!(State, flags) == 32);
        assert!(offset_of!(State, ram) == 36);
        assert!(size_of::<State>() == 36 + 4 * RAM_WORDS);
        assert!(align_of::<State>() == 4);
    };

    // SAFETY: Both signatures match the C11 definitions in this package.
    // probe_control takes and returns only a value. It has no side effects.
    unsafe extern "C" {
        fn probe_run(state: *mut State, bank: u32, count: u32, bad_address: *mut u32) -> u32;
        safe fn probe_control(value: u32) -> u32;
    }

    pub fn control(value: u32) -> u32 {
        probe_control(value)
    }

    pub fn run(state: &mut State, bank: usize, count: u32) -> Result<(), Fault> {
        let bank = u32::try_from(bank).map_err(|_| Fault::InvalidBank)?;
        let mut bad_address = 0;
        // SAFETY: Both pointers are valid, aligned, exclusive and disjoint
        // until return. The C implementation retains neither pointer, checks
        // RAM indices, bank and batch, and never unwinds or calls Rust.
        match unsafe { probe_run(state, bank, count, &mut bad_address) } {
            0 => Ok(()),
            1 => Err(Fault::Address(bad_address)),
            2 => Err(Fault::Batch),
            3 => Err(Fault::InvalidBank),
            status => panic!("unexpected C status {status}"),
        }
    }
}

pub fn validate_count(count: u32) -> Result<(), Fault> {
    if (1..=MAX_BATCH).contains(&count) {
        Ok(())
    } else {
        Err(Fault::Batch)
    }
}
