use super::alu::shift;
use super::*;

impl<const NINE: bool> Cpu<NINE> {
    #[inline]
    pub(super) fn exec_thumb<B: Bus>(&mut self, bus: &mut B, op: u32, pc: u32) -> Cycles {
        let rd = (op & 7) as usize;
        let rs = ((op >> 3) & 7) as usize;
        let high = ((op >> 8) & 7) as usize;
        let imm = op & 255;
        match op >> 11 {
            0..=2 => {
                let (value, carry) =
                    shift(self.r[rs], op >> 11, (op >> 6) & 31, false, self.carry());
                self.logical(value, carry);
                self.r[rd] = value;
            }
            3 => {
                let nn = (op >> 6) & 7;
                let b = if op & 1024 != 0 {
                    nn
                } else {
                    self.r[nn as usize]
                };
                self.r[rd] = if op & 512 != 0 {
                    self.sum(self.r[rs], !b, true, true)
                } else {
                    self.sum(self.r[rs], b, false, true)
                };
            }
            4 => {
                self.r[high] = imm;
                self.nz(imm);
            }
            5 => {
                self.sum(self.r[high], !imm, true, true);
            }
            6 => {
                self.r[high] = self.sum(self.r[high], imm, false, true);
            }
            7 => {
                self.r[high] = self.sum(self.r[high], !imm, true, true);
            }
            8 if op & 1024 == 0 => return Ok(self.thumb_alu(rd, rs, (op >> 6) & 15)),
            8 => {
                let dest = rd | ((op as usize >> 4) & 8);
                let source = ((op >> 3) & 15) as usize;
                let b = self.operand(source, pc);
                match (op >> 8) & 3 {
                    1 => {
                        self.sum(self.operand(dest, pc), !b, true, true);
                    }
                    3 => {
                        if op & 128 != 0 {
                            if !NINE {
                                return Err(Reason::Undefined);
                            }
                            if source == PC {
                                return Err(Reason::Unpredictable);
                            }
                            self.r[LR] = self.r[PC] | 1;
                        }
                        self.exchange(b);
                        return Ok(3);
                    }
                    kind => {
                        let value = if kind == 0 {
                            self.operand(dest, pc).wrapping_add(b)
                        } else {
                            b
                        };
                        if dest == PC {
                            self.branch(value);
                            return Ok(3);
                        }
                        self.r[dest] = value;
                    }
                }
            }
            9 => {
                self.r[high] = bus.read32((pc & !3).wrapping_add(imm * 4));
                return Ok(3);
            }
            10..=17 => {
                // Kind is the three-bit register-offset transfer operation.
                let (kind, offset) = match op >> 12 {
                    5 => ((op >> 9) & 7, self.r[((op >> 6) & 7) as usize]),
                    6 => ((op >> 9) & 4, (op >> 4) & 124),
                    7 => (2 | ((op >> 9) & 4), (op >> 6) & 31),
                    _ => (1 | ((op >> 9) & 4), (op >> 5) & 62),
                };
                let addr = self.r[rs].wrapping_add(offset);
                match kind {
                    0 => bus.write32(addr & !3, self.r[rd]),
                    1 => bus.write16(addr & !1, self.r[rd] as u16),
                    2 => bus.write8(addr, self.r[rd] as u8),
                    3 => self.r[rd] = bus.read8(addr) as i8 as i32 as u32,
                    4 => self.r[rd] = Self::word(bus, addr),
                    5 => self.r[rd] = Self::half(bus, addr, false),
                    6 => self.r[rd] = u32::from(bus.read8(addr)),
                    _ => self.r[rd] = Self::half(bus, addr, true),
                }
                return Ok(if kind < 3 { 2 } else { 3 });
            }
            18 | 19 => {
                let addr = self.r[SP].wrapping_add(imm * 4);
                if op & 2048 != 0 {
                    self.r[high] = Self::word(bus, addr);
                    return Ok(3);
                }
                bus.write32(addr & !3, self.r[high]);
                return Ok(2);
            }
            20 | 21 => {
                let base = if op & 2048 == 0 { pc & !3 } else { self.r[SP] };
                self.r[high] = base.wrapping_add(imm * 4);
            }
            22 | 23 if op & 0xff00 == 0xb000 => {
                let offset = (op & 127) * 4;
                self.r[SP] = if op & 128 != 0 {
                    self.r[SP].wrapping_sub(offset)
                } else {
                    self.r[SP].wrapping_add(offset)
                };
            }
            22 | 23 if op & 0xf600 == 0xb400 => {
                let pop = op & 2048 != 0;
                let mut fields = if pop { 0x00bd_0000 } else { 0x012d_0000 };
                if op & 256 != 0 {
                    fields |= 1 << if pop { PC } else { LR };
                }
                return self.multiple(bus, fields | imm, pc, true);
            }
            23 if NINE && op & 0xff00 == 0xbe00 => return Err(Reason::Breakpoint),
            24 | 25 => {
                let fields = 0x00a0_0000 | ((high as u32) << 16) | ((op & 2048) << 9);
                return self.multiple(bus, fields | imm, pc, true);
            }
            26 | 27 => {
                let cond = (op >> 8) & 15;
                if cond == 15 {
                    return self.firmware(bus, imm as u8);
                }
                if cond == 14 {
                    return Err(Reason::Undefined);
                }
                if self.passes(cond) {
                    self.r[PC] = pc.wrapping_add_signed((imm as i8 as i32) * 2);
                    return Ok(3);
                }
            }
            28 => {
                self.r[PC] = pc.wrapping_add(((op << 21) as i32 >> 20) as u32);
                return Ok(3);
            }
            30 => self.r[LR] = pc.wrapping_add(((op << 21) as i32 >> 9) as u32),
            29 | 31 => {
                if op & 4096 == 0 {
                    if !NINE || op & 1 != 0 {
                        return Err(Reason::Undefined);
                    }
                    self.cpsr &= !T;
                }
                let target = self.r[LR].wrapping_add((op & 2047) * 2);
                self.r[LR] = self.r[PC] | 1;
                self.branch(target);
                return Ok(3);
            }
            _ => return Err(Reason::Undefined),
        }
        Ok(1)
    }

    #[inline]
    fn thumb_alu(&mut self, rd: usize, rs: usize, kind: u32) -> u32 {
        let a = self.r[rd];
        let b = self.r[rs];
        let value = match kind {
            0 => a & b,
            1 => a ^ b,
            2..=4 | 7 => {
                let shift_type = if kind == 7 { 3 } else { kind - 2 };
                let (value, carry) = shift(a, shift_type, b & 255, true, self.carry());
                self.logical(value, carry);
                self.r[rd] = value;
                return 2;
            }
            5 => self.sum(a, b, self.carry(), true),
            6 => self.sum(a, !b, self.carry(), true),
            8 => {
                self.nz(a & b);
                return 1;
            }
            9 => self.sum(0, !b, true, true),
            10 => {
                self.sum(a, !b, true, true);
                return 1;
            }
            11 => {
                self.sum(a, b, false, true);
                return 1;
            }
            12 => a | b,
            13 => a.wrapping_mul(b),
            14 => a & !b,
            _ => !b,
        };
        if !matches!(kind, 5 | 6 | 9) {
            self.nz(value);
        }
        self.r[rd] = value;
        if kind == 13 { 4 } else { 1 }
    }
}
