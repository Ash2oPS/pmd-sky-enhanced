use super::alu::shift;
use super::*;

impl<const NINE: bool> Cpu<NINE> {
    #[inline]
    pub(super) fn word<B: Bus>(bus: &mut B, addr: u32) -> u32 {
        bus.read32(addr & !3).rotate_right((addr & 3) * 8)
    }

    #[inline]
    pub(super) fn half<B: Bus>(bus: &mut B, addr: u32, signed: bool) -> u32 {
        if !NINE && addr & 1 != 0 {
            if signed {
                return bus.read8(addr) as i8 as i32 as u32;
            }
            return u32::from(bus.read16(addr & !1)).rotate_right(8);
        }
        let value = bus.read16(addr & !1);
        if signed {
            value as i16 as i32 as u32
        } else {
            u32::from(value)
        }
    }

    pub(super) fn swap<B: Bus>(&mut self, bus: &mut B, op: u32) -> Cycles {
        let rn = ((op >> 16) & 15) as usize;
        let rd = ((op >> 12) & 15) as usize;
        let rm = (op & 15) as usize;
        if [rn, rd, rm].contains(&PC) {
            return Err(Reason::Unpredictable);
        }
        let addr = self.r[rn];
        let value = self.r[rm];
        self.r[rd] = if op & (1 << 22) != 0 {
            let previous = bus.read8(addr);
            bus.write8(addr, value as u8);
            u32::from(previous)
        } else {
            let previous = Self::word(bus, addr);
            bus.write32(addr & !3, value);
            previous
        };
        Ok(4)
    }

    #[inline]
    pub(super) fn single<B: Bus>(&mut self, bus: &mut B, op: u32, pc: u32, extra: bool) -> Cycles {
        let rn = ((op >> 16) & 15) as usize;
        let rd = ((op >> 12) & 15) as usize;
        let pre = op & (1 << 24) != 0;
        let up = op & (1 << 23) != 0;
        let bit22 = op & (1 << 22) != 0;
        let writeback = !pre || op & (1 << 21) != 0;
        let load = op & (1 << 20) != 0;
        let kind = (op >> 5) & 3;
        let pair = extra && !load && kind >= 2;
        if (writeback && rn == PC) || (pair && (rd >= 14 || rd & 1 != 0)) {
            return Err(Reason::Unpredictable);
        }
        if pair && !NINE {
            return Err(Reason::Undefined);
        }
        let offset = if extra {
            if bit22 {
                (op & 15) | ((op >> 4) & 0xf0)
            } else {
                if op & 0xf00 != 0 || op & 15 == 15 {
                    return Err(Reason::Undefined);
                }
                self.r[(op & 15) as usize]
            }
        } else if op & (1 << 25) != 0 {
            if op & 16 != 0 || op & 15 == 15 {
                return Err(Reason::Undefined);
            }
            shift(
                self.r[(op & 15) as usize],
                kind,
                (op >> 7) & 31,
                false,
                self.carry(),
            )
            .0
        } else {
            op & 0xfff
        };
        let base = self.operand(rn, pc);
        let end = if up {
            base.wrapping_add(offset)
        } else {
            base.wrapping_sub(offset)
        };
        let addr = if pre { end } else { base };
        if pair {
            let addr = addr & !3;
            if kind == 2 {
                self.r[rd] = bus.read32(addr);
                self.r[rd + 1] = bus.read32(addr.wrapping_add(4));
            } else {
                bus.write32(addr, self.r[rd]);
                bus.write32(addr.wrapping_add(4), self.r[rd + 1]);
            }
            if writeback {
                self.r[rn] = end;
            }
            return Ok(4);
        }
        if load {
            let value = if extra {
                if kind == 2 {
                    bus.read8(addr) as i8 as i32 as u32
                } else {
                    Self::half(bus, addr, kind == 3)
                }
            } else if bit22 {
                u32::from(bus.read8(addr))
            } else {
                Self::word(bus, addr)
            };
            if writeback && rn != rd {
                self.r[rn] = end;
            }
            if rd == PC {
                self.load_pc(value);
                return Ok(5);
            }
            self.r[rd] = value;
            Ok(3)
        } else {
            let value = self.operand(rd, pc.wrapping_add(4));
            if extra {
                bus.write16(addr & !1, value as u16);
            } else if bit22 {
                bus.write8(addr, value as u8);
            } else {
                bus.write32(addr & !3, value);
            }
            if writeback {
                self.r[rn] = end;
            }
            Ok(2)
        }
    }

    fn user_reg(&mut self, reg: usize) -> &mut u32 {
        let mode = self.cpsr & 31;
        match reg {
            8..=12 if mode == 0x11 => &mut self.fiq[reg - 8],
            SP if !matches!(mode, USER | SYSTEM) => &mut self.banks[0].sp,
            LR if !matches!(mode, USER | SYSTEM) => &mut self.banks[0].lr,
            _ => &mut self.r[reg],
        }
    }

    /// The Thumb decoder supplies the equivalent P/U/S/W/L/Rn fields.
    /// Memory accesses are always in increasing address order. Writeback
    /// uses the pre-transfer base including its original low address bits.
    pub(super) fn multiple<B: Bus>(
        &mut self,
        bus: &mut B,
        op: u32,
        pc: u32,
        thumb: bool,
    ) -> Cycles {
        let rn = ((op >> 16) & 15) as usize;
        if rn == PC {
            return Err(Reason::Unpredictable);
        }
        let pre = op & (1 << 24) != 0;
        let up = op & (1 << 23) != 0;
        let special = op & (1 << 22) != 0;
        let writeback = op & (1 << 21) != 0;
        let load = op & (1 << 20) != 0;
        let mut list = op & 0xffff;
        let base = self.r[rn];
        let count = list.count_ones();
        let delta = if list == 0 { 64 } else { 4 * count };
        if list == 0 && !NINE {
            list = 1 << PC;
        }
        let end = if up {
            base.wrapping_add(delta)
        } else {
            base.wrapping_sub(delta)
        };
        let mut addr = (if up { base } else { end }) & !3;
        if pre == up {
            addr = addr.wrapping_add(4);
        }
        let returns = special && load && list & (1 << PC) != 0;
        let restore = if returns {
            Some(self.return_psr()?)
        } else {
            None
        };
        let user = special && !returns;
        let in_list = list & (1 << rn) != 0;
        let base_first = list.trailing_zeros() as usize == rn;
        let ldm_writes_base = !in_list || (NINE && !thumb && (count == 1 || list >> (rn + 1) != 0));
        let mut target = None;
        while list != 0 {
            let reg = list.trailing_zeros() as usize;
            list &= list - 1;
            if load {
                let value = bus.read32(addr);
                if reg == PC {
                    target = Some(value)
                } else if user {
                    *self.user_reg(reg) = value;
                } else {
                    self.r[reg] = value;
                }
            } else {
                let value = if reg == PC {
                    pc.wrapping_add(if thumb { 2 } else { 4 })
                } else if !NINE && writeback && rn == reg && !base_first {
                    end
                } else if user {
                    *self.user_reg(reg)
                } else {
                    self.r[reg]
                };
                bus.write32(addr, value);
            }
            addr = addr.wrapping_add(4);
        }
        if writeback && (!load || ldm_writes_base) {
            self.r[rn] = end;
        }
        if let Some(value) = target {
            if let Some(saved) = restore {
                self.set_cpsr(saved);
                self.branch(value);
            } else {
                self.load_pc(value);
            }
        }
        Ok(1 + count + u32::from(load) + 2 * u32::from(target.is_some()))
    }
}
