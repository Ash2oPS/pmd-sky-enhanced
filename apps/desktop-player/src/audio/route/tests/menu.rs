//! Optional verification with private menu inputs and a silent synthetic sink.
use super::*;
use sha2::{Digest, Sha256};
use sky_nds::{boot::Cartridge, machine::Machine};
use std::{env, fs::File, io::Read, path::Path};

const STEPS: usize = 3690;
type Input = (u16, Option<(u8, u8)>);

fn commands() -> Vec<Input> {
    let mut list = String::new();
    File::open(env::var_os("SKY_MENU_INPUTS").unwrap())
        .unwrap()
        .take(65536)
        .read_to_string(&mut list)
        .unwrap();
    assert!(list.len() < 65536);
    let mut commands = vec![(0, None); STEPS];
    for spec in list.split_ascii_whitespace() {
        let fields = spec
            .split(',')
            .map(|s| s.parse::<usize>().unwrap())
            .collect::<Vec<_>>();
        assert!(matches!(fields.len(), 3 | 5));
        let (first, last, keys) = (fields[0], fields[1], fields[2]);
        assert!(first > 0 && first <= last && last <= STEPS && keys <= 4095);
        for (buttons, touch) in &mut commands[first - 1..last] {
            *buttons |= keys as u16;
            if fields.len() == 5 {
                assert!(fields[3] < 256 && fields[4] < 192);
                *touch = Some((fields[3] as u8, fields[4] as u8));
            }
        }
    }
    commands
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Mode {
    Silent,
    Healthy,
    Interrupted,
}

// Keep only fingerprints, never samples. Include every stereo pair in order
// and all visible CPU registers, counters, IRQ state and cartridge progress.
fn observe(machine: &Machine) -> [u8; 32] {
    let mut h = Sha256::new();
    for value in [
        machine.frames(),
        machine.cycles(),
        machine.words_read(),
        machine.revision(),
    ] {
        h.update(value.to_le_bytes());
    }
    for c in machine.cores() {
        for value in c.regs.into_iter().chain([c.mask, c.flags, c.cpsr]) {
            h.update(value.to_le_bytes());
        }
        h.update([c.sleep as u8, c.master as u8]);
        h.update(c.instructions.to_le_bytes());
        h.update(c.interrupts.to_le_bytes());
        for n in c.calls {
            h.update(n.to_le_bytes());
        }
    }
    h.update((machine.samples().len() as u64).to_le_bytes());
    for sample in machine.samples() {
        h.update(sample.to_le_bytes());
    }
    h.finalize().into()
}

#[test]
#[ignore = "explicit private EU image and menu commands, fake endpoint only"]
fn private_silent_menu_and_route_recovery() {
    let path = env::var_os("SKY_MENU_IMAGE").unwrap();
    let sha = env::var("SKY_MENU_SHA").unwrap();
    let commands = commands();
    let mut expected = Vec::with_capacity(STEPS);
    for mode in [Mode::Silent, Mode::Healthy, Mode::Interrupted] {
        let mut machine = Machine::new(Cartridge::open(Path::new(&path), &sha).unwrap());
        let epoch = AtomicU64::new(0);
        let mut route = Route::<Sink>::new();
        let base = Instant::now();
        let mut opened = Vec::new();
        let mut costs = Vec::with_capacity(STEPS);
        let (mut pairs, mut dropped, mut accepted, mut peak) = (0, 0, 0, 0);
        for (index, &(keys, point)) in commands.iter().enumerate() {
            let frame = index + 1;
            assert!(machine.frame(keys, point, true).is_ok());
            let block = machine.samples();
            assert!(block.len() <= SAMPLES && block.len().is_multiple_of(2) && !block.is_empty());
            pairs += block.len() / 2;
            if mode == Mode::Silent {
                expected.push(observe(&machine));
                continue;
            }
            // Advance the fake driver's clock from the target cadence, not
            // from the varying wall time of this test.
            let now = base + Duration::from_nanos(machine.cycles() * 1_000_000_000 / 33_513_982);
            let interrupted = mode == Mode::Interrupted;
            let mut open = || {
                opened.push(frame);
                // The first attempt after the write fault finds no endpoint.
                (!(interrupted && frame == 1362)).then(Sink::default)
            };
            if interrupted && frame == 1302 {
                route.queue.as_mut().unwrap().device.fault = true;
            }
            if interrupted && frame == 1600 {
                route.queue.as_mut().unwrap().device.reset_error = true;
                epoch.store(1, Ordering::Release);
                route.accept(&Batch::new(1, now, &[]), &epoch, || now, &mut open);
            }
            let start = Instant::now();
            let batch = Batch::new(epoch.load(Ordering::Acquire), now, block);
            route.accept(&batch, &epoch, || now, &mut open);
            costs.push(start.elapsed().as_nanos());
            let lost =
                interrupted && ((1302..1422).contains(&frame) || (1600..1660).contains(&frame));
            if lost {
                assert!(route.queue.is_none());
                dropped += block.len() / 2;
            } else {
                let q = route.queue.as_ref().unwrap();
                let first = *opened.last().unwrap();
                assert_eq!(q.device.writes, frame - first + 1);
                peak = peak.max(q.device.prepared);
                let last = &q.slots[(q.next + CAPACITY - 1) % CAPACITY];
                assert!(
                    last.prepared && last.packet.pcm[..block.len()] == *block,
                    "late batch at {frame}"
                );
                accepted += 1;
            }
            assert!(
                expected[index] == observe(&machine),
                "first guest divergence at {frame}"
            );
        }
        assert_eq!(machine.revision(), 0);
        if mode == Mode::Silent {
            println!("silent steps={STEPS} pairs={pairs}");
            continue;
        }
        if mode == Mode::Interrupted {
            assert_eq!(opened, [1, 1362, 1422, 1660]);
            assert_eq!(accepted, STEPS - 180);
        } else {
            assert_eq!(opened, [1]);
            assert_eq!(accepted, STEPS);
        }
        assert_eq!(peak, CAPACITY);
        costs.sort_unstable();
        println!(
            "mode={mode:?} writes={accepted} pairs={pairs} dropped_pairs={dropped} max_prepared={peak} service_ns p50={} p95={} max={}",
            costs[STEPS / 2],
            costs[STEPS * 95 / 100],
            costs[STEPS - 1]
        );
    }
}
