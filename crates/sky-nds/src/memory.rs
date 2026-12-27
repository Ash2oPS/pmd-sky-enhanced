//! Physical RAM by backing page, independent of the two CPU address spaces.
use crate::boot::{RAM, half, word};
#[cfg(test)]
#[path = "memory/busproof.rs"]
mod busproof;
const SHARED: usize = RAM;
const WORK: usize = SHARED + 0x8000;
const ITCM: usize = WORK + 0x10000;
const DTCM: usize = ITCM + 0x8000;
const END: usize = DTCM + 0x4000;
const PAGE: usize = 4096;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Stamp {
    page: usize,
    version: u64,
    mapping: u64,
}

pub struct Memory {
    pub(crate) bytes: Box<[u8]>,
    pub(crate) control: u32,
    pub(crate) dtcm: u32,
    pub(crate) itcm: u32,
    pub(crate) share: u8,
    versions: Box<[u64]>,
    mapping: u64,
}

impl Memory {
    pub(crate) fn new(main: Box<[u8]>) -> Self {
        assert_eq!(main.len(), RAM);
        let mut bytes = main.into_vec();
        bytes.resize(END, 0);
        Self {
            bytes: bytes.into_boxed_slice(),
            control: 0x52078,
            dtcm: 0x0300000a,
            itcm: 0x20,
            share: 3,
            versions: vec![0; END / PAGE].into_boxed_slice(),
            mapping: 0,
        }
    }

    pub(crate) fn remap(&mut self) {
        self.mapping = self.mapping.saturating_add(1);
    }
    #[inline]
    pub(crate) fn dtcm_base(&self) -> u32 {
        self.dtcm & 0xffff_f000
    }

    // WIDTH is known to the caller. A page-aligned physical mapping cannot
    // straddle the backing for an aligned one, two or four byte access.
    #[inline(always)]
    pub(crate) fn offset<const NINE: bool>(&self, a: u32, fetch: bool, dma: bool) -> Option<usize> {
        let i = a as usize;
        if NINE && !dma {
            if !fetch && self.control & 0x10000 != 0 {
                let delta = a.wrapping_sub(self.dtcm_base());
                if u64::from(delta) < region_size(self.dtcm) {
                    return Some(DTCM + (i & 0x3fff));
                }
            }
            if self.control & 0x40000 != 0 && u64::from(a) < region_size(self.itcm) {
                return Some(ITCM + (i & 0x7fff));
            }
        }
        match a >> 24 {
            2 => Some(i & (RAM - 1)),
            3 if !NINE && (a >= 0x03800000 || self.share == 0) => Some(WORK + (i & 0xffff)),
            3 => match (NINE, self.share) {
                (true, 0) | (false, 3) => Some(SHARED + (i & 0x7fff)),
                (true, 1) | (false, 2) => Some(SHARED + 0x4000 + (i & 0x3fff)),
                (true, 2) | (false, 1) => Some(SHARED + (i & 0x3fff)),
                _ => None,
            },
            _ => None,
        }
    }

    #[inline(always)]
    pub(crate) fn load<const W: usize>(&self, i: usize) -> u32 {
        match W {
            1 => self.bytes[i] as u32,
            2 => half(&self.bytes, i) as u32,
            4 => word(&self.bytes, i),
            _ => unreachable!(),
        }
    }
    #[inline(always)]
    pub(crate) fn store<const W: usize>(&mut self, i: usize, value: u32) {
        let stamp = &mut self.versions[i / PAGE];
        if *stamp != 0 {
            *stamp = stamp.saturating_add(1);
        }
        match W {
            1 => self.bytes[i] = value as u8,
            2 => self.bytes[i..i + 2].copy_from_slice(&(value as u16).to_le_bytes()),
            4 => self.bytes[i..i + 4].copy_from_slice(&value.to_le_bytes()),
            _ => unreachable!(),
        }
    }
    /// Read RAM only. No peripheral side effects, wraparound or implicit rotation.
    pub fn peek<const NINE: bool>(&self, a: u32, width: u8) -> Option<u32> {
        if !matches!(width, 1 | 2 | 4) || a & (width as u32 - 1) != 0 {
            return None;
        }
        let i = self.offset::<NINE>(a, false, false)?;
        Some(match width {
            1 => self.load::<1>(i),
            2 => self.load::<2>(i),
            _ => self.load::<4>(i),
        })
    }

    /// The caller records a stamp for each page covered by a translation.
    pub fn watch<const NINE: bool>(&mut self, a: u32) -> Option<Stamp> {
        let page = self.offset::<NINE>(a, true, false)? / PAGE;
        let version = &mut self.versions[page];
        *version = (*version).max(1);
        let stamp = Stamp {
            page,
            version: *version,
            mapping: self.mapping,
        };
        self.valid(stamp).then_some(stamp)
    }
    #[inline]
    pub fn valid(&self, s: Stamp) -> bool {
        self.mapping != u64::MAX
            && self.mapping == s.mapping
            && s.version != u64::MAX
            && self.versions[s.page] == s.version
    }
}

#[inline(always)]
fn region_size(reg: u32) -> u64 {
    // ARM DDI 0201D, table 2-23. The exclusive end of the largest
    // legal region is 2^32. Preserve the old fallback for reserved codes.
    match (reg >> 1) & 31 {
        size @ 3..=23 => 512_u64 << size,
        _ => 4096,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ram() -> Memory {
        Memory::new(vec![0; RAM].into_boxed_slice())
    }
    #[test]
    fn mirrors_invalidate_the_right_page() {
        let mut m = ram();
        let lower = m.watch::<true>(0x0200_0ffc).unwrap();
        let upper = m.watch::<true>(0x0200_1000).unwrap();
        assert!(m.valid(lower) && m.valid(upper));
        for mirror in 0..4 {
            let addr = 0x0200_1000 + mirror * 0x40_0000;
            let at = m.offset::<false>(addr, false, true).unwrap();
            let stamp = m.watch::<true>(addr).unwrap();
            m.store::<4>(at, mirror + 1);
            assert!(!m.valid(stamp) && !m.valid(upper) && m.valid(lower));
            assert_eq!(m.peek::<true>(0x02001000, 4), Some(mirror + 1));
        }
        m.versions[1] = u64::MAX - 1;
        let last = m.watch::<true>(0x02001000).unwrap();
        m.store::<1>(PAGE, 5);
        assert!(!m.valid(last));
        assert!(m.watch::<true>(0x02001000).is_none());
        m.remap();
        assert!(!m.valid(lower));
    }
    #[test]
    fn tightly_coupled_regions_are_cpu_local() {
        let mut m = ram();
        m.dtcm = 0x027e000a;
        assert_eq!(
            m.offset::<true>(0x027e3ffc, false, false),
            Some(DTCM + 0x3ffc)
        );
        assert_eq!(m.offset::<true>(0x027e3ffc, true, false), Some(0x3e3ffc));
        assert_eq!(m.offset::<true>(0x027e3ffc, false, true), Some(0x3e3ffc));
        assert_eq!(m.offset::<false>(0x027e3ffc, false, false), Some(0x3e3ffc));
        assert_eq!(m.offset::<true>(0x01ff8004, true, false), Some(ITCM + 4));
        for n in 0..4 {
            m.share = n;
            let a = m.offset::<true>(0x03000000, false, false);
            let b = m.offset::<false>(0x03000000, false, false);
            assert_eq!(
                a,
                [Some(SHARED), Some(SHARED + 0x4000), Some(SHARED), None][n as usize]
            );
            assert_eq!(
                b,
                [
                    Some(WORK),
                    Some(SHARED),
                    Some(SHARED + 0x4000),
                    Some(SHARED)
                ][n as usize]
            );
        }
    }
    #[test]
    fn reject_invalid_width_alignment_and_unknown_ranges() {
        let mut m = ram();
        m.control = 0x2078;
        for width in [1u8, 2, 4] {
            for addr in [
                0x01ff_ffff,
                0x0200_0000,
                0x023f_ffff,
                0x0240_0000,
                0x02ff_ffff,
                0x0300_0000,
                0x0300_0001,
                0xffff_ffff,
            ] {
                for delta in 0..=4 {
                    let a = u32::wrapping_add(addr, delta);
                    let expected =
                        (0x0200_0000..0x0300_0000).contains(&a) && a.is_multiple_of(width as u32);
                    assert_eq!(m.peek::<true>(a, width).is_some(), expected);
                }
            }
        }
        for w in [0, 3, 7, 8, 255] {
            assert_eq!(m.peek::<true>(0x02000000, w), None);
        }
    }
}
