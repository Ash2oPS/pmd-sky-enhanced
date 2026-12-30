//! Synthetic ARM7 -> cartridge bus -> EEPROM -> native store -> cold restart.
//! Each cut owns a fresh directory, a valid first generation and two machines.

use super::{tests::sample, *};
use crate::boot::{Cartridge, MAIN, Segment};
use std::time::Instant;

const HOLD: u32 = 0x40;
const READ_STATUS: [u32; 2] = [0x0005_a040, 0x0000_a000];
const WAIT: u32 = 0x8000_0000 | 42_000; // 168,000 ARM7 clocks between programs
const OLD: u32 = 0x0403_0201;
const NEW: u32 = 0x0807_0605;
const ARM7: u32 = MAIN + 0x2000;

// Each word controls one transfer. Poll the serial busy bit after each byte.
// A high bit requests a delay in units of four local clocks. Zero stops.
const SEND: [u32; 14] = [
    0xe3a0_4301, // mov r4,#0x04000000
    0xe28f_502c, // add r5,pc,#44
    0xe495_0004, // next: ldr r0,[r5],#4
    0xe350_0000, // cmp r0,#0
    0x0f06_0000, // swieq 6
    0xe310_0102, // tst r0,#0x80000000
    0x13c0_0102, // bicne r0,r0,#0x80000000
    0x1f03_0000, // swine 3
    0x1aff_fff8, // bne next
    0xe584_01a0, // str r0,[r4,#0x1a0]
    0xe594_11a0, // busy: ldr r1,[r4,#0x1a0]
    0xe311_0080, // tst r1,#0x80
    0x1aff_fffc, // bne busy
    0xeaff_fff3, // b next
];

pub(super) fn machine(script: &[u32]) -> Machine {
    let mut bytes = vec![0; 0x200];
    bytes.extend(0xef06_0000u32.to_le_bytes()); // ARM9 sleeps throughout.
    for word in SEND.iter().chain(script).chain([&0]) {
        bytes.extend(word.to_le_bytes());
    }
    let end = bytes.len();
    bytes.resize(end.next_power_of_two(), 0);
    Machine::new(Cartridge {
        fingerprint: Sha256::digest(&bytes).into(),
        families: false,
        bytes: bytes.into_boxed_slice(),
        arm9: Segment {
            entry: MAIN,
            source: 0x200..0x204,
            target: MAIN..MAIN + 4,
        },
        arm7: Segment {
            entry: ARM7,
            source: 0x204..end,
            target: ARM7..ARM7 + (end - 0x204) as u32,
        },
        overlays: vec![],
        id: u32::from_le_bytes(*b"TEST"),
    })
}

pub(super) fn program(address: usize, payload: &[u8]) -> Vec<u32> {
    let [_, hi, mid, lo] = (address as u32).to_be_bytes();
    let mut script = vec![0x0006_a000]; // WREN, release chip select
    for byte in [2, hi, mid, lo].iter().chain(payload) {
        script.push(0xa000 | HOLD | (u32::from(*byte) << 16));
    }
    *script.last_mut().unwrap() &= !HOLD;
    script
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cut {
    InFlight,
    Closed,
    DropBeforeFlush,
    DropBeforeQuiet,
    Flush,
    Quiet,
}

fn same_bytes(actual: &[u8], expected: &[u8]) {
    assert_eq!((actual.len(), expected.len()), (EEPROM_BYTES, EEPROM_BYTES));
    assert_eq!(actual.iter().zip(expected).position(|(a, b)| a != b), None);
}

#[track_caller]
fn restart(script: &[u32], live: &[u8], last: Option<(usize, usize)>, cut: Cut) {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let mut m = machine(script);
    let id = context(m.fingerprint());
    let slot = || Slot::open(root, "local", "main", id);
    let seed = sample(OLD);
    assert_eq!(slot().unwrap().commit(&seed).unwrap(), 1);
    let mut store = NativeStore::selected(root, &mut m).unwrap();
    assert!(matches!(slot(), Err(StoreError::Busy)));
    same_bytes(m.save(), seed.raw());
    m.frame(0, None, false).unwrap();
    let sender = m.cores()[1];
    assert!(sender.sleep);
    let end = ARM7 + 4 * (SEND.len() + script.len() + 1) as u32;
    assert_eq!(sender.regs[5], end, "script length {}", script.len());
    assert_eq!(sender.regs[1] & 0x80, 0);
    if script.ends_with(&READ_STATUS) {
        assert_eq!((sender.regs[1] >> 16) & 0xff, 1); // WIP after deselection
    }
    assert_eq!(m.save_idle(), cut != Cut::InFlight);
    assert_eq!(m.completed_write(), last);
    same_bytes(m.save(), live);
    store.after_frame(&m).unwrap();
    let changed = seed.raw() != live;
    assert_eq!(store.dirty(), changed);
    assert_eq!(store.generation(), 1);
    let publish = matches!(cut, Cut::Flush | Cut::Quiet);
    if matches!(cut, Cut::Quiet | Cut::DropBeforeQuiet) {
        let frames = if cut == Cut::Quiet { 8 } else { 7 };
        for frame in 1..=frames {
            m.frame(0, None, false).unwrap();
            store.after_frame(&m).unwrap();
            assert_eq!(store.submitted == m.revision(), frame == 8);
        }
    }
    if !matches!(cut, Cut::DropBeforeFlush | Cut::DropBeforeQuiet) {
        let start = Instant::now();
        let result = store.flush(&m);
        let elapsed = start.elapsed();
        if changed && !publish {
            assert!(matches!(result, Err(Failure::InvalidNativeData)));
            assert!(store.dirty());
        } else {
            result.unwrap();
            assert!(!store.dirty());
            store.flush(&m).unwrap(); // Repeating the barrier must be idempotent.
        }
        assert_eq!(store.generation(), 1 + u64::from(publish));
        if publish {
            println!(
                "save_cuts barrier={cut:?} words={} flush_us={}",
                script.len(),
                elapsed.as_micros()
            );
        }
    }
    drop(store);
    drop(m);
    let durable = if publish { live } else { seed.raw() };
    {
        let reopened = slot().unwrap();
        let history: &[u64] = if publish { &[2, 1] } else { &[1] };
        assert_eq!(reopened.history().unwrap(), history);
        same_bytes(reopened.load(1).unwrap().raw(), seed.raw());
        let latest = reopened.latest().unwrap();
        assert!(acceptable(&latest, id));
        same_bytes(latest.raw(), durable);
    }
    let mut cold = machine(script);
    let again = NativeStore::selected(root, &mut cold).unwrap();
    assert_eq!(again.generation(), 1 + u64::from(publish));
    assert!(cold.save_idle() && !again.dirty());
    assert_eq!(cold.completed_write(), None);
    same_bytes(cold.save(), durable);
    drop(again);
    drop(cold);
    directory.close().unwrap();
}

#[test]
fn held_frames_and_interrupted_programming_preserve_the_head() {
    let seed = sample(OLD);
    let next = sample(NEW);
    let mut script = program(CONTROL, &next.raw()[CONTROL..CONTROL + PAGE]);
    restart(&[script[0] | HOLD], seed.raw(), None, Cut::InFlight);
    // WREN, WRITE, each address byte, and both sides of data boundaries.
    for length in [1, 2, 3, 4, 5, 6, 12, 13, 133, 260] {
        restart(&script[..length], seed.raw(), None, Cut::InFlight);
    }
    *script.last_mut().unwrap() |= HOLD;
    restart(&script, seed.raw(), None, Cut::InFlight);
    *script.last_mut().unwrap() &= !HOLD;
    // Submit late enough that the serial transfer ends, but the EEPROM
    // cannot finish its internal program cycle within the first frame.
    script.insert(0, 0x8000_0000 | 115_000);
    script.extend(READ_STATUS);
    restart(&script, seed.raw(), None, Cut::InFlight);
}

#[test]
fn short_closed_writes_and_invalid_ranges_cannot_publish() {
    let seed = sample(OLD);
    let next = sample(NEW);
    let payload = &next.raw()[CONTROL..CONTROL + PAGE];
    let script = program(CONTROL, payload);
    restart(&script[1..], seed.raw(), None, Cut::Closed); // No WREN
    for length in 2..=5 {
        let mut partial = script[..length].to_vec();
        *partial.last_mut().unwrap() &= !HOLD;
        restart(&partial, seed.raw(), None, Cut::Closed);
    }
    for address in [EEPROM_BYTES, 0x800000, 0xffffff] {
        restart(&program(address, &[9]), seed.raw(), None, Cut::Closed);
    }
    // Masking high address bits would publish an otherwise valid page.
    restart(
        &program(EEPROM_BYTES | CONTROL, payload),
        seed.raw(),
        None,
        Cut::Closed,
    );
    restart(&program(CONTROL, &[9; 257]), seed.raw(), None, Cut::Closed);
    for length in [1, 7, 8, 128, 255] {
        let mut live = seed.raw().to_vec();
        live[CONTROL..CONTROL + length].copy_from_slice(&payload[..length]);
        // At eight bytes the checksum already matches. Length still matters.
        assert_eq!(
            acceptable(&SaveImage::parse(&live).unwrap(), context([0; 32])),
            length >= 8
        );
        restart(
            &program(CONTROL, &payload[..length]),
            &live,
            Some((CONTROL, length)),
            Cut::Closed,
        );
    }
}

#[test]
fn page_and_image_edges_wrap_without_a_save_boundary() {
    let seed = sample(OLD);
    for start in [0x18ffe, 0x1fffe] {
        let mut live = seed.raw().to_vec();
        live[start..start + 2].copy_from_slice(&[1, 2]);
        live[start - 254..start - 252].copy_from_slice(&[3, 4]);
        restart(
            &program(start, &[1, 2, 3, 4]),
            &live,
            Some((start, 4)),
            Cut::Closed,
        );
    }
}

#[test]
fn a_complete_control_page_requires_both_integrity_and_publication() {
    let mut live = sample(OLD).raw().to_vec();
    let last = Some((CONTROL, PAGE));
    let control = CONTROL..CONTROL + PAGE;
    live[control.clone()].copy_from_slice(&sample(NEW).raw()[control.clone()]);
    let script = program(CONTROL, &live[control.clone()]);
    for cut in [
        Cut::DropBeforeFlush,
        Cut::DropBeforeQuiet,
        Cut::Flush,
        Cut::Quiet,
    ] {
        restart(&script, &live, last, cut);
    }
    // A previous write may be complete and valid while a new frame is open.
    let mut pending = script;
    pending.extend([WAIT, 0x0006_a000, 0x0002_a040]);
    restart(&pending, &live, last, Cut::InFlight);
    live[CONTROL + 255] ^= 1;
    restart(&program(CONTROL, &live[control]), &live, last, Cut::Closed);
}

#[test]
fn a_normal_end_requires_both_records_and_unchanged_quicksave() {
    let mut live = sample(OLD).raw().to_vec();
    let next = sample(NEW);
    let data = &next.raw()[..8];
    let tail = [0; 92];
    for copies in [1, 2] {
        let mut script = Vec::new();
        for start in [0xc800, 0].into_iter().take(copies) {
            live[start..start + 8].copy_from_slice(data);
            script.extend(program(start, data));
            script.push(WAIT);
        }
        for length in [91, 92] {
            let mut end = script.clone();
            end.extend(program(0xb600, &tail[..length]));
            let cut = if copies == 2 && length == 92 {
                Cut::Flush
            } else {
                Cut::Closed
            };
            restart(&end, &live, Some((0xb600, length)), cut);
        }
    }
    let mut quick = sample(OLD).raw().to_vec();
    quick[0x19000..0x19008].copy_from_slice(data);
    let mut script = program(0x19000, data);
    script.push(WAIT);
    script.extend(program(0xb600, &tail));
    restart(&script, &quick, Some((0xb600, 92)), Cut::Closed);
    script.push(WAIT);
    script.extend(program(CONTROL, &quick[CONTROL..CONTROL + PAGE]));
    restart(&script, &quick, Some((CONTROL, PAGE)), Cut::Flush);
}
