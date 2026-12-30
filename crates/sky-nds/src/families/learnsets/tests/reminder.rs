//! Real C2SP link-shop queries on an isolated, fabricated assembly member.
//! No inventory, slot or user-supplied party is opened.
use crate::families::{
    Form, roster,
    tests::{active, call, load_overlay, until, write},
};
use crate::machine::Machine;

const ASSEMBLY: u32 = 0x020b_138c;
const MEMBER: u32 = 0x023d_0000;
const INDEX: u32 = MEMBER + 0x100;
const COUNT: u32 = 0x0238_b6f0;
const MOVE_AT: u32 = 0x0238_b8e8;
const LEVEL_CACHE: u32 = 0x022a_c270;

fn read(m: &Machine, at: u32) -> [u8; 68] {
    std::array::from_fn(|i| m.peek::<true>(at + i as u32, 1).unwrap() as u8)
}

fn member(id: u16, level: u8, equipped: &[u16]) -> [u8; 68] {
    let mut row = [0; 68];
    row[0] = 1;
    row[1] = level;
    row[4..6].copy_from_slice(&id.to_le_bytes());
    row[8] = 1;
    for (i, &id) in equipped.iter().enumerate() {
        let at = 0x22 + 6 * i;
        row[at] = if i == 0 { 5 } else { 1 };
        row[at + 2..at + 4].copy_from_slice(&id.to_le_bytes());
        row[at + 4] = i as u8;
    }
    row
}

// The menu uses the assembly index, not a pointer to a party entity. Test
// the count, every displayed choice, and the sentinel just beyond the list.
fn check(m: &mut Machine, row: &[u8; 68], expected: &[u16]) {
    write(m, MEMBER, row);
    assert_eq!(call(m, COUNT, &[0]) as usize, expected.len());
    for (i, &id) in expected.iter().enumerate() {
        assert_eq!(call(m, MOVE_AT, &[0, i as u32]), u32::from(id));
    }
    assert_eq!(call(m, MOVE_AT, &[0, expected.len() as u32]), 0);
    assert!(read(m, MEMBER) == *row);
}

// These are the two eligibility checks called by the town item menu.
// Both take an item ID, unlike the species compatibility predicate.
#[test]
#[ignore = "requires a verified local C2SP cartridge"]
fn private_native_tm_checks_assembly_and_active_party() {
    const TEAM: u32 = MEMBER + 0x200;
    const TEAM_POINTER: u32 = MEMBER + 0x984c;
    const RESERVE: u32 = MEMBER + 5 * 68;
    let m = &mut active();
    assert_eq!(m.peek::<true>(TEAM_POINTER, 4), Some(0));
    write(m, ASSEMBLY, &MEMBER.to_le_bytes());
    write(m, TEAM_POINTER, &TEAM.to_le_bytes());
    assert_eq!(call(m, 0x0205_5924, &[5]), RESERVE);
    assert_eq!(call(m, 0x0205_6708, &[0]), TEAM);
    let forms = roster().unwrap();
    for (item, technique) in [(200, 345u16), (215, 8), (217, 127), (227, 179), (233, 214)] {
        assert_eq!(call(m, 0x0200_cb84, &[item]), u32::from(technique));
        for form in &forms {
            let compatible = form.machines.contains(&technique)
                || form.moves.iter().any(|&(_, id)| id == technique);
            for kind in [form.primary, form.primary + 600] {
                for equipped in [false, true] {
                    if equipped && !compatible {
                        continue;
                    }
                    let mut slots: [u16; 4] = std::array::from_fn(|i| form.moves[i].1);
                    if equipped {
                        slots[3] = technique;
                    }
                    let reserve = member(kind, 100, &slots);
                    let mut team = [0; 104];
                    team[0] = 1;
                    team[2] = 100;
                    team[8] = 5;
                    team[12..14].copy_from_slice(&kind.to_le_bytes());
                    for (i, &id) in slots.iter().enumerate() {
                        team[0x1c + 8 * i] = 1;
                        team[0x20 + 8 * i..0x22 + 8 * i].copy_from_slice(&id.to_le_bytes());
                    }
                    write(m, RESERVE, &reserve);
                    write(m, TEAM, &team);
                    let offered = u32::from(compatible && !slots.contains(&technique));
                    assert_eq!(call(m, 0x0205_6348, &[5, item]), offered);
                    assert_eq!(call(m, 0x0205_8a6c, &[0, item]), offered);
                    assert!(read(m, RESERVE) == reserve);
                    let unchanged = team
                        .iter()
                        .enumerate()
                        .all(|(i, &b)| m.peek::<true>(TEAM + i as u32, 1) == Some(u32::from(b)));
                    assert!(unchanged);
                }
            }
        }
    }
}

// Exercise the Spring's form change up to the asynchronous name lookup.
// The growth table is preloaded as in the separate decompression probe.
fn evolve(m: &mut Machine, row: &[u8; 68], next: &Form, bank: u16) -> [u8; 68] {
    write(m, MEMBER, row);
    write(m, INDEX, &[0; 2]);
    write(m, LEVEL_CACHE - 4, &next.primary.to_le_bytes());
    write(m, LEVEL_CACHE, next.growth.as_flattened());
    let target = next.primary + bank;
    let regs = until(m, 0x0205_a604, &[INDEX, u32::from(target)], 0x0205_a734);
    let evolved = read(m, regs[13] + 76);
    assert_eq!(evolved[4..6], target.to_le_bytes());
    assert_eq!(evolved[1], row[1]);
    assert_eq!(evolved[6], 100);
    assert_eq!(evolved[7], if next.parent == next.root { 0 } else { 100 });
    assert_eq!(evolved[16..20], next.growth[99][..4]);
    assert!(evolved[0x22..0x3a] == row[0x22..0x3a]);
    evolved
}

#[test]
#[ignore = "requires a verified local C2SP cartridge"]
fn private_native_reminder_before_and_after_late_evolution() {
    let mut m = active();
    load_overlay(&mut m, 18);
    for at in [0x0238_b81c, 0x0238_ba28] {
        assert_eq!(m.peek::<true>(at, 4), Some(ASSEMBLY));
    }
    write(&mut m, ASSEMBLY, &MEMBER.to_le_bytes());
    assert_eq!(call(&mut m, 0x0205_5924, &[0]), MEMBER);
    let forms = roster().unwrap();
    let mut histories = 0;
    let mut signatures = 0;
    for form in &forms {
        let root = forms.iter().find(|f| f.primary == form.root).unwrap();
        let equipped: Vec<_> = root.moves.iter().take(4).map(|p| p.1).collect();
        assert_eq!(equipped.len(), 4);
        for bank in [0, 600] {
            let id = form.primary + bank;
            // Pure TMs are compatible but never free reminders. A TM also
            // learned by leveling is offered only from its natural level.
            for &tm in &form.machines {
                assert_eq!(
                    call(&mut m, 0x0205_4098, &[u32::from(tm), u32::from(id)]),
                    1
                );
            }
            let mut natural = Vec::new();
            for level in 1..=100 {
                let old = natural.len();
                for &(_, move_id) in form.moves.iter().filter(|(lv, _)| *lv == level) {
                    if !natural.contains(&move_id) {
                        natural.push(move_id);
                    }
                }
                if level == form.level
                    || level == 100
                    || old != natural.len()
                    || level + 1 == form.level
                {
                    check(&mut m, &member(id, level, &[]), &natural);
                    let mut missing = natural.clone();
                    let chosen = missing.pop().unwrap();
                    check(&mut m, &member(id, level, &[chosen]), &missing);
                }
            }
            // Build actual evolution history with four occupied slots. All
            // inherited moves appear only once even with two late changes.
            let mut row = member(form.root + bank, 100, &equipped);
            if form.parent != 0 {
                if form.parent != form.root {
                    let previous = forms.iter().find(|f| f.primary == form.parent).unwrap();
                    row = evolve(&mut m, &row, previous, bank);
                }
                row = evolve(&mut m, &row, form, bank);
                histories += 1;
            }
            let available = |slots: &[u16]| {
                natural
                    .iter()
                    .copied()
                    .filter(|n| !slots.contains(n))
                    .collect::<Vec<_>>()
            };
            let missing = available(&equipped);
            check(&mut m, &row, &missing);
            let signature = match form.primary {
                539 => Some(413),
                542 => Some(414),
                545 => Some(415),
                547 | 549 => Some(416),
                551 => Some(417),
                _ => None,
            };
            for n in 413..=417 {
                assert_eq!(missing.contains(&n), signature == Some(n));
            }
            if let Some(signature) = signature {
                row[0x36..0x38].copy_from_slice(&signature.to_le_bytes());
                let mut known = equipped.clone();
                known[3] = signature;
                check(&mut m, &row, &available(&known));
                signatures += 1;
            }
        }
    }
    assert_eq!((histories, signatures), (20, 12));
    assert_eq!(m.revision(), 0);
}
