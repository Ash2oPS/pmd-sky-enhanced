//! Firmware service boundary for direct NTR boot. No BIOS file or firmware code.
use super::{DeviceFault, Hardware};

impl Hardware {
    pub(crate) fn irq_base<const NINE: bool>(&self) -> u32 {
        if NINE {
            self.mem.dtcm_base().wrapping_add(0x3ff8)
        } else {
            0x0380_fff8
        }
    }
    pub(crate) fn check_wait<const NINE: bool>(&mut self, discard: bool) {
        let p = usize::from(!NINE);
        let at = self.irq_base::<NINE>();
        let bits = self.read::<NINE, 4>(at, false);
        let wanted = self.wait_mask[p];
        self.write::<NINE, 4>(at, bits & !wanted, false);
        self.sleep[p] = discard || bits & wanted == 0;
        if !self.sleep[p] {
            self.wait_mask[p] = 0;
        }
        self.master[p] = true;
        self.io[p].setw(0x208, 1);
    }
    fn copy<const NINE: bool, const W: usize>(&mut self, r: &[u32; 16]) {
        let fill = r[2] & 0x1000000 != 0;
        let count = r[2] & 0x1fffff;
        let mut a = r[0] & !(W as u32 - 1);
        let mut b = r[1] & !(W as u32 - 1);
        let mut v = 0;
        for i in 0..count {
            if i == 0 || !fill {
                v = self.read::<NINE, W>(a, false);
                a = a.wrapping_add(W as u32);
            }
            self.write::<NINE, W>(b, v, false);
            if self.fault.is_some() {
                break;
            }
            b = b.wrapping_add(W as u32);
        }
        self.delay[usize::from(!NINE)] = count * 3;
    }
    pub(super) fn bios<const NINE: bool>(&mut self, n: u8, r: &mut [u32; 16]) -> bool {
        let p = usize::from(!NINE);
        if let Some(counter) = self.bios_calls[p].get_mut(n as usize) {
            *counter = counter.saturating_add(1);
        }
        match n {
            3 => {
                let loops = (r[0] as i32).max(1) as u32;
                self.delay[p] = loops.saturating_mul(4);
                r[0] = 0;
            }
            4 | 5 => {
                self.wait_mask[p] = if n == 5 { 1 } else { r[1] };
                self.check_wait::<NINE>(n == 5 || r[0] != 0);
            }
            6 => self.sleep[p] = true,
            7 | 0x1f if !NINE => self.sleep[p] = true,
            8 if !NINE => self.io[1].seth(0x504, if r[0] == 0 { 0 } else { 0x200 }),
            9 => {
                let (q, rem) = super::peripherals::divide(
                    i64::from(r[0] as i32),
                    i64::from(r[1] as i32),
                    false,
                );
                r[0] = q as u32;
                r[1] = rem as u32;
                r[3] = q.unsigned_abs() as u32;
            }
            11 if r[2] & (1 << 26) == 0 => self.copy::<NINE, 2>(r),
            11 | 12 => self.copy::<NINE, 4>(r),
            13 => r[0] = r[0].isqrt(),
            14 if r[2] <= 0x1000000 => {
                let mut crc = r[0] as u16;
                for i in 0..(r[2] >> 1) {
                    let d = self.read::<NINE, 2>(r[1].wrapping_add(2 * i), false);
                    r[3] = d;
                    crc ^= d as u16;
                    for _ in 0..16 {
                        crc = if crc & 1 != 0 {
                            (crc >> 1) ^ 0xa001
                        } else {
                            crc >> 1
                        };
                    }
                }
                r[0] = u32::from(crc);
                self.delay[p] = r[2] * 8;
            }
            15 => r[0] = 0,
            0x1a if !NINE && r[0] < 64 => {
                r[0] = (32768.0 * (std::f64::consts::PI * (r[0] as f64) / 128.0).sin()) as u32;
            }
            0x1b if !NINE && r[0] < 768 => {
                r[0] = (65536.0 * ((r[0] as f64 / 768.0).exp2() - 1.0)).round() as u32;
            }
            0x1c if !NINE && r[0] < 724 => {
                let db = r[0] as i32 - 723;
                let scale = match db {
                    ..=-241 => 16,
                    -240..=-121 => 4,
                    -120..=-61 => 2,
                    _ => 1,
                };
                r[0] = (127.0 * scale as f64 * 10.0_f64.powf(db as f64 / 200.0))
                    .round()
                    .min(127.) as u32;
            }
            0x1f if NINE => self.io[p][0x300] = r[0] as u8,
            _ => {
                self.fault = Some(DeviceFault::UnsupportedBios(n));
                return false;
            }
        }
        true
    }
}
