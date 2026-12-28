//! Independent ARM-state scalar predictions. Neither CPU decoder nor the
//! active RAM mapping provides instruction or literal data to this reader.
use super::*;

pub(super) struct Oracle {
    pub r: [u32; 16],
    pub status: u32,
    banks: [[u32; 2]; 3],
    pub control: u32,
    pub dtcm: u32,
    pub itcm: u32,
    pub stores: u32,
    pub coprocessor: u32,
    pub cycles: u64,
}

pub(super) fn word(cart: &Cartridge, addr: u32) -> Option<u32> {
    let arm = &cart.arm9;
    if !addr.is_multiple_of(4) || !arm.target.contains(&addr) {
        return None;
    }
    Some(crate::boot::word(
        &cart.bytes,
        arm.source.start + (addr - arm.target.start) as usize,
    ))
}

impl Oracle {
    pub fn new(entry: u32) -> Self {
        let mut r = [0; 16];
        r[12..].copy_from_slice(&[entry, 0x0300_2f7c, entry, entry]);
        Self {
            r,
            status: 31,
            banks: [[0, 0], [0x0300_3f80, 0], [0x0300_3fc0, 0]],
            control: 0x52078,
            dtcm: 0x0300_000a,
            itcm: 0x20,
            stores: 0,
            coprocessor: 0,
            cycles: 0,
        }
    }

    fn bank(&mut self, value: u32, flags: bool) -> Option<()> {
        let index = |mode| match mode {
            31 => Some(0),
            18 => Some(1),
            19 => Some(2),
            _ => None,
        };
        let old = index(self.status & 31)?;
        let new = index(value)?;
        self.banks[old].copy_from_slice(&self.r[13..15]);
        self.r[13..15].copy_from_slice(&self.banks[new]);
        self.status = if flags {
            value
        } else {
            (self.status & 0xf800_0000) | value
        };
        Some(())
    }

    // Only the direct boot profile. There are no hardware cache lines or
    // pending writes. Region and permission settings are register images.
    fn transfer(&mut self, key: [u8; 3], read: bool, reg: usize) -> Option<Access> {
        if reg >= 13 || self.status & 31 != 31 {
            return None;
        }
        let v = self.r[reg];
        match (self.coprocessor, key, read) {
            (0 | 20, [1, 0, 0], true) => self.r[reg] = self.control,
            (1, [1, 0, 0], false) if v == self.control - (1 << 16) - (1 << 18) => self.control = v,
            (2, [7, 5, 0], false) | (3, [7, 6, 0], false) | (4, [7, 10, 4], false) if v == 0 => {}
            (n @ 5..=12, [6, i, 0], false) if u32::from(i) == n - 5 => {}
            (13, [9, 1, 1], false) if v == 32 => self.itcm = v,
            (14, [9, 1, 0], false) if v & 0x3fff == 10 && v >> 24 == 2 => self.dtcm = v,
            (15, [2, 0, 1], false)
            | (16, [2, 0, 0], false)
            | (17, [3, 0, 0], false)
            | (18, [5, 0, 3], false)
            | (19, [5, 0, 2], false) => {}
            (21, [1, 0, 0], false)
                if v == (self.control | (1 << 18) | (1 << 16) | (1 << 14) | (1 << 12) | 5) =>
            {
                self.control = v
            }
            _ => return None,
        }
        self.coprocessor += 1;
        Some(Access::Cp(key, read, self.r[reg]))
    }

    pub fn step(&mut self, cart: &Cartridge, line: u32) -> Option<Access> {
        let pc = self.r[15];
        let op = word(cart, pc)?;
        let rd = ((op >> 12) & 15) as usize;
        let rn = ((op >> 16) & 15) as usize;
        let rm = (op & 15) as usize;
        let mut access = Access::None;
        let mut cost = 1;
        let mut next = pc.checked_add(4)?;
        let zero = self.status & (1 << 30) != 0;
        let take = match op >> 28 {
            0 => zero,
            1 => !zero,
            11 => (self.status >> 31) != (self.status >> 28 & 1),
            14 => true,
            _ => return None,
        };
        if op >> 25 & 7 == 5 {
            if take {
                if op & (1 << 24) != 0 {
                    self.r[14] = next;
                }
                let delta = i64::from(op & 0xff_ffff) - i64::from(op & 0x80_0000 != 0) * 0x100_0000;
                next = u32::try_from(i64::from(pc) + 8 + delta * 4).ok()?;
                cost = 3;
            }
        } else if op == 0xe12f_ff1e {
            next = self.r[14];
            if next & 3 != 0 {
                return None;
            }
            cost = 3;
        } else if op & 0xffff_fff0 == 0xe121_f000 || op & 0xffff_fff0 == 0xe12f_f000 {
            self.bank(self.r[rm], op & (1 << 19) != 0)?;
        } else if op & 0xffe0_0f10 == 0xee00_0f10 {
            access = self.transfer(
                [rn as u8, rm as u8, (op >> 5 & 7) as u8],
                op & (1 << 20) != 0,
                rd,
            )?;
            cost = 3;
        } else if op >> 16 == 0xe59f && rd < 15 {
            let at = pc + 8 + (op & 4095);
            self.r[rd] = word(cart, at)?;
            access = Access::Read(at, 4, self.r[rd]);
            cost = 3;
        } else if op >> 20 == 0xe58 && rd < 15 && rn < 15 {
            let at = self.r[rn].checked_add(op & 4095)?;
            if at != IME || self.r[rd] & 1 != 0 {
                return None;
            }
            access = Access::Write(at, self.r[rd]);
            cost = 2;
        } else if op & 0xfff0_00f0 == 0xe1d0_00b0 && rd < 15 && rn < 15 {
            let at = self.r[rn].checked_add((op >> 4 & 240) | (op & 15))?;
            if at != VCOUNT {
                return None;
            }
            self.r[rd] = line;
            access = Access::Read(at, 2, line);
            cost = 3;
        } else if op >> 20 == 0xe8a && rn < 15 && (op & 0xffff).count_ones() == 1 {
            let reg = op.trailing_zeros() as usize;
            let at = self.r[rn];
            if reg >= 15
                || reg == rn
                || self.r[reg] != 0
                || self.control & (1 << 16) == 0
                || self.stores >= 4096
                || at != (self.dtcm & !0x3fff) + 4 * self.stores
            {
                return None;
            }
            access = Access::Write(at, 0);
            self.r[rn] += 4;
            self.stores += 1;
            cost = 2;
        } else if op >> 26 == 0x38 && rd < 15 && rn < 15 {
            let a = self.r[rn];
            let b = if op & (1 << 25) != 0 {
                (op & 255).rotate_right(2 * (op >> 8 & 15))
            } else if op & 0xff0 == 0 && rm < 15 {
                self.r[rm]
            } else {
                return None;
            };
            match op >> 20 & 31 {
                4 => self.r[rd] = a.wrapping_sub(b),
                8 => self.r[rd] = a.wrapping_add(b),
                17 if rd == 0 && op & 0xf00 == 0 => {
                    self.status = (self.status & 0x3fff_ffff)
                        | ((a & b) & 0x8000_0000)
                        | (u32::from(a & b == 0) << 30);
                }
                21 if rd == 0 => {
                    let diff = i64::from(a as i32) - i64::from(b as i32);
                    self.status = (self.status & 0x0fff_ffff)
                        | ((diff as u32) & 0x8000_0000)
                        | (u32::from(a == b) << 30)
                        | (u32::from(a >= b) << 29)
                        | (u32::from(i32::try_from(diff).is_err()) << 28);
                }
                24 => self.r[rd] = a | b,
                26 if rn == 0 => self.r[rd] = b,
                28 => self.r[rd] = a & !b,
                _ => return None,
            }
        } else {
            return None;
        }
        self.r[15] = next;
        self.cycles += cost;
        Some(access)
    }
}
