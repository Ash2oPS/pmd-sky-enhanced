use super::*;
use crate::{EEPROM_BYTES, Slot, test_support::dsv};
use RegionChecksum::{Blank, Differs, Matches};

const CONTEXT: [u8; 32] = [0x42; 32];
const BASE: ChecksumProfile = ChecksumProfile::EuropeanBaseRev0 {
    context_sha256: CONTEXT,
};
const WINDOWS: [(usize, usize); 3] = [(0, 0xb65c), (0xc800, 0x17e5c), (0x19000, 0x1e800)];

// Hand-computed vectors. No production routine generates or repairs a checksum.
fn sample() -> Vec<u8> {
    let mut raw = vec![0; EEPROM_BYTES];
    for (offset, word) in [
        // A carry across the low byte distinguishes little- and big-endian reads.
        (0x0000, 0x0000_0100u32),
        (0x0004, 0x0000_00ff),
        (0xb658, 0x0000_0001),
        // A nonblank region can wrap exactly to zero.
        (0xc804, 0xffff_ffff),
        (0x17e58, 0x0000_0001),
        // The last quicksave word is included.
        (0x19000, 0x0000_0010),
        (0x19004, 0x7fff_fff0),
        (0x1e7fc, 0x8000_0020),
    ] {
        raw[offset..offset + 4].copy_from_slice(&word.to_le_bytes());
    }
    raw
}

fn report([first, second, quicksave]: [RegionChecksum; 3]) -> ChecksumReport {
    ChecksumReport::Compared {
        first,
        second,
        quicksave,
    }
}

fn check(raw: &[u8]) -> ChecksumReport {
    let image = SaveImage::parse(raw).unwrap();
    let result = image.compare_checksums(BASE);
    assert_eq!(image.original(), raw);
    result
}

#[test]
fn little_endian_carries_and_all_combinations_are_independent() {
    for mask in 0..8 {
        let mut bytes = sample();
        let mut expected = [Matches; 3];
        for (index, (start, _)) in WINDOWS.into_iter().enumerate() {
            if mask & (1 << index) != 0 {
                bytes[start + 4] ^= 0x80;
                expected[index] = Differs;
            }
        }
        assert_eq!(check(&bytes), report(expected));
    }
}

#[test]
fn each_interval_includes_its_first_and_last_payload_words_only_up_to_the_end() {
    for (index, (start, end)) in WINDOWS.into_iter().enumerate() {
        let mut expected = [Matches; 3];
        expected[index] = Differs;
        for word in [start, start + 4, start + 0x1400, end - 4] {
            for byte in word..word + 4 {
                let mut bytes = sample();
                bytes[byte] ^= 1;
                assert_eq!(check(&bytes), report(expected), "byte {byte:#x}");
            }
        }
    }

    let mut bytes = sample();
    for gap in [0xb65c..0xc800, 0x17e5c..0x19000, 0x1e800..EEPROM_BYTES] {
        bytes[gap].fill(0xa7);
    }
    assert_eq!(check(&bytes), report([Matches; 3]));
}

#[test]
fn blank_regions_are_neither_matches_nor_evidence_of_a_failed_load() {
    for (index, (start, end)) in WINDOWS.into_iter().enumerate() {
        for fill in [0, 0xff] {
            let mut bytes = sample();
            bytes[start..end].fill(fill);
            let mut expected = [Matches; 3];
            expected[index] = Blank;
            assert_eq!(check(&bytes), report(expected));
        }
    }
}

#[test]
fn opaque_input_and_unrelated_slot_context_remain_undetermined() {
    let image = SaveImage::parse(&sample()).unwrap();
    assert_eq!(
        image.compare_checksums(ChecksumProfile::default()),
        ChecksumReport::Undetermined
    );
    let root = tempfile::tempdir().unwrap();
    let mut slot = Slot::open(root.path(), "a", "s", CONTEXT).unwrap();
    slot.commit(&image).unwrap();
    let stored = slot.latest().unwrap();
    assert_eq!(stored.compare_checksums(BASE), report([Matches; 3]));
    let foreign = ChecksumProfile::EuropeanBaseRev0 {
        context_sha256: [0x75; 32],
    };
    assert_eq!(
        stored.compare_checksums(foreign),
        ChecksumReport::Undetermined
    );
    assert_eq!(slot.history().unwrap(), [1]);
    assert_eq!(slot.latest().unwrap().original(), image.original());
}

#[test]
fn container_metadata_does_not_participate_in_the_comparisons() {
    let raw = sample();
    for size in [EEPROM_BYTES, EEPROM_BYTES * 2] {
        let mut container = dsv(0, size);
        container[..EEPROM_BYTES].copy_from_slice(&raw);
        for chip in [5, 6] {
            container[size + 90] = chip;
            assert_eq!(check(&container), report([Matches; 3]));
        }
        container[0x1e7ff] ^= 1;
        assert_eq!(check(&container), report([Matches, Matches, Differs]));
    }
}
