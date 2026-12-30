//! Private probes run on a newly booted disposable machine. None opens a
//! real player slot, takes a snapshot, or prints any personal data.
use super::*;
use std::{env, fs, path::PathBuf};
mod legacy;
mod story;

pub(crate) fn source() -> Cartridge {
    let root = PathBuf::from(env::var_os("SKY_FAMILIES_SOURCE").expect("private cartridge root"));
    assert!(root.is_absolute());
    let digest = fs::read_to_string(root.join("game.sha256")).unwrap();
    Cartridge::open(&root.join("game.nds"), digest.trim()).unwrap()
}

pub(crate) fn active() -> Machine {
    let mut m = Machine::new(source().for_player().unwrap());
    for _ in 0..900 {
        m.frame(0, None, false).unwrap();
    }
    m
}

pub(crate) fn in_dungeon() -> Machine {
    let mut m = Machine::new(source().for_player().unwrap());
    m.hw.families.as_mut().unwrap().native_quiz = true;
    advance_to(&mut m, 27401);
    m
}

pub(crate) fn advance_to(m: &mut Machine, frame: usize) {
    let path = PathBuf::from(env::var_os("SKY_FAMILIES_INPUT").expect("French route"));
    assert!(path.is_absolute());
    for (keys, touch) in super::menu_video::replay(&path, frame)
        .into_iter()
        .skip(m.frames() as usize)
    {
        m.frame(keys, touch, false).unwrap();
    }
}

pub(crate) fn write(m: &mut Machine, addr: u32, bytes: &[u8]) {
    let i = addr.checked_sub(MAIN).unwrap() as usize;
    assert!(i + bytes.len() <= crate::boot::RAM);
    for (at, &v) in bytes.iter().enumerate() {
        m.hw.mem.store::<1>(i + at, u32::from(v));
    }
}

pub(crate) fn load_overlay(m: &mut Machine, index: usize) {
    let overlay = m.hw.cart.overlays[index].clone();
    assert_eq!(overlay.id, index as u32);
    let bytes = m.hw.cart.bytes[overlay.source].to_vec();
    write(m, overlay.target.start, &bytes);
    write(
        m,
        overlay.target.end,
        &vec![0; (overlay.bss_end - overlay.target.end) as usize],
    );
}

/// Exercise a synchronous guest routine on the same mapping and data as a
/// live game. The dedicated stack and arguments exist only in the probe.
pub(crate) fn call(m: &mut Machine, entry: u32, args: &[u32]) -> u32 {
    until(m, entry, args, 0x03001100)[0]
}

pub(crate) fn until(m: &mut Machine, entry: u32, args: &[u32], end: u32) -> [u32; 16] {
    assert!(args.len() <= 4);
    let mut cpu = Cpu::<true>::new(entry, 0x023de000, 0x023df000, 0x023dff00);
    cpu.r[..args.len()].copy_from_slice(args);
    cpu.r[14] = 0x03001100;
    for _ in 0..250_000 {
        let pc = cpu.r[15];
        if pc == end {
            return cpu.r;
        }
        if !cpu.thumb()
            && crate::families::boundary(pc)
            && let Some(game) = m.hw.families.as_mut()
        {
            game.dispatch(&mut m.hw.mem, &mut cpu.r);
            if cpu.r[15] != pc {
                continue;
            }
        }
        cpu.step(&mut Port::<true>(&mut m.hw))
            .expect("native probe fault");
        assert!(m.hw.fault.is_none() && !cpu.halted);
    }
    panic!("native probe exceeded step budget at {:08x}", cpu.r[15]);
}

#[test]
#[ignore = "requires a verified C2SP cartridge"]
fn private_native_adventure_log_counts_each_species_once() {
    let mut m = active();
    const LOG: u32 = 0x023d_0000;
    const ASSEMBLY: u32 = 0x023d_0800;
    write(&mut m, LOG, &[0; 636]);
    write(&mut m, 0x020b_0894, &LOG.to_le_bytes());
    write(&mut m, ASSEMBLY, &vec![0; 555 * 68]);
    write(&mut m, 0x020b_138c, &ASSEMBLY.to_le_bytes());
    for kind in (537..=551).chain(1137..=1151).chain([1, 601]) {
        call(&mut m, 0x0205_0134, &[kind]);
        call(&mut m, 0x0205_0190, &[kind]);
    }
    call(&mut m, 0x0205_0324, &[]);
    // One original and thirteen additional numbers, despite 32 records.
    for counter in [0x2c, 0x30] {
        assert_eq!(m.peek::<true>(LOG + counter, 4), Some(14));
    }
    assert_eq!(m.peek::<true>(LOG + 0x34, 4), Some(0));
}

#[test]
#[ignore = "requires a verified local image, timing is host dependent"]
fn private_opening_matches_before_the_quiz() {
    use std::time::Instant;
    let mut setup = [0; 3];
    let mut costs = [Vec::new(), Vec::new()];
    let mut id = None;
    for (round, mount) in setup.iter_mut().enumerate() {
        let original = source();
        let cart = source();
        let started = Instant::now();
        let changed = cart.for_player().unwrap();
        *mount = started.elapsed().as_micros();
        assert_eq!(original.fingerprint, changed.fingerprint);
        if let Some(expected) = id {
            assert_eq!(changed.fingerprint, expected);
        }
        id = Some(changed.fingerprint);
        let mut machines = [Machine::new(original), Machine::new(changed)];
        for i in 0..360 {
            let first = (round + i) % 2;
            for k in [first, 1 - first] {
                let started = Instant::now();
                machines[k].frame(0, None, true).unwrap();
                costs[k].push(started.elapsed().as_micros());
            }
            let [a, b] = &machines;
            assert_eq!(a.cycles(), b.cycles());
            assert!(a.screens() == b.screens(), "screen mismatch at {i}");
            assert!(a.samples() == b.samples(), "sample mismatch at {i}");
        }
        assert!(machines[0].save() == machines[1].save());
    }
    setup.sort_unstable();
    println!("mount_us {setup:?}");
    for (k, samples) in costs.iter_mut().enumerate() {
        samples.sort_unstable();
        let n = samples.len();
        println!(
            "profile={k} frames={n} median_us={} p95_us={} p99_us={}",
            samples[n / 2],
            samples[n * 95 / 100],
            samples[n * 99 / 100]
        );
    }
}
