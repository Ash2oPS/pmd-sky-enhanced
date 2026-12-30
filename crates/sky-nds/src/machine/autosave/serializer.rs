//! Run the installed game's serialization code on an isolated data bus.
//! Only private scratch pages are writable. No guest processor, peripheral,
//! scheduled input or live backup state is reused by this short-lived call.
use super::Machine;
use crate::{
    boot::MAIN,
    cpu::{Bus, Cpu},
};
use sky_saves::{EEPROM_BYTES, SaveImage};

const PAGE: usize = 4096;
const SCRATCH: u32 = 0x0f00_0000;
const STACK: u32 = SCRATCH + 0x10_0000;
const RETURN: u32 = 0xff00_0000;
const WRITE_PAGES: u32 = 0x0204_ad00;
const ALLOCATE: u32 = 0x0200_1170;
const RELEASE: u32 = 0x0200_1188;
const TRACE_TIME: u32 = 0x0200_37b4;
const DEBUG_LOG: u32 = 0x0200_c284;

const BASE: usize = 0x40_0000;
const MAX_PAGES: usize = (BASE + (STACK - SCRATCH) as usize) / PAGE;
pub(super) struct Serializer {
    pages: Box<[usize]>,
    pool: Vec<u8>,
    heap: u32,
    image: Vec<u8>,
    records: u8,
    failed: bool,
}

impl Serializer {
    pub(super) fn new(machine: &Machine) -> Self {
        let ram = &machine.hw.mem.bytes;
        let mut job = Self {
            pages: vec![usize::MAX; MAX_PAGES].into_boxed_slice(),
            pool: Vec::with_capacity(896 * 1024),
            heap: SCRATCH,
            image: machine.save().to_vec(),
            records: 0,
            failed: false,
        };
        let mut include = |start: usize, end: usize| {
            for index in start / PAGE..end.div_ceil(PAGE) {
                if job.pages[index] == usize::MAX {
                    job.pages[index] = job.pool.len();
                    job.pool
                        .extend_from_slice(&ram[index * PAGE..(index + 1) * PAGE]);
                }
            }
        };
        // The EU writer calls serialization, arithmetic and table routines.
        // Live CPU registers, stacks and framebuffers are not required.
        for (start, end) in [
            (0x02000, 0x04000),
            (0x0d000, 0x15000),
            (0x20000, 0x21000),
            (0x48000, 0x61000),
            (0x87000, 0x90000),
            (0x9d000, 0xa5000),
            (0xaf000, 0xb2000),
            (0x2a4000, 0x2b8000),
        ] {
            include(start, end)
        }
        for (ptr, len) in [
            (0xb0888, 0x1000),
            (0xb0890, 0x20c),
            (0xb0894, 0x1000),
            (0xb12d0, 1155 * 68),
            (0xb1398, 0x5000),
            (0xb139c, 0x5000),
            (0xb13a0, 0x5000),
            (0xb13a4, 0x1000),
            (0xb13bc, 0x1000),
        ] {
            let address = crate::boot::word(ram, ptr).wrapping_sub(MAIN) as usize;
            if (0x90000..0x2dcb80).contains(&address) {
                include(address, address + len);
            }
        }
        if crate::boot::word(ram, 0xafad4) == 14 {
            let d = crate::boot::word(ram, 0x354138).wrapping_sub(MAIN) as usize;
            if (0x90000..0x2dcb80).contains(&d) {
                include(d, d + 0x2ca0c)
            }
            include(0x2e1000, 0x2e2000);
            include(0x354000, 0x355000);
            // This range is filled by the floor writer and its overlay.
            include(0x37d000, 0x388000);
        }
        job
    }
    #[inline]
    fn offset(&self, address: u32, code: bool) -> Option<usize> {
        if !code && (SCRATCH..STACK).contains(&address) {
            return Some(BASE + (address - SCRATCH) as usize);
        }
        let at = address.wrapping_sub(MAIN) as usize;
        if code && !matches!(at, 0..0x90000 | 0x2e1000..0x2e2000 | 0x383420..0x386cc0) {
            return None;
        }
        (at < BASE).then_some(at)
    }
    #[inline]
    fn slice(&self, offset: usize, n: usize) -> Option<&[u8]> {
        let at = offset % PAGE;
        let index = offset / PAGE;
        if n > PAGE - at {
            return None;
        }
        let base = self.pages[index];
        if base != usize::MAX {
            self.pool.get(base + at..base + at + n)
        } else if offset >= BASE {
            static ZERO: [u8; PAGE] = [0; PAGE];
            ZERO.get(at..at + n)
        } else {
            None
        }
    }
    #[inline]
    fn put(&mut self, offset: usize, data: &[u8]) -> Option<()> {
        if data.len() > PAGE - offset % PAGE {
            return None;
        }
        let index = offset / PAGE;
        let base = &mut self.pages[index];
        if *base == usize::MAX {
            if offset < BASE {
                return None;
            }
            *base = self.pool.len();
            self.pool.resize(self.pool.len() + PAGE, 0);
        }
        let start = *base + offset % PAGE;
        self.pool
            .get_mut(start..start + data.len())?
            .copy_from_slice(data);
        Some(())
    }
    pub(super) fn write(&mut self, mut address: u32, mut bytes: &[u8]) -> Option<()> {
        while !bytes.is_empty() {
            let offset = self.offset(address, false)?;
            let n = bytes.len().min(PAGE - offset % PAGE);
            self.put(offset, &bytes[..n])?;
            bytes = &bytes[n..];
            address = address.checked_add(n as u32)?;
        }
        Some(())
    }
    pub(super) fn read(&self, mut address: u32, n: usize) -> Option<Vec<u8>> {
        if n > EEPROM_BYTES {
            return None;
        }
        let mut bytes = Vec::with_capacity(n);
        while bytes.len() < n {
            let at = self.offset(address, false)?;
            let size = (n - bytes.len()).min(PAGE - at % PAGE);
            bytes.extend_from_slice(self.slice(at, size)?);
            address = address.checked_add(size as u32)?;
        }
        Some(bytes)
    }
    pub(super) fn word(&self, address: u32) -> Option<u32> {
        let at = self.offset(address, false)?;
        Some(u32::from_le_bytes(self.slice(at, 4)?.try_into().ok()?))
    }
    fn backup(&mut self, r: &[u32; 16]) -> Option<()> {
        let (start, flag) = match (r[0], r[2]) {
            (0, 0xb65c) => (0, 1),
            (0xc8, 0xb65c) => (0xc800, 2),
            (0x1ea, 0x100) => (0x1ea00, 4),
            (0x190, 0x5800) => (0x19000, 8),
            _ => return None,
        };
        let src = self.read(r[1], r[2] as usize)?;
        self.image
            .get_mut(start..start + src.len())?
            .copy_from_slice(&src);
        self.records |= flag;
        Some(())
    }
    pub(super) fn call(&mut self, pc: u32, args: &[u32]) -> Option<u32> {
        if args.len() > 4 || self.failed || !pc.is_multiple_of(4) {
            return None;
        }
        let mut cpu = Cpu::<true>::new(pc, STACK, 0, 0);
        cpu.r[14] = RETURN;
        cpu.r[..args.len()].copy_from_slice(args);
        for _ in 0..12_000_000 {
            let pc = cpu.r[15];
            if self.failed || cpu.halted {
                return None;
            }
            match pc {
                RETURN => return (cpu.r[13] == STACK).then_some(cpu.r[0]),
                ALLOCATE => {
                    let bytes = cpu.r[0].checked_add(31)? & !31;
                    cpu.r[0] = self.heap;
                    self.heap = self.heap.checked_add(bytes)?;
                    if self.heap > STACK - 0x10000 {
                        return None;
                    }
                }
                RELEASE | TRACE_TIME | DEBUG_LOG => cpu.r[0] = 0,
                WRITE_PAGES => {
                    self.backup(&cpu.r)?;
                    cpu.r[0] = 0;
                }
                _ => {
                    let at = self.offset(pc, true)?;
                    let op = if cpu.thumb() {
                        u32::from(u16::from_le_bytes(self.slice(at, 2)?.try_into().ok()?))
                    } else {
                        u32::from_le_bytes(self.slice(at, 4)?.try_into().ok()?)
                    };
                    cpu.step_decoded(self, op).ok()?;
                    continue;
                }
            }
            cpu.r[15] = cpu.r[14] & !3;
        }
        None
    }
    pub(super) fn finish(self) -> Option<SaveImage> {
        if self.failed || self.records & 7 != 7 || self.image.len() != EEPROM_BYTES {
            return None;
        }
        let out = SaveImage::parse(&self.image).ok()?;
        if self.image[0x2c] == 2 && self.records & 8 == 0 {
            return None;
        }
        Some(out)
    }
    fn load<const N: usize>(&mut self, address: u32) -> [u8; N] {
        if let Some(bytes) = self.offset(address, false).and_then(|at| self.slice(at, N)) {
            return bytes.try_into().expect("fixed width");
        }
        self.failed = true;
        [0; N]
    }
    fn store(&mut self, address: u32, src: &[u8]) {
        if self
            .offset(address, false)
            .and_then(|at| self.put(at, src))
            .is_none()
        {
            self.failed = true;
        }
    }
}

impl Bus for Serializer {
    fn read8(&mut self, a: u32) -> u8 {
        self.load::<1>(a)[0]
    }
    fn read16(&mut self, a: u32) -> u16 {
        u16::from_le_bytes(self.load(a))
    }
    fn read32(&mut self, a: u32) -> u32 {
        u32::from_le_bytes(self.load(a))
    }
    fn write8(&mut self, a: u32, v: u8) {
        self.store(a, &[v])
    }
    fn write16(&mut self, a: u32, v: u16) {
        self.store(a, &v.to_le_bytes())
    }
    fn write32(&mut self, a: u32, v: u32) {
        self.store(a, &v.to_le_bytes())
    }
    fn cp_read(&mut self, _: u8, _: u8, _: u8) -> u32 {
        self.failed = true;
        0
    }
    fn cp_write(&mut self, _: u8, _: u8, _: u8, _: u32) {
        self.failed = true
    }
    fn swi(&mut self, _: u8, _: &mut [u32; 16]) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_are_local_and_unmapped_io_prevents_publication() {
        let m = crate::machine::tests::system(&[0xef06_0000], &[0xef06_0000], false);
        let mut task = Serializer::new(&m);
        let original = m.peek::<true>(MAIN + 0x2abc, 4);
        task.write32(MAIN + 0x2abc, 0x1abc);
        assert_eq!(task.read32(MAIN + 0x2abc), 0x1abc);
        assert_eq!(m.peek::<true>(MAIN + 0x2abc, 4), original);
        assert_eq!(task.call(ALLOCATE, &[32]), Some(SCRATCH));
        assert_eq!(task.word(SCRATCH), Some(0));
        let src = SCRATCH + PAGE as u32 - 3;
        assert_eq!(task.write(src, &[7, 6, 5, 4, 3]), Some(()));
        assert_eq!(task.read(src, 5), Some(vec![7, 6, 5, 4, 3]));
        assert!(task.word(src).is_none());
        assert!(task.read(SCRATCH, EEPROM_BYTES + 1).is_none());
        assert!(task.call(SCRATCH, &[]).is_none());
        assert!(task.call(WRITE_PAGES, &[2, SCRATCH, 0xb65c]).is_none());
        task.write8(0x0400_0000, 1);
        assert!(task.finish().is_none());
        assert!(m.save().iter().all(|&b| b == 255));
    }
}
