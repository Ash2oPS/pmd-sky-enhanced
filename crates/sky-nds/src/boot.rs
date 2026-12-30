//! Direct NTR startup using an explicitly selected, unmodified local image.
//! Validate both initial ranges and the overlay *catalogue*. No overlay is
//! installed by the loader. Its position alone cannot identify executable code.
use sky_inspect::Program;
use std::io::{self, Cursor, Read};
use std::ops::Range;
use std::path::Path;

pub const IMAGE_SIZE: usize = 128 << 20;
pub const MAIN: u32 = 0x0200_0000;
pub const RAM: usize = 4 << 20;
const LAST: u32 = 0x023b_fe00;

pub(crate) fn invalid(what: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what)
}

#[inline]
pub(crate) fn word(b: &[u8], pos: usize) -> u32 {
    u32::from_le_bytes(b[pos..pos + 4].try_into().unwrap())
}

#[inline]
pub(crate) fn half(b: &[u8], pos: usize) -> u16 {
    u16::from_le_bytes([b[pos], b[pos + 1]])
}

#[derive(Clone, Debug)]
pub struct Segment {
    pub source: Range<usize>,
    pub target: Range<u32>,
    pub entry: u32,
}

impl Segment {
    fn validate(p: &Program, limit: usize) -> io::Result<Self> {
        let end = p
            .ram
            .checked_add(u32::try_from(p.size).map_err(|_| invalid("size"))?)
            .ok_or_else(|| invalid("load overflow"))?;
        let source = p.offset
            ..p.offset
                .checked_add(p.size)
                .ok_or_else(|| invalid("file overflow"))?;
        let target = p.ram..end;
        if source.start < 0x200
            || source.end > limit
            || (p.entry | p.ram | p.size as u32) & 3 != 0
            || p.ram < MAIN
            || end > LAST
            || !target.contains(&p.entry)
        {
            return Err(invalid("invalid direct boot program"));
        }
        Ok(Self {
            source,
            target,
            entry: p.entry,
        })
    }
}

fn separate<T: Ord>(a: &Range<T>, b: &Range<T>) -> bool {
    a.start >= b.end || b.start >= a.end
}

#[derive(Clone, Debug)]
pub struct Overlay {
    pub id: u32,
    pub source: Range<usize>,
    pub target: Range<u32>,
    pub bss_end: u32,
    pub vacant: bool,
}

impl Overlay {
    // This profile is the unmodified EU table. Other flag encodings,
    // transforms or storage layouts need a separate contract before boot.
    pub(crate) fn read_eu(
        image: &[u8],
        index: usize,
        directory: usize,
        fat: usize,
        arm9: &Segment,
        arm7: &Segment,
    ) -> io::Result<Self> {
        let entry = |base: usize, stride: usize| {
            index
                .checked_mul(stride)
                .and_then(|offset| base.checked_add(offset))
                .and_then(|at| image.get(at..))
                .and_then(|tail| tail.get(..stride))
                .ok_or_else(|| invalid("truncated overlay entry"))
        };
        let row = entry(directory, 32)?;
        let id = word(row, 0);
        if index >= 36 || id as usize != index || word(row, 24) != id || word(row, 28) != 0 {
            return Err(invalid("unsupported EU overlay identity or transformation"));
        }
        let file = entry(fat, 8)?;
        let source = word(file, 0) as usize..word(file, 4) as usize;
        let data = image
            .get(source.clone())
            .ok_or_else(|| invalid("invalid overlay source"))?;
        let base = word(row, 4);
        let len = word(row, 8);
        let end = base
            .checked_add(len)
            .ok_or_else(|| invalid("overlay range"))?;
        let bss_end = end
            .checked_add(word(row, 12))
            .ok_or_else(|| invalid("overlay BSS"))?;
        let first = word(row, 16);
        let last = word(row, 20);
        // The guest can reuse the ARM7 staging area after relocation.
        // A constructor range is metadata, never a grant to execute.
        if source.start < 0x200
            || !separate(&arm9.source, &source)
            || !separate(&arm7.source, &source)
            || base < MAIN
            || bss_end > LAST
            || (base | end | bss_end | first | last) & 3 != 0
            || !separate(&arm9.target, &(base..bss_end))
            || len == 0
            || data.len() != len as usize
            || first < base
            || last < first
            || last > end
        {
            return Err(invalid("unsupported EU overlay layout"));
        }
        let vacant = data == [0; 32] && end == bss_end;
        if vacant != matches!(index, 12 | 32 | 33 | 35) {
            return Err(invalid("unexpected empty EU overlay"));
        }
        Ok(Self {
            id,
            source,
            target: base..end,
            bss_end,
            vacant,
        })
    }
}

pub struct Cartridge {
    pub(crate) bytes: Box<[u8]>,
    /// Only the checked family mount enables the extra gameplay boundaries.
    pub(crate) families: bool,
    pub arm9: Segment,
    pub arm7: Segment,
    pub overlays: Vec<Overlay>,
    pub(crate) id: u32,
    /// Kept only in memory to bind saves to this exact input.
    pub fingerprint: [u8; 32],
}

impl Cartridge {
    pub fn open(path: &Path, expected: &str) -> io::Result<Self> {
        let mut file = sky_inspect::open_read_only(path)?;
        if file.metadata()?.len() != IMAGE_SIZE as u64 {
            return Err(invalid("unsupported image length"));
        }
        let mut bytes = vec![0; IMAGE_SIZE];
        file.read_exact(&mut bytes)?;
        if file.read(&mut [0])? != 0 {
            return Err(invalid("image changed"));
        }
        Self::from_bytes(bytes, expected)
    }

    pub fn from_bytes(bytes: Vec<u8>, expected: &str) -> io::Result<Self> {
        if bytes.len() != IMAGE_SIZE
            || expected.len() != 64
            || !expected.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err(invalid("expected a local image and SHA-256"));
        }
        let report = sky_inspect::inspect(&mut Cursor::new(&bytes))?;
        if !report.sha256.eq_ignore_ascii_case(expected) {
            return Err(invalid("image identity mismatch"));
        }
        let mut fingerprint = [0; 32];
        for (byte, pair) in fingerprint
            .iter_mut()
            .zip(report.sha256.as_bytes().as_chunks::<2>().0)
        {
            *byte = u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap();
        }
        let lang = report
            .eu_tables
            .ok_or_else(|| invalid("missing EU language tables"))?;
        if report.game_code != "C2SP"
            || report.revision != 0
            || !lang.known_cartridge_marker
            || lang.inconsistent_scripts != 0
            || lang.consistent_scripts == 0
            || report.arm9.overlays != 36
            || report.arm7.overlays != 0
            || report.arm9.compressed_overlays != 0
        {
            return Err(invalid("unsupported cartridge profile"));
        }
        let arm9 = Segment::validate(&report.arm9, report.used_bytes)?;
        let arm7 = Segment::validate(&report.arm7, report.used_bytes)?;
        if !separate(&arm9.source, &arm7.source) || !separate(&arm9.target, &arm7.target) {
            return Err(invalid("initial programs overlap"));
        }
        let directory = word(&bytes, 0x50) as usize;
        let fat = word(&bytes, 0x48) as usize;
        let mut overlays = Vec::with_capacity(report.arm9.overlays);
        let fnt = word(&bytes, 0x40) as usize;
        // All three table bounds have already been checked by sky-inspect.
        let reserved = [
            fnt..fnt + word(&bytes, 0x44) as usize,
            fat..fat + report.fat_entries * 8,
            directory..directory + report.arm9.overlays * 32,
        ];
        let mut previous_end = 0;
        // sky-inspect has checked both tables and the file IDs in this same
        // immutable buffer. Check the DS physical placement before recording it.
        for i in 0..report.arm9.overlays {
            let overlay = Overlay::read_eu(&bytes, i, directory, fat, &arm9, &arm7)?;
            if overlay.source.start < previous_end
                || reserved.iter().any(|r| !separate(r, &overlay.source))
            {
                return Err(invalid("overlapping EU overlay allocation"));
            }
            previous_end = overlay.source.end;
            overlays.push(overlay);
        }
        // Standard mask-ROM density encoding, 128 MiB. Both the bus and
        // firmware parameter area expose the same identifier.
        let id = (((bytes.len() >> 20) as u32 - 1) << 8) | 0xc2;
        Ok(Self {
            bytes: bytes.into_boxed_slice(),
            families: false,
            arm9,
            arm7,
            overlays,
            id,
            fingerprint,
        })
    }

    pub(crate) fn start_ram(&self, user: &[u8]) -> Box<[u8]> {
        let mut ram = vec![0; RAM].into_boxed_slice();
        for p in [&self.arm9, &self.arm7] {
            let start = (p.target.start - MAIN) as usize;
            ram[start..start + p.source.len()].copy_from_slice(&self.bytes[p.source.clone()]);
        }
        let page = &mut ram[RAM - 0x800..];
        page[0x600..0x770].copy_from_slice(&self.bytes[..0x170]);
        page[0x480..0x4f0].copy_from_slice(&user[..0x70]);
        for base in [0, 0x400] {
            for at in [base, base + 4] {
                page[at..at + 4].copy_from_slice(&self.id.to_le_bytes());
            }
            page[base + 8..base + 10].copy_from_slice(&self.bytes[0x15e..0x160]);
            page[base + 10..base + 12].copy_from_slice(&self.bytes[0x6c..0x6e]);
        }
        for (at, value) in [
            (0x10, 0xffffu16),
            (0x50, 0x5835),
            (0x410, 0x5835),
            (0x430, 0xffff),
            (0x440, 1),
        ] {
            page[at..at + 2].copy_from_slice(&value.to_le_bytes());
        }
        ram
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn program() -> Program {
        Program {
            offset: 0x1000,
            entry: MAIN + 4,
            ram: MAIN,
            size: 8,
            overlays: 0,
            compressed_overlays: 0,
            overlay_bases: Default::default(),
        }
    }
    #[test]
    fn exact_boundaries_and_negative_layouts() {
        let mut p = program();
        let s = Segment::validate(&p, 0x1008).unwrap();
        assert_eq!(s.source, 0x1000..0x1008);
        assert!(Segment::validate(&p, 0x1007).is_err());
        assert!(!separate(&s.target, &(MAIN + 4..MAIN + 8)));
        assert!(separate(&s.target, &(MAIN + 8..MAIN + 12)));
        for entry in [MAIN - 4, MAIN + 1, MAIN + 8, u32::MAX] {
            p.entry = entry;
            assert!(Segment::validate(&p, 0x2000).is_err());
        }
        p.entry = MAIN;
        p.offset = usize::MAX - 4;
        assert!(Segment::validate(&p, usize::MAX).is_err());
        p = program();
        p.ram = u32::MAX - 3;
        assert!(Segment::validate(&p, usize::MAX).is_err());
        p.ram = LAST - 4;
        assert!(Segment::validate(&p, usize::MAX).is_err());
    }
    #[test]
    fn only_a_complete_image_can_be_accepted() {
        assert!(Cartridge::from_bytes(vec![0; 512], &"0".repeat(64)).is_err());
    }
}
