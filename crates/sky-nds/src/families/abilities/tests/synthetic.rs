use super::super::*;
use crate::boot::RAM;

const BASE: usize = 0x120000;
const FLOOR: u32 = MAIN + BASE as u32;
const HERO: usize = BASE + 0x7f4;
const FOE: usize = HERO + 4 * 0x240;
const LEAD: u32 = FLOOR + 0x12dcc;
const MONSTER: u32 = LEAD + 4 * 184;
const MOVE: usize = HERO + 0x124;
const SP: usize = 0x3c0000;
const SPEC: usize = 0x1d0000;

fn tile(x: usize) -> usize {
    BASE + 0x40e0 + (56 * 8 + x) * 20
}

fn place(m: &mut Memory, slot: usize, x: usize, kind: u16, talent: u8) {
    let e = BASE + 0x12dcc + slot * 184;
    let at = HERO + slot * 0x240;
    let pointer = MAIN + e as u32;
    m.store::<4>(BASE + 0x12b28 + slot * 4, pointer);
    m.store::<4>(tile(x) + 12, pointer);
    m.store::<4>(e, 1);
    m.store::<4>(e + 4, x as u32 + (8 << 16));
    m.store::<2>(e + 0x26, slot as u32 + 21);
    m.store::<4>(e + 0xb4, MAIN + at as u32);
    m.store::<2>(at + 2, u32::from(kind));
    m.store::<2>(at + 4, u32::from(kind));
    m.store::<1>(at + 6, u32::from(slot >= 4));
    m.store::<2>(at + 12, slot as u32);
    m.store::<2>(at + 16, 50);
    m.store::<1>(at + 0x60, u32::from(talent));
}

pub(in crate::families::abilities) fn fixture() -> Memory {
    let mut m = Memory::new(vec![0; RAM].into_boxed_slice());
    m.store::<4>(0x354138, FLOOR);
    m.store::<4>(0x35413c, FLOOR);
    m.store::<4>(0xafad4, 14);
    m.store::<4>(0xaffb0, MAIN + SPEC as u32);
    m.store::<2>(BASE + 0x748, 0x101);
    for (pc, op) in [
        (0x0232_f2a4, 0xe92d_4ff8),
        (0x0232_6578, 0xe350_001f),
        (BEGIN_ACTION, 0xe1d5_24ba),
        (ATTACK, 0xe1d8_10b4),
        (FIRST_ROLL, 0xe350_0000),
        (APPLY_HIT, 0xebff_55fe),
        (GENERATE_FLOOR, 0xe92d_4ff0),
        (RESUME_FLOOR, 0xe92d_4070),
        (FREE_DUNGEON, 0xe92d_4008),
    ] {
        m.store::<4>((pc - MAIN) as usize, op);
    }
    place(&mut m, 0, 7, 550, ILLUSION);
    place(&mut m, 1, 6, 1151, ILLUSION);
    place(&mut m, 4, 8, 37, 0);
    m.store::<2>(MOVE + 4, 154);
    m.store::<1>(MOVE + 6, 19);
    m.store::<2>(SPEC + 154 * 26 + 22, 154);
    m
}

fn begin(g: &mut Abilities, m: &mut Memory, owner: u32) {
    m.store::<4>(BASE + 0xc4, owner);
    let mut r = [0; 16];
    r[6] = owner;
    r[15] = BEGIN_ACTION;
    g.dispatch(m, &mut r);
}

fn hits(g: &mut Abilities, m: &mut Memory, target: u32, shape: u8) -> bool {
    m.store::<1>(SPEC + 154 * 26 + 4, u32::from(shape));
    let mut r = [0; 16];
    r[0] = 1;
    r[4] = target;
    r[6] = 154;
    r[8] = MAIN + MOVE as u32;
    r[9] = MONSTER;
    r[11] = 1;
    r[13] = MAIN + SP as u32;
    r[15] = FIRST_ROLL;
    let mut unchanged = r;
    g.dispatch(m, &mut r);
    unchanged[0] = r[0];
    assert_eq!(r, unchanged);
    assert_eq!(m.bytes[MOVE + 6], 19);
    r[0] != 0
}

#[test]
fn one_decoy_per_member_until_floor_change_including_multi_hits() {
    let mut m = fixture();
    let mut g = Abilities::default();
    begin(&mut g, &mut m, MONSTER);
    assert!(!hits(&mut g, &mut m, LEAD, 0));
    assert!(!hits(&mut g, &mut m, LEAD, 0));
    begin(&mut g, &mut m, MONSTER);
    assert!(hits(&mut g, &mut m, LEAD, 0));
    assert!(!hits(&mut g, &mut m, LEAD + 184, 0x52));
    m.store::<1>(BASE + 0x749, 2);
    begin(&mut g, &mut m, MONSTER);
    assert!(!hits(&mut g, &mut m, LEAD, 0x40));
    for pc in [GENERATE_FLOOR, FREE_DUNGEON] {
        let mut r = [0; 16];
        r[15] = pc;
        g.dispatch(&mut m, &mut r);
        begin(&mut g, &mut m, MONSTER);
        assert!(!hits(&mut g, &mut m, LEAD, 0x80));
    }
}

#[test]
fn restored_floor_does_not_refresh_used_decoys_or_block_fresh_recruits() {
    let mut m = fixture();
    let mut g = Abilities::default();
    let mut r = [0; 16];
    r[14] = 0x022e_0090;
    r[15] = RESUME_FLOOR;
    g.dispatch(&mut m, &mut r);
    begin(&mut g, &mut m, MONSTER);
    assert!(hits(&mut g, &mut m, LEAD, 0));
    assert!(hits(&mut g, &mut m, LEAD + 184, 0));
    place(&mut m, 2, 9, 550, ILLUSION);
    assert!(!hits(&mut g, &mut m, LEAD + 368, 0));
    r[15] = GENERATE_FLOOR;
    g.dispatch(&mut m, &mut r);
    begin(&mut g, &mut m, MONSTER);
    assert!(!hits(&mut g, &mut m, LEAD, 0));
}

#[test]
fn areas_bosses_allies_and_suppressed_abilities_do_not_consume_the_decoy() {
    let mut m = fixture();
    let mut g = Abilities::default();
    begin(&mut g, &mut m, MONSTER);
    for shape in [0x10, 0x20, 0x30, 0x60, 0x73, 0xff] {
        assert!(hits(&mut g, &mut m, LEAD, shape));
    }
    for (at, value) in [
        (FOE + 8, 1),
        (FOE + 9, 1),
        (FOE + 0x100, 1),
        (BASE + 0x40da, 4),
        (HERO + 0xd8, 4),
        (FOE + 0x60, 83),
        (HERO + 6, 1),
    ] {
        m.store::<1>(at, value);
        assert!(hits(&mut g, &mut m, LEAD, 0));
        m.store::<1>(at, 0);
    }
    assert!(!hits(&mut g, &mut m, LEAD, 0));
}

#[test]
fn distant_contact_and_invalid_direction_do_not_spend_illusion() {
    let mut m = fixture();
    let mut g = Abilities::default();
    begin(&mut g, &mut m, MONSTER);
    assert!(hits(&mut g, &mut m, LEAD + 184, 0));
    assert!(!hits(&mut g, &mut m, LEAD + 184, 0x40));
    let foe = BASE + 0x12dcc + 4 * 184;
    m.store::<4>(tile(8) + 12, 0);
    m.store::<4>(foe + 4, 10 + (9 << 16));
    m.store::<4>(tile(10) + 56 * 20 + 12, MONSTER);
    assert!(hits(&mut g, &mut m, LEAD, 0x52));
    m.store::<4>(tile(10) + 56 * 20 + 12, 0);
    place(&mut m, 4, 10, 37, 0);
    assert!(!hits(&mut g, &mut m, LEAD, 0x52));
}

#[test]
fn attacking_consumes_illusion_before_any_hit_but_self_support_does_not() {
    for (aim, expected) in [(0, true), (0x30, true), (0x52, true), (0x73, false)] {
        let mut m = fixture();
        let mut g = Abilities::default();
        begin(&mut g, &mut m, LEAD);
        m.store::<1>(SPEC + 154 * 26 + 4, aim);
        let mut r = [0; 16];
        r[6] = LEAD;
        r[8] = MAIN + MOVE as u32;
        r[15] = ATTACK;
        g.dispatch(&mut m, &mut r);
        begin(&mut g, &mut m, MONSTER);
        assert_eq!(hits(&mut g, &mut m, LEAD, 0), expected);
    }
}

fn damage(g: &mut Abilities, m: &mut Memory, id: u32, amount: u32) -> u32 {
    m.store::<4>(SP + 4, id);
    m.store::<4>(SP + 40, id);
    m.store::<4>(SP + 60, amount);
    let mut r = [0; 16];
    r[0] = LEAD;
    r[1] = MONSTER;
    r[2] = MAIN + SP as u32 + 60;
    r[8] = r[0];
    r[7] = r[1];
    r[6] = r[2];
    r[13] = MAIN + SP as u32;
    r[15] = APPLY_HIT;
    let before = r;
    g.dispatch(m, &mut r);
    assert_eq!(r, before);
    assert_eq!(m.bytes[MOVE + 6], 19);
    word(&m.bytes, SP + 60)
}

#[test]
fn one_successful_adjacent_bite_per_opportunity_after_native_modifiers() {
    let mut m = fixture();
    place(&mut m, 0, 7, 1149, CLAWS);
    let mut g = Abilities::default();
    begin(&mut g, &mut m, LEAD);
    for id in [154, 355, 51, 77, 310, 415] {
        assert_eq!(damage(&mut g, &mut m, id, 100), 100);
    }
    for (at, v) in [
        (SP + 60 + 15, 1),
        (SP + 60 + 16, 1),
        (HERO + 0xd8, 4),
        (FOE + 8, 1),
        (FOE + 9, 1),
        (FOE + 9, 2),
    ] {
        m.store::<1>(at, v);
        assert_eq!(damage(&mut g, &mut m, 63, 100), 100);
        m.store::<1>(at, 0);
    }
    assert_eq!(damage(&mut g, &mut m, 63, 0), 0);
    place(&mut m, 4, 9, 37, 0);
    assert_eq!(damage(&mut g, &mut m, 63, 100), 100);
    place(&mut m, 4, 8, 37, 0);
    for id in [62, 63, 522] {
        assert_eq!(damage(&mut g, &mut m, id, 100), 115);
        assert_eq!(damage(&mut g, &mut m, id, 100), 100);
        begin(&mut g, &mut m, LEAD);
    }
    assert_eq!(damage(&mut g, &mut m, 63, 42), 48);
}

#[test]
fn invalid_heap_ownership_and_stale_slots_fail_closed() {
    let mut m = fixture();
    let mut g = Abilities::default();
    begin(&mut g, &mut m, MONSTER);
    for at in [
        0x35413c,
        0xafad4,
        0x326578,
        0x32f2a4,
        (FIRST_ROLL - MAIN) as usize,
        BASE + 0xc4,
        BASE + 0x12b28,
        tile(7) + 12,
        BASE + 0x12dcc + 0xb4,
    ] {
        m.bytes[at] ^= 1;
        assert!(hits(&mut g, &mut m, LEAD, 0));
        m.bytes[at] ^= 1;
    }
    m.bytes[BASE + 0x12dcc + 4 * 184 + 0x26] ^= 1;
    assert!(hits(&mut g, &mut m, LEAD, 0));
    m.bytes[BASE + 0x12dcc + 4 * 184 + 0x26] ^= 1;
    assert!(!hits(&mut g, &mut m, LEAD, 0));
}
