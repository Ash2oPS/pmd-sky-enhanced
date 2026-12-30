//! Select a test destination in a new, unsaved session. The staircase,
//! loading, filtering, random roster and monsters all belong to the guest.
use super::{LISTS, Map, additions, half, rows, word};
use crate::families::tests::{advance_to, call, in_dungeon, write};
use crate::machine::Machine;
mod recruit;

fn get(m: &Machine, addr: u32, width: u8) -> u32 {
    m.peek::<true>(addr, width).unwrap()
}

fn scene(m: &Machine) -> u32 {
    let base = get(m, 0x0235_4138, 4);
    assert_eq!(get(m, 0x020a_fad4, 4), 14);
    assert!((0x0209_0000..0x022d_cb80).contains(&base) && get(m, 0x0235_413c, 4) == base);
    base
}

fn enter(zone: u8, floor: u8, progress: u8) -> Machine {
    let revisiting = if zone == 44 {
        progress >= 6
    } else {
        progress >= 3
    };
    let mut m = in_dungeon();
    advance_to(&mut m, 29078);
    let d = scene(&m);
    assert_eq!(get(&m, d + 0x748, 2), 0x101);
    assert!(get(&m, d + 0x12dcc + 4, 4) == get(&m, d + 0x40c4 + 0x8c20, 4));
    // At the prompt, verify the guest's own threshold checks before
    // selecting the requested stage of the story for this test.
    let script = get(&m, 0x0204_b630, 4);
    assert!(get(&m, 0x0204_b81c, 4) == script && get(&m, 0x0209_ddf4 + 19 * 16 + 4, 2) == 176);
    let flag = script + 176;
    for level in [2, 3, 4, 5] {
        write(&mut m, flag, &[level]);
        assert_eq!(call(&mut m, 0x0204_cecc, &[]), u32::from(level));
        for id in 537..=551 {
            let threshold = if matches!(id, 537 | 540 | 543 | 546 | 550) {
                3
            } else {
                5
            };
            assert_eq!(
                call(&mut m, 0x022f_bff8, &[id]),
                u32::from(level >= threshold)
            );
        }
    }
    let maximum = call(&mut m, 0x0204_f8ec, &[u32::from(zone)]);
    let descriptor = 0x0209_e924 + u32::from(zone) * 4;
    let group = get(&m, descriptor + 1, 1);
    assert_eq!(get(&m, descriptor + 2, 1), 0);
    assert_eq!(maximum, get(&m, descriptor, 1) + 1);
    assert!(floor > 1 && u32::from(floor) < maximum);
    assert_eq!(get(&m, d + 0x2caf4, 1), 5);
    write(&mut m, d + 0x2caf4, &[maximum as u8]);
    write(&mut m, d + 0x748, &[zone, floor - 1]);
    write(&mut m, flag, &[progress]);
    if revisiting {
        write(&mut m, d + 0x759, &[1]);
        write(&mut m, d + 0x75d, &[0]);
    }
    advance_to(&mut m, 29382);
    let d = scene(&m);
    assert_eq!(
        get(&m, d + 0x748, 2),
        u32::from(zone) + u32::from(floor) * 256
    );
    assert_eq!(get(&m, d + 0x286b0, 2), group + u32::from(floor) * 256);
    assert_eq!(get(&m, d + 0x286c4, 1), 0);
    assert_eq!(get(&m, d + 0x759, 1), u32::from(revisiting));

    // Compare every chosen entry back to the mounted source, including
    // the two reserved rows, allowing the secondary gender on even floors.
    let data = m.menu_file(b"BALANCE", b"mappa_s.bin").unwrap();
    let map = Map::read(data).unwrap();
    let start = word(data, map.groups + group as usize * 4) as usize;
    let list = usize::from(half(data, start + usize::from(floor) * 18 + 2));
    let source = rows(data, map.lists, list, LISTS).unwrap();
    let count = (source.len() / 8 - 1 - usize::from(progress < 3)).min(16) as u32;
    assert_eq!(get(&m, d + 0x2c9e4, 2), count);
    assert_eq!(get(&m, d + 0x3e20, 4), count);
    // Serialized keys retain every original row number. New forms get
    // consecutive keys after them, even though their weights interleave.
    let mut stable = source.as_chunks::<8>().0.to_vec();
    assert_eq!(stable.pop(), Some([0; 8]));
    stable.sort_by_key(|r| (537..=551).contains(&half(r, 6)));
    let mut extras = Vec::new();
    for i in 0..count {
        let n = get(&m, d + 0x2c9ea + i * 2, 2) as usize;
        let record = &stable[n];
        let at = d + 0x3974 + 8 * i;
        let id = get(&m, at + 6, 2);
        assert_eq!(id % 600, u32::from(half(record, 6)));
        for field in [0, 2, 4] {
            assert_eq!(
                get(&m, at + field, 2),
                u32::from(half(record, field as usize))
            );
        }
        if (537..=551).contains(&(id % 600)) {
            let level = get(&m, at, 2) >> 9;
            assert!(
                additions(group as usize, usize::from(floor))
                    .contains(&((id % 600) as u16, level as u16))
            );
            extras.push((id, level));
        }
    }
    assert_eq!(extras.is_empty(), progress < 3);
    let mut live = 0;
    for i in 4..20 {
        let e = d + 0x12dcc + 184 * i;
        if get(&m, e, 4) != 1 {
            continue;
        }
        let r = d + 0x7f4 + 0x240 * i;
        let id = get(&m, r + 4, 2);
        if (537..=551).contains(&(id % 600)) {
            assert!(extras.contains(&(id, get(&m, r + 10, 1))));
            live += 1;
        }
    }
    if zone == 44 && floor == 2 {
        assert!(live > 0);
    }
    if zone == 44 {
        // Check the story gate independently of which subset was picked
        // today. Both genders of all fifteen forms must agree.
        for id in (537..=551).chain(1137..=1151) {
            assert_eq!(call(&mut m, 0x0230_e588, &[id]), u32::from(revisiting));
        }
    }
    let mut draws = 0;
    for &(id, level) in &extras {
        assert_eq!(call(&mut m, 0x022e_8808, &[id]), level);
        assert_eq!(call(&mut m, 0x0230_e588, &[id]), u32::from(revisiting));
        if zone == 44 && revisiting {
            continue;
        }
        let n = (0..1000)
            .filter(|_| call(&mut m, 0x022e_8750, &[0]) == id)
            .count();
        assert!(n > 0);
        draws += n;
    }
    println!(
        "zone={zone} floor={floor} progress={progress} chosen={} live={live} positive_draws={draws}",
        extras.len()
    );
    assert_eq!(m.revision(), 0);
    m
}

#[test]
#[ignore = "requires verified private C2SP cartridge and first staircase inputs"]
fn private_forest_base() {
    enter(44, 2, 5);
}

#[test]
#[ignore = "requires verified private C2SP cartridge and first staircase inputs"]
fn private_forest_evolved() {
    enter(44, 11, 5);
}

#[test]
#[ignore = "six cold C2SP starts and first staircase inputs"]
fn private_five_habitats_and_locked_visit() {
    // Place the leader on the last regular mountain floor. The next
    // dungeon section is a separate, unchanged boss list.
    enter(4, 9, 2);
    for (zone, floor) in [(4, 9), (6, 6), (7, 6), (10, 2), (12, 6)] {
        enter(zone, floor, 3);
    }
}
