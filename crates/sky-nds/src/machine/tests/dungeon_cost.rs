//! Run via tools/performance/dungeon.ps1. The driver accepts times only after
//! checking the observations from all fresh processes for the same route.
use super::{dungeon_turns, menu_video, *};
use crate::{
    boot::{RAM, word},
    hardware::{Effect, cost::Meter},
    sound::AudioProfile,
};
use sha2::{Digest, Sha256};
use std::{env, path::PathBuf, time::Instant};

const BEGIN: usize = 26_500;
const FIRST: usize = 27_251;
const ENTRY: &[(&str, usize)] = &[("entry", FIRST - 1)];
const WAIT: &[(&str, usize)] = &[("light", dungeon_turns::WAIT_END)];
const ROUTE: &[(&str, usize)] = &[
    ("opening", 28_276),
    ("stairs", 29_382),
    ("bag", 34_352),
    ("floors", 36_497),
    ("scene", 38_368),
    ("combat", 40_791),
    ("exit", 42_682),
];

fn observe(m: &Machine, digest: &mut Sha256, end: bool) {
    for number in [m.frames(), m.cycles(), m.words_read(), m.revision()] {
        digest.update(number.to_le_bytes());
    }
    for c in m.cores() {
        for v in c
            .regs
            .into_iter()
            .chain(c.calls)
            .chain([c.mask, c.flags, c.cpsr])
        {
            digest.update(v.to_le_bytes());
        }
        digest.update([c.master as u8, c.sleep as u8]);
        digest.update(c.instructions.to_le_bytes());
        digest.update(c.interrupts.to_le_bytes());
    }
    let mut buffer = [0; 4096];
    digest.update((m.samples().len() as u32).to_le_bytes());
    for block in m.samples().chunks(2048) {
        for (src, dst) in block.iter().zip(buffer.as_chunks_mut::<2>().0) {
            *dst = src.to_le_bytes();
        }
        digest.update(&buffer[..block.len() * 2]);
    }
    let (a, b) = m.screens();
    for screen in [a, b] {
        for block in screen.chunks(1024) {
            for (src, dst) in block.iter().zip(buffer.as_chunks_mut::<4>().0) {
                *dst = src.to_le_bytes();
            }
            digest.update(&buffer[..block.len() * 4]);
        }
    }
    if end {
        digest.update(&m.hw.mem.bytes[..RAM]);
        digest.update(m.save());
    }
}

fn distribution(values: &mut [u64]) -> [u64; 5] {
    assert!(!values.is_empty());
    values.sort_unstable();
    [500, 950, 990, 999, 1000].map(|p| values[(values.len() * p).div_ceil(1000) - 1])
}

fn report(m: &Machine) {
    let Some(c) = m.hw.meter.counts.as_ref() else {
        return;
    };
    let samples = c.phases.map(|p| p.count);
    let elapsed = c.phases.map(|p| p.ns);
    assert!(samples.iter().all(|n| *n > 0) && c.busy.count > 0);
    let mut bins = c.pages.clone();
    bins.sort_unstable_by(|a, b| b.cmp(a));
    let top = bins.iter().take(5).sum::<u64>();
    // Only totals leave this process. No address, guest state or per-page ID.
    println!(
        "meter slices={} samples={samples:?} ns={elapsed:?} busy={} ai={} ai_ns={} top5={top}",
        c.slices, c.busy.count, c.ai.count, c.ai.ns
    );
}

#[test]
fn cost_has_nearest_rank_tails_and_disjoint_samples() {
    assert_eq!(distribution(&mut [3]), [3; 5]);
    assert_eq!(distribution(&mut [4, 3, 5, 1, 2]), [3, 5, 5, 5, 5]);
    assert_eq!(
        distribution(&mut (1..=1000).rev().collect::<Vec<_>>()),
        [500, 950, 990, 999, 1000]
    );
    let mut a = system(&[HALT], &[HALT], false);
    let mut b = system(&[HALT], &[HALT], false);
    b.hw.meter = Meter::enabled(17);
    let mut hashes = [Sha256::new(), Sha256::new()];
    for _ in 0..3 {
        for (machine, hash) in [&mut a, &mut b].into_iter().zip(&mut hashes) {
            machine.frame(0, None, true).unwrap();
            observe(machine, hash, true);
        }
    }
    let [ha, hb] = hashes.map(|h| h.finalize());
    assert!(ha == hb && a.hw.meter.counts.is_none());
    let c = b.hw.meter.counts.unwrap();
    // The first active quantum executes both HALTs. Each remaining stretch
    // of idle clocks ends at the next of the three scanline boundaries.
    let expected = 1 + 3 * u64::from(LINES) * 3;
    assert_eq!(c.slices, expected);
    for total in &c.phases[..6] {
        assert!(total.count.abs_diff(expected / 251) <= 1);
    }
    assert_eq!(c.phases[6].count, 3 * 192);
}

#[test]
#[ignore = "private original-profile CPU and scanout cost, explicit routes only"]
fn private_dungeon_cost() {
    let path = |name| PathBuf::from(env::var_os(name).unwrap());
    let wait = match env::var("SKY_COST_CASE").unwrap().as_str() {
        "light" => true,
        "normal" => false,
        _ => panic!("unknown route"),
    };
    let (translate, trace) = match env::var("SKY_COST_MODE").unwrap().as_str() {
        "base" => (true, false),
        "detail" => (true, true),
        "interpreter" => (false, false),
        _ => panic!("unknown mode"),
    };
    let offset: u8 = env::var("SKY_COST_OFFSET").unwrap().parse().unwrap();
    let windows = if wait { WAIT } else { ROUTE };
    let end = windows.last().unwrap().1;
    let inputs = menu_video::replay(&path("SKY_COST_INPUT"), end);
    let cart =
        Cartridge::open(&path("SKY_COST_IMAGE"), &env::var("SKY_COST_SHA").unwrap()).unwrap();
    let mut m = Machine::with_audio_profile(cart, AudioProfile::Original);
    m.set_translation(translate);
    let mut digest = Sha256::new();
    for &(keys, touch) in &inputs[..BEGIN - 1] {
        assert!(m.frame(keys, touch, false).is_ok());
    }
    assert_eq!(m.revision(), 0);
    observe(&m, &mut digest, true);
    let mut start = BEGIN;
    let mut audit = Vec::new();
    if trace {
        audit.reserve_exact(256_000);
    }
    for &(stage, last) in ENTRY.iter().chain(windows) {
        let n = last + 1 - start;
        let mut times = Vec::with_capacity(n);
        let mut data = [0_u64; 3];
        let mut audits = 0;
        if trace {
            m.hw.meter = Meter::enabled(offset);
        }
        let reads = m.words_read();
        let instructions = m.cores().map(|x| x.instructions);
        let [before, _] = m.translation_stats();
        for frame in start..=last {
            let (keys, touch) = if wait && frame > 28_276 {
                (dungeon_turns::survey(frame), None)
            } else {
                inputs[frame - 1]
            };
            if trace {
                m.hw.meter.dungeon = word(&m.hw.mem.bytes, 0xafad4) == 14;
                if (frame - start).is_multiple_of(120) {
                    m.hw.audit = Some(std::mem::take(&mut audit));
                }
            }
            let at = Instant::now();
            let step = m.frame(keys, touch, true);
            times.push(at.elapsed().as_nanos() as u64);
            assert!(step.is_ok(), "stopped at {frame}");
            assert_eq!(m.frames(), frame as u64);
            assert_eq!(m.cycles(), m.frames() * u64::from(crate::FRAME_CYCLES));
            assert_eq!(m.revision(), 0);
            if let Some(mut rows) = m.hw.audit.take() {
                audits += 1;
                for &(_, _, effect) in &rows {
                    if let Effect::Data { dma, write, .. } = effect {
                        data[if dma { 2 } else { usize::from(write) }] += 1;
                    }
                }
                rows.clear();
                audit = rows;
            }
            observe(&m, &mut digest, frame == last);
        }
        let [a, b] = m.cores();
        let [stats, _] = m.translation_stats();
        let (nine, seven) = (
            a.instructions - instructions[0],
            b.instructions - instructions[1],
        );
        let cart = m.words_read() - reads;
        let blocks = stats.blocks - before.blocks;
        let fallback = stats.fallback - before.fallback;
        let compiled = stats.compiled - before.compiled;
        let misses = times.iter().filter(|v| **v > 16_666_666).count();
        let total = times.iter().sum::<u64>();
        let [median, p95, p99, p999, peak] = distribution(&mut times);
        println!(
            "cost stage={stage} frames={n} median={median} p95={p95} p99={p99} p999={p999} peak={peak} total={total} misses={misses}"
        );
        println!(
            "work nine={nine} seven={seven} cart={cart} blocks={blocks} fallback={fallback} compiled={compiled} audits={audits} transfers={data:?}"
        );
        report(&m);
        println!("effect stage={stage} key={:x}", digest.clone().finalize());
        start = last + 1;
    }
    assert_eq!(start, end + 1);
}
