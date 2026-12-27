use super::*;

impl<const NINE: bool> Cpu<NINE> {
    #[inline]
    pub(super) fn exec_arm<B: Bus>(&mut self, bus: &mut B, op: u32, pc: u32) -> Cycles {
        let condition = op >> 28;
        if condition == 15 && NINE {
            if (op >> 25) & 7 == 5 {
                // BLX immediate: H is the second lowest target bit.
                let disp = ((op << 8) as i32 >> 6) as u32 | ((op >> 23) & 2);
                self.r[LR] = self.r[PC];
                self.exchange(pc.wrapping_add(disp) | 1);
                return Ok(3);
            }
            if op & 0x0d70_f000 == 0x0550_f000 && (op & (1 << 25) == 0 || op & 16 == 0) {
                // PLD is a cache hint and must not read an MMIO register.
                return Ok(1);
            }
            return Err(Reason::Undefined);
        }
        if condition != 14 && !self.passes(condition) {
            return Ok(1);
        }
        match (op >> 25) & 7 {
            0 | 1 => {
                if op & (1 << 25) == 0 && op & 0x90 == 0x90 {
                    if op & 0x60 != 0 {
                        return self.single(bus, op, pc, true);
                    }
                    if op & 0x0fc0_00f0 == 0x0000_0090 || op & 0x0f80_00f0 == 0x0080_0090 {
                        return self.multiply(op);
                    }
                    if op & 0x0fb0_0ff0 == 0x0100_0090 {
                        return self.swap(bus, op);
                    }
                    return Err(Reason::Undefined);
                }
                if op & 0x0190_0000 == 0x0100_0000 {
                    return self.special(op, pc);
                }
                self.alu(op, pc)
            }
            2 | 3 => self.single(bus, op, pc, false),
            4 => self.multiple(bus, op, pc, false),
            5 => {
                if op & (1 << 24) != 0 {
                    self.r[LR] = self.r[PC];
                }
                self.r[PC] = pc.wrapping_add(((op << 8) as i32 >> 6) as u32);
                Ok(3)
            }
            7 if op & (1 << 24) != 0 => self.firmware(bus, (op >> 16) as u8),
            7 if NINE && op & 0x00e0_0f10 == 0x0000_0f10 && self.cpsr & 31 != USER => {
                let crn = ((op >> 16) & 15) as u8;
                let crm = (op & 15) as u8;
                let op2 = ((op >> 5) & 7) as u8;
                let rd = ((op >> 12) & 15) as usize;
                if op & (1 << 20) != 0 {
                    let value = bus.cp_read(crn, crm, op2);
                    if rd == PC {
                        self.cpsr = (self.cpsr & !NZCV) | (value & NZCV);
                    } else {
                        self.r[rd] = value;
                    }
                } else {
                    bus.cp_write(crn, crm, op2, self.operand(rd, pc.wrapping_add(4)));
                    if matches!((crn, crm, op2), (7, 0, 4) | (15, 8, 2)) {
                        self.halted = true;
                    }
                }
                Ok(3)
            }
            _ => Err(Reason::Coprocessor),
        }
    }

    fn special(&mut self, op: u32, pc: u32) -> Cycles {
        let rd = ((op >> 12) & 15) as usize;
        let rm = (op & 15) as usize;
        let saved = op & (1 << 22) != 0;
        if op & 0x0fff_ffd0 == 0x012f_ff10 {
            let link = op & 32 != 0;
            if link && !NINE {
                return Err(Reason::Undefined);
            }
            let target = self.operand(rm, pc);
            if link {
                self.r[LR] = self.r[PC];
            }
            self.exchange(target);
            return Ok(3);
        }
        if op & 0x0fbf_0fff == 0x010f_0000 {
            if rd == PC {
                return Err(Reason::Unpredictable);
            }
            self.r[rd] = if saved {
                self.spsr().ok_or(Reason::BadMode)?
            } else {
                self.cpsr
            };
            return Ok(1);
        }
        if op & 0x0fb0_fff0 == 0x0120_f000 || op & 0x0fb0_f000 == 0x0320_f000 {
            let value = if op & (1 << 25) != 0 {
                (op & 255).rotate_right((op >> 7) & 30)
            } else if rm == PC {
                return Err(Reason::Unpredictable);
            } else {
                self.r[rm]
            };
            let flags = if NINE { NZCV | Q } else { NZCV };
            let mut mask = if op & (1 << 19) != 0 { flags } else { 0 };
            if op & (1 << 16) != 0 && self.cpsr & 31 != USER {
                // Only an exception return or an interworking branch changes T.
                mask |= if saved { 0xff } else { 0xff & !T };
            }
            if saved {
                let index = bank(self.cpsr).filter(|n| *n != 0).ok_or(Reason::BadMode)?;
                let dest = &mut self.banks[index].spsr;
                *dest = (*dest & !mask) | (value & mask);
            } else if !self.set_cpsr((self.cpsr & !mask) | (value & mask)) {
                return Err(Reason::BadMode);
            }
            return Ok(1);
        }
        if NINE {
            if op & 0x0fff_0ff0 == 0x016f_0f10 {
                if rd == PC || rm == PC {
                    return Err(Reason::Unpredictable);
                }
                self.r[rd] = self.r[rm].leading_zeros();
                return Ok(1);
            }
            if op & 0x0f90_0ff0 == 0x0100_0050 {
                return self.saturating(op);
            }
            if op & 0x0f90_0090 == 0x0100_0080 {
                return self.signed_multiply(op);
            }
            if op & 0x0ff0_00f0 == 0x0120_0070 {
                return Err(Reason::Breakpoint);
            }
        }
        Err(Reason::Undefined)
    }
}
