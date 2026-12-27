//! Test-only witnesses for the checked RAM view. All addresses are synthetic.

use super::*;

fn blank() -> Memory {
    Memory::new(vec![0; RAM].into_boxed_slice())
}

#[test]
fn legal_4_gib_tcm_window_includes_the_last_byte_without_wrapping() {
    let mut m = blank();
    m.control = 0x40000;
    m.itcm = 0x2e;
    for a in [0, 0x1000, 0x0200_0000, 0x8000_0000, 0xffff_fffc, u32::MAX] {
        assert_eq!(
            m.offset::<true>(a, true, false),
            Some(ITCM + (a as usize % 32768)),
            "{a:08x}"
        );
    }
    assert_eq!(m.offset::<false>(u32::MAX, true, false), None);
    assert_eq!(m.offset::<true>(u32::MAX, false, true), None);
    m.control = 0x10000;
    m.dtcm = 0x2e;
    for a in [0, 0x1000, 0x0200_0000, 0x8000_0000, 0xffff_fffc, u32::MAX] {
        assert_eq!(
            m.offset::<true>(a, false, false),
            Some(DTCM + (a as usize % 16384)),
            "{a:08x}"
        );
    }
    assert_eq!(m.offset::<true>(u32::MAX, true, false), None);
    assert_eq!(m.offset::<true>(u32::MAX, false, true), None);
    for code in 3..=23 {
        assert_eq!(region_size(code * 2), 1_u64 << (code + 9));
    }
    for code in [0, 1, 2, 24, 31] {
        assert_eq!(region_size(code * 2), 4096);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Route {
    Fetch,
    Read,
    Write,
    DmaRead,
    DmaWrite,
}

impl Route {
    fn dma(self) -> bool {
        matches!(self, Self::DmaRead | Self::DmaWrite)
    }

    fn writes(self) -> bool {
        matches!(self, Self::Write | Self::DmaWrite)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rejection {
    Width,
    Overflow,
    Alignment,
    Missing,
    Overlap,
    Discontinuous,
}

// A strict, test-only observer of the existing physical paths. The actual
// CPU handles architectural alignment/rotation and open-bus reads separately.
fn checked<const NINE: bool>(
    mem: &mut Memory,
    route: Route,
    a: u32,
    width: u8,
    value: u32,
) -> Result<(usize, u32), Rejection> {
    if !matches!(width, 1 | 2 | 4) {
        return Err(Rejection::Width);
    }
    let mask = u32::from(width) - 1;
    let last = a.checked_add(mask).ok_or(Rejection::Overflow)?;
    if a & mask != 0 {
        return Err(Rejection::Alignment);
    }
    let fetch = route == Route::Fetch;
    if NINE
        && !fetch
        && !route.dma()
        && mem.control & 0x50000 == 0x50000
        && u64::from(a) < region_size(mem.itcm)
        && u64::from(a.wrapping_sub(mem.dtcm_base())) < region_size(mem.dtcm)
    {
        return Err(Rejection::Overlap);
    }
    let offset = mem
        .offset::<NINE>(a, fetch, route.dma())
        .ok_or(Rejection::Missing)?;
    if mem.offset::<NINE>(last, fetch, route.dma()) != Some(offset + mask as usize)
        || offset + mask as usize >= mem.bytes.len()
    {
        return Err(Rejection::Discontinuous);
    }
    if route.writes() {
        match width {
            1 => mem.store::<1>(offset, value),
            2 => mem.store::<2>(offset, value),
            _ => mem.store::<4>(offset, value),
        }
    }
    let read = match width {
        1 => mem.load::<1>(offset),
        2 => mem.load::<2>(offset),
        _ => mem.load::<4>(offset),
    };
    Ok((offset, read))
}

// Independent byte table: no CP15 size decoder, bitmask mirroring, or calls
// to the mapping implementation. Local RAM overlays precede ordinary regions.
#[derive(Clone, Copy)]
struct Window {
    lo: u64,
    hi: u64,
    backing: usize,
    period: u64,
    local: bool,
}

impl Window {
    fn resolve(self, a: u64) -> Option<usize> {
        (self.lo..self.hi)
            .contains(&a)
            .then(|| self.backing + ((a - self.lo) % self.period) as usize)
    }
}

#[derive(Clone, Copy, Debug)]
enum Profile {
    Boot,
    Relocated,
    Disabled,
    Overlap,
}

impl Profile {
    fn configure(self, m: &mut Memory) {
        m.control = if matches!(self, Self::Disabled) {
            0x2078
        } else {
            0x52078
        };
        m.itcm = if matches!(self, Self::Relocated) {
            0x0c
        } else {
            0x20
        };
        m.dtcm = match self {
            Self::Relocated => 0x027e_000a,
            Self::Overlap => 0x0000_000a,
            _ => 0x0300_000a,
        };
        m.remap();
    }

    fn table(self, nine: bool, share: u8, route: Route) -> Vec<Window> {
        let mut table = Vec::new();
        let mut add = |lo, hi, backing, period, local| {
            table.push(Window {
                lo,
                hi,
                backing,
                period,
                local,
            });
        };
        if nine && !route.dma() && !matches!(self, Self::Disabled) {
            let end = if matches!(self, Self::Relocated) {
                32_768
            } else {
                0x0200_0000
            };
            add(0, end, 4_292_608, 32_768, true);
            if route != Route::Fetch {
                let base = match self {
                    Self::Relocated => 0x027e_0000,
                    Self::Overlap => 0,
                    _ => 0x0300_0000,
                };
                add(base, base + 16_384, 4_325_376, 16_384, true);
            }
        }
        add(0x0200_0000, 0x0300_0000, 0, 4_194_304, false);
        if nine {
            let regions = [
                Some((4_194_304, 32_768)),
                Some((4_210_688, 16_384)),
                Some((4_194_304, 16_384)),
                None,
            ];
            if let Some((at, period)) = regions[share as usize] {
                add(0x0300_0000, 0x0400_0000, at, period, false);
            }
        } else {
            let regions = [
                (4_227_072, 65_536),
                (4_194_304, 16_384),
                (4_210_688, 16_384),
                (4_194_304, 32_768),
            ];
            let (at, period) = regions[share as usize];
            add(0x0300_0000, 0x0380_0000, at, period, false);
            add(0x0380_0000, 0x0400_0000, 4_227_072, 65_536, false);
        }
        table
    }
}

fn reference(table: &[Window], a: u32, width: u8) -> Result<usize, Rejection> {
    if width == 0 || !width.is_power_of_two() || width > 4 {
        return Err(Rejection::Width);
    }
    let from = u64::from(a);
    let span = u64::from(width);
    if from + span > 1 << 32 {
        return Err(Rejection::Overflow);
    }
    if !from.is_multiple_of(span) {
        return Err(Rejection::Alignment);
    }
    let mut first = None;
    for delta in 0..span {
        let mut selected = None;
        for &region in table {
            if let Some(offset) = region.resolve(from + delta) {
                if selected.is_some() && region.local {
                    return Err(Rejection::Overlap);
                }
                selected.get_or_insert(offset);
            }
        }
        let offset = selected.ok_or(Rejection::Missing)?;
        let base = *first.get_or_insert(offset);
        if base + delta as usize != offset {
            return Err(Rejection::Discontinuous);
        }
    }
    first.ok_or(Rejection::Missing)
}

fn boundaries(table: &[Window]) -> Vec<u32> {
    let mut addresses = Vec::new();
    let mut around = |at: u64| {
        for delta in -4_i64..=4 {
            if let Ok(a) = u32::try_from(at as i64 + delta) {
                addresses.push(a);
            }
        }
    };
    for at in [
        0,
        4096,
        0x0200_0000,
        0x027e_0000,
        0x027e_4000,
        0x0300_0000,
        0x0380_0000,
        0x0400_0000,
        1 << 32,
    ] {
        around(at);
    }
    for region in table {
        let mut cursor = region.lo;
        while cursor <= region.hi {
            around(cursor);
            cursor += region.period;
        }
    }
    addresses.sort_unstable();
    addresses.dedup();
    addresses
}

fn pattern() -> Vec<u8> {
    (0..4_341_760)
        .map(|i| (i * 61 + i / 256 * 73 + i / 65536 * 109) as u8)
        .collect()
}

fn sweep<const NINE: bool>(m: &mut Memory, original: &[u8], totals: &mut [usize; 7]) {
    let mut versions = m.versions.to_vec();
    for mode in [Profile::Boot, Profile::Relocated, Profile::Disabled] {
        mode.configure(m);
        for share in 0..=3 {
            m.share = share;
            m.remap();
            for route in [
                Route::Fetch,
                Route::Read,
                Route::Write,
                Route::DmaRead,
                Route::DmaWrite,
            ] {
                let windows = mode.table(NINE, share, route);
                let addresses = boundaries(&windows);
                for width in [1, 2, 4] {
                    let bytes = usize::from(width);
                    for &a in &addresses {
                        let expect = reference(&windows, a, width);
                        let value = a.rotate_left(8) ^ 0xa53c_d62b;
                        let got = checked::<NINE>(m, route, a, width, value);
                        assert_eq!(
                            got.map(|(i, _)| i),
                            expect,
                            "{NINE} {mode:?} {share} {route:?} {a:08x}/{width}"
                        );
                        if route == Route::Read {
                            assert_eq!(m.peek::<NINE>(a, width), got.ok().map(|(_, v)| v));
                        }
                        match got {
                            Ok((index, data)) => {
                                totals[route as usize] += 1;
                                let mut expected = 0;
                                for byte in 0..bytes {
                                    let part = if route.writes() {
                                        (value >> (byte * 8)) as u8
                                    } else {
                                        original[index + byte]
                                    };
                                    expected += u32::from(part) << (byte * 8);
                                }
                                assert_eq!(
                                    data, expected,
                                    "{NINE} {mode:?} {share} {route:?} {a:08x}/{width}"
                                );
                                if route.writes() {
                                    versions[index / 4096] += 1;
                                    assert_eq!(m.versions[index / 4096], versions[index / 4096]);
                                    // Restore only the cells belonging to an accepted write.
                                    m.bytes[index..index + bytes]
                                        .copy_from_slice(&original[index..index + bytes]);
                                }
                            }
                            Err(_) => {
                                totals[5] += 1;
                                totals[6] += usize::from(route.writes());
                            }
                        }
                    }
                }
            }
        }
        assert!(m.bytes.as_ref() == original);
        assert!(m.versions.as_ref() == versions);
    }
}

#[test]
fn all_ram_window_edges_and_mirrors_match_the_byte_table() {
    let mut m = blank();
    let original = pattern();
    m.bytes.copy_from_slice(&original);
    m.versions.fill(1);
    let mut totals = [0; 7];
    sweep::<true>(&mut m, &original, &mut totals);
    sweep::<false>(&mut m, &original, &mut totals);
    println!(
        "ram_edges fetch={} reads={} writes={} dma_reads={} dma_writes={} refused={} refused_writes={}",
        totals[0], totals[1], totals[2], totals[3], totals[4], totals[5], totals[6]
    );
}

#[test]
fn rejected_probe_operations_preserve_all_ram_and_page_generations() {
    let mut m = blank();
    let original = pattern();
    m.bytes.copy_from_slice(&original);
    m.versions.fill(29);
    Profile::Overlap.configure(&mut m);
    let table = Profile::Overlap.table(true, 3, Route::Write);
    let mut rejected = 0;
    for a in [
        0,
        1,
        4095,
        0x3ffc,
        0x4000,
        0x0400_0000,
        0xffff_fffd,
        u32::MAX,
    ] {
        for width in [0, 1, 2, 3, 4, 5, 8, 255] {
            if let Err(reason) = reference(&table, a, width) {
                assert_eq!(
                    checked::<true>(&mut m, Route::Write, a, width, 0),
                    Err(reason)
                );
                rejected += 1;
            }
        }
    }
    assert_eq!(rejected, 61);
    assert!(m.bytes.as_ref() == original);
    assert!(m.versions.iter().all(|&n| n == 29));
    // Keep the unresolved hardware priority visible. The runtime currently
    // selects DTCM for data and ITCM for instructions, the witness declines.
    assert_eq!(m.offset::<true>(0, false, false), Some(DTCM));
    assert_eq!(m.offset::<true>(0, true, false), Some(ITCM));
    assert_eq!(
        checked::<true>(&mut m, Route::Write, 0, 4, 0),
        Err(Rejection::Overlap)
    );
}

// Expose the penultimate generation to the integrated cache test only.
impl Memory {
    pub(crate) fn stage_saturated_page(&mut self, pc: u32) {
        let page = self.offset::<true>(pc, true, false).unwrap() / PAGE;
        self.versions[page] = u64::MAX - 1;
    }
}

#[test]
fn fragmented_mutations_invalidate_only_touched_pages_and_remaps_never_wrap() {
    let mut m = blank();
    let mut seen = Vec::new();
    for at in (0x0200_0000..0x0240_0000).step_by(4096) {
        seen.push(m.watch::<true>(at).unwrap());
    }
    for at in (0x0300_0000..0x0300_8000).step_by(4096) {
        seen.push(m.watch::<false>(at).unwrap());
    }
    for at in (0x0380_0000..0x0381_0000).step_by(4096) {
        seen.push(m.watch::<false>(at).unwrap());
    }
    for at in (0..32_768).step_by(4096) {
        seen.push(m.watch::<true>(at).unwrap());
    }
    assert_eq!(seen.len(), 1056);
    assert!(seen.iter().enumerate().all(|(i, s)| s.page == i));
    assert_eq!(m.versions.iter().filter(|&&v| v != 0).count(), seen.len());
    for block in (0..1024).step_by(2) {
        let alias = 0x02c0_0000 + block * 4096;
        let index = m.offset::<false>(alias, false, true).unwrap();
        m.store::<4>(index, block);
    }
    for (i, &stamp) in seen.iter().enumerate() {
        assert_eq!(m.valid(stamp), i >= 1024 || i % 2 == 1);
    }
    let valid = seen.iter().filter(|&&s| m.valid(s)).count();
    assert_eq!(valid, 544);
    m.mapping = u64::MAX - 1;
    let last = m.watch::<true>(0x0200_0000).unwrap();
    m.remap();
    m.remap();
    assert!(!m.valid(last));
    assert!(m.watch::<true>(0x0200_0000).is_none());
    assert_eq!(m.mapping, u64::MAX);
    println!(
        "physical_pages={} executable_pages={} still_valid={} ram_bytes={} generation_bytes={} state_bytes={}",
        m.versions.len(),
        seen.len(),
        valid,
        m.bytes.len(),
        std::mem::size_of_val(&*m.versions),
        std::mem::size_of::<Memory>()
    );
}

#[test]
fn million_accesses_per_path_cover_four_mirrors_and_1024_pages() {
    use std::{hint::black_box, time::Instant};

    const COUNT: u32 = 1_000_000;
    fn address(i: u32) -> u32 {
        let page = (i * 67) % 1024;
        let word = (page * 41) % 1024;
        0x0200_0000 + ((i / 1024) % 4) * 0x40_0000 + page * 4096 + word * 4
    }
    let mut m = blank();
    let mut stamps = Vec::new();
    for n in 0..1024 {
        let physical = n * 4096 + (n * 41 % 1024) * 4;
        m.bytes[physical..physical + 4].copy_from_slice(&(37 * n as u32 + 1).to_le_bytes());
    }
    let expected: u64 = (0..COUNT)
        .map(|i| u64::from((i * 67 % 1024) * 37 + 1))
        .sum();
    let start = Instant::now();
    let mut fetched = 0_u64;
    for i in 0..COUNT {
        let a = black_box(address(i));
        let offset = m.offset::<true>(a, true, false).unwrap();
        fetched += u64::from(m.load::<4>(offset));
    }
    let fetch_ns = start.elapsed().as_nanos();
    assert_eq!(fetched, expected);
    let start = Instant::now();
    let mut loaded = 0_u64;
    for i in 0..COUNT {
        loaded += u64::from(m.peek::<true>(black_box(address(i)), 4).unwrap());
    }
    let read_ns = start.elapsed().as_nanos();
    assert_eq!(loaded, expected);
    let start = Instant::now();
    for i in 0..COUNT {
        let offset = m
            .offset::<false>(black_box(address(i)), false, true)
            .unwrap();
        m.store::<4>(offset, i);
    }
    let write_ns = start.elapsed().as_nanos();
    black_box(&m.bytes);
    assert_eq!(m.peek::<true>(address(COUNT - 1), 4), Some(COUNT - 1));
    assert!(m.versions.iter().all(|&v| v == 0));
    for page in 0..1024 {
        stamps.push(m.watch::<true>(0x0200_0000 + page * 4096).unwrap());
    }
    let start = Instant::now();
    let mut invalidations = 0;
    for i in 0..COUNT {
        let a = black_box(address(i));
        let offset = m.offset::<false>(a, false, true).unwrap();
        m.store::<4>(offset, !i);
        let stamp = &mut stamps[offset / 4096];
        invalidations += u32::from(!m.valid(*stamp));
        *stamp = m.watch::<true>(a).unwrap();
    }
    let tracked_ns = start.elapsed().as_nanos();
    assert_eq!(invalidations, COUNT);
    assert_eq!(m.peek::<true>(address(COUNT - 1), 4), Some(!(COUNT - 1)));
    assert_eq!(m.versions.iter().sum::<u64>(), u64::from(COUNT) + 1024);
    println!(
        "operations={COUNT} sum={expected} fetch_ns={fetch_ns} read_ns={read_ns} write_ns={write_ns} store_check_refresh_ns={tracked_ns} invalidated={invalidations}"
    );
}
