use super::*;
use crate::families::{roster, species};
mod native;

fn put(data: &mut [u8], at: usize, n: usize) {
    data[at..at + 4].copy_from_slice(&(n as u32).to_le_bytes());
}

// A synthetic file with different offsets, list indices and weights from the
// cartridge. Only the grouping of shared target floors follows the contract.
fn fixture() -> Vec<u8> {
    let mut ids = [[0u16; 15]; GROUPS];
    ids[3][4..10].copy_from_slice(&[1, 1, 2, 2, 2, 2]);
    ids[4][5..9].copy_from_slice(&[3, 4, 4, 4]);
    ids[5][6..10].copy_from_slice(&[5, 6, 7, 7]);
    ids[8][1..6].copy_from_slice(&[8, 9, 10, 8, 8]);
    ids[10][6..12].copy_from_slice(&[11, 12, 12, 12, 13, 13]);
    ids[27][1..14].copy_from_slice(&[14, 14, 15, 15, 15, 16, 16, 16, 17, 18, 19, 19, 20]);
    let mut data = vec![0; 16];
    for group in ids {
        for (f, id) in group.into_iter().enumerate() {
            data.extend((f as u16).to_le_bytes());
            data.extend(id.to_le_bytes());
            data.extend([0; 14]);
        }
    }
    let groups = data.len();
    for g in 0..GROUPS {
        data.extend(((16 + 18 * 15 * g) as u32).to_le_bytes());
    }
    let layouts = data.len();
    data.resize(layouts + 15 * 32, 0);
    for f in 1..15 {
        data[layouts + 32 * f + 6] = 4;
        data[layouts + 32 * f + 17] = f as u8;
    }
    for _ in 0..LISTS {
        for (id, w) in [
            (1u16, 2500u16),
            (2, 5000),
            (383, 0),
            (3, 7500),
            (4, 10000),
            (553, 0),
        ] {
            for value in [7 << 9, w, w, id] {
                data.extend(value.to_le_bytes());
            }
        }
        data.extend([0; ROW]);
    }
    let lists = data.len();
    let traps = lists + LISTS * 4 + TRAPS * 50;
    let items = traps + TRAPS * 4 + ITEMS * 4;
    let header = items + ITEMS * 4 + 8;
    let reloc = header + 32;
    data.resize(reloc, 0xaa);
    data[..4].copy_from_slice(b"SIR0");
    put(&mut data, 4, header);
    put(&mut data, 8, reloc);
    for (i, start) in [groups, layouts, items, lists, traps]
        .into_iter()
        .enumerate()
    {
        put(&mut data, header + i * 4, start);
    }
    for i in 0..LISTS {
        put(&mut data, lists + i * 4, layouts + 15 * 32 + i * 7 * ROW);
    }
    for i in 0..TRAPS {
        put(&mut data, traps + i * 4, lists + LISTS * 4 + i * 50);
    }
    for i in 0..ITEMS {
        put(&mut data, items + i * 4, traps + TRAPS * 4 + i * 4);
    }
    let map = Map {
        groups,
        layouts,
        lists,
        traps,
        items,
        header,
        reloc,
    };
    data.extend(map.relocations(0));
    data
}

// Decode actual pointer sites as the game does, independently of sites().
fn pointers(data: &[u8]) -> Vec<(usize, usize)> {
    let mut sites = vec![];
    let (mut value, mut address) = (0, 0);
    for &byte in &data[word(data, 8) as usize..] {
        value = value * 128 + usize::from(byte & 127);
        if byte & 128 == 0 {
            if value == 0 {
                return sites;
            }
            address += value;
            sites.push((address, word(data, address) as usize));
            value = 0;
        }
    }
    panic!("unterminated relocation stream");
}

fn compare(source: &[u8], result: &[u8]) {
    let old = Map::read(source).unwrap();
    let new = Map::read(result).unwrap();
    assert_eq!(result.len(), source.len() + 224);
    assert!(
        source[16..word(source, old.lists) as usize]
            == result[16..word(result, new.lists) as usize]
    );
    let before = pointers(source);
    let after = pointers(result);
    assert_eq!((before.len(), after.len()), (1411, 1411));
    let mut changed = 0;
    let mut inserted = 0;
    for ((a, from), (b, to)) in before.into_iter().zip(after) {
        assert_eq!(b, if a < old.lists { a } else { a + 224 });
        if !(old.lists..old.lists + LISTS * 4).contains(&a) {
            assert_eq!(to, if from < old.lists { from } else { from + 224 });
            continue;
        }
        let i = (a - old.lists) / 4;
        let previous = rows(source, old.lists, i, LISTS).unwrap();
        let current = rows(result, new.lists, i, LISTS).unwrap();
        if current == previous {
            continue;
        }
        changed += 1;
        let mut original = previous.as_chunks::<ROW>().0.iter();
        let mut last = 0;
        for row in current.as_chunks::<ROW>().0 {
            let weight = half(row, 2);
            assert_eq!(weight, half(row, 4));
            if weight > 0 {
                assert!(weight > last);
                last = weight;
            }
            if (537..=551).contains(&half(row, 6)) {
                assert!(weight != 0 && weight < 10_000);
                inserted += 1;
            } else {
                assert!(original.next() == Some(row));
            }
        }
        assert!(original.next().is_none());
        assert_eq!(last, 10_000);
    }
    assert_eq!((changed, inserted), (20, 28));
    for (a, b, count) in [(old.traps, new.traps, TRAPS), (old.items, new.items, ITEMS)] {
        for i in 0..count {
            assert!(rows(source, a, i, count).unwrap() == rows(result, b, i, count).unwrap());
        }
    }
}

#[test]
fn weighted_additions_preserve_shared_floors_and_pre_unlock_thresholds() {
    let data = fixture();
    let result = apply(&data).unwrap();
    compare(&data, &result);
    assert!(apply(&result).is_err());
    let d = Map::read(&result).unwrap();
    for n in [0, 1, 16, 19, 20] {
        let list = rows(&result, d.lists, n, LISTS).unwrap();
        let ids = list
            .as_chunks::<ROW>()
            .0
            .iter()
            .map(|row| half(row, 6))
            .filter(|n| (537..=551).contains(n))
            .collect::<Vec<_>>();
        assert_eq!(
            ids,
            match n {
                1 => vec![546],
                16 => vec![550],
                19 => vec![539, 542, 545],
                20 => vec![549, 551],
                _ => vec![],
            }
        );
    }
}

#[test]
fn refuse_cross_group_alias_fixed_room_and_invalid_pointer_or_weight() {
    let data = fixture();
    let map = Map::read(&data).unwrap();
    let first = word(&data, map.lists + 4) as usize;
    let boss = word(&data, map.groups + 27 * 4) as usize + 14 * 18;
    for (site, value) in [
        (0, 0),
        (4, u32::MAX as usize),
        (8, 0),
        (map.header, 0),
        (map.groups, 0),
        (map.lists + 4, first + 1),
        (map.traps, 0),
        (map.items, 0),
        (map.reloc, 0),
        (first + 2, 0),
        (first + 6, 537),
        (first + 6 * ROW, 1),
        (boss + 2, 20),
        (map.layouts + 32 * 6 + 18, 1),
        (map.layouts + 32 * 6 + 6, 0),
    ] {
        let mut bad = data.clone();
        put(&mut bad, site, value);
        assert!(apply(&bad).is_err(), "site {site}");
    }
    for end in [0, 4, 8, 16, 63, 64, map.header, map.reloc, data.len() - 1] {
        assert!(apply(&data[..end]).is_err());
    }
    assert!(extend(&mut vec![], &[0; ROW * 64], &[(537, 12)]).is_none());
}

#[test]
#[ignore = "requires a verified C2SP cartridge"]
fn private_floors_keep_native_encounters_and_fit_the_sprite_budget() {
    let cart = crate::families::tests::source();
    let data =
        crate::world::portrait::nitro::file(&cart.bytes, b"BALANCE", b"mappa_s.bin").unwrap();
    let result = apply(data).unwrap();
    compare(data, &result);
    let map = Map::read(&result).unwrap();
    let mut arm9 = cart.bytes[cart.arm9.source.clone()].to_vec();
    let forms = roster().unwrap();
    species::sprite_sizes(&mut arm9, &forms).unwrap();
    // Both boss sections share a group with an expanded ordinary area.
    // Read their routing descriptors independently from the guest's ARM9.
    let old = Map::read(data).unwrap();
    for (boss, group, last) in [(5, 3, 10), (45, 27, 14)] {
        let a = 0x9e924 + boss * 4;
        assert_eq!(&arm9[a..a + 4], &[1, group, last - 1, last]);
        let start = word(&result, map.groups + usize::from(group) * 4) as usize;
        let at = start + usize::from(last) * 18;
        assert_ne!(
            result[map.layouts + usize::from(half(&result, at)) * 32 + 18],
            0
        );
        let id = usize::from(half(&result, at + 2));
        assert!(
            rows(&result, map.lists, id, LISTS).unwrap()
                == rows(data, old.lists, id, LISTS).unwrap()
        );
    }
    let mut observed = [false; 15];
    let mut peak = 0;
    for (dungeon, span) in [
        (4, 4..=9),
        (6, 5..=8),
        (7, 6..=9),
        (10, 1..=5),
        (12, 6..=11),
        (44, 1..=13),
    ] {
        let a = 0x9e924 + dungeon * 4;
        let group = usize::from(arm9[a + 1]);
        let start = word(&result, map.groups + group * 4) as usize;
        assert_ne!(arm9[0xa11e8 + dungeon * 12] & 8, 0);
        for floor in span {
            let id = half(&result, start + floor * 18 + 2);
            let list = rows(&result, map.lists, usize::from(id), LISTS).unwrap();
            let mut candidates = Vec::new();
            let mut fixed = 0;
            let mut extra = vec![];
            for row in list.as_chunks::<ROW>().0 {
                let id = half(row, 6);
                if id == 0 {
                    break;
                }
                let size = usize::from(arm9[0xa332d + 2 * usize::from(id % 600)]) * 512;
                if matches!(id, 383 | 553) {
                    fixed += size;
                } else {
                    candidates.push(size);
                }
                if (537..=551).contains(&id) {
                    let index = usize::from(id - 537);
                    let level = half(row, 0) >> 9;
                    assert_eq!(forms[index].primary, id);
                    assert!(level >= u16::from(forms[index].level));
                    if dungeon == 44 {
                        observed[index] = true;
                    } else {
                        assert_eq!(forms[index].parent, 0);
                    }
                    extra.push((id, level));
                }
            }
            assert!(!extra.is_empty() && extra == additions(group, floor));
            candidates.sort_unstable_by(|a, b| b.cmp(a));
            assert!(candidates.len() <= 64);
            peak = peak.max(fixed + candidates.iter().take(14).sum::<usize>());
        }
    }
    assert!(observed.into_iter().all(|v| v));
    assert!(peak <= 0x58000);
    println!("floors=38 lists=20 added=28 forest_forms=15 sprite_peak={peak}");
}
