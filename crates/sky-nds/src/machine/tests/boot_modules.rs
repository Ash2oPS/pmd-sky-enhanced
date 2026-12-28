//! A host-side model of a single reusable window, plus a separate observer
//! of the guest's own loader. Never inject a module into a running cartridge.
use super::*;
use crate::{
    boot::{Overlay, invalid, word},
    cpu::{Bus, translate::CodeBus},
};
use std::{io, time::Instant};

mod guest;

const DIRECTORY: usize = 0x300;
const FAT: usize = 0x500;
const BASE: u32 = MAIN + 0x4ff8;

fn words(image: &mut [u8], at: usize, values: &[u32]) {
    for (n, v) in values.iter().enumerate() {
        image[at + n * 4..at + n * 4 + 4].copy_from_slice(&v.to_le_bytes());
    }
}

fn fixture() -> Machine {
    let mut m = system(&[HALT], &[HALT], true);
    let mut image = std::mem::take(&mut m.hw.cart.bytes).into_vec();
    image.resize(0x920, 0);
    for (i, src, len, bss) in [(0, 0x800, 16, 8), (1, 0x840, 12, 4), (12, 0x900, 32, 0)] {
        words(
            &mut image,
            DIRECTORY + i * 32,
            &[i as u32, BASE, len, bss, BASE, BASE + 4, i as u32, 0],
        );
        words(&mut image, FAT + i * 8, &[src, src + len]);
    }
    words(&mut image, 0x800, &[0, 0, 0xe3a0_2007, 42]);
    words(&mut image, 0x840, &[0, 0, 0xe3a0_200d]);
    m.hw.cart.bytes = image.into_boxed_slice();
    m
}

#[derive(Default)]
struct Window {
    live: Option<Overlay>,
    generation: u64,
    // Ordered (destination, value), all aligned 32-bit bus writes.
    writes: Vec<(u32, u32)>,
}
impl Window {
    // All checks finish before the first bus write. On a shorter replacement
    // also scrub the old suffix. The model owns this test window exclusively.
    fn change(&mut self, m: &mut Machine, index: Option<usize>) -> io::Result<()> {
        let c = &m.hw.cart;
        let new = if let Some(i) = index {
            let item = Overlay::read_eu(&c.bytes, i, DIRECTORY, FAT, &c.arm9, &c.arm7)?;
            if item.vacant {
                return Ok(());
            }
            if item.target.start != BASE {
                return Err(invalid("wrong window"));
            }
            Some(item)
        } else {
            None
        };
        let end = self
            .live
            .iter()
            .chain(&new)
            .map(|o| o.bss_end)
            .max()
            .ok_or_else(|| invalid("window already empty"))?;
        let generation = self
            .generation
            .checked_add(1)
            .ok_or_else(|| invalid("generation exhausted"))?;
        for at in (BASE..end).step_by(4) {
            let physical = Some((at - MAIN) as usize);
            if m.hw.mem.offset::<true>(at, false, false) != physical
                || m.hw.mem.offset::<true>(at, true, false) != physical
            {
                return Err(invalid("local memory shadow"));
            }
        }
        let mut bus = Port::<true>(&mut m.hw);
        for at in (BASE..end).step_by(4) {
            let value = new
                .as_ref()
                .filter(|o| o.target.contains(&at))
                .map_or(0, |o| {
                    word(&bus.0.cart.bytes, o.source.start + (at - BASE) as usize)
                });
            bus.write32(at, value);
            self.writes.push((at, value));
        }
        self.generation = generation;
        self.live = new;
        Ok(())
    }
}

fn execute(m: &mut Machine, value: u32) {
    let mut port = Port::<true>(&mut m.hw);
    let a = &mut m.a;
    let b = &mut m.b;
    for thumb in [false, true] {
        a.cpu.r[15] = BASE + 8;
        assert!(a.cpu.set_cpsr(if thumb { 0x3f } else { 31 }));
        assert_eq!(
            a.engine.run(&mut a.cpu, &mut port, 1).unwrap().instructions,
            1
        );
        assert_eq!(a.cpu.r[if thumb { 0 } else { 2 }], value);
    }
    b.cpu.r[15] = BASE + 8 + 0x400000;
    assert_eq!(
        b.engine
            .run(&mut b.cpu, &mut Port::<false>(&mut m.hw), 1)
            .unwrap()
            .instructions,
        1
    );
    assert_eq!(b.cpu.r[2], value);
}

#[test]
fn busproof_replacing_removing_and_reloading_expires_all_shared_code() {
    let mut m = fixture();
    let mut w = Window::default();
    let mut retired = vec![];
    m.hw.write::<true, 4>(BASE - 4, 9, false);
    m.hw.write::<true, 4>(BASE + 24, 10, false);
    for at in (BASE..BASE + 24).step_by(4) {
        m.hw.write::<true, 4>(at, u32::MAX, false);
    }
    let start = Instant::now();
    for (id, values) in [
        (Some(0), &[0, 0, 0xe3a0_2007, 42, 0, 0][..]),
        (Some(1), &[0, 0, 0xe3a0_200d, 0, 0, 0][..]),
        (None, &[0, 0, 0, 0][..]),
        (Some(0), &[0, 0, 0xe3a0_2007, 42, 0, 0][..]),
    ] {
        retired.push(m.hw.mem.watch::<true>(BASE).unwrap());
        retired.push(m.hw.mem.watch::<false>(BASE + 8 + 0x400000).unwrap());
        let mark = w.writes.len();
        w.change(&mut m, id).unwrap();
        assert_eq!(w.live.as_ref().map(|o| o.id as usize), id);
        assert!(retired.iter().all(|&s| !m.hw.mem.valid(s)));
        assert_eq!(w.writes.len(), mark + values.len());
        for (i, &v) in values.iter().enumerate() {
            let at = BASE + 4 * i as u32;
            assert_eq!(w.writes[mark + i], (at, v));
            assert_eq!(m.peek::<false>(at + 0xc00000, 4), Some(v));
        }
        if let Some(i) = id {
            execute(&mut m, if i == 0 { 7 } else { 13 });
        }
    }
    assert_eq!((w.writes.len(), w.generation), (22, 4));
    assert_eq!(m.peek::<true>(BASE - 4, 4), Some(9));
    assert_eq!(m.peek::<true>(BASE + 24, 4), Some(10));
    assert_eq!(m.translation_stats().map(|s| s.invalidations), [4, 2]);
    println!(
        "windows=1 pages=2 writes=22 generations=4 invalidations=6 elapsed_us={}",
        start.elapsed().as_micros()
    );
}

#[test]
fn busproof_invalid_and_vacant_overlays_preserve_the_live_window() {
    let mut m = fixture();
    let mut w = Window::default();
    w.change(&mut m, Some(0)).unwrap();
    let stamps = [BASE, BASE + 8].map(|a| m.hw.mem.watch::<true>(a).unwrap());
    let initial = m.hw.mem.bytes.clone();
    w.change(&mut m, Some(12)).unwrap();
    for (at, bad) in [
        (DIRECTORY, 1),
        (DIRECTORY + 4, MAIN + 0x1000),
        (DIRECTORY + 8, u32::MAX),
        (DIRECTORY + 12, u32::MAX),
        (DIRECTORY + 16, BASE - 4),
        (DIRECTORY + 20, BASE + 20),
        (DIRECTORY + 24, 1),
        (DIRECTORY + 28, 1 << 24),
        (DIRECTORY + 28, 1 << 31),
        (FAT + 4, 0x80f),
        (FAT + 4, 0x811),
        (FAT + 4, 0x7ff),
    ] {
        let c = &mut m.hw.cart;
        let before = word(&c.bytes, at);
        words(&mut c.bytes, at, &[bad]);
        assert!(w.change(&mut m, Some(0)).is_err());
        words(&mut m.hw.cart.bytes, at, &[before]);
    }
    assert!(w.change(&mut m, Some(usize::MAX)).is_err());
    let c = &m.hw.cart;
    for n in [DIRECTORY + 31, FAT + 7, 0x80f] {
        assert!(Overlay::read_eu(&c.bytes[..n], 0, DIRECTORY, FAT, &c.arm9, &c.arm7).is_err());
    }
    assert_eq!(
        (w.generation, w.writes.len(), w.live.unwrap().id),
        (1, 6, 0)
    );
    assert!(m.hw.mem.bytes == initial);
    assert!(stamps.iter().all(|&s| m.hw.mem.valid(s)));
}
