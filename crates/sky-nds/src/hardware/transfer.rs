//! Timed cartridge words and bounded hardware DMA transfers.
use super::{DeviceFault, Hardware};

#[derive(Default, Copy, Clone)]
pub(super) struct Dma {
    control: u32,
    source: u32,
    dest: u32,
    left: u32,
    trigger: u8,
}

#[derive(Default)]
pub(super) struct Card {
    owner: usize,
    command: u8,
    at: u32,
    left: u32,
    pub(super) wait: u32,
    period: u32,
    latch: u32,
}

fn length(nine: bool, k: usize, control: u32) -> u32 {
    let len = if nine {
        1 << 21
    } else if k == 3 {
        1 << 16
    } else {
        1 << 14
    };
    let count = control & (len - 1);
    if count == 0 { len } else { count }
}

impl Hardware {
    pub(super) fn latch_dma<const NINE: bool>(&mut self, k: usize, prev: u32) {
        let p = usize::from(!NINE);
        let at = 0xb0 + 12 * k;
        let r = &self.io[p];
        let control = r.w(at + 8);
        if control & (1 << 31) == 0 {
            self.dma[p][k].control = 0;
            return;
        }
        if prev & (1 << 31) != 0 {
            return;
        }
        let mut source = r.w(at) & 0x0fff_ffff;
        let mut dest = r.w(at + 4) & 0x0fff_ffff;
        if !NINE {
            if k == 0 {
                source &= 0x07ff_ffff;
            }
            if k != 3 {
                dest &= 0x07ff_ffff;
            }
        }
        let trigger = if NINE {
            (control >> 27) & 7
        } else {
            (control >> 28) & 3
        } as u8;
        self.dma[p][k] = Dma {
            control,
            source,
            dest,
            left: length(NINE, k, control),
            trigger,
        };
        if trigger == 0 || (NINE && trigger == 7) {
            self.run_dma::<NINE>(k);
        }
    }

    pub(super) fn trigger_dma<const NINE: bool>(&mut self, trigger: u8) {
        let p = usize::from(!NINE);
        for k in 0..4 {
            let d = self.dma[p][k];
            if d.control != 0 && d.trigger == trigger {
                self.run_dma::<NINE>(k);
            }
        }
    }

    fn run_dma<const NINE: bool>(&mut self, k: usize) {
        if self.fault.is_some() {
            return;
        }
        if self.dma_active {
            self.fault = Some(DeviceFault::InvalidDma);
            return;
        }
        let p = usize::from(!NINE);
        let mut d = self.dma[p][k];
        let at = 0xb0 + 12 * k;
        let unit = if d.control & 0x04000000 != 0 { 4u32 } else { 2 };
        let step = |i: u32| match i & 3 {
            1 => unit.wrapping_neg(),
            2 => 0,
            _ => unit,
        };
        let dst = step(d.control >> 21);
        let src = step(d.control >> 23);
        let card = d.trigger == if NINE { 5 } else { 2 };
        let count = if card { 1 } else { d.left };
        d.source &= !(unit - 1);
        d.dest &= !(unit - 1);
        self.dma_active = true;
        for _ in 0..count {
            let value = if unit == 4 {
                self.read::<NINE, 4>(d.source, true)
            } else {
                self.read::<NINE, 2>(d.source, true)
            };
            if self.fault.is_some() {
                break;
            }
            if unit == 4 {
                self.write::<NINE, 4>(d.dest, value, true);
            } else {
                self.write::<NINE, 2>(d.dest, value, true);
            }
            if self.fault.is_some() {
                break;
            }
            d.source = d.source.wrapping_add(src);
            d.dest = d.dest.wrapping_add(dst);
            d.left -= 1;
        }
        self.dma_active = false;
        if d.left == 0 {
            if d.control & (1 << 30) != 0 {
                self.raise(p, 8 + k as u32);
            }
            if d.control & (1 << 25) != 0 && d.trigger != 0 {
                d.left = length(NINE, k, d.control);
                if (d.control >> 21) & 3 == 3 {
                    d.dest = self.io[p].w(at + 4);
                }
            } else {
                self.io[p][at + 11] &= 0x7f;
                d.control = 0;
            }
        }
        self.dma[p][k] = d;
    }

    pub(super) fn start_card(&mut self, p: usize) {
        let r = &mut self.io[p];
        let control = r.w(0x1a4);
        r[0x1a6] &= 0x7f;
        r[0x1a5] &= 0x7f;
        if control >> 31 == 0 {
            // Withdrawing the active request cancels any unpublished word.
            if p == self.card.owner {
                self.card.wait = 0;
                self.card.left = 0;
            }
            return;
        }
        let size = match (control >> 24) & 7 {
            0 => 0,
            7 => 4,
            n => 0x100 << n,
        };
        let command = r[0x1a8];
        let addr = u32::from_be_bytes(r[0x1a9..0x1ad].try_into().unwrap());
        if size != 0 && !matches!(command, 0xb7 | 0xb8 | 0x90 | 0x9f | 0xff | 0) {
            self.fault = Some(DeviceFault::UnsupportedCommand(command));
            return;
        }
        let at = if command == 0xb7 {
            addr & (self.cart.bytes.len() as u32 - 1)
        } else {
            0
        };
        let clk = if control & 0x0800_0000 == 0 { 5 } else { 8 };
        self.card = Card {
            owner: p,
            command,
            at,
            left: size,
            wait: clk * (12 + (control & 0x1fff)),
            period: 4 * clk,
            latch: 0,
        };
    }

    fn card_done(&mut self, p: usize) {
        self.io[p][0x1a7] &= 0x7f;
        self.card.wait = 0;
        if self.io[p][0x1a1] & 0x40 != 0 {
            self.raise(p, 19);
        }
    }

    pub(super) fn card_tick(&mut self, n: u32) {
        if self.card.wait == 0 {
            return;
        }
        self.card.wait = self.card.wait.saturating_sub(n);
        if self.card.wait != 0 {
            return;
        }
        let p = self.card.owner;
        if self.card.left == 0 {
            self.card_done(p);
            return;
        }
        self.io[p][0x1a6] |= 0x80;
        if p == 0 {
            self.trigger_dma::<true>(5);
        } else {
            self.trigger_dma::<false>(2);
        }
    }
    pub(super) fn read_card(&mut self, p: usize) -> u32 {
        if self.card.owner != p || self.io[p][0x1a6] & 0x80 == 0 || self.card.left == 0 {
            return self.card.latch;
        }
        let at = self.card.at;
        let v = match self.card.command {
            0 | 0xb7 => {
                let offset = (at & !3) as usize;
                let Some(bytes) = self
                    .cart
                    .bytes
                    .get(offset..)
                    .and_then(|b| b.first_chunk::<4>())
                else {
                    self.fault = Some(DeviceFault::InvalidTransfer);
                    return self.card.latch;
                };
                u32::from_le_bytes(*bytes)
            }
            0xb8 | 0x90 => self.cart.id,
            _ => u32::MAX,
        };
        self.reads += 1;
        self.io[p][0x1a6] &= 0x7f;
        self.card.latch = v;
        self.card.at = (at & !0xfff) | ((at + 4) & 0xfff);
        self.card.left -= 4;
        if self.card.left == 0 {
            self.card_done(p);
        } else {
            self.card.wait = self.card.period;
        }
        v
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn channel_sizes() {
        use super::length;
        assert_eq!(length(true, 2, 0x80000000), 1 << 21);
        assert_eq!(length(false, 2, 0x80000000), 1 << 14);
        assert_eq!(length(false, 3, 0x80000000), 1 << 16);
        assert_eq!(length(false, 1, 0x80004001), 1);
    }
}
