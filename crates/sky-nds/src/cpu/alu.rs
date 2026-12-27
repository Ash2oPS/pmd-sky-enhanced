use super::*;

/// Shifts by immediate zero have special meanings. Register shifts use the
/// low byte of Rs and a zero shift preserves both value and carry.
#[inline]
pub(super) fn shift(x: u32, kind: u32, count: u32, by_reg: bool, carry: bool) -> (u32, bool) {
    if count == 0 {
        return match (by_reg, kind) {
            (true, _) | (_, 0) => (x, carry),
            (_, 1) => (0, x & N != 0),
            (_, 2) => ((x as i32 >> 31) as u32, x & N != 0),
            _ => ((x >> 1) | ((carry as u32) << 31), x & 1 != 0),
        };
    }
    match kind {
        0 if count < 32 => (x << count, (x >> (32 - count)) & 1 != 0),
        0 => (0, count == 32 && x & 1 != 0),
        1 if count < 32 => (x >> count, (x >> (count - 1)) & 1 != 0),
        1 => (0, count == 32 && x & N != 0),
        2 => (
            (x as i32 >> count.min(31)) as u32,
            (x >> (count - 1).min(31)) & 1 != 0,
        ),
        _ => {
            let r = x.rotate_right(count);
            (r, r & N != 0)
        }
    }
}

impl<const NINE: bool> Cpu<NINE> {
    #[inline]
    pub(super) fn carry(&self) -> bool {
        self.cpsr & C != 0
    }

    #[inline]
    pub(super) fn passes(&self, cond: u32) -> bool {
        let f = self.cpsr;
        let equal_signs = (f ^ (f << 3)) & N == 0;
        let ok = match cond >> 1 {
            0 => f & Z != 0,
            1 => f & C != 0,
            2 => f & N != 0,
            3 => f & V != 0,
            4 => f & (Z | C) == C,
            5 => equal_signs,
            6 => f & Z == 0 && equal_signs,
            _ => true,
        };
        ok ^ (cond & 1 != 0)
    }

    #[inline]
    pub(super) fn nz(&mut self, value: u32) {
        self.cpsr = (self.cpsr & !(N | Z)) | (value & N) | (((value == 0) as u32) << 30);
    }

    #[inline]
    pub(super) fn logical(&mut self, value: u32, carry: bool) {
        self.nz(value);
        self.cpsr = (self.cpsr & !C) | ((carry as u32) << 29);
    }

    /// Subtraction uses a + !b + carry. The sign of !b selects the correct
    /// overflow rule, including the case where the incoming carry is clear.
    #[inline]
    pub(super) fn sum(&mut self, a: u32, b: u32, carry: bool, set: bool) -> u32 {
        let sum = a as u64 + b as u64 + carry as u64;
        let value = sum as u32;
        if set {
            self.cpsr = (self.cpsr & !NZCV)
                | (value & N)
                | (((value == 0) as u32) << 30)
                | ((sum >> 32) as u32) << 29
                | ((!(a ^ b) & (a ^ value) & N) >> 3);
        }
        value
    }

    #[inline]
    pub(super) fn alu(&mut self, op: u32, visible_pc: u32) -> Cycles {
        let rn = ((op >> 16) & 15) as usize;
        let rd = ((op >> 12) & 15) as usize;
        let kind = (op >> 21) & 15;
        let test = (8..12).contains(&kind);
        let write_flags = op & (1 << 20) != 0;
        let immediate = op & (1 << 25) != 0;
        let by_reg = !immediate && op & 16 != 0;
        let pc = visible_pc.wrapping_add((by_reg as u32) * 4);
        let a = self.operand(rn, pc);
        let (b, shift_carry) = if immediate {
            let rotation = (op >> 7) & 30;
            let value = (op & 255).rotate_right(rotation);
            (
                value,
                if rotation == 0 {
                    self.carry()
                } else {
                    value & N != 0
                },
            )
        } else {
            let count = if by_reg {
                let rs = ((op >> 8) & 15) as usize;
                if rs == PC {
                    return Err(Reason::Unpredictable);
                }
                self.r[rs] & 255
            } else {
                (op >> 7) & 31
            };
            shift(
                self.operand((op & 15) as usize, pc),
                (op >> 5) & 3,
                count,
                by_reg,
                self.carry(),
            )
        };
        let set = write_flags && (test || rd != PC);
        let result = match kind {
            0 | 8 => a & b,
            1 | 9 => a ^ b,
            2 | 10 => self.sum(a, !b, true, set),
            3 => self.sum(b, !a, true, set),
            4 | 11 => self.sum(a, b, false, set),
            5 => self.sum(a, b, self.carry(), set),
            6 => self.sum(a, !b, self.carry(), set),
            7 => self.sum(b, !a, self.carry(), set),
            12 => a | b,
            13 => b,
            14 => a & !b,
            _ => !b,
        };
        if set && matches!(kind, 0 | 1 | 8 | 9 | 12..=15) {
            self.logical(result, shift_carry);
        }
        let cost = 1 + u32::from(by_reg);
        if test {
            return Ok(cost);
        }
        if rd != PC {
            self.r[rd] = result;
            return Ok(cost);
        }
        if write_flags {
            let saved = self.return_psr()?;
            self.set_cpsr(saved);
        }
        self.branch(result);
        Ok(cost + 2)
    }

    pub(super) fn multiply(&mut self, op: u32) -> Cycles {
        let rm = (op & 15) as usize;
        let rs = ((op >> 8) & 15) as usize;
        let lo = ((op >> 12) & 15) as usize;
        let hi = ((op >> 16) & 15) as usize;
        if [rm, rs, lo, hi].contains(&PC) {
            return Err(Reason::Unpredictable);
        }
        let a = self.r[rm];
        let b = self.r[rs];
        let accumulate = op & (1 << 21) != 0;
        let set = op & (1 << 20) != 0;
        let wide = op & (1 << 23) != 0;
        if wide {
            if lo == hi {
                return Err(Reason::Unpredictable);
            }
            let mut product = if op & (1 << 22) != 0 {
                ((a as i32 as i64) * (b as i32 as i64)) as u64
            } else {
                (a as u64) * (b as u64)
            };
            if accumulate {
                product = product.wrapping_add((self.r[hi] as u64) << 32 | self.r[lo] as u64);
            }
            self.r[lo] = product as u32;
            self.r[hi] = (product >> 32) as u32;
            if set {
                self.cpsr =
                    (self.cpsr & !(N | Z)) | (self.r[hi] & N) | (((product == 0) as u32) << 30);
            }
        } else {
            let mut product = a.wrapping_mul(b);
            if accumulate {
                product = product.wrapping_add(self.r[lo]);
            }
            self.r[hi] = product;
            if set {
                self.nz(product);
            }
        }
        Ok(3 + u32::from(accumulate) + u32::from(wide))
    }

    pub(super) fn signed_multiply(&mut self, op: u32) -> Cycles {
        let rm = (op & 15) as usize;
        let rs = ((op >> 8) & 15) as usize;
        let acc = ((op >> 12) & 15) as usize;
        let rd = ((op >> 16) & 15) as usize;
        let kind = (op >> 21) & 3;
        let x = op & 32 != 0;
        if [rm, rs, acc, rd].contains(&PC) || (kind == 2 && rd == acc) {
            return Err(Reason::Unpredictable);
        }
        let half = |v: u32, high: bool| (if high { v >> 16 } else { v }) as i16 as i32;
        let a = self.r[rm];
        let b = half(self.r[rs], op & 64 != 0);
        let product = if kind == 1 {
            ((a as i32 as i64 * b as i64) >> 16) as i32
        } else {
            half(a, x) * b
        };
        if kind == 2 {
            let pair = (self.r[rd] as u64) << 32 | self.r[acc] as u64;
            let result = pair.wrapping_add_signed(product as i64);
            self.r[acc] = result as u32;
            self.r[rd] = (result >> 32) as u32;
        } else if kind == 3 || (kind == 1 && x) {
            self.r[rd] = product as u32;
        } else {
            let (result, overflow) = product.overflowing_add(self.r[acc] as i32);
            if overflow {
                self.cpsr |= Q;
            }
            self.r[rd] = result as u32;
        }
        Ok(2 + u32::from(kind == 2))
    }

    pub(super) fn saturating(&mut self, op: u32) -> Cycles {
        let rm = (op & 15) as usize;
        let rn = ((op >> 16) & 15) as usize;
        let rd = ((op >> 12) & 15) as usize;
        if [rm, rn, rd].contains(&PC) {
            return Err(Reason::Unpredictable);
        }
        let mut clip = |wide: i64| {
            let v = wide.clamp(i32::MIN as i64, i32::MAX as i64);
            if v != wide {
                self.cpsr |= Q;
            }
            v
        };
        let a = self.r[rm] as i32 as i64;
        let mut b = self.r[rn] as i32 as i64;
        if op & (1 << 22) != 0 {
            b = clip(2 * b);
        }
        self.r[rd] = clip(if op & (1 << 21) != 0 { a - b } else { a + b }) as u32;
        Ok(1)
    }
}
