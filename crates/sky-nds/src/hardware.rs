//! Shared NTR hardware. I/O is owned by the session, never by a renderer.
use crate::{
    boot::{Cartridge, half, word},
    memory::Memory,
    spi::Spi,
    video::Video,
};
use std::collections::VecDeque;
use std::ops::{Deref, DerefMut};
mod bios;
#[cfg(test)]
pub(crate) mod cost;
#[cfg(test)]
use cost::Part;
mod peripherals;
mod ports;
mod transfer;
use peripherals::{Pipe, Timer};
pub(crate) use ports::Port;
use transfer::{Card, Dma};

pub(crate) struct Registers(Box<[u8]>);
impl Registers {
    fn new() -> Self {
        Self(vec![0; 0x2000].into_boxed_slice())
    }
    #[inline]
    fn h(&self, p: usize) -> u16 {
        half(self, p)
    }
    #[inline]
    pub(crate) fn w(&self, p: usize) -> u32 {
        word(self, p)
    }
    #[inline]
    fn seth(&mut self, p: usize, x: u16) {
        self[p..p + 2].copy_from_slice(&x.to_le_bytes());
    }
    #[inline]
    fn setw(&mut self, p: usize, x: u32) {
        self[p..p + 4].copy_from_slice(&x.to_le_bytes());
    }
}
impl Deref for Registers {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.0
    }
}
impl DerefMut for Registers {
    fn deref_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IoEvent {
    pub nine: bool,
    pub cycle: u64,
    pub pc: u32,
    pub addr: u32,
    pub value: u32,
    pub width: usize,
    pub write: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceFault {
    UnsupportedBios(u8),
    UnsupportedCommand(u8),
    Coprocessor(u8, u8, u8),
    InvalidDma,
    InvalidTransfer,
    UnsupportedBoot,
}

// Lossless test-only observation, scoped to one frame. Guest bytes never
// leave the process. Unlike the I/O ring this also sees RAM and coprocessors.
#[cfg(test)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Effect {
    Data {
        address: u32,
        backing: Option<u32>,
        width: u8,
        value: u32,
        write: bool,
        dma: bool,
    },
    Control {
        key: [u8; 3],
        value: u32,
        write: bool,
    },
    Service {
        number: u8,
        input: u32,
        output: u32,
        delay: u32,
        accepted: bool,
    },
    Line(u16),
    Blank(u16),
    Raise(u32),
}

#[cfg(test)]
pub(crate) type AuditEvent = (u64, usize, Effect);

pub(crate) struct Hardware {
    /// Optional host policy. A marked instruction must start in scalar dispatch.
    pub arm9_boundary: Option<fn(u32) -> bool>,
    pub families: Option<Box<crate::families::Session>>,
    #[cfg(test)]
    pub meter: cost::Meter,
    #[cfg(test)]
    pub audit: Option<Vec<AuditEvent>>,
    pub mem: Memory,
    pub cart: Cartridge,
    pub io: [Registers; 2],
    pub video: Video,
    pub spi: Spi,
    pub sound: crate::sound::Sound,
    pub cycle: u64,
    pub irq_flags: [u32; 2],
    pub irq_mask: [u32; 2],
    pub master: [bool; 2],
    pub sleep: [bool; 2],
    pub wait_mask: [u32; 2],
    pub delay: [u32; 2],
    pub fault: Option<DeviceFault>,
    pub pc: [u32; 2],
    pub diag: VecDeque<IoEvent>,
    pub diag_limit: usize,
    pub diag_start: u64,
    pub diag_end: u64,
    pub irq_count: [u64; 2],
    pub reads: u64,
    pub geometry: [u64; 128],
    pub bios_calls: [[u32; 32]; 2],
    pub frame: u64,
    pub render: bool,
    pipes: [Pipe; 2],
    timers: [[Timer; 4]; 2],
    dma: [[Dma; 4]; 2],
    dma_active: bool,
    card: Card,
    serial_cycles: [u32; 3],
    div_cycles: u32,
    sqrt_cycles: u32,
    pub cp: [u32; 2048],
    wifi: Box<[u8]>,
}

impl Hardware {
    #[cfg(test)]
    fn observe(&mut self, cpu: usize, effect: Effect) {
        if let Some(rows) = self.audit.as_mut() {
            assert!(rows.len() < 2_000_000, "frame audit exhausted");
            rows.push((self.cycle, cpu, effect));
        }
    }

    pub fn new(cart: Cartridge, profile: crate::sound::AudioProfile) -> Self {
        let spi = Spi::new();
        let mem = Memory::new(cart.start_ram(spi.user_settings()));
        let mut io = [Registers::new(), Registers::new()];
        for r in &mut io {
            r.seth(0x130, 0x3ff);
            r.seth(0x184, 0x101);
            r.seth(0x204, 0xe880);
            r.seth(0x1a0, 0x8000);
            r[0x300] = 1;
        }
        io[0][0x247] = 3;
        io[0].seth(0x304, 0x820f);
        io[0].setw(0x600, 0x06000000);
        io[1][0x241] = 3;
        io[1][0x136] = 0x7f;
        io[1].seth(0x134, 0x8000);
        io[1].seth(0x304, 1);
        io[1].seth(0x504, 0x200);
        io[1].seth(0x308, 0x1204);
        io[1].seth(0x206, 0x30);
        let mut cp = [0; 2048];
        cp[0] = 0x41059461;
        cp[1] = 0x0f0d2112;
        cp[2] = 0x00140180;
        cp[2 << 7] = 0x42;
        cp[(2 << 7) + 1] = 0x42;
        cp[3 << 7] = 2;
        cp[(5 << 7) + 2] = 0x15111011;
        cp[(5 << 7) + 3] = 0x05100011;
        for (i, reg) in [
            0x04000033, 0x0200002b, 0, 0x08000035, 0x0300001b, 0, 0xffff001d, 0x027ff017,
        ]
        .into_iter()
        .enumerate()
        {
            cp[6 * 128 + i * 8] = reg;
            cp[6 * 128 + i * 8 + 1] = reg;
        }
        Self {
            arm9_boundary: None,
            families: cart.has_families().then(Box::default),
            #[cfg(test)]
            meter: cost::Meter::default(),
            #[cfg(test)]
            audit: None,
            mem,
            cart,
            io,
            video: Video::new(),
            spi,
            cp,
            cycle: 0,
            irq_flags: [0; 2],
            irq_mask: [0; 2],
            master: [false; 2],
            sleep: [false; 2],
            wait_mask: [0; 2],
            delay: [0; 2],
            fault: None,
            sound: crate::sound::Sound::with_profile(profile),
            pc: [0; 2],
            diag: VecDeque::new(),
            diag_limit: 0,
            diag_start: 0,
            diag_end: u64::MAX,
            irq_count: [0; 2],
            reads: 0,
            geometry: [0; 128],
            bios_calls: [[0; 32]; 2],
            frame: 0,
            render: true,
            pipes: Default::default(),
            timers: Default::default(),
            dma: Default::default(),
            dma_active: false,
            card: Default::default(),
            serial_cycles: [0; 3],
            div_cycles: 0,
            sqrt_cycles: 0,
            wifi: vec![0; 0x8000].into_boxed_slice(),
        }
    }

    pub fn buttons(&mut self, pressed: u16, point: Option<(u8, u8)>) {
        let key = !pressed & 0x3ff;
        for p in 0..2 {
            let r = &mut self.io[p];
            let old = r.h(0x130);
            r.seth(0x130, key);
            let mode = r.h(0x132);
            let mask = mode & 0x3ff;
            if old != key
                && mode & 0x4000 != 0
                && if mode & 0x8000 != 0 {
                    key & mask == 0
                } else {
                    (!key & mask) != 0
                }
            {
                self.raise(p, 12);
            }
        }
        self.io[1][0x136] =
            0x3c | ((!pressed >> 10) as u8 & 3) | if point.is_none() { 0x40 } else { 0 };
        self.spi.set_touch(point);
    }

    #[inline]
    pub fn raise(&mut self, p: usize, bit: u32) {
        #[cfg(test)]
        self.observe(p, Effect::Raise(bit));
        self.irq_flags[p] |= 1 << bit;
    }
    pub fn serial_idle(&self) -> bool {
        self.serial_cycles[..2] == [0, 0]
    }

    pub fn line_start(&mut self, line: usize) {
        #[cfg(test)]
        self.observe(0, Effect::Line(line as u16));
        for p in 0..2 {
            let old = self.io[p].h(4);
            let compare = (old >> 8) | ((old & 0x80) << 1);
            let vblank = (192..262).contains(&line);
            let equal = compare as usize == line;
            let stat = (old & !7) | u16::from(vblank) | (u16::from(equal) << 2);
            self.io[p].seth(4, stat);
            self.io[p].seth(6, line as u16);
            if line == 192 && stat & 8 != 0 {
                self.raise(p, 0);
            }
            if equal && stat & 0x20 != 0 {
                self.raise(p, 2);
            }
        }
        if line == 192 {
            if self.video.end_visible() {
                self.io[0][0x67] &= 0x7f;
            }
            self.video.gx_swap(&self.io[0]);
            self.trigger_dma::<true>(1);
            self.trigger_dma::<false>(1);
        }
        if (2..=193).contains(&line) {
            self.trigger_dma::<true>(3);
        }
    }

    pub fn hblank(&mut self, p: usize, line: usize) {
        #[cfg(test)]
        self.observe(p, Effect::Blank(line as u16));
        if p == 0 && line < 192 && (self.render || self.io[0][0x67] & 0x80 != 0) {
            #[cfg(test)]
            let t = self.meter.start(Part::Scanout);
            self.video.render_line(line, &self.io[0]);
            #[cfg(test)]
            self.meter.stop(Part::Scanout, t);
        }
        self.io[p][4] |= 2;
        if self.io[p][4] & 0x10 != 0 {
            self.raise(p, 1);
        }
        if p == 0 && line < 192 {
            self.trigger_dma::<true>(2);
        }
    }
    // Both CPUs are asleep. Keep the original boundaries for transfers and
    // faults. Otherwise only a timer can wake either CPU before the next
    // scan edge. Deliver its first overflow at the same end of quantum as usual.
    pub fn idle_span(&self, left: u32, quantum: u32) -> u32 {
        if self.card.wait != 0 || self.serial_cycles != [0; 3] || self.fault.is_some() {
            return quantum;
        }
        self.timers
            .iter()
            .flatten()
            .filter_map(Timer::overflow_in)
            .min()
            .map_or(left, |n| left.min(n.next_multiple_of(quantum)))
    }

    pub fn advance(&mut self, n: u32) {
        self.cycle += n as u64;
        self.spi.advance(n);
        #[cfg(test)]
        let t = self.meter.start(Part::Mix);
        self.sound.advance(n, &mut self.io[1], &self.mem);
        #[cfg(test)]
        self.meter.stop(Part::Mix, t);
        self.timers_tick(n);
        if self.div_cycles != 0 {
            self.div_cycles = self.div_cycles.saturating_sub(n);
            if self.div_cycles == 0 {
                self.io[0][0x281] &= 0x7f;
            }
        }
        if self.sqrt_cycles != 0 {
            self.sqrt_cycles = self.sqrt_cycles.saturating_sub(n);
            if self.sqrt_cycles == 0 {
                self.io[0][0x2b1] &= 0x7f;
            }
        }
        #[cfg(test)]
        let t = self.meter.start(Part::Card);
        self.card_tick(n);
        #[cfg(test)]
        self.meter.stop(Part::Card, t);
        for i in 0..3 {
            if self.serial_cycles[i] == 0 {
                continue;
            }
            self.serial_cycles[i] = self.serial_cycles[i].saturating_sub(n);
            if self.serial_cycles[i] == 0 {
                if i == 2 {
                    self.io[1][0x1c0] &= 0x7f;
                    if self.io[1][0x1c1] & 0x40 != 0 {
                        self.raise(1, 23);
                    }
                } else {
                    self.io[i][0x1a0] &= 0x7f;
                }
            }
        }
    }
    #[cold]
    fn record(&mut self, p: usize, addr: u32, value: u32, width: usize, write: bool) {
        if self.frame < self.diag_start || self.frame > self.diag_end {
            return;
        }
        if self.diag.len() == self.diag_limit {
            self.diag.pop_front();
        }
        self.diag.push_back(IoEvent {
            nine: p == 0,
            cycle: self.cycle,
            pc: self.pc[p],
            addr,
            value,
            width,
            write,
        });
    }
}
