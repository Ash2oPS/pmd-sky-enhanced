use super::*;
use crate::families::roster;

fn block(archive: &[u8], index: usize) -> &[u8] {
    let start = word(archive, 8 * index) as usize;
    &archive[start..start + word(archive, 8 * index + 4) as usize]
}

fn synthetic() -> Vec<u8> {
    let mut archive = vec![0; HEADER];
    archive[4..8].copy_from_slice(&(COUNT as u32).to_le_bytes());
    archive[8 * (COUNT + 2)..HEADER].fill(0xff);
    let blank = encode(&[[0; 12]; 100]).unwrap();
    let witness = encode(&[[3; 12]; 100]).unwrap();
    for i in 1..=COUNT {
        let bytes = if (FIRST..FIRST + SLOTS).contains(&i) {
            &blank
        } else {
            &witness
        };
        let pos = archive.len() as u32;
        archive[i * 8..i * 8 + 4].copy_from_slice(&pos.to_le_bytes());
        archive[i * 8 + 4..i * 8 + 8].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
        archive.extend_from_slice(bytes);
    }
    archive
}

fn verify(archive: &[u8]) {
    let forms = roster().unwrap();
    let result = apply(archive, &forms).unwrap();
    let mut cursor = HEADER;
    for i in 1..=COUNT {
        assert_eq!(word(&result, 8 * i) as usize, cursor);
        let actual = block(&result, i);
        assert!(actual.len().is_multiple_of(16) && actual.len() <= MAX_BLOCK);
        if (FIRST..FIRST + SLOTS).contains(&i) {
            let raw = px::monster(packet(actual).unwrap()).unwrap();
            assert!(raw == forms[i - FIRST].growth.as_flattened());
        } else {
            assert!(actual == block(archive, i));
        }
        cursor += actual.len();
    }
    assert_eq!(cursor, result.len());
    assert!(apply(archive, &forms).unwrap() == result);
}

#[test]
fn growth_is_aligned_round_trips_and_keeps_both_neighbors() {
    verify(&synthetic());
}

#[test]
fn invalid_or_oversized_curves_cannot_publish() {
    let mut data = synthetic();
    let forms = roster().unwrap();
    let start = word(&data, FIRST * 8) as usize;
    let reserved = block(&data, FIRST).len();
    for offset in [
        0,
        4,
        HEADER - 1,
        8,
        FIRST * 8 + 4,
        start,
        start + 8,
        start + 16,
        start + 21,
        start + 32,
        start + reserved - 16,
        start + reserved + 40,
        COUNT * 8,
    ] {
        data[offset] ^= 1;
        assert!(apply(&data, &forms).is_err());
        data[offset] ^= 1;
    }
    for n in [0, HEADER - 1, start + 1, data.len() - 1] {
        assert!(apply(&data[..n], &forms).is_err());
    }
    assert!(apply(&data, &forms[..SLOTS - 1]).is_err());
    data.push(0);
    assert!(apply(&data, &forms).is_err());

    let mut noise = [[0; 12]; 100];
    let mut x = 1u32;
    for b in noise.as_flattened_mut() {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        *b = (x >> 24) as u8;
    }
    assert!(encode(&noise).is_err());
}

#[test]
#[ignore = "requires a verified C2SP cartridge"]
fn private_level_archive_retains_all_other_blocks() {
    let cart = crate::families::tests::source();
    let data =
        crate::world::portrait::nitro::file(&cart.bytes, b"BALANCE", b"m_level.bin").unwrap();
    verify(data);
}

#[test]
#[ignore = "requires a verified C2SP cartridge"]
fn private_native_growth_for_both_banks_at_every_level() {
    use crate::families::tests::{call, source, write};
    use crate::machine::Machine;
    const MEMBER: u32 = 0x023d_0000;
    const PACKET: u32 = 0x023d_1000;
    const CACHED_SPECIES: u32 = 0x022a_c26c;
    const CACHE: u32 = 0x022a_c270;
    let cart = source().with_families().unwrap();
    let archive =
        crate::world::portrait::nitro::file(&cart.bytes, b"BALANCE", b"m_level.bin").unwrap();
    let blocks: Vec<_> = (FIRST..FIRST + SLOTS)
        .map(|i| block(archive, i).to_vec())
        .collect();
    let m = &mut Machine::new(cart);
    for _ in 0..900 {
        m.frame(0, None, false).unwrap();
    }
    assert!((0..68).all(|n| m.peek::<true>(MEMBER + n, 1) == Some(0)));
    assert!((0..MAX_BLOCK as u32).all(|n| m.peek::<true>(PACKET + n, 1) == Some(0)));
    for (form, block) in roster().unwrap().iter().zip(&blocks) {
        let primary = u32::from(form.primary);
        assert_eq!(call(m, 0x0200_c3c4, &[5, primary - 1]), block.len() as u32);
        // Feed the mounted packet to the actual guest decompressor. Only the
        // asynchronous file transfer into the guest's cache is bypassed.
        write(m, PACKET, packet(block).unwrap());
        write(m, CACHE, &[0xff; RAW]);
        call(m, 0x0201_f65c, &[CACHE, 0, PACKET]);
        write(m, CACHED_SPECIES, &form.primary.to_le_bytes());
        for (i, &v) in form.growth.as_flattened().iter().enumerate() {
            assert_eq!(m.peek::<true>(CACHE + i as u32, 1), Some(u32::from(v)));
        }
        for kind in [primary, primary + 600] {
            write(m, MEMBER, &[0; 68]);
            write(m, MEMBER, &[1]);
            write(m, MEMBER + 4, &(kind as u16).to_le_bytes());
            call(m, 0x0205_3278, &[MEMBER]);
            let mut stats = form.stats.map(u32::from);
            for (i, row) in form.growth.iter().enumerate() {
                let level = i as u32 + 1;
                if level > 1 {
                    call(m, 0x0205_4844, &[MEMBER, level, 0]);
                }
                assert_eq!(m.peek::<true>(MEMBER + 1, 1), Some(level));
                assert_eq!(m.peek::<true>(MEMBER + 16, 4), Some(word(row, 0)));
                stats[0] += u32::from(half(row, 4));
                assert_eq!(m.peek::<true>(MEMBER + 10, 2), Some(stats[0]));
                for (j, v) in stats[1..].iter_mut().enumerate() {
                    *v += u32::from(row[6 + j]);
                    assert_eq!(m.peek::<true>(MEMBER + 12 + j as u32, 1), Some(*v));
                }
            }
        }
    }
}
