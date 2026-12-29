//! Synthetic cartridge tables and an independently addressed leader in slot 2.
use super::super::{CELLS, DUNGEON_PTR, OVERLAY_GROUP, WIDTH};
use super::*;

const BASE: usize = 0x10_0000;
const TABLE: usize = 0x18_0000;
const ACTOR: usize = 2;
const E: usize = BASE + ENTITIES + ACTOR * ENTITY_SIZE;
const M: usize = BASE + INFO + ACTOR * STRIDE;
const C: usize = BASE + CAMERA;

fn h(b: &mut [u8], at: usize, n: u16) {
    b[at..at + 2].copy_from_slice(&n.to_le_bytes());
}

fn w(b: &mut [u8], at: usize, n: u32) {
    b[at..at + 4].copy_from_slice(&n.to_le_bytes());
}

fn addr(offset: usize) -> u32 {
    RAM_BASE + offset as u32
}

fn tables() -> (Vec<u8>, Vec<u8>) {
    let footer = 16 + COUNT * SPEC;
    let mut defs = vec![0; footer + 8];
    defs[..4].copy_from_slice(b"SIR0");
    w(&mut defs, 4, footer as u32);
    w(&mut defs, footer, 16);
    w(&mut defs, footer + 4, footer as u32);
    let mut names = vec![0; 18_483 * 4];
    w(&mut names, 0, 18_483 * 4);
    for i in 0..COUNT {
        let start = 16 + SPEC * i;
        defs[start + 3] = (i % 3) as u8;
        defs[start + 8] = 15;
        defs[start + 18] = u8::from(i == 4);
        defs[start + 20] = u8::from(i != 1);
        h(&mut defs, start + 22, i as u16);
        let end = names.len() as u32;
        w(&mut names, (FIRST_NAME + i) * 4, end);
        names.extend_from_slice(b"T\xe9moin\0");
    }
    let end = names.len() as u32;
    w(&mut names, (FIRST_NAME + COUNT) * 4, end);
    (defs, names)
}

pub(crate) fn fixture() -> (Catalog, Vec<u8>) {
    let (defs, names) = tables();
    let catalog = Catalog::tables(&defs, &names).unwrap();
    let mut ram = vec![0; DUNGEON_PTR + 8];
    ram[LANGUAGE] = 1;
    w(&mut ram, MOVES_PTR, addr(TABLE));
    ram[TABLE..TABLE + COUNT * SPEC].copy_from_slice(&defs[16..16 + COUNT * SPEC]);
    w(&mut ram, DUNGEON_PTR, addr(BASE));
    w(&mut ram, DUNGEON_PTR + 4, addr(BASE));
    w(&mut ram, OVERLAY_GROUP, 14);
    ram[BASE + 0x749] = 3;
    w(&mut ram, BASE + 0x12b28 + 4 * ACTOR, addr(E));
    w(&mut ram, BASE + 0x12b28 + 0x50, addr(E));
    w(&mut ram, BASE + CELLS + 20 * (WIDTH * 8 + 9) + 12, addr(E));
    w(&mut ram, E, 1);
    w(&mut ram, E + 4, 9 | 8 << 16);
    w(&mut ram, E + 12, (9 * 24 + 12) << 8);
    w(&mut ram, E + 16, (8 * 24 + 16) << 8);
    w(&mut ram, E + 0x48, 128 | 108 << 16);
    h(&mut ram, E + 0x26, 313);
    h(&mut ram, E + 0xa4, 3);
    ram[E + 0xb0] = 3;
    w(&mut ram, E + 0xb4, addr(M));
    h(&mut ram, M + 4, 5);
    ram[M + 7] = 1;
    ram[M + 0xa] = 6;
    h(&mut ram, M + 12, ACTOR as u16);
    h(&mut ram, M + 16, 20);
    h(&mut ram, M + 18, 30);
    for i in 0..4 {
        w(&mut ram, M + 0x34 + 4 * i, 256);
        let at = M + MOVES + 8 * i;
        ram[at] = if i == 1 { 13 } else { 5 };
        h(&mut ram, at + 4, 1 + i as u16);
        ram[at + 6] = 10;
    }
    ram[M + 0x4c] = 3;
    w(&mut ram, C, 9 | 8 << 16);
    w(&mut ram, C + 8, 100 | 100 << 16);
    w(&mut ram, C + 16, addr(E));
    ram[C + 0x2f] = 1;
    w(&mut ram, C + 0x3c, 3 | 6 << 16);
    w(&mut ram, C + 0x40, 20 | 30 << 16);
    (catalog, ram)
}

#[test]
fn current_leader_not_first_actor_and_order_is_native() {
    let (catalog, mut ram) = fixture();
    let leader = catalog.read(&ram).unwrap();
    assert_eq!((leader.actor, leader.id, leader.floor), (2, 313, 3));
    assert_eq!(
        (leader.tile, leader.origin, leader.direction),
        ((9, 8), (128, 108), 3)
    );
    assert_eq!(leader.slots.map(|s| s.id), [1, 2, 3, 4]);
    assert_eq!(leader.slots.map(|s| s.set), [false, true, false, false]);
    assert_eq!(leader.slots.map(|s| s.status), [Status::Ready; 4]);
    assert_eq!(&leader.slots[0].name[..7], b"T\xe9moin\0");
    // A vacant record can retain stale bytes. Never collapse the next slot.
    ram[M + MOVES] = 0;
    ram[M + MOVES + 3 * 8 + 6] = 0;
    let leader = catalog.read(&ram).unwrap();
    assert_eq!(leader.slots[0], Slot::default());
    assert_eq!(leader.slots[1].id, 2);
    assert_eq!(leader.slots[3].status, Status::Exhausted);
}

#[test]
fn reject_incoherent_ownership_location_and_tables() {
    let (catalog, mut ram) = fixture();
    for (offset, change) in [
        (LANGUAGE, 2),
        (DUNGEON_PTR, 1),
        (OVERLAY_GROUP, 1),
        (E + 0xb4, 1),
        (E + 0x48, 1),
        (E + 0xb0, 1),
        (E + 0xa4, 1),
        (C + 16, 4),
        (C + 0x2f, 1),
        (C + 0x40, 1),
        (M + 7, 1),
        (M + 12, 1),
        (M + 0x4c, 8),
        (M + MOVES + 5, 128),
        (MOVES_PTR, 1),
        (TABLE + SPEC + 8, 1),
        (TABLE + SPEC + 18, 1),
        (TABLE + SPEC + 20, 1),
        (TABLE + SPEC + 22, 1),
        (M + 0xa9 + 0x16, 128),
        (M + MOVES, 8),
    ] {
        ram[offset] ^= change;
        assert!(catalog.read(&ram).is_none(), "changed offset {offset:x}");
        ram[offset] ^= change;
    }
    for n in [0, 1, LANGUAGE, BASE, BASE + CAMERA, DUNGEON_PTR + 7] {
        assert!(catalog.read(&ram[..n]).is_none());
    }
    h(&mut ram, E + 0x26, 314);
    assert_eq!(catalog.read(&ram).unwrap().id, 314);
    h(&mut ram, E + 0x26, 0);
    assert!(catalog.read(&ram).is_none());
}

#[test]
fn a_link_blocks_the_head_and_all_followers() {
    let (catalog, mut ram) = fixture();
    ram[M + MOVES + 8] |= 2;
    ram[M + MOVES + 16] |= 2;
    ram[M + MOVES + 24 + 2] |= 1;
    let slots = catalog.read(&ram).unwrap().slots;
    assert_eq!(
        slots.map(|s| s.status),
        [
            Status::Linked,
            Status::Linked,
            Status::Linked,
            Status::Sealed
        ]
    );
}

#[test]
fn separate_disabling_flags_from_a_prior_use_and_favorite() {
    let (catalog, mut ram) = fixture();
    ram[M + MOVES] |= 0x20;
    ram[M + MOVES + 8] |= 0x10;
    ram[M + MOVES + 8 + 2] |= 2;
    ram[M + MOVES + 16 + 6] = 0;
    ram[M + MOVES + 24 + 3] = 4;
    let slots = catalog.read(&ram).unwrap().slots;
    assert_eq!(
        slots.map(|s| s.status),
        [
            Status::Unavailable,
            Status::Ready,
            Status::Exhausted,
            Status::Unavailable
        ]
    );
    assert!(slots[1].set);
}

#[test]
fn unknown_flags_and_pending_costs_cannot_rearm_a_move() {
    let (catalog, mut ram) = fixture();
    for (offset, mask) in [(0, 0x40), (1, 1), (2, 8), (2, 0x40), (3, 0x80)] {
        let at = M + MOVES + offset;
        ram[at] |= mask;
        let slots = catalog.read(&ram).unwrap().slots;
        assert_eq!(slots[0].status, Status::Unavailable);
        assert!(slots[1..].iter().all(|s| s.status == Status::Ready));
        ram[at] &= !mask;
    }
}

#[test]
fn bonuses_are_per_move_and_capped() {
    let (mut catalog, mut ram) = fixture();
    for i in 0..4 {
        ram[M + MOVES + 8 * i + 3] = i as u8;
    }
    let slots = catalog.read(&ram).unwrap().slots;
    assert_eq!(slots.map(|s| s.max_pp), [15, 20, 17, 22]);
    assert_eq!(slots.map(|s| s.pp), [10; 4]);
    ram[M + MOVES + 6] = 16;
    assert_eq!(
        catalog.read(&ram).unwrap().slots[0].status,
        Status::Unavailable
    );
    catalog.0[4].pp = 95;
    ram[TABLE + SPEC * 4 + 8] = 95;
    assert_eq!(catalog.read(&ram).unwrap().slots[3].max_pp, 99);
}

#[test]
fn impairments_use_the_leader_and_native_move_exceptions() {
    let (catalog, mut ram) = fixture();
    let statuses = |r: &[u8]| catalog.read(r).unwrap().slots.map(|s| s.status);
    ram[M + 0xa9 + 0x16] = 4;
    assert_eq!(statuses(&ram), [Status::Unavailable; 4]);
    ram[M + 0xa9 + 0x16] = 2;
    assert_eq!(statuses(&ram), [Status::Ready; 4]);
    ram[M + 0xa9 + 0x4a] = 1;
    assert_eq!(
        statuses(&ram),
        [
            Status::Ready,
            Status::Ready,
            Status::Ready,
            Status::Unavailable
        ]
    );
    ram[M + 0xa9 + 0x4a] = 0;
    ram[M + 0xa9 + 0x27] = 5;
    assert_eq!(
        statuses(&ram),
        [
            Status::Unavailable,
            Status::Ready,
            Status::Ready,
            Status::Ready
        ]
    );
    ram[M + 0xa9 + 0x27] = 6;
    ram[M + MOVES + 16] |= 0x10;
    assert_eq!(
        statuses(&ram),
        [
            Status::Unavailable,
            Status::Unavailable,
            Status::Ready,
            Status::Unavailable
        ]
    );
}

#[test]
fn reject_truncated_and_reversed_cartridge_ranges() {
    let (mut defs, mut names) = tables();
    assert!(Catalog::new(&[]).is_none());
    for n in [0, 4, 8, 134, defs.len() - 1] {
        assert!(Catalog::tables(&defs[..n], &names).is_none());
    }
    for n in [0, 4, 8, (FIRST_NAME + 1) * 4, names.len() - 1] {
        assert!(Catalog::tables(&defs, &names[..n]).is_none());
    }
    w(&mut names, (FIRST_NAME + 1) * 4, u32::MAX);
    assert!(Catalog::tables(&defs, &names).is_none());
    let (_, names) = tables();
    w(&mut defs, 4, u32::MAX);
    assert!(Catalog::tables(&defs, &names).is_none());
}

#[test]
fn invalid_move_records_do_not_turn_into_named_attacks() {
    let (mut defs, mut names) = tables();
    let (_, ram) = fixture();
    let name = word(&names, (FIRST_NAME + 1) * 4) as usize;
    names[name] = b'[';
    assert!(Catalog::tables(&defs, &names).unwrap().read(&ram).is_none());
    names[name] = b'T';
    h(&mut defs, 16 + SPEC + 22, 2);
    assert!(Catalog::tables(&defs, &names).unwrap().read(&ram).is_none());
    w(&mut defs, 16 + COUNT * SPEC, 0);
    assert!(Catalog::tables(&defs, &names).is_none());
}
