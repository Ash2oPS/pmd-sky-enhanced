use super::Hardware;
use std::collections::VecDeque;

#[derive(Default, Clone, Copy)]
pub(super) struct Timer {
    pub count: u16,
    reload: u16,
    control: u16,
    remainder: u32,
}

impl Timer {
    fn shift(&self) -> u32 {
        [0, 6, 8, 10][(self.control & 3) as usize]
    }

    // A cascaded timer cannot advance before a clocked predecessor wraps.
    pub(super) fn overflow_in(&self) -> Option<u32> {
        if self.control & 0x84 != 0x80 {
            return None;
        }
        let clocks = (65536 - u32::from(self.count)) << self.shift();
        // A live prescaler change can leave more than a full tick pending.
        Some(clocks.saturating_sub(self.remainder).max(1))
    }

    fn tick(&mut self, cycles: u32, previous: u32) -> u32 {
        if self.control & 0x80 == 0 {
            return 0;
        }
        let ticks = if self.control & 4 != 0 {
            previous
        } else {
            let shift = self.shift();
            self.remainder += cycles;
            let tick = self.remainder >> shift;
            self.remainder &= (1 << shift) - 1;
            tick
        };
        let sum = u32::from(self.count) + ticks;
        if sum < 65536 {
            self.count = sum as u16;
            return 0;
        }
        let delta = sum - 65536;
        let period = 65536 - u32::from(self.reload);
        self.count = self.reload + (delta % period) as u16;
        1 + delta / period
    }

    pub fn write(&mut self, raw: u32, high: bool) {
        self.reload = raw as u16;
        if !high {
            return;
        }
        let next = (raw >> 16) as u16;
        if next & 0x80 != 0 && self.control & 0x80 == 0 {
            self.count = self.reload;
            self.remainder = 0;
        }
        self.control = next;
    }
}

#[derive(Default)]
pub(super) struct Pipe {
    values: VecDeque<u32>,
    last: u32,
}

impl Hardware {
    pub fn timers_tick(&mut self, n: u32) {
        for p in 0..2 {
            let mut overflows = 0;
            for k in 0..4 {
                let t = &mut self.timers[p][k];
                overflows = t.tick(n, overflows);
                if overflows != 0 && t.control & 0x40 != 0 {
                    self.raise(p, 3 + k as u32);
                }
            }
        }
    }

    pub(super) fn ipc_sync(&mut self, p: usize) {
        let sent = self.io[p][0x181];
        let other = &mut self.io[p ^ 1];
        other[0x180] = sent & 15;
        if sent & 0x20 != 0 && other[0x181] & 0x40 != 0 {
            self.raise(p ^ 1, 16);
        }
        self.io[p][0x181] &= 0x4f;
        self.io[p][0x180] = self.io[p ^ 1][0x181] & 15;
    }
    fn fifo_edges(&mut self, old: [u16; 2]) {
        for (p, prev) in old.into_iter().enumerate() {
            let tx = self.pipes[p].values.len();
            let rx = self.pipes[1 - p].values.len();
            let mut next = self.io[p].h(0x184) & 0xc404;
            next |= u16::from(tx == 0)
                | (u16::from(tx == 16) << 1)
                | (u16::from(rx == 0) << 8)
                | (u16::from(rx == 16) << 9);
            self.io[p].seth(0x184, next);
            if prev & 5 != 5 && next & 5 == 5 {
                self.raise(p, 17);
            }
            if prev & 0x500 != 0x400 && next & 0x500 == 0x400 {
                self.raise(p, 18);
            }
        }
    }
    pub(super) fn fifo_ctrl(&mut self, p: usize, prev: u16, ack: bool) {
        let mut old = self.fifo_flags();
        old[p] = prev;
        if self.io[p][0x184] & 8 != 0 {
            self.pipes[p].values.clear();
            self.pipes[p].last = 0;
        }
        self.io[p][0x185] &= !0x40;
        if !ack && prev & 0x4000 != 0 {
            self.io[p][0x185] |= 0x40;
        }
        self.fifo_edges(old);
    }
    fn fifo_flags(&self) -> [u16; 2] {
        [self.io[0].h(0x184), self.io[1].h(0x184)]
    }
    pub(super) fn send(&mut self, p: usize, value: u32) {
        let old = self.fifo_flags();
        if old[p] & 0x8000 == 0 {
            return;
        }
        let q = &mut self.pipes[p].values;
        if q.len() == 16 {
            self.io[p][0x185] |= 0x40;
            return;
        }
        q.push_back(value);
        self.fifo_edges(old);
    }
    pub(super) fn receive(&mut self, p: usize) -> u32 {
        let old = self.fifo_flags();
        let other = &mut self.pipes[p ^ 1];
        let Some(&v) = other.values.front() else {
            if old[p] & 0x8000 != 0 {
                self.io[p][0x185] |= 0x40;
            }
            return other.last;
        };
        if old[p] & 0x8000 != 0 {
            other.last = v;
            other.values.pop_front();
            self.fifo_edges(old);
        }
        v
    }

    pub(super) fn compute(&mut self, sqrt: bool) {
        let r = &mut self.io[0];
        if sqrt {
            let arg = if r[0x2b0] & 1 == 0 {
                r.w(0x2b8) as u64
            } else {
                u64::from_le_bytes(r[0x2b8..0x2c0].try_into().unwrap())
            };
            r.setw(0x2b4, arg.isqrt() as u32);
            self.sqrt_cycles = 13;
            r[0x2b1] = 0x80;
        } else {
            let mode = r[0x280] & 3;
            let n = i64::from_le_bytes(r[0x290..0x298].try_into().unwrap());
            let d = i64::from_le_bytes(r[0x298..0x2a0].try_into().unwrap());
            let numerator = if mode == 0 { i64::from(n as i32) } else { n };
            let divisor = if mode == 2 { d } else { i64::from(d as i32) };
            let (q, rem) = divide(numerator, divisor, mode == 0);
            r[0x2a0..0x2a8].copy_from_slice(&q.to_le_bytes());
            r[0x2a8..0x2b0].copy_from_slice(&rem.to_le_bytes());
            r[0x281] = if d == 0 { 0xc0 } else { 0x80 };
            self.div_cycles = if mode == 0 { 18 } else { 34 };
        }
    }
}

pub(super) fn divide(n: i64, d: i64, short: bool) -> (i64, i64) {
    if d == 0 {
        let result = if n < 0 { 1 } else { -1 };
        (
            if short {
                result ^ (!0i64 << 32)
            } else {
                result
            },
            n,
        )
    } else {
        (n.wrapping_div(d), n.wrapping_rem(d))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prescale_reload_cascade() {
        let mut t = Timer::default();
        t.write(0x0081_fffe, true);
        assert_eq!(t.tick(63, 0), 0);
        assert_eq!(t.tick(65, 0), 1);
        assert_eq!(t.count, 65534);
        t.write(0x0084_ffff, true);
        assert_eq!(t.tick(20, 4), 3);
        assert_eq!(t.count, 65535);
    }
    #[test]
    fn division_modes() {
        assert_eq!(divide(-23, 5, false), (-4, -3));
        assert_eq!(divide(-5, 0, true), (-4294967295, -5));
        assert_eq!(divide(37, 0, true), (4294967295, 37));
        assert_eq!(divide(i64::MIN, -1, false), (i64::MIN, 0));
        assert_eq!(divide(i32::MIN as i64, -1, true), (2147483648, 0));
    }
}
