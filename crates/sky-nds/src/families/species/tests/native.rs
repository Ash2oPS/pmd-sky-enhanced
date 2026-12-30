//! Run the original eligibility and list builders, including their item
//! lookup. Only this disposable test machine sees the synthetic ground
//! monster, bag, and storage. No slot or real user inventory is opened.
use super::*;
use crate::families::tests::{active, call, load_overlay, until, write};
use crate::machine::Machine;

const SUBJECT: u32 = 0x023d_0000;
const WINDOW: u32 = SUBJECT + 0x200;
const RESULT: u32 = WINDOW + 2;
const INVENTORY: u32 = SUBJECT + 0x800;
const BAG: u32 = SUBJECT + 0x2400;
const BAG_POINTER: u32 = 0x020a_ff70;
const SPRING: u32 = 0x0205_9e94;
const FIND_ITEM: u32 = 0x0200_d300;
const ITEMS: [u16; 3] = [55, 56, 162];

fn read(m: &Machine, at: u32) -> u16 {
    m.peek::<true>(at, 2).unwrap() as u16
}

fn inventory(m: &mut Machine, mask: u8, storage: bool) {
    write(m, INVENTORY, &[0; 0x1800]);
    write(m, BAG, &[0; 300]);
    write(m, BAG_POINTER, &INVENTORY.to_le_bytes());
    write(m, INVENTORY + 0x384, &BAG.to_le_bytes());
    let mut next = 0;
    for (i, id) in ITEMS.into_iter().enumerate() {
        let index = next;
        if mask & (1 << i) != 0 {
            next += 1;
            if storage {
                write(m, INVENTORY + 0x38a + 2 * index, &id.to_le_bytes());
            } else {
                let at = BAG + 6 * index;
                write(m, at, &[1]);
                write(m, at + 4, &id.to_le_bytes());
            }
        }
        let slot = call(m, FIND_ITEM, &[u32::from(id)]);
        let expected = if mask & (1 << i) == 0 {
            u32::MAX
        } else if storage {
            0x8000 + index
        } else {
            index
        };
        assert_eq!(slot, expected);
    }
}

// Overlay 16 uses eight sparse slots for the form and its two item
// columns. Exercise the real slot compaction, confirmation, stat bonus and
// payment independently of opening a graphical menu or moving the party.
#[test]
#[ignore = "requires verified private C2SP cartridge"]
fn private_native_spring_spends_only_the_selected_item() {
    const PANEL: u32 = 0x0238_d980;
    let mut m = active();
    load_overlay(&mut m, 16);
    let mut checks = 0;
    for storage in [false, true] {
        for bank in [0u16, 600] {
            for mask in 1u8..8 {
                for (idx, item) in ITEMS.into_iter().enumerate() {
                    if mask & (1 << idx) == 0 {
                        continue;
                    }
                    inventory(&mut m, mask, storage);
                    write(&mut m, WINDOW, &[0; 0x200]);
                    write(&mut m, PANEL, &WINDOW.to_le_bytes());
                    write(&mut m, WINDOW + 0x3c, &SUBJECT.to_le_bytes());
                    let options = choices(&mut m, 546 + bank, 25);
                    assert_eq!(options.len(), mask.count_ones() as usize);
                    let mode = until(&mut m, 0x0238_b270, &[WINDOW, PANEL], 0x0238_b31c)[0];
                    if options.len() == 1 {
                        assert_eq!(mode, 1);
                        assert_eq!(m.peek::<true>(WINDOW + 0x40, 4), Some(0));
                    } else {
                        assert_eq!(mode, 2);
                        let count = until(&mut m, 0x0238_bb78, &[0, PANEL], 0x0238_bba8)[12];
                        assert_eq!(count, mask.count_ones());
                        // Simulate selecting the row for this item after filtering.
                        let visible = (mask & ((1 << idx) - 1)).count_ones();
                        let slot = m.peek::<true>(WINDOW + 0x50 + 4 * visible, 4).unwrap();
                        assert_eq!(slot, idx as u32);
                        write(&mut m, WINDOW + 0x40, &slot.to_le_bytes());
                    }
                    let confirm = until(&mut m, 0x0238_b390, &[WINDOW, PANEL], 0x0238_b41c);
                    assert_eq!(confirm[1], 1);
                    assert_eq!(
                        m.peek::<true>(WINDOW + 0xec, 4),
                        Some(u32::from(bank) + 547 + idx as u32)
                    );
                    assert_eq!(m.peek::<true>(WINDOW + 0xf8, 4), Some(u32::from(item)));
                    assert_ne!(call(&mut m, FIND_ITEM, &[u32::from(item)]), u32::MAX);
                    // This point follows the form change and precedes the
                    // inventory update. Exercise both normal and capped stats.
                    let (hp, stats): (u16, [u8; 4]) = if storage {
                        (998, [251, 252, 253, 254])
                    } else {
                        (85, [44, 24, 39, 31])
                    };
                    write(&mut m, SUBJECT + 10, &hp.to_le_bytes());
                    write(&mut m, SUBJECT + 12, &stats);
                    until(&mut m, 0x0238_b734, &[], 0x0238_b8e0);
                    assert_eq!(read(&m, SUBJECT + 10), (hp + 10).min(999));
                    for (i, stat) in stats.into_iter().enumerate() {
                        assert_eq!(
                            m.peek::<true>(SUBJECT + 12 + i as u32, 1),
                            Some(u32::from(stat.saturating_add(5)))
                        );
                    }
                    for (i, id) in ITEMS.into_iter().enumerate() {
                        assert_eq!(
                            call(&mut m, FIND_ITEM, &[u32::from(id)]) != u32::MAX,
                            mask & (1 << i) != 0 && i != idx
                        );
                    }
                    checks += 1;
                }
            }
        }
    }
    assert_eq!(checks, 48);
}

fn choices(m: &mut Machine, id: u16, level: u8) -> Vec<(u16, u16, u16)> {
    let mut row = [0; 68];
    row[0] = 1;
    row[1] = level;
    row[4..6].copy_from_slice(&id.to_le_bytes());
    write(m, SUBJECT, &row);
    write(m, RESULT, &[0; 58]);
    call(m, SPRING, &[SUBJECT, RESULT]);
    let mut available = Vec::new();
    for i in 0..8 {
        let at = RESULT + 10 + i * 2;
        let child = read(m, at);
        if child != 0 {
            available.push((child, read(m, at + 16), read(m, at + 32)));
        }
    }
    assert_eq!(read(m, RESULT + 6) & 1 != 0, !available.is_empty());
    assert_eq!(read(m, RESULT + 8), available.last().map_or(0, |c| c.0));
    assert_eq!(read(m, SUBJECT + 4), id);
    available
}

#[test]
#[ignore = "requires verified private C2SP cartridge"]
fn private_native_entry_points_and_spring() {
    let mut m = active();
    let forms = roster().unwrap();
    for bank in [0u16, 600] {
        for f in &forms {
            let id = f.primary + bank;
            let who = u32::from(id);
            let base = f.parent == 0;
            assert_eq!(call(&mut m, 0x0205_2a78, &[who]), u32::from(f.dex));
            assert_eq!(
                call(&mut m, 0x0205_2ae0, &[who]),
                if bank == 0 { 1 } else { 2 }
            );
            assert_eq!(call(&mut m, 0x0205_2b18, &[who]), 6);
            let donor = u32::from(f.donor + bank);
            assert_eq!(
                call(&mut m, 0x0205_2b54, &[who]),
                call(&mut m, 0x0205_2b54, &[donor])
            );
            assert_eq!(call(&mut m, 0x0205_2d5c, &[who, 0]), u32::from(f.ability));
            assert_eq!(call(&mut m, 0x0205_2d5c, &[who, 1]), 0);
            assert_eq!(
                call(&mut m, 0x0205_2d98, &[who]),
                if base { 82 } else { 10 }
            );
            assert_eq!(
                call(&mut m, 0x0205_2d7c, &[who]),
                if base { 164 } else { 10 }
            );
            assert_eq!(call(&mut m, 0x0205_2e7c, &[who]), if base { 3 } else { 5 });
            let expected: Vec<_> = forms
                .iter()
                .filter(|g| g.parent == f.primary)
                .map(|g| g.primary + bank)
                .collect();
            let n = call(&mut m, 0x0205_4204, &[who, RESULT, 0, 0]);
            assert_eq!(n as usize, expected.len());
            for (i, &child) in expected.iter().enumerate() {
                assert_eq!(read(&m, RESULT + 2 * i as u32), child);
            }
            if expected.is_empty() {
                assert!(choices(&mut m, id, 100).is_empty());
            }
            if !base && f.item == 0 {
                let parent = f.parent + bank;
                assert!(choices(&mut m, parent, f.level - 1).is_empty());
                assert_eq!(choices(&mut m, parent, f.level), [(id, 0, 0)]);
                assert_eq!(choices(&mut m, parent, 100), [(id, 0, 0)]);
            }
        }
    }
    // Both bag and storage, with no item, each singleton, each pair and
    // all three at once. The check must never consume any item itself.
    for storage in [false, true] {
        for mask in 0..8 {
            inventory(&mut m, mask, storage);
            for bank in [0u16, 600] {
                let parent = 546 + bank;
                let expected: Vec<_> = [
                    (547 + bank, 0, 55),
                    (548 + bank, 0, 56),
                    (549 + bank, 162, 0),
                ]
                .into_iter()
                .enumerate()
                .filter(|(i, _)| mask & (1 << i) != 0)
                .map(|(_, v)| v)
                .collect();
                assert!(choices(&mut m, parent, 24).is_empty());
                assert_eq!(read(&m, RESULT + 26 + 2 * 2), 0);
                assert_eq!(choices(&mut m, parent, 25), expected);
                assert_eq!(choices(&mut m, parent, 100), expected);
                // Stock Dusk Stone evolution still has no level gate.
                let stock = choices(&mut m, 198 + bank, 1);
                if mask & 4 == 0 {
                    assert!(stock.is_empty());
                } else {
                    assert_eq!(stock, [(472 + bank, 162, 0)]);
                }
            }
            for (i, id) in ITEMS.into_iter().enumerate() {
                assert_eq!(
                    call(&mut m, FIND_ITEM, &[u32::from(id)]) != u32::MAX,
                    mask & (1 << i) != 0
                );
            }
        }
    }
}
