//! Public bus surface only. No game files or host profile involved.

use super::Spi;

const SLOT: u16 = 0xa000;
const HOLD: u16 = 0x40;
const PROGRAM_CYCLES: u32 = 167_570;
const SIZE: usize = 0x20000;
const SECOND: u32 = 33_513_982;

fn synthetic(seed: u8) -> Vec<u8> {
    (0..SIZE)
        .map(|index| (index ^ (index >> 8) ^ (index >> 16)) as u8 ^ seed)
        .collect()
}

fn status(spi: &mut Spi) -> u8 {
    spi.backup(SLOT | HOLD, 5);
    spi.backup(SLOT, 0)
}

fn address(spi: &mut Spi, opcode: u8, address: usize) {
    for value in [
        opcode,
        (address >> 16) as u8,
        (address >> 8) as u8,
        address as u8,
    ] {
        spi.backup(SLOT | HOLD, value);
    }
}

fn read(spi: &mut Spi, start: usize, len: usize) -> Vec<u8> {
    address(spi, 3, start);
    let bytes = (0..len).map(|_| spi.backup(SLOT | HOLD, 0)).collect();
    spi.deselect(true);
    bytes
}

fn write(spi: &mut Spi, start: usize, data: &[u8]) {
    spi.backup(SLOT, 6);
    address(spi, 2, start);
    for &byte in data {
        spi.backup(SLOT | HOLD, byte);
    }
    spi.deselect(true);
}

#[test]
fn raw_images_are_exact_and_machines_are_independent() {
    let mut a = Spi::new();
    let mut b = Spi::new();
    assert_eq!(a.save().len(), SIZE);
    assert!(a.save().iter().all(|&b| b == 0xff));
    assert_eq!(a.revision(), 0);
    let original = synthetic(0x5c);
    assert!(a.load_save(&original));
    assert!(a.load_save(&original));
    assert_eq!(a.revision(), 1);
    for invalid in [
        vec![],
        vec![0; SIZE - 1],
        vec![0; SIZE + 1],
        vec![0; SIZE + 122],
    ] {
        assert!(!a.load_save(&invalid));
        assert_eq!(a.save(), original);
    }
    assert!(b.load_save(&synthetic(0x41)));
    assert_eq!(read(&mut a, 0, SIZE), original);
    assert_eq!(read(&mut b, 0, SIZE), synthetic(0x41));
    assert_eq!(a.revision(), 1);
    assert_eq!(b.revision(), 1);
}

#[test]
fn every_page_survives_program_read_and_restart() {
    let mut machine = Spi::new();
    let image = synthetic(0x27);
    let (pages, tail) = image.as_chunks::<256>();
    assert!(tail.is_empty());
    for (number, page) in pages.iter().enumerate() {
        let start = number * 256;
        write(&mut machine, start, page);
        assert_eq!(status(&mut machine), 1);
        machine.advance(PROGRAM_CYCLES);
        assert_eq!(status(&mut machine), 0);
        assert_eq!(machine.revision(), number as u64 + 1);
        assert_eq!(read(&mut machine, start, 256), page);
    }
    assert_eq!(machine.save(), image);
    let mut restarted = Spi::new();
    assert!(restarted.load_save(machine.save()));
    assert_eq!(read(&mut restarted, 0, SIZE), image);
    write(&mut restarted, 0x1ff00, &image[0x1ff00..]);
    restarted.advance(PROGRAM_CYCLES);
    assert_eq!(restarted.revision(), 1);
    assert_eq!(restarted.save(), image);
}

#[test]
fn incomplete_frames_and_invalid_ranges_preserve_the_image() {
    let mut spi = Spi::new();
    let original = synthetic(0x51);
    assert!(spi.load_save(&original));
    for len in 0..=4 {
        spi.backup(SLOT, 6);
        for &byte in &[2, 1, 0x50, 0][..len] {
            spi.backup(SLOT | HOLD, byte);
        }
        spi.deselect(true);
        spi.backup(SLOT, 4);
        spi.advance(PROGRAM_CYCLES);
        assert_eq!(spi.save(), original);
    }
    for start in [0x020000, 0x800000, 0xffffff] {
        write(&mut spi, start, &[0x66]);
        spi.advance(PROGRAM_CYCLES);
        assert_eq!(read(&mut spi, start, 3), [0xff; 3]);
    }
    write(&mut spi, 0x10000, &[0; 257]);
    spi.advance(PROGRAM_CYCLES);
    assert_eq!(spi.save(), original);
    assert_eq!(spi.revision(), 1);
    assert_eq!(status(&mut spi), 0);
}

#[test]
fn write_becomes_visible_only_after_deselect_and_programming() {
    let mut spi = Spi::new();
    let original = synthetic(0x11);
    assert!(spi.load_save(&original));
    let replacement = synthetic(0x42);
    spi.backup(SLOT, 6);
    assert_eq!(status(&mut spi), 2);
    assert!(!spi.load_save(&replacement));
    address(&mut spi, 2, 0x10100);
    for &byte in &[0x18, 0x29, 0x3a] {
        spi.backup(SLOT | HOLD, byte);
        spi.advance(PROGRAM_CYCLES);
        assert!(!spi.load_save(&replacement));
        assert_eq!(spi.save(), original);
    }
    spi.backup(SLOT, 0x4b);
    spi.deselect(true);
    assert_eq!(status(&mut spi), 1);
    assert!(!spi.load_save(&replacement));
    write(&mut spi, 0x10100, &[0xff]);
    assert_eq!(read(&mut spi, 0x10100, 4), [0xff; 4]);
    spi.advance(PROGRAM_CYCLES - 1);
    spi.backup(SLOT | HOLD, 5);
    assert_eq!(spi.backup(SLOT | HOLD, 0), 1);
    assert_eq!(spi.save(), original);
    let mut restarted = Spi::new();
    assert!(restarted.load_save(spi.save()));
    assert_eq!(restarted.save(), original);
    spi.advance(1);
    assert_eq!(spi.backup(SLOT, 0), 0);
    let mut expected = original;
    expected[0x10100..0x10104].copy_from_slice(&[0x18, 0x29, 0x3a, 0x4b]);
    assert_eq!(spi.save(), expected);
    assert_eq!(spi.revision(), 2);
    assert!(restarted.load_save(spi.save()));
    assert_eq!(restarted.save(), expected);
}

#[test]
fn page_wrap_is_local_but_sequential_reads_wrap_at_image_end() {
    let mut spi = Spi::new();
    write(&mut spi, 0, &[0x5c]);
    spi.advance(PROGRAM_CYCLES);
    write(&mut spi, 0x1fffe, &[1, 2, 3, 4]);
    spi.advance(PROGRAM_CYCLES);
    assert_eq!(read(&mut spi, 0x1fffe, 3), [1, 2, 0x5c]);
    assert_eq!(read(&mut spi, 0x1ff00, 3), [3, 4, 0xff]);
    assert_eq!(spi.revision(), 2);
}

#[test]
fn enable_status_protection_and_invalid_commands_do_not_leak_between_frames() {
    let mut spi = Spi::new();
    for ctl in [0, 0x8000, 0x2000] {
        spi.backup(ctl, 6);
    }
    assert_eq!(status(&mut spi), 0);
    spi.backup(SLOT | HOLD, 6);
    spi.backup(SLOT, 0);
    assert_eq!(status(&mut spi), 0);
    spi.backup(SLOT, 6);
    spi.backup(SLOT, 4);
    address(&mut spi, 2, 0);
    spi.backup(SLOT, 0x55);
    spi.advance(PROGRAM_CYCLES);
    assert_eq!(spi.revision(), 0);
    spi.backup(SLOT | HOLD, 0x9f);
    assert_eq!(spi.backup(SLOT, 0), 0xff);
    for (protection, boundary) in [(0x84, 0x18000), (0x08, 0x10000), (0x0c, 0)] {
        spi.backup(SLOT, 6);
        spi.backup(SLOT | HOLD, 1);
        spi.backup(SLOT, protection | 0x73);
        spi.advance(PROGRAM_CYCLES);
        assert_eq!(status(&mut spi), protection);
        let before = spi.revision();
        write(&mut spi, boundary, &[0x5a]);
        spi.advance(PROGRAM_CYCLES);
        assert_eq!(spi.revision(), before);
        if boundary > 0 {
            write(&mut spi, boundary - 1, &[0xa5]);
            spi.advance(PROGRAM_CYCLES);
            assert_eq!(spi.revision(), before + 1);
        }
    }
}

fn firmware(spi: &mut Spi, fast: bool, address: usize, len: usize) -> Vec<u8> {
    for data in [
        if fast { 0x0b } else { 3 },
        (address >> 16) as u8,
        (address >> 8) as u8,
        address as u8,
    ] {
        spi.transfer(0x8900, data);
    }
    if fast {
        spi.transfer(0x8900, 0);
    }
    let bytes = (0..len).map(|_| spi.transfer(0x8900, 0)).collect();
    spi.deselect(false);
    bytes
}

#[test]
fn busproof_eu_test_language_keeps_both_firmware_records_consistent() {
    let defaults = Spi::new().user_settings().to_vec();
    for language in 1..=5 {
        let mut spi = Spi::new();
        spi.select_eu_language(language);
        let mut expected = defaults.clone();
        expected[0x64] = expected[0x64] & !7 | language;
        assert_eq!(spi.user_settings(), expected);
        let mut crc = 0xffff_u16;
        for &byte in &expected {
            crc ^= u16::from(byte.reverse_bits()) << 8;
            for _ in 0..8 {
                crc = (crc << 1) ^ if crc & 0x8000 != 0 { 0x8005 } else { 0 };
            }
        }
        for copy in 0..2 {
            let record = firmware(&mut spi, copy != 0, 0x3fe00 + copy * 256, 0x74);
            assert_eq!(record[..0x70], expected);
            assert_eq!(record[0x70..0x72], (copy as u16).to_le_bytes());
            assert_eq!(record[0x72..], crc.reverse_bits().to_le_bytes());
        }
        assert_eq!(spi.revision(), 0);
    }
}

#[test]
fn firmware_exposes_two_valid_french_records_and_an_immutable_ram_view() {
    let mut spi = Spi::new();
    spi.transfer(0x8900, 0x9f);
    assert_eq!(spi.transfer(0x8900, 0), 0x20);
    assert_eq!(spi.transfer(0x8900, 0), 0x50);
    assert_eq!(spi.transfer(0x8100, 0), 0x12);
    let offset = firmware(&mut spi, false, 0x20, 2);
    let base = 8 * usize::from(u16::from_le_bytes([offset[0], offset[1]]));
    assert_eq!(base, 0x3fe00);
    for counter in [0, 1] {
        let address = base + usize::from(counter) * 256;
        let record = firmware(&mut spi, counter != 0, address, 0x74);
        assert_eq!(&record[..0x70], spi.user_settings());
        assert_eq!(record[0], 5);
        assert_eq!(record[0x64] & 7, 2);
        // Fixed vector computed independently with a left-shift 0x8005 recurrence.
        assert_eq!(&record[0x70..], &[counter, 0, 0xc6, 0x1c]);
    }
    spi.transfer(0x8100, 6);
    for data in [2, 3, 0xff, 0x64, 0] {
        spi.transfer(0x8900, data);
    }
    spi.deselect(false);
    spi.advance(50000);
    assert_eq!(firmware(&mut spi, false, 0x3ff64, 1), [0]);
    assert_eq!(spi.user_settings()[0x64], 0x72);
    assert_eq!(spi.revision(), 0);
}

#[test]
fn flash_latch_busy_and_commit_are_separate_from_save() {
    let mut spi = Spi::new();
    let status = |s: &mut Spi| {
        s.transfer(0x8900, 5);
        s.transfer(0x8100, 0)
    };
    assert_eq!(status(&mut spi), 0);
    spi.transfer(0x8100, 6);
    assert_eq!(status(&mut spi), 2);
    spi.transfer(0x8100, 4);
    assert_eq!(status(&mut spi), 0);
    spi.transfer(0x8100, 6);
    for data in [10, 3, 0xfb, 0, 0x88] {
        spi.transfer(0x8900, data);
    }
    spi.transfer(0x8100, 0x99);
    assert_eq!(status(&mut spi), 1);
    spi.advance(368653);
    assert_eq!(status(&mut spi), 1);
    spi.advance(1);
    assert_eq!(status(&mut spi), 0);
    assert_eq!(firmware(&mut spi, false, 0x3fb00, 3), [0x88, 0x99, 0xff]);
    assert_eq!(spi.revision(), 0);
}

fn sample(spi: &mut Spi, command: u8) -> u16 {
    spi.transfer(0x8a01, command);
    let hi = spi.transfer(0x8a01, 0);
    let lo = spi.transfer(0x8201, 0);
    u16::from_be_bytes([hi, lo]) >> 3
}

fn pixel(record: &[u8], axis: usize, sample: u16) -> i32 {
    let adc = |base: usize| {
        let at = base + 2 * axis;
        i32::from(u16::from_le_bytes([record[at], record[at + 1]]))
    };
    let p1 = i32::from(record[0x5c + axis]);
    let p2 = i32::from(record[0x62 + axis]);
    (i32::from(sample) - adc(0x58)) * (p2 - p1) / (adc(0x5e) - adc(0x58)) + p1 - 1
}

#[test]
fn all_49152_native_pixels_convert_through_the_reported_calibration() {
    let mut spi = Spi::new();
    for y in 0..192 {
        for x in 0..=255 {
            spi.set_touch(Some((x, y)));
            let raw_x = sample(&mut spi, 0xd0);
            let raw_y = sample(&mut spi, 0x90);
            assert_eq!(pixel(spi.user_settings(), 0, raw_x), i32::from(x));
            assert_eq!(pixel(spi.user_settings(), 1, raw_y), i32::from(y));
        }
    }
}

#[test]
fn touch_conversion_latches_the_sample_and_overlaps_the_next_command() {
    let mut spi = Spi::new();
    assert_eq!(sample(&mut spi, 0xd0), 0);
    assert_eq!(sample(&mut spi, 0x90), 0xfff);
    spi.set_touch(Some((1, 1)));
    spi.transfer(0x8a01, 0xd0);
    let high = spi.transfer(0x8a01, 0);
    spi.set_touch(Some((255, 191)));
    let low = spi.transfer(0x8a01, 0x90);
    assert_eq!(u16::from_be_bytes([high, low]), 270 << 3);
    let high = spi.transfer(0x8a01, 0);
    let low = spi.transfer(0x8201, 0);
    assert_eq!(u16::from_be_bytes([high, low]), 3805 << 3);
    assert_eq!(sample(&mut spi, 0x98), 3805 & 0xff0);
    assert_eq!(sample(&mut spi, 0xe4), 0x800);
    spi.set_touch(Some((3, 192)));
    assert_eq!(sample(&mut spi, 0x90), 0xfff);
    spi.set_touch(None);
    assert_eq!(sample(&mut spi, 0xd0), 0);
}

#[test]
fn power_masks_mirrors_and_chip_selects_are_independent() {
    let mut spi = Spi::new();
    for (index, expected) in [(0, 0x7d), (1, 0), (2, 1), (3, 3), (4, 0x47)] {
        spi.transfer(0x8802, index);
        spi.transfer(0x8002, 0xff);
        spi.transfer(0x8802, index | 0x88);
        assert_eq!(spi.transfer(0x8002, 0), expected);
    }
    spi.transfer(0x8802, 0x87);
    assert_eq!(spi.transfer(0x8002, 0), 0x47);
    spi.backup(SLOT | HOLD, 6);
    spi.transfer(0x8900, 0x9f);
    spi.transfer(0x8a00, 0x90);
    spi.transfer(0x8900, 0x9f);
    spi.deselect(true);
    assert_eq!(spi.transfer(0x8100, 0), 0x20);
    assert_eq!(status(&mut spi), 2);
    spi.transfer(0x8900, 0x9f);
    assert_eq!(spi.transfer(0, 0), 0);
    assert_eq!(spi.transfer(0x8100, 0), 0xff);
}

// Bit-bang the ARM7 register. Direction bits 6..4 are part of every write.
fn clock_out(spi: &mut Spi, byte: u8) {
    for shift in 0..8 {
        let pins = 0x74 | u16::from((byte >> shift) & 1);
        spi.rtc_write(pins);
        spi.rtc_write(pins | 2);
    }
}

fn clock_in(spi: &mut Spi) -> u8 {
    let mut value = 0;
    for shift in 0..8 {
        spi.rtc_write(0x64);
        spi.rtc_write(0x66);
        let pins = spi.rtc_read();
        assert_eq!(pins, spi.rtc_read());
        assert_eq!(pins & !1, 0x66);
        value |= ((pins & 1) as u8) << shift;
    }
    value
}

fn clock_select(spi: &mut Spi, opcode: u8) {
    spi.rtc_write(0x72);
    spi.rtc_write(0x76);
    clock_out(spi, opcode);
}

fn clock_write(spi: &mut Spi, opcode: u8, bytes: &[u8]) {
    clock_select(spi, opcode);
    for &byte in bytes {
        clock_out(spi, byte);
    }
    spi.rtc_write(0x72);
}

fn clock_read<const N: usize>(spi: &mut Spi, opcode: u8) -> [u8; N] {
    clock_select(spi, opcode);
    let bytes = std::array::from_fn(|_| clock_in(spi));
    spi.rtc_write(0x62);
    bytes
}

#[test]
fn rtc_handles_both_command_orders_and_24_or_12_hour_payloads() {
    let mut spi = Spi::new();
    assert_eq!(clock_read(&mut spi, 0x86), [2]);
    assert_eq!(clock_read(&mut spi, 0x61), [2]);
    assert_eq!(clock_read(&mut spi, 0xa6), [0, 1, 1, 6, 0, 0, 0]);
    clock_write(&mut spi, 0x66, &[0x23, 0x48, 0x59]);
    assert_eq!(clock_read(&mut spi, 0xe6), [0x63, 0x48, 0x59]);
    clock_write(&mut spi, 0x06, &[0]);
    assert_eq!(clock_read(&mut spi, 0x67), [0x51, 0x48, 0x59]);
    clock_write(&mut spi, 0x66, &[0x40, 0, 0]);
    clock_write(&mut spi, 0x60, &[2]);
    assert_eq!(clock_read(&mut spi, 0xe6), [0x52, 0, 0]);
    clock_write(&mut spi, 0x46, &[4]);
    assert_eq!(clock_read(&mut spi, 0xc6), [4]);
    clock_write(&mut spi, 0x16, &[1, 2, 3]);
    assert_eq!(clock_read(&mut spi, 0x96), [1, 2, 3]);
    clock_write(&mut spi, 0x76, &[0x7d]);
    assert_eq!(clock_read(&mut spi, 0xf6), [0x7d]);
}

#[test]
fn rtc_snapshots_do_not_tear_and_calendar_follows_guest_cycles() {
    let mut spi = Spi::new();
    let now = [0x24, 2, 0x28, 3, 0x63, 0x59, 0x59];
    clock_write(&mut spi, 0x26, &now);
    spi.advance(SECOND - 1);
    clock_select(&mut spi, 0xa6);
    assert_eq!(clock_in(&mut spi), 0x24);
    spi.advance(1);
    for &expected in &now[1..] {
        assert_eq!(clock_in(&mut spi), expected);
    }
    spi.rtc_write(0x62);
    assert_eq!(clock_read(&mut spi, 0xa6), [0x24, 2, 0x29, 4, 0, 0, 0]);
    clock_write(&mut spi, 0x64, &[0x99, 0x12, 0x31, 6, 0x63, 0x59, 0x59]);
    spi.advance(SECOND);
    assert_eq!(clock_read(&mut spi, 0x65), [0, 1, 1, 0, 0, 0, 0]);
    spi.advance(u32::MAX);
    assert_eq!(clock_read(&mut spi, 0xe6), [0, 2, 8]);
}

#[test]
fn rtc_rejects_bad_bcd_invalid_dates_partial_overlong_and_unknown_writes() {
    let mut spi = Spi::new();
    let start: [u8; 7] = clock_read(&mut spi, 0xa6);
    for invalid in [
        [0x23, 2, 0x29, 3, 0, 0, 0],
        [0x24, 0, 0x18, 3, 0, 0, 0],
        [0x24, 4, 0x31, 3, 0, 0, 0],
        [0x24, 5, 0x31, 7, 0, 0, 0],
        [0x24, 5, 0x31, 0, 0x24, 0, 0],
        [0x24, 5, 0x31, 0, 0, 0x3a, 0],
        [0x24, 5, 0x31, 0, 0, 0, 0x60],
    ] {
        clock_write(&mut spi, 0x26, &invalid);
        assert_eq!(clock_read(&mut spi, 0xa6), start);
    }
    clock_write(&mut spi, 0x66, &[1, 2]);
    clock_write(&mut spi, 0x66, &[1, 2, 3, 4]);
    clock_write(&mut spi, 0xff, &[1, 2, 3]);
    assert_eq!(clock_read(&mut spi, 0xa6), start);
}
