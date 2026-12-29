//! Fabricated directory, portrait, and species records only.
use super::*;

const FNT: usize = 0x200;
const FAT: usize = 0x300;
const KAO: usize = 0x400;
const FIRST: usize = KAO + TABLE;

fn put(dst: &mut [u8], at: usize, n: usize) {
    dst[at..at + 4].copy_from_slice(&(n as u32).to_le_bytes());
}

fn packet(commands: &[u8]) -> Vec<u8> {
    let mut out = b"AT4PX\0\0\x01\x02\x03\x04\x05\x06\x07\x08\x09\x20\x03".to_vec();
    out.extend_from_slice(commands);
    let len = out.len() as u16;
    out[5..7].copy_from_slice(&len.to_le_bytes());
    out
}

fn literals(dst: &mut Vec<u8>, n: usize) {
    for j in 0..n {
        if j % 8 == 0 {
            dst.push(255);
        }
        dst.push(0x64);
    }
}

fn base_image(first: u8) -> Vec<u8> {
    let mut data = vec![0u8; 48];
    data[..9].copy_from_slice(&[200, 45, 210, 1, 2, 3, 44, 55, 66]);
    let mut stream = Vec::new();
    for i in 0..800 {
        if i % 8 == 0 {
            stream.push(255);
        }
        stream.push(match i {
            0 => first,
            32 => 0x02,
            160 => 0x01,
            799 => 0x21,
            _ => 0,
        });
    }
    data.extend(packet(&stream));
    data
}

fn fixture() -> Vec<u8> {
    let mut rom = vec![0u8; FIRST];
    rom[12..16].copy_from_slice(b"C2SP");
    let names = b"\x84FONT\x01\xf0\x87BALANCE\x02\xf0\x00\x0bkaomado.kao\0\x0amonster.md\0";
    put(&mut rom, 0x40, FNT);
    put(&mut rom, 0x44, 24 + names.len());
    put(&mut rom, 0x48, FAT);
    put(&mut rom, 0x4c, 16);
    for (i, (start, n)) in [(24, 3 << 16), (42, 0xf0000000), (55, 0xf0000001)]
        .into_iter()
        .enumerate()
    {
        put(&mut rom, FNT + i * 8, start);
        put(&mut rom, FNT + i * 8 + 4, n);
    }
    rom[FNT + 24..FNT + 24 + names.len()].copy_from_slice(names);
    for i in (ROW..TABLE).step_by(4) {
        let start = rom.len() - KAO;
        let first = match i - ROW {
            0 => 0x10,
            4 => 0x22,
            8 => 0x21,
            _ => 0,
        };
        if first == 0 {
            put(&mut rom, KAO + i, 0u32.wrapping_sub(start as u32) as usize);
        } else {
            put(&mut rom, KAO + i, start);
            rom.extend(base_image(first));
        }
    }
    let md = rom.len();
    let used = md + 8 + COUNT * 68;
    rom.resize(used, 0);
    put(&mut rom, 0x80, used);
    put(&mut rom, FAT, KAO);
    put(&mut rom, FAT + 4, md);
    put(&mut rom, FAT + 8, md);
    put(&mut rom, FAT + 12, used);
    rom[md..md + 4].copy_from_slice(b"MD\0\0");
    put(&mut rom, md + 4, COUNT);
    for n in [1, 2, 601, 602] {
        put(&mut rom, md + 8 + n * 68 + 4, 19);
    }
    put(&mut rom, md + 8 + 3 * 68, 493);
    rom
}

#[test]
fn direct_and_secondary_records_preserve_tile_order_and_exact_argb() {
    let rom = fixture();
    for kind in [1, 601] {
        let mut pixels = [7; 1600];
        assert!(read(&rom, kind, &mut pixels));
        assert_eq!(&pixels[..2], &[0, 0xff010203]);
        assert_eq!(pixels[8], 0xff2c3742);
        assert_eq!(pixels[8 * 40], 0xff010203);
        assert_eq!(&pixels[1598..], &[0xff010203, 0xff2c3742]);
        assert!(emotion(&rom, kind, 1, &mut pixels));
        assert_eq!(&pixels[..2], &[0xff010203, 0xff2c3742]);
        assert!(!emotion(&rom, kind, 2, &mut pixels));
        assert_eq!(&pixels[..2], &[0xff010203, 0xff2c3742]);
    }
}

#[test]
fn a_malformed_marker_or_partial_secondary_must_not_steal_another_pose() {
    let mut rom = fixture();
    let at = KAO + 601 * ROW;
    let mut pixels = [9; 1600];
    for wrong in [0, 1, TABLE, i32::MIN as usize] {
        put(&mut rom, at + 4, wrong);
        assert!(!read(&rom, 601, &mut pixels));
        assert!(!emotion(&rom, 601, 1, &mut pixels));
    }
    let fake = (-(TABLE as i32)).to_le_bytes();
    for entry in rom[at..at + ROW].as_chunks_mut::<4>().0 {
        *entry = fake;
    }
    assert!(!read(&rom, 601, &mut pixels));
    for kind in [0, 2, 600, 1155, u16::MAX] {
        assert!(!read(&rom, kind, &mut pixels));
    }
    for e in [20, 255] {
        assert!(!emotion(&rom, 1, e, &mut pixels));
    }
    assert!(!read(&rom, 1, &mut pixels[..1599]));
    assert_eq!(pixels, [9; 1600]);
}

#[test]
fn invalid_offsets_magic_and_lengths_never_publish_pixels() {
    let mut rom = fixture();
    let mut output = [5; 1600];
    for offset in [
        12,
        30,
        0x40,
        0x48,
        0x80,
        FNT + 6,
        FNT + 8,
        FNT + 14,
        FNT + 25,
        FNT + 43,
        FAT,
        FAT + 4,
        KAO,
        KAO + ROW,
        KAO + ROW + 4,
        FIRST + 48,
        FIRST + 53,
        FIRST + 64,
    ] {
        rom[offset] ^= 1;
        assert!(!read(&rom, 1, &mut output), "changed {offset:x}");
        rom[offset] ^= 1;
    }
    for at in [
        0x40,
        0x44,
        0x48,
        0x4c,
        0x80,
        FNT,
        FNT + 8,
        FAT,
        FAT + 4,
        KAO + ROW + 4,
    ] {
        let old = nitro::word(&rom, at).unwrap();
        put(&mut rom, at, u32::MAX as usize);
        assert!(!read(&rom, 1, &mut output));
        put(&mut rom, at, old);
    }
    for len in [0, 12, 30, 0x80, FNT, FAT, KAO, FIRST, rom.len() - 1] {
        assert!(!read(&rom[..len], 1, &mut output));
    }
    assert_eq!(output, [5; 1600]);
}

#[test]
fn national_number_does_not_determine_primary_row_or_species_placeholder() {
    let mut rom = fixture();
    for (kind, primary) in [(1, 1), (2, 2), (601, 1), (602, 2)] {
        let id = identity(&rom, kind).unwrap();
        assert_eq!((id.national, id.primary, id.kind), (19, primary, kind));
    }
    for k in [0, 3, 600, 1155, u16::MAX] {
        assert!(identity(&rom, k).is_none());
    }
    let md = nitro::word(&rom, FAT + 8).unwrap();
    put(&mut rom, md + 8 + 601 * 68 + 4, 20);
    assert!(identity(&rom, 601).is_none());
    put(&mut rom, md + 8 + 68 + 4, 493);
    assert!(identity(&rom, 1).is_none());
    rom[md] ^= 1;
    assert!(identity(&rom, 2).is_none());
}

#[test]
fn extended_identity_requires_a_reserved_pair_and_matching_records() {
    let mut rom = fixture();
    let md = nitro::word(&rom, FAT + 8).unwrap();
    for (p, n, allowed) in [
        (536, 500, false),
        (537, 493, true),
        (551, 1025, true),
        (552, 500, false),
        (538, 1026, false),
    ] {
        put(&mut rom, md + 8 + p * 68 + 4, n);
        assert!(identity(&rom, p as u16).is_none());
        put(&mut rom, md + 8 + (p + 600) * 68 + 4, n);
        for kind in [p as u16, p as u16 + 600] {
            assert_eq!(
                identity(&rom, kind).map(|id| (id.national, id.primary)),
                allowed.then_some((n as u16, p as u16))
            );
        }
    }
}

#[test]
fn nine_patterns_and_overlapping_backreferences_are_bit_exact() {
    let mut data = vec![
        0, 0x15, 0x25, 0x35, 0x45, 0x55, 0x65, 0x75, 0x85, 0x7f, 0x95,
    ];
    data.extend([1, 2, 3, 4, 5, 6, 7]);
    literals(&mut data, 775);
    let out = px::decode(&packet(&data)).unwrap();
    assert_eq!(
        &out[..18],
        &[
            0x55, 0x55, 0x56, 0x66, 0x54, 0x55, 0x55, 0x45, 0x55, 0x54, 0x54, 0x44, 0x56, 0x55,
            0x55, 0x65, 0x55, 0x56
        ]
    );
    let mut data = vec![0xdf, 0x46, 0x82, 0x0f, 0xfe, 1, 2, 3, 4, 5];
    literals(&mut data, 790);
    let bytes = packet(&data);
    let out = px::decode(&bytes).unwrap();
    assert_eq!(&out[..10], &[0x46, 0x82, 0x46, 0x82, 0x46, 1, 2, 3, 4, 5]);
    for cut in 0..bytes.len() {
        assert!(px::decode(&bytes[..cut]).is_none());
    }
}

#[test]
fn reject_invalid_history_symbols_data_after_end_and_output_overrun() {
    for first in [0, 0x2f, 0x30, 0x60, 0x7f] {
        let mut data = vec![0x7f, first];
        data.extend([1, 2, 3, 4, 5, 6, 7]);
        literals(&mut data, 791);
        assert!(px::decode(&packet(&data)).is_none());
    }
    let mut data = Vec::new();
    literals(&mut data, 800);
    let mut bytes = packet(&data);
    assert!(px::decode(&bytes).is_some());
    bytes[7] = 2;
    assert!(px::decode(&bytes).is_none());
    bytes[7] = 16;
    assert!(px::decode(&bytes).is_none());
    data.push(0);
    assert!(px::decode(&packet(&data)).is_none());
    data.truncate(900);
    data[891] = 0xfe;
    data[899] = 0x15;
    assert!(px::decode(&packet(&data)).is_none());
}
