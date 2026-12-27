//! Exercise the real cache against the real RAM mapping, without a cartridge.

use super::*;
use crate::cpu::{Bus, translate::CodeBus};

const LOWER: u32 = MAIN + 0x4ffc;
const UPPER: u32 = LOWER + 4;

fn at(m: &mut Machine, pc: u32, thumb: bool, cycles: u32) -> u32 {
    let a = &mut m.a;
    a.cpu.r[15] = pc;
    assert!(
        a.cpu
            .set_cpsr((a.cpu.cpsr & !0x20) | (u32::from(thumb) << 5))
    );
    a.engine
        .run(&mut a.cpu, &mut Port::<true>(&mut m.hw), cycles)
        .unwrap()
        .instructions
}

#[test]
fn fetch_data_and_dma_have_distinct_views_and_widths_at_the_tcm_overlay() {
    let mut m = system(&[HALT], &[HALT], true);
    let at = 0x027e_0000;
    let mut p = Port::<true>(&mut m.hw);
    p.cp_write(9, 1, 0, at | 0x0a);
    for delta in [0, 0x3ffc] {
        let address = at + delta;
        p.0.write::<false, 4>(address, 0x7766_5544, true);
        let tag = p.watch(address).unwrap();
        p.write32(address, 0x4433_2211);
        assert!(p.valid(tag));
        assert_eq!(p.read8(address + 1), 0x22);
        assert_eq!(p.read16(address + 2), 0x4433);
        assert_eq!(p.read32(address), 0x4433_2211);
        assert_eq!(p.fetch_code(address, 1), None);
        assert_eq!(p.fetch_code(address, 2), Some(0x5544));
        assert_eq!(p.fetch_code(address + 2, 2), Some(0x7766));
        assert_eq!(p.fetch_code(address, 4), Some(0x7766_5544));
        assert_eq!(p.fetch_code(address + 1, 2), None);
        assert_eq!(p.fetch_code(address + 2, 4), None);
        assert_eq!(p.0.read::<true, 4>(address, true), 0x7766_5544);
        p.0.write::<true, 2>(address + 2, 0xaa99, true);
        assert!(!p.valid(tag));
        assert_eq!(p.fetch_code(address, 4), Some(0xaa99_5544));
        assert_eq!(p.read32(address), 0x4433_2211);
    }
    for address in [at - 4, at + 0x4000] {
        p.write32(address, 0xabcdef01);
        assert_eq!(p.fetch_code(address, 4), Some(0xabcdef01));
    }
    assert_eq!(p.fetch_code(0x0400_0004, 4), None);
    assert_eq!(p.fetch_code(u32::MAX, 4), None);
}

#[test]
fn a_page_split_reloads_only_the_changed_suffix_and_its_sibling_block() {
    let mut m = system(&[HALT], &[HALT], true);
    m.hw.write::<true, 4>(LOWER, 0xe3a0_5001, false); // mov r5,#1
    m.hw.write::<true, 4>(UPPER, 0xe285_5003, false); // add r5,r5,#3
    m.hw.write::<true, 4>(UPPER + 4, HALT, false);
    m.hw.write::<true, 4>(UPPER + 32, 0xe3a0_607b, false); // mov r6,#123
    let run = |m: &mut Machine, amount: u32| {
        assert_eq!(at(m, LOWER, false, 2), 2);
        assert_eq!((m.a.cpu.r[5], m.a.cpu.r[15]), (amount + 1, UPPER + 4));
        m.a.cpu.r[6] = 0;
        assert_eq!(at(m, UPPER + 32, false, 1), 1);
        assert_eq!(m.a.cpu.r[6], 123);
    };
    run(&mut m, 3);
    assert_eq!(m.translation_stats()[0].compiled, 3);
    let prefix = m.hw.mem.watch::<true>(LOWER).unwrap();
    for alias in 0..4 {
        let old = m.translation_stats()[0];
        let value = 11 + alias;
        let address = UPPER + alias * 0x0040_0000;
        m.hw.write::<false, 4>(address, 0xe285_5000 | value, alias & 1 == 0);
        assert!(m.hw.mem.valid(prefix));
        run(&mut m, value);
        let next = m.translation_stats()[0];
        assert_eq!(next.invalidations - old.invalidations, 2);
        assert_eq!(next.compiled - old.compiled, 2);
        run(&mut m, value);
        assert_eq!(m.translation_stats()[0].compiled, next.compiled);
    }
    let stats = m.translation_stats()[0];
    println!(
        "split compiled={} invalidated={} evicted={} final_r5={}",
        stats.compiled, stats.invalidations, stats.evictions, m.a.cpu.r[5]
    );
}

#[test]
fn mode_machine_and_cache_instance_are_part_of_the_execution_context() {
    let mut a = system(&[HALT], &[HALT], true);
    let mut b = system(&[HALT], &[HALT], true);
    for (m, n) in [(&mut a, 7), (&mut b, 13)] {
        // Low halfword encodes Thumb mov r0,#n, full word ARM mov r2,#n.
        m.hw.write::<true, 4>(UPPER, 0xe3a0_2000 | n, false);
    }
    for (m, n) in [(&mut a, 7), (&mut b, 13)] {
        assert_eq!(at(m, UPPER, false, 1), 1);
        assert_eq!(m.a.cpu.r[2], n);
        assert_eq!(at(m, UPPER, true, 1), 1);
        assert_eq!(m.a.cpu.r[0], n);
        assert_eq!(m.translation_stats()[0].compiled, 2);
        m.b.cpu.r[15] = UPPER;
        m.b.run(&mut m.hw, 1).unwrap();
        assert_eq!(m.b.cpu.r[2], n);
        assert_eq!(m.translation_stats()[1].compiled, 1);
    }
    a.hw.write::<false, 1>(UPPER + 0x40_0000, 25, true);
    for (m, n) in [(&mut a, 25), (&mut b, 13)] {
        assert_eq!(at(m, UPPER, false, 1), 1);
        assert_eq!(at(m, UPPER, true, 1), 1);
        assert_eq!((m.a.cpu.r[2], m.a.cpu.r[0]), (n, n));
        m.b.cpu.r[15] = UPPER;
        m.b.run(&mut m.hw, 1).unwrap();
        assert_eq!(m.b.cpu.r[2], n);
    }
    assert_eq!(a.translation_stats().map(|s| s.invalidations), [2, 1]);
    assert_eq!(b.translation_stats().map(|s| s.invalidations), [0, 0]);
}

#[test]
fn exhausted_page_is_never_reused_and_the_core_executes_fresh_bytes() {
    let mut m = system(&[HALT], &[HALT], true);
    m.hw.write::<true, 4>(UPPER, 0xe3a0_0001, false);
    m.hw.write::<true, 4>(UPPER + 4, HALT, false);
    m.hw.mem.stage_saturated_page(UPPER);
    assert_eq!(at(&mut m, UPPER, false, 1), 1);
    assert_eq!(m.a.cpu.r[0], 1);
    m.hw.write::<false, 4>(UPPER + 0x80_0000, 0xe3a0_0009, true);
    assert_eq!(at(&mut m, UPPER, false, 1), 0);
    assert_eq!(m.translation_stats()[0].invalidations, 1);
    assert_eq!(m.a.cpu.r[15], UPPER);
    m.a.run(&mut m.hw, 1).unwrap();
    assert_eq!(m.a.cpu.r[0], 9);
    assert_eq!(m.translation_stats()[0].compiled, 1);
    assert!(m.hw.mem.watch::<true>(UPPER).is_none());
}

#[test]
fn sparse_code_pressure_reuses_bounded_tables_without_stale_results() {
    let mut m = system(&[HALT], &[HALT], true);
    for page in 0..1024 {
        m.hw.write::<true, 4>(MAIN + 4096 * page, 0xe3a0_0000 | (page & 255), false);
    }
    for slots in [64, 256, 1024] {
        let allocated = m.configure_cache(slots, 2, false).unwrap();
        for pass in 0..3 {
            for i in 0..1024 {
                let page = (i * 193) % 1024;
                let pc = MAIN + 4096 * page;
                let expected = (page & 255) ^ if pass != 0 && page % 2 == 0 { 0x55 } else { 0 };
                if pass == 1 && page % 2 == 0 {
                    m.hw.write::<false, 1>(pc + 0xc0_0000, expected, true);
                }
                m.a.cpu.r[0] = 0xffff;
                assert_eq!(at(&mut m, pc, false, 1), 1);
                assert_eq!(m.a.cpu.r[0], expected);
            }
        }
        let stats = m.translation_stats()[0];
        assert!(stats.compiled >= 1024);
        assert_eq!(
            m.a.engine.cache_bytes() + m.b.engine.cache_bytes(),
            allocated
        );
        for page in (0..1024).step_by(2) {
            m.hw.write::<false, 1>(MAIN + 4096 * page, page & 255, true);
        }
        println!(
            "pressure slots_per_cpu={slots} combined_bytes={allocated} compiled={} invalidated={} evicted={}",
            stats.compiled, stats.invalidations, stats.evictions
        );
    }
}
