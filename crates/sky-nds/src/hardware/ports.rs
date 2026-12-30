#[cfg(test)]
use super::Effect;
use super::Hardware;
use crate::cpu::Bus;

pub(crate) struct Port<'a, const NINE: bool>(pub &'a mut Hardware);

impl<const NINE: bool> crate::cpu::translate::CodeBus for Port<'_, NINE> {
    type Stamp = crate::memory::Stamp;
    fn watch(&mut self, pc: u32) -> Option<Self::Stamp> {
        self.0.mem.watch::<NINE>(pc)
    }
    #[inline]
    fn valid(&self, s: Self::Stamp) -> bool {
        self.0.mem.valid(s)
    }
    fn fetch_code(&self, pc: u32, width: u8) -> Option<u32> {
        if NINE
            && width == 4
            && (self.0.arm9_boundary.is_some_and(|stop| stop(pc))
                || (self.0.families.is_some() && crate::families::boundary(pc)))
        {
            return None;
        }
        let i = self.0.mem.offset::<NINE>(pc, true, false)?;
        match width {
            2 if pc & 1 == 0 => Some(self.0.mem.load::<2>(i)),
            4 if pc & 3 == 0 => Some(self.0.mem.load::<4>(i)),
            _ => None,
        }
    }
    #[inline]
    fn event_pending(&self) -> bool {
        let p = usize::from(!NINE);
        self.0.sleep[p]
            || self.0.delay[p] != 0
            || self.0.fault.is_some()
            || (self.0.master[p] && self.0.irq_mask[p] & self.0.irq_flags[p] != 0)
    }
}

impl<const NINE: bool> Bus for Port<'_, NINE> {
    #[inline]
    fn read8(&mut self, a: u32) -> u8 {
        self.0.read::<NINE, 1>(a, false) as u8
    }
    #[inline]
    fn read16(&mut self, a: u32) -> u16 {
        self.0.read::<NINE, 2>(a, false) as u16
    }
    #[inline]
    fn read32(&mut self, a: u32) -> u32 {
        self.0.read::<NINE, 4>(a, false)
    }
    #[inline]
    fn write8(&mut self, a: u32, v: u8) {
        self.0.write::<NINE, 1>(a, v as u32, false)
    }
    #[inline]
    fn write16(&mut self, a: u32, v: u16) {
        self.0.write::<NINE, 2>(a, v as u32, false)
    }
    #[inline]
    fn write32(&mut self, a: u32, v: u32) {
        self.0.write::<NINE, 4>(a, v, false)
    }
    fn cp_read(&mut self, crn: u8, crm: u8, op: u8) -> u32 {
        let hw = &mut self.0;
        let value = match (crn, crm, op) {
            (1, 0, 0) => hw.mem.control,
            (9, 1, 0) => hw.mem.dtcm,
            (9, 1, 1) => hw.mem.itcm,
            _ => hw.cp[(crn as usize * 128) + (crm as usize * 8) + op as usize],
        };
        #[cfg(test)]
        hw.observe(
            usize::from(!NINE),
            Effect::Control {
                key: [crn, crm, op],
                value,
                write: false,
            },
        );
        value
    }
    fn cp_write(&mut self, crn: u8, crm: u8, op: u8, v: u32) {
        let hw = &mut self.0;
        #[cfg(test)]
        hw.observe(
            usize::from(!NINE),
            Effect::Control {
                key: [crn, crm, op],
                value: v,
                write: true,
            },
        );
        match (crn, crm, op) {
            (1, 0, 0) => {
                hw.mem.control = (v & 0x000ff085) | 0x78;
                hw.mem.remap();
            }
            (9, 1, 0) => {
                hw.mem.dtcm = v & 0xffff_f03e;
                hw.mem.remap();
            }
            (9, 1, 1) => {
                hw.mem.itcm = v & 0x3e;
                hw.mem.remap();
            }
            (0 | 7, _, _) => {}
            _ => hw.cp[(crn as usize * 128) + (crm as usize * 8) + op as usize] = v,
        }
    }
    fn swi(&mut self, n: u8, r: &mut [u32; 16]) -> bool {
        #[cfg(test)]
        let input = r[0];
        let accepted = self.0.bios::<NINE>(n, r);
        #[cfg(test)]
        self.0.observe(
            usize::from(!NINE),
            Effect::Service {
                number: n,
                input,
                output: r[0],
                delay: self.0.delay[usize::from(!NINE)],
                accepted,
            },
        );
        accepted
    }
}

impl Hardware {
    #[inline]
    pub(crate) fn read<const NINE: bool, const W: usize>(&mut self, a: u32, dma: bool) -> u32 {
        let a = a & !(W as u32 - 1);
        if let Some(i) = self.mem.offset::<NINE>(a, false, dma) {
            let value = self.mem.load::<W>(i);
            #[cfg(test)]
            self.observe(
                usize::from(!NINE),
                Effect::Data {
                    address: a,
                    backing: Some(i as u32),
                    width: W as u8,
                    value,
                    write: false,
                    dma,
                },
            );
            return value;
        }
        let p = usize::from(!NINE);
        let x = match a {
            0x04000000..=0x04001fff => self.in_reg::<NINE, W>(a as usize & 0x1fff),
            0x04100000 => self.receive(p),
            0x04100010 => self.read_card(p),
            0x04800000..=0x0480ffff if !NINE => {
                let at = a as usize & 0x7fff;
                let mut x = 0;
                for i in 0..W {
                    x |= u32::from(self.wifi[at + i]) << (i * 8);
                }
                x
            }
            0x05000000..=0x07ffffff => {
                let mut x = 0;
                for i in 0..W {
                    x |= u32::from(self.video.read8(NINE, a + i as u32)) << (8 * i);
                }
                #[cfg(test)]
                self.observe(
                    p,
                    Effect::Data {
                        address: a,
                        backing: None,
                        width: W as u8,
                        value: x,
                        write: false,
                        dma,
                    },
                );
                return x;
            }
            0x08000000..=0x0affffff => u32::MAX,
            _ => 0,
        };
        let result = x & (u32::MAX >> (32 - W * 8));
        #[cfg(test)]
        self.observe(
            p,
            Effect::Data {
                address: a,
                backing: None,
                width: W as u8,
                value: result,
                write: false,
                dma,
            },
        );
        if self.diag_limit != 0 {
            self.record(p, a, result, W, false);
        }
        result
    }

    #[inline]
    pub(crate) fn write<const NINE: bool, const W: usize>(&mut self, a: u32, v: u32, dma: bool) {
        let a = a & !(W as u32 - 1);
        if let Some(i) = self.mem.offset::<NINE>(a, false, dma) {
            #[cfg(test)]
            self.observe(
                usize::from(!NINE),
                Effect::Data {
                    address: a,
                    backing: Some(i as u32),
                    width: W as u8,
                    value: v,
                    write: true,
                    dma,
                },
            );
            self.mem.store::<W>(i, v);
            return;
        }
        let p = usize::from(!NINE);
        #[cfg(test)]
        self.observe(
            p,
            Effect::Data {
                address: a,
                backing: None,
                width: W as u8,
                value: v,
                write: true,
                dma,
            },
        );
        if self.diag_limit != 0 && a < 0x05000000 {
            self.record(p, a, v, W, true);
        }
        match a {
            0x04000000..=0x04001fff => self.out_reg::<NINE, W>(a as usize & 0x1fff, v),
            0x04800000..=0x0480ffff if !NINE => {
                let at = a as usize & 0x7fff;
                self.wifi[at..at + W].copy_from_slice(&v.to_le_bytes()[..W]);
            }
            0x05000000..=0x07ffffff if !NINE || W != 1 => {
                for i in 0..W {
                    self.video.write8(NINE, a + i as u32, (v >> (8 * i)) as u8);
                }
            }
            _ => {}
        }
    }
    fn in_reg<const NINE: bool, const W: usize>(&mut self, off: usize) -> u32 {
        let p = usize::from(!NINE);
        let group = off & !3;
        let r = &self.io[p];
        let word = match group {
            0x100..=0x10c => {
                (r.w(group) & 0xffff0000) | u32::from(self.timers[p][(group - 0x100) >> 2].count)
            }
            0x138 if !NINE => self.spi.rtc_read() as u32,
            0x214 => self.irq_flags[p],
            0x240 if !NINE => self.video.vramstat() as u32 | ((self.mem.share as u32) << 8),
            0x600 if NINE => (r.w(group) & 0xc0000000) | self.video.gx_read(group),
            0x604..=0x6a0 if NINE => self.video.gx_read(group),
            0x400..=0x4fc if !NINE && group & 15 != 0 => 0,
            _ => r.w(group),
        };
        word >> ((off & 3) * 8)
    }

    fn out_reg<const NINE: bool, const W: usize>(&mut self, off: usize, v: u32) {
        let p = usize::from(!NINE);
        let group = off & !3;
        let shift = (off & 3) * 8;
        let mask = (u32::MAX >> (32 - W * 8)) << shift;
        let value = (v << shift) & mask;
        let old = self.io[p].w(group);
        let x = (old & !mask) | value;
        let next = match group {
            4 => (old & 0xffff0007) | (x & 0xfff8),
            // TM0 has no preceding counter. Selecting cascade cannot stop it.
            0x100 => x & !(4 << 16),
            0x130 => (old & 0xffff) | (x & 0xc3ff0000),
            0x134 if !NINE => (old & 0xffff0000) | (x & 0xffff),
            // ROMCTRL word availability is driven by the card clock, including
            // when software only updates one byte of the gap configuration.
            0x1a4 => (x & !0x0080_0000) | (old & 0x0080_0000),
            0x208 => x & 1,
            0x214 => {
                self.irq_flags[p] &= !value;
                return;
            }
            0x240 if !NINE => return,
            0x1c0 if !NINE => x & 0x00ffcf03,
            0x1a0 => x & 0x00ffe043,
            0x300 => (old & 1) | (x & 0xffffc003),
            0x600 if NINE => x & 0xc0000000,
            _ => x,
        };
        self.io[p].setw(group, next);
        match group {
            0x028 | 0x02c | 0x038 | 0x03c | 0x1028 | 0x102c | 0x1038 | 0x103c if NINE => {
                self.video.notify_io_write(off);
            }
            0x68 if NINE => self.video.fifo_write(next),
            0xb8 | 0xc4 | 0xd0 | 0xdc => self.latch_dma::<NINE>((group - 0xb8) / 12, old),
            0x100..=0x10c => self.timers[p][(group - 0x100) >> 2].write(next, mask >> 16 != 0),
            0x138 if !NINE => self.spi.rtc_write(next as u16),
            0x180 => self.ipc_sync(p),
            0x184 => self.fifo_ctrl(p, old as u16, value & 0x4000 != 0),
            0x188 => self.send(
                p,
                match W {
                    1 => v * 0x01010101,
                    2 => v * 0x10001,
                    _ => v,
                },
            ),
            0x1a0 => {
                let control = next as u16;
                if control & 0xa000 != 0xa000 {
                    self.spi.deselect(true);
                } else if mask & 0xff0000 != 0 {
                    self.io[p][0x1a2] = self.spi.backup(control, (next >> 16) as u8);
                    self.serial_cycles[p] = 64 << (control & 3);
                }
                if self.serial_cycles[p] != 0 {
                    self.io[p][0x1a0] |= 0x80;
                }
            }
            0x1a4 if mask >> 31 != 0 => self.start_card(p),
            0x1c0 if !NINE => {
                let control = next as u16;
                if control & 0x8000 == 0 || (old ^ next) & 0x300 != 0 {
                    self.spi.deselect(false);
                }
                if control & 0x8000 != 0 && mask & 0xff0000 != 0 {
                    self.io[p][0x1c2] = self.spi.transfer(control, (next >> 16) as u8);
                    self.serial_cycles[2] = 64 << (control & 3);
                }
                if self.serial_cycles[2] != 0 {
                    self.io[p][0x1c0] |= 0x80;
                }
            }
            0x204 => {
                let ownership = if NINE {
                    next & 0x7fff
                } else {
                    self.io[0].w(0x204) & 0x7fff
                };
                self.io[0].seth(0x204, (ownership as u16) | 0x8000);
                self.io[1].seth(0x204, (ownership as u16) | 0x8000);
            }
            0x208 => self.master[p] = next & 1 != 0,
            0x210 => self.irq_mask[p] = next,
            0x240..=0x248 if NINE => {
                for i in off..off + W {
                    let val = self.io[0][i];
                    match i {
                        0x247 => {
                            self.mem.share = val & 3;
                            self.io[1][0x241] = val & 3;
                            self.mem.remap();
                        }
                        0x240..=0x246 => self.video.set_bank(i - 0x240, val),
                        0x248..=0x249 => self.video.set_bank(i - 0x241, val),
                        _ => {}
                    }
                }
            }
            0x280 | 0x290..=0x29c if NINE => self.compute(false),
            0x2b0 | 0x2b8 | 0x2bc if NINE => self.compute(true),
            0x300 if !NINE && value & 0xc000 != 0 => self.sleep[p] = true,
            0x400..=0x51c if !NINE => self.sound.on_write(off, &self.io[1]),
            0x400..=0x5fc if NINE => {
                self.geometry[(group - 0x400) / 4] += 1;
                self.video.gx_write(group, next);
            }
            0x600 if NINE => {
                self.video.gx_write(group, value);
                if next >> 30 != 0 {
                    self.raise(p, 21);
                }
            }
            _ => {}
        }
    }
}
