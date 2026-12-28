//! Synthetic transfer edges and opt-in checks on the supplied EU image.
use super::*;
use std::time::Instant;

const DMA: u32 = 0x0400_00b0;
const ROM: u32 = 0x0400_01a4;
const PORT: u32 = 0x0410_0010;
const READY: u32 = 1 << 23;
const BUSY: u32 = 1 << 31;
const CARD_IRQ: u32 = 1 << 19;
const DMA_IRQ: u32 = 1 << 8;
const DST: u32 = MAIN + 0x1fffc;
const SOURCE: u32 = 0x1ff9;

fn reference(i: u32) -> u32 {
    // Independent address arithmetic for the synthetic 4 KiB card page.
    let start = 4096 + (4088 + 4 * i) % 4096;
    u32::from_le_bytes(std::array::from_fn(|j| {
        let n = start + j as u32;
        (n * 7 + n / 256 * 11) as u8
    }))
}

fn through_line<const NINE: bool>(size: u32, words: u32, slow: bool) {
    let mut m = fixture();
    let p = usize::from(!NINE);
    let (gap, clock) = if slow { (256, 8) } else { (416, 5) };
    let start = clock * (12 + gap);
    let end = DST + 4 * words;
    for a in [DST - 4, end] {
        m.hw.write::<true, 4>(a, 0xdead_beef, false);
    }
    let pages: Vec<_> = (DST..end)
        .step_by(4)
        .filter(|a| *a == DST || a % 4096 == 0)
        .map(|a| m.hw.mem.watch::<true>(a).unwrap())
        .collect();
    let channel = if NINE { 0x2d00_0000 } else { 0x2500_0000 };
    dma::<NINE>(&mut m.hw, PORT, DST + 3, channel | words);
    issue::<NINE>(
        &mut m.hw,
        SOURCE,
        (size << 24) | (u32::from(slow) << 27) | gap,
    );
    assert_eq!(m.hw.io[p].w(0x1a4) & (BUSY | READY), BUSY);
    m.trace_io(words as usize + 1, 0, 0);
    let now = Instant::now();
    m.frame(0, None, false).unwrap();
    let elapsed = now.elapsed();
    assert_eq!(m.events().len(), words as usize);
    assert_eq!(m.words_read(), u64::from(words));
    for (i, e) in m.events().iter().enumerate() {
        let n = i as u32;
        let expected = reference(n);
        assert_eq!(
            (e.nine, e.cycle, e.addr, e.width, e.write, e.value),
            (
                NINE,
                u64::from(start + 4 * clock * n),
                PORT,
                4,
                false,
                expected
            )
        );
        assert_eq!(m.peek::<false>(DST + 4 * n, 4), Some(expected));
    }
    assert!(pages.iter().all(|s| !m.hw.mem.valid(*s)));
    assert_eq!(m.hw.irq_flags[p], CARD_IRQ | DMA_IRQ);
    assert_eq!(m.hw.irq_flags[p ^ 1], 0);
    assert_eq!(m.hw.io[p].w(0x1a4) & (BUSY | READY), 0);
    assert_eq!(m.hw.io[p].w(0xb8) & BUSY, 0);
    for a in [DST - 4, end] {
        assert_eq!(m.peek::<true>(a, 4), Some(0xdead_beef));
    }
    println!(
        "card arm9={NINE} words={words} pages={} last={} trace_bytes={} frame_us={}",
        pages.len(),
        start + 4 * clock * (words - 1),
        m.events().capacity() * size_of::<IoEvent>(),
        elapsed.as_micros()
    );
}

#[test]
fn busproof_card_dma_spans_lines_and_wraps_only_inside_the_source_page() {
    for slow in [false, true] {
        through_line::<true>(7, 1, slow);
        through_line::<false>(1, 128, slow);
        through_line::<true>(6, 4096, slow);
    }
}

#[test]
fn busproof_overlapping_immediate_dma_consumes_previous_units_in_bus_order() {
    for width in [2, 4] {
        let mut m = fixture();
        for i in 0..6 {
            m.hw.write::<true, 2>(DST + width * i, i + 1, false);
        }
        let flags = if width == 4 { 1 << 26 } else { 0 };
        dma::<true>(&mut m.hw, DST + 1, DST + 0x40_0000 + width + 1, flags | 4);
        for i in 0..6 {
            assert_eq!(
                m.peek::<true>(DST + width * i, width as u8),
                Some(if i == 5 { 6 } else { 1 })
            );
        }
        assert_eq!(m.hw.irq_flags, [DMA_IRQ, 0]);
    }
}

#[test]
fn busproof_alias_write_before_and_after_first_word_preserves_both_generations() {
    let mut m = fixture();
    dma::<true>(&mut m.hw, PORT, DST, 0x2d00_0002);
    issue::<true>(&mut m.hw, SOURCE, 1 << 24);
    m.interval(59).unwrap();
    assert_eq!(m.words_read(), 0);
    // ARM7 writes through a mirror at issue clock 59. DMA becomes visible
    // at 60, before the next CPU issue. A subsequent CPU write wins.
    let alias = DST + 0x40_0000;
    m.hw.write::<false, 4>(alias, 1, false);
    let before = m.hw.mem.watch::<true>(DST).unwrap();
    let after = m.hw.mem.watch::<true>(DST + 4).unwrap();
    m.interval(1).unwrap();
    assert_eq!(m.words_read(), 1);
    assert_eq!(m.peek::<true>(DST, 4), Some(reference(0)));
    assert!(!m.hw.mem.valid(before) && m.hw.mem.valid(after));
    let first = m.hw.mem.watch::<true>(DST).unwrap();
    m.hw.write::<false, 4>(alias, 2, false);
    assert!(!m.hw.mem.valid(first));
    let current = m.hw.mem.watch::<true>(DST).unwrap();
    m.interval(20).unwrap();
    assert!(m.hw.mem.valid(current) && !m.hw.mem.valid(after));
    assert_eq!(m.peek::<true>(DST, 4), Some(2));
    assert_eq!(m.peek::<true>(DST + 4, 4), Some(reference(1)));
    assert_eq!(m.hw.irq_flags, [DMA_IRQ, 0]);
    // DMA stopped, but the longer card request still owns the port.
    m.interval(20).unwrap();
    assert_eq!(
        m.hw.read::<true, 4>(ROM, false) & (BUSY | READY),
        BUSY | READY
    );
    m.hw.read::<false, 4>(PORT, false);
    assert_eq!(m.words_read(), 2);
    assert_eq!(m.hw.read::<true, 4>(PORT, false), reference(2));
    assert_eq!(m.words_read(), 3);
    assert_eq!(m.peek::<true>(DST + 8, 4), Some(0));
}

fn fixture() -> Machine {
    let mut m = system(&[HALT], &[HALT], true);
    m.hw.cart.bytes = (0..8192).map(|i| (i * 7 + i / 256 * 11) as u8).collect();
    m.set_precise_bus(true);
    m.hw.render = false;
    m
}

fn issue<const NINE: bool>(hw: &mut Hardware, address: u32, control: u32) {
    hw.write::<NINE, 2>(ROM - 4, 0xc000, false);
    hw.write::<NINE, 1>(ROM + 4, 0xb7, false);
    for (i, b) in address.to_be_bytes().into_iter().enumerate() {
        hw.write::<NINE, 1>(ROM + 5 + i as u32, b as u32, false);
    }
    hw.write::<NINE, 4>(ROM, BUSY | control, false);
}

fn dma<const NINE: bool>(hw: &mut Hardware, src: u32, dst: u32, control: u32) {
    hw.write::<NINE, 4>(DMA, src, false);
    hw.write::<NINE, 4>(DMA + 4, dst, false);
    hw.write::<NINE, 4>(DMA + 8, BUSY | (1 << 30) | control, false);
}

#[test]
fn busproof_partial_control_writes_cannot_forge_readiness() {
    let mut m = fixture();
    issue::<true>(&mut m.hw, SOURCE, 7 << 24);
    m.hw.write::<true, 1>(ROM + 2, 0x80, false);
    assert_eq!(m.hw.read::<true, 4>(ROM, false) & READY, 0);
    m.interval(60).unwrap();
    m.hw.write::<true, 1>(ROM + 2, 0, false);
    assert_eq!(m.hw.read::<true, 4>(ROM, false) & READY, READY);
}

#[test]
fn busproof_cancel_does_not_publish_a_late_dma_word() {
    let mut m = fixture();
    dma::<true>(&mut m.hw, PORT, DST, 0x2d00_0002);
    issue::<true>(&mut m.hw, SOURCE, 1 << 24);
    m.interval(79).unwrap();
    assert_eq!(m.words_read(), 1);
    let stamp = m.hw.mem.watch::<true>(DST + 4).unwrap();
    m.hw.write::<true, 4>(ROM, 0, false);
    m.interval(2130).unwrap();
    assert_eq!(m.words_read(), 1);
    assert!(m.hw.mem.valid(stamp));
    assert_eq!(m.hw.irq_flags, [0; 2]);
    assert_eq!(m.hw.read::<true, 4>(ROM, false) & (BUSY | READY), 0);
}

#[test]
fn busproof_rejected_nested_dma_cannot_signal_completion() {
    let mut m = fixture();
    // The first transfer starts another immediate channel and is refused.
    m.hw.write::<true, 4>(DST, BUSY | 1, false);
    dma::<true>(&mut m.hw, DST, DMA + 20, 0x0400_0002);
    assert_eq!(m.hw.fault, Some(DeviceFault::InvalidDma));
    assert_eq!(m.hw.irq_flags, [0; 2]);
}

#[test]
fn busproof_partial_card_read_stops_before_unmapped_storage() {
    // A deliberately tiny synthetic backing has no second half-page.
    let mut m = system(&[HALT], &[HALT], false);
    let last = m.hw.cart.bytes.len() as u32 - 4;
    dma::<true>(&mut m.hw, PORT, DST, 0x2d00_0002);
    issue::<true>(&mut m.hw, last, 1 << 24);
    m.hw.advance(60);
    let suffix = m.hw.mem.watch::<true>(DST + 4).unwrap();
    m.hw.advance(20);
    assert_eq!(m.hw.fault, Some(DeviceFault::InvalidTransfer));
    assert!(m.hw.mem.valid(suffix));
    assert_eq!(m.words_read(), 1);
    assert_eq!(m.hw.irq_flags, [0; 2]);
}

// Independent reconstruction for the two retail commands observed at startup.
// The register trace is kept in memory only. Compare against source slices,
// never against the card's internal cursor or latch.
fn compare_reads(m: &Machine) {
    let mut command = [0u8; 8];
    let mut address = None;
    let mut remaining = 0;
    let mut ready = false;
    let mut deadline = 0;
    let mut period = 0;
    let mut starts = [0; 2];
    let mut reads = 0;
    for (index, e) in m.events().iter().enumerate() {
        if (ROM + 4..ROM + 12).contains(&e.addr) && e.write {
            assert!(e.nine && e.width == 1);
            command[(e.addr - ROM - 4) as usize] = e.value as u8;
        } else if e.addr == ROM {
            assert!(e.nine && e.width == 4);
            if e.write {
                assert!(e.value & BUSY != 0 && remaining == 0);
                let clock = if e.value & (1 << 27) == 0 { 5 } else { 8 };
                deadline = e.cycle + clock * (12 + u64::from(e.value & 8191));
                period = 4 * clock;
                match (command[0], (e.value >> 24) & 7) {
                    (0xb8, 7) => {
                        address = None;
                        remaining = 1;
                        starts[0] += 1;
                    }
                    (0xb7, 1) => {
                        let start = u32::from_be_bytes(command[1..5].try_into().unwrap()) as usize;
                        assert!(start.is_multiple_of(512) && start + 512 <= m.hw.cart.bytes.len());
                        address = Some(start);
                        remaining = 128;
                        starts[1] += 1;
                    }
                    _ => panic!("unrecognized request at event {index}"),
                }
            } else {
                assert_eq!(
                    e.value & BUSY != 0,
                    remaining != 0,
                    "busy flag at event {index}"
                );
                ready = e.value & READY != 0;
                if ready {
                    assert!(remaining > 0 && e.cycle >= deadline);
                }
            }
        } else if e.addr == PORT {
            assert!(e.nine && !e.write && e.width == 4 && ready && remaining > 0);
            let expected = if let Some(at) = address {
                address = Some(at + 4);
                u32::from_le_bytes(m.hw.cart.bytes[at..at + 4].try_into().unwrap())
            } else {
                ((m.hw.cart.bytes.len() as u32 / (1 << 20) - 1) << 8) | 0xc2
            };
            assert!(e.value == expected, "word {reads} differs");
            remaining -= 1;
            reads += 1;
            ready = false;
            deadline = e.cycle + period;
        }
    }
    assert_eq!(remaining, 0);
    assert_eq!(starts, [821, 283]);
    assert_eq!(reads, m.words_read());
    assert_eq!(reads, 37045);
}

#[test]
#[ignore = "explicit local EU image and independent SHA-256"]
fn private_eu_transfer_counts() {
    let path = std::env::var_os("SKY_TRANSFER_IMAGE").unwrap();
    let sha = std::env::var("SKY_TRANSFER_SHA").unwrap();
    let mut baseline = None;
    for traced in [true, false] {
        let cart = Cartridge::open(std::path::Path::new(&path), &sha).unwrap();
        let mut m = Machine::new(cart);
        if traced {
            m.trace_io(1_000_000, 0, 21);
        }
        let mut counts = [0; 22];
        let start = Instant::now();
        for count in &mut counts {
            assert!(m.frame(0, None, false).is_ok());
            *count = m.words_read();
        }
        let elapsed = start.elapsed();
        let state = (
            counts,
            m.cores()
                .map(|c| (c.regs, c.cpsr, c.interrupts, c.instructions)),
        );
        assert_eq!(m.cycles(), 22 * 560190);
        println!(
            "transfer trace={traced} events={} words={} elapsed_us={}",
            m.events().len(),
            m.words_read(),
            elapsed.as_micros()
        );
        if traced {
            assert!(m.events().len() < 1_000_000);
            compare_reads(&m);
            baseline = Some(state);
        } else {
            assert!(
                baseline == Some(state),
                "end state or per-frame access count differs"
            );
        }
    }
}
