//! Integer ARM946E-S / ARM7TDMI interpreter. All memory and firmware effects
//! are provided by the caller. The PC always names the next instruction at
//! public boundaries. Returned costs are estimates in local processor cycles.

#[path = "cpu/alu.rs"]
mod alu;
#[path = "cpu/arm.rs"]
mod arm;
#[path = "cpu/memory.rs"]
mod memory;
#[cfg(test)]
#[path = "cpu/tests.rs"]
mod tests;
#[path = "cpu/thumb.rs"]
mod thumb;
#[path = "cpu/translate.rs"]
pub mod translate;

/// Little-endian guest bus. The CPU aligns physical accesses. A rejected
/// firmware call must not publish bus effects. No host instruction is invoked.
pub trait Bus {
    fn read8(&mut self, addr: u32) -> u8;
    fn read16(&mut self, addr: u32) -> u16;
    fn read32(&mut self, addr: u32) -> u32;
    fn write8(&mut self, addr: u32, value: u8);
    fn write16(&mut self, addr: u32, value: u16);
    fn write32(&mut self, addr: u32, value: u32);
    fn cp_read(&mut self, crn: u8, crm: u8, op2: u8) -> u32;
    fn cp_write(&mut self, crn: u8, crm: u8, op2: u8, value: u32);
    fn swi(&mut self, n: u8, r: &mut [u32; 16]) -> bool;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Fault {
    pub pc: u32,
    pub opcode: u32,
    pub reason: Reason,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reason {
    Undefined,
    Unpredictable,
    Coprocessor,
    Breakpoint,
    SoftwareInterrupt(u8),
    BadMode,
    MisalignedPc,
}

type Cycles = Result<u32, Reason>;
const N: u32 = 1 << 31;
const Z: u32 = 1 << 30;
const C: u32 = 1 << 29;
const V: u32 = 1 << 28;
const Q: u32 = 1 << 27;
const NZCV: u32 = N | Z | C | V;
const I: u32 = 1 << 7;
const T: u32 = 1 << 5;
const PC: usize = 15;
const LR: usize = 14;
const SP: usize = 13;
const USER: u32 = 0x10;
const IRQ: u32 = 0x12;
const SYSTEM: u32 = 0x1f;

#[derive(Default, Debug)]
struct Bank {
    sp: u32,
    lr: u32,
    spsr: u32,
}

fn bank(mode: u32) -> Option<usize> {
    match mode & 31 {
        USER | SYSTEM => Some(0),
        0x11 => Some(1),
        IRQ => Some(2),
        0x13 => Some(3),
        0x17 => Some(4),
        0x1b => Some(5),
        _ => None,
    }
}

#[derive(Debug)]
pub struct Cpu<const NINE: bool> {
    pub r: [u32; 16],
    /// For mode changes use `set_cpsr` to preserve the banked registers.
    pub cpsr: u32,
    pub halted: bool,
    banks: [Bank; 6],
    // Inactive side of the R8-R12 swap between FIQ and all other modes.
    fiq: [u32; 5],
}

impl<const NINE: bool> Cpu<NINE> {
    pub fn new(entry: u32, sp: u32, irq_sp: u32, svc_sp: u32) -> Self {
        let mut cpu = Self {
            r: [0; 16],
            cpsr: SYSTEM,
            halted: false,
            banks: Default::default(),
            fiq: [0; 5],
        };
        cpu.r[PC] = entry;
        cpu.r[SP] = sp;
        cpu.banks[2].sp = irq_sp;
        cpu.banks[3].sp = svc_sp;
        cpu
    }

    #[inline]
    pub fn thumb(&self) -> bool {
        self.cpsr & T != 0
    }

    pub fn spsr(&self) -> Option<u32> {
        let idx = bank(self.cpsr)?;
        (idx != 0).then_some(self.banks[idx].spsr)
    }

    /// Reject unknown modes without modifying any register.
    pub fn set_cpsr(&mut self, value: u32) -> bool {
        let (Some(old), Some(new)) = (bank(self.cpsr), bank(value)) else {
            return false;
        };
        if old != new {
            if old == 1 || new == 1 {
                self.fiq.swap_with_slice(&mut self.r[8..13]);
            }
            self.banks[old].sp = self.r[SP];
            self.banks[old].lr = self.r[LR];
            self.r[SP] = self.banks[new].sp;
            self.r[LR] = self.banks[new].lr;
        }
        self.cpsr = value;
        true
    }

    /// Called only on an asserted interrupt line, between instructions.
    pub fn irq(&mut self) {
        self.halted = false;
        let old = self.cpsr;
        if old & I != 0 || !self.set_cpsr((old & !(31 | T)) | IRQ | I) {
            return;
        }
        self.banks[2].spsr = old;
        self.r[LR] = self.r[PC].wrapping_add(4);
        self.r[PC] = if NINE { 0xffff_0018 } else { 0x18 };
    }

    #[inline]
    fn branch(&mut self, addr: u32) {
        self.r[PC] = addr & if self.thumb() { !1 } else { !3 };
    }

    #[inline]
    fn exchange(&mut self, addr: u32) {
        self.cpsr = (self.cpsr & !T) | ((addr & 1) << 5);
        self.branch(addr);
    }

    #[inline]
    fn load_pc(&mut self, addr: u32) {
        if NINE {
            self.exchange(addr);
        } else {
            self.branch(addr);
        }
    }

    fn return_psr(&self) -> Result<u32, Reason> {
        self.spsr()
            .filter(|v| bank(*v).is_some())
            .ok_or(Reason::BadMode)
    }

    #[inline]
    fn operand(&self, reg: usize, visible_pc: u32) -> u32 {
        if reg == PC { visible_pc } else { self.r[reg] }
    }

    fn firmware<B: Bus>(&mut self, bus: &mut B, n: u8) -> Cycles {
        let mut next = self.r;
        if !bus.swi(n, &mut next) {
            return Err(Reason::SoftwareInterrupt(n));
        }
        self.r = next;
        Ok(3)
    }

    #[inline]
    pub fn step<B: Bus>(&mut self, bus: &mut B) -> Result<u32, Fault> {
        if self.halted {
            return Ok(1);
        }
        let pc = self.r[PC];
        if pc & if self.thumb() { 1 } else { 3 } != 0 {
            return Err(Fault {
                pc,
                opcode: 0,
                reason: Reason::MisalignedPc,
            });
        }
        let opcode = if self.thumb() {
            u32::from(bus.read16(pc))
        } else {
            bus.read32(pc)
        };
        self.step_decoded(bus, opcode)
    }

    /// Execute a previously fetched instruction at `r[15]`. The caller must
    /// guard the code identity, instruction set and event deadline before use.
    /// A Thumb opcode is zero-extended. No fetch is performed in this path.
    #[inline]
    pub fn step_decoded<B: Bus>(&mut self, bus: &mut B, opcode: u32) -> Result<u32, Fault> {
        if self.halted {
            return Ok(1);
        }
        let pc = self.r[PC];
        let result = if self.thumb() {
            if pc & 1 != 0 {
                Err(Reason::MisalignedPc)
            } else if opcode > 0xffff {
                Err(Reason::Undefined)
            } else {
                self.r[PC] = pc.wrapping_add(2);
                self.exec_thumb(bus, opcode, pc.wrapping_add(4))
            }
        } else if pc & 3 != 0 {
            Err(Reason::MisalignedPc)
        } else {
            self.r[PC] = pc.wrapping_add(4);
            self.exec_arm(bus, opcode, pc.wrapping_add(8))
        };
        result.map_err(|reason| {
            self.r[PC] = pc;
            Fault { pc, opcode, reason }
        })
    }
}
