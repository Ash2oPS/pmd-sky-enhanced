//! Independent absolute issue clocks and closed boot bus. The two CPU
//! instruction decoders are shared with the slow interpreter only.
use super::*;
use crate::cpu::Bus;

const RAM: usize = 4 << 20;
const SHARED: usize = RAM;
const WORK: usize = SHARED + 32768;
const CODE: usize = WORK + 65536;
const DATA: usize = CODE + 32768;

pub(super) struct Reference {
    a: Cpu<true>,
    b: Cpu<false>,
    due: [u64; 2],
    pub instructions: [u64; 2],
    pub bus: Model,
}

pub(super) struct Model {
    pub events: Vec<AuditEvent>,
    ram: Box<[u8]>,
    who: usize,
    tick: u64,
    delay: u32,
    pub services: u32,
    pub sync: u32,
    pub controls: u32,
    ime: [bool; 2],
    mask: u32,
    sent: u32,
    fifo: u16,
    c1: u32,
    data: u32,
    cp: [u32; 2048],
    video: [[u8; 1024]; 2],
    palette: [usize; 2],
}

impl Model {
    fn emit(&mut self, op: Effect) {
        self.events.push((self.tick, self.who, op));
    }

    fn offset(&self, address: u32, fetch: bool) -> Option<usize> {
        let a = address as usize;
        if self.who == 0 {
            let base = (self.data & !0x3fff) as usize;
            if !fetch && self.c1 & (1 << 16) != 0 && (base..base + 16384).contains(&a) {
                return Some(DATA + a - base);
            }
            if self.c1 & (1 << 18) != 0 && a < 0x0200_0000 {
                return Some(CODE + a % 32768);
            }
        }
        match a {
            0x0200_0000..=0x02ff_ffff => Some(a % RAM),
            0x0300_0000..=0x037f_ffff if self.who == 1 => Some(SHARED + a % 32768),
            0x0380_0000..=0x03ff_ffff if self.who == 1 => Some(WORK + a % 65536),
            _ => None,
        }
    }

    fn load(&self, i: usize, width: u8) -> u32 {
        let mut bytes = [0; 4];
        let n = width as usize;
        bytes[..n].copy_from_slice(&self.ram[i..i + n]);
        u32::from_le_bytes(bytes)
    }

    pub fn external(&mut self, a: u32, width: u8, v: Option<u32>) -> Option<u32> {
        let p = self.who;
        let result = match (p, a, width, v) {
            (0, 0x0400_0006, 2, None) => ((self.tick / 2130) % 263) as u32,
            (_, 0x0400_0208, 4, Some(x)) | (1, 0x0400_0208, 2, Some(x)) => {
                self.ime[p] = x & 1 != 0;
                x
            }
            (1, 0x0400_0208, 2, None) => u32::from(self.ime[p]),
            (1, 0x0400_0210, 4, Some(x)) => {
                self.mask = x;
                x
            }
            (1, 0x0400_0210, 4, None) => self.mask,
            (1, 0x0400_0214, 4, x) => x.unwrap_or(0), // no sources raised
            (1, 0x0400_0180, 2, Some(x)) if x & !0x0f00 == 0 => {
                self.sync += 1;
                self.sent = x;
                x
            }
            (1, 0x0400_0180, 2, None) => self.sent,
            (1, 0x0400_0184, 2, Some(x)) if x & 0x8408 == 0x8408 => {
                self.fifo = 0x0101 | (x as u16 & 0x8404);
                x
            }
            (0, 0x0500_0000..=0x0500_03ff | 0x0700_0000..=0x0700_03ff, 4, Some(x)) => {
                let bank = usize::from(a >> 24 == 7);
                let at = a as usize % 1024;
                if at != 4 * self.palette[bank] {
                    return None;
                }
                self.video[bank][at..at + 4].copy_from_slice(&x.to_le_bytes());
                self.palette[bank] += 1;
                x
            }
            _ => return None,
        };
        Some(result)
    }

    fn data(&mut self, address: u32, width: u8, write: Option<u32>) -> u32 {
        assert!(address.is_multiple_of(u32::from(width)));
        let backing = self.offset(address, false);
        let value = if let Some(i) = backing {
            if let Some(v) = write {
                let n = width as usize;
                self.ram[i..i + n].copy_from_slice(&v.to_le_bytes()[..n]);
                v
            } else {
                self.load(i, width)
            }
        } else {
            self.external(address, width, write)
                .expect("unqualified peripheral or unmapped data")
        };
        self.emit(Effect::Data {
            address,
            backing: backing.map(|v| v as u32),
            width,
            value,
            write: write.is_some(),
            dma: false,
        });
        value
    }

    // Only the direct-1 initialization, then explicit line maintenance.
    // Main memory is coherent; there are no dirty lines or deferred stores.
    pub fn control(&mut self, key: [u8; 3], word: Option<u32>) -> Option<u32> {
        if self.who != 0 {
            return None;
        }
        let value = match (key, word) {
            ([1, 0, 0], None) => self.c1,
            ([1, 0, 0], Some(x))
                if self.controls == 1 && x == 0x2078 || self.controls == 21 && x == 0x5707d =>
            {
                self.c1 = x;
                x
            }
            ([9, 1, 1], Some(32)) => 32,
            ([9, 1, 0], Some(x)) if x & 0x3fff == 10 && x >> 24 == 2 => {
                self.data = x;
                x
            }
            ([2, 0, 0 | 1] | [3, 0, 0] | [5, 0, 2 | 3] | [6, 0..=7, 0], Some(x))
                if self.c1 & 1 == 0 =>
            {
                self.cp[key[0] as usize * 128 + key[1] as usize * 8 + key[2] as usize] = x;
                x
            }
            ([7, 5 | 6, 0], Some(0)) if self.c1 & 0x1004 == 0 => 0,
            ([7, 10, 4], Some(x)) => x,
            ([7, 5 | 14, 1], Some(x)) if self.offset(x, false).is_some() => x,
            _ => return None,
        };
        self.controls += 1;
        self.emit(Effect::Control {
            key,
            value,
            write: word.is_some(),
        });
        Some(value)
    }

    fn issue<const NINE: bool>(&mut self, cpu: &mut Cpu<NINE>, at: u64) -> u64 {
        self.tick = at;
        self.who = usize::from(!NINE);
        let pc = cpu.r[15];
        let op = self.load(
            self.offset(pc, true).expect("unmapped fetch"),
            if cpu.thumb() { 2 } else { 4 },
        );
        self.delay = 0;
        let cost = cpu
            .step_decoded(self, op)
            .unwrap_or_else(|_| panic!("unknown operation"));
        assert!(!cpu.halted && cost > 0);
        u64::from(cost) + u64::from(self.delay)
    }
}

impl Bus for Model {
    fn read8(&mut self, a: u32) -> u8 {
        self.data(a, 1, None) as u8
    }
    fn read16(&mut self, a: u32) -> u16 {
        self.data(a, 2, None) as u16
    }
    fn read32(&mut self, a: u32) -> u32 {
        self.data(a, 4, None)
    }
    fn write8(&mut self, a: u32, v: u8) {
        self.data(a, 1, Some(v.into()));
    }
    fn write16(&mut self, a: u32, v: u16) {
        self.data(a, 2, Some(v.into()));
    }
    fn write32(&mut self, a: u32, v: u32) {
        self.data(a, 4, Some(v));
    }
    fn cp_read(&mut self, n: u8, m: u8, k: u8) -> u32 {
        self.control([n, m, k], None).expect("unknown CP read")
    }
    fn cp_write(&mut self, n: u8, m: u8, k: u8, v: u32) {
        self.control([n, m, k], Some(v)).expect("unknown CP write");
    }
    fn swi(&mut self, n: u8, r: &mut [u32; 16]) -> bool {
        if self.who != 1 || n != 3 || r[0] == 0 || r[0] > u32::MAX / 4 {
            return false;
        }
        self.services += 1;
        self.delay = 4 * r[0];
        self.emit(Effect::Service {
            number: n,
            input: r[0],
            output: 0,
            delay: self.delay,
            accepted: true,
        });
        r[0] = 0;
        true
    }
}

impl Reference {
    pub fn new(m: &Machine) -> Self {
        let hw = &m.hw;
        let mut a = Cpu::new(hw.cart.arm9.entry, 0x0300_2f7c, 0x0300_3f80, 0x0300_3fc0);
        let mut b = Cpu::new(hw.cart.arm7.entry, 0x0380_fd80, 0x0380_ff80, 0x0380_ffc0);
        for r in [&mut a.r, &mut b.r] {
            r[12] = r[15];
            r[14] = r[15];
        }
        let bus = Model {
            events: Vec::new(),
            ram: hw.mem.bytes.clone(),
            who: 0,
            tick: 0,
            delay: 0,
            services: 0,
            sync: 0,
            controls: 0,
            ime: [false; 2],
            mask: 0,
            sent: 0,
            fifo: 0x101,
            c1: 0x52078,
            data: 0x0300_000a,
            cp: hw.cp,
            video: [[0; 1024]; 2],
            palette: [0; 2],
        };
        Self {
            a,
            b,
            due: [0; 2],
            instructions: [0; 2],
            bus,
        }
    }

    pub fn frame(&mut self, number: u64) {
        self.bus.events.clear();
        for line in 0..263 {
            let base = (number * 263 + line) * 2130;
            for (p, event, end) in [
                (0, Effect::Line(line as u16), 1606),
                (0, Effect::Blank(line as u16), 1613),
                (1, Effect::Blank(line as u16), 2130),
            ] {
                let start = match end {
                    1606 => 0,
                    1613 => 1606,
                    _ => 1613,
                };
                self.bus.events.push((base + start, p, event));
                loop {
                    let [a, b] = self.due;
                    if (a / 2).min(b) >= base + end {
                        break;
                    }
                    if a / 2 <= b {
                        self.due[0] += self.bus.issue(&mut self.a, a / 2);
                        self.instructions[0] += 1;
                    } else {
                        self.due[1] += self.bus.issue(&mut self.b, b);
                        self.instructions[1] += 1;
                    }
                }
            }
        }
    }

    pub fn check(&self, m: &Machine) {
        let h = &m.hw;
        let b = &self.bus;
        assert!(m.a.cpu.r == self.a.r && m.a.cpu.cpsr == self.a.cpsr);
        assert!(m.b.cpu.r == self.b.r && m.b.cpu.cpsr == self.b.cpsr);
        assert_eq!(m.cores().map(|s| s.instructions), self.instructions);
        assert_eq!(
            [-m.a.credit, -m.b.credit],
            [
                (self.due[0] - 2 * h.cycle) as i64,
                (self.due[1] - h.cycle) as i64
            ]
        );
        assert!(
            h.mem.bytes == b.ram
                && h.cp == b.cp
                && h.mem.control == b.c1
                && h.mem.dtcm == b.data
                && h.mem.itcm == 32
        );
        assert!(
            h.irq_flags == [0; 2]
                && h.irq_mask == [0, b.mask]
                && h.master == b.ime
                && h.irq_count == [0; 2]
        );
        assert!(
            h.io[1].w(0x180) & 65535 == b.sent && h.io[1].w(0x184) & 65535 == u32::from(b.fifo)
        );
        assert!(h.reads == 0 && h.bios_calls[1][3] == b.services && h.fault.is_none());
        for (addr, bytes) in [0x0500_0000, 0x0700_0000].into_iter().zip(&b.video) {
            for (i, &byte) in bytes.iter().enumerate() {
                assert!(m.peek_video(addr + i as u32) == Some(byte));
            }
        }
    }
}
