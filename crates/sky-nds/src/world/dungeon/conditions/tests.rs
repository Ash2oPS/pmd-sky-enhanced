//! Artificial member records only. No runtime or cartridge data.

use super::super::party::Member;
use super::{Conditions as C, INFO, Party, RECORD, STATUS};

fn neutral() -> [u8; RECORD] {
    let mut info = [0; RECORD];
    for start in (0x24..0x30).step_by(2) {
        info[start..start + 2].copy_from_slice(&10_u16.to_le_bytes());
    }
    for start in (0x34..0x44).step_by(4) {
        info[start..start + 4].copy_from_slice(&256_u32.to_le_bytes());
    }
    info
}

fn read(info: &[u8]) -> (u32, u32) {
    let result = C::decode(info).expect("well-formed record");
    assert_eq!(result.icons & !result.active, 0);
    (result.active, result.icons)
}

#[test]
fn separate_effects_can_share_an_icon() {
    let mut info = neutral();
    info[0x21b] = 4;
    for (selector, effect) in [(1, C::SLEEP), (3, C::NIGHTMARE), (5, C::NAPPING)] {
        info[STATUS + 0x14] = selector;
        assert_eq!(read(&info), (effect, effect));
    }
    info[STATUS + 0x14] = 4;
    assert_eq!(read(&info), (C::YAWNING, 0));
    info[STATUS + 0x14] = 2;
    assert_eq!(read(&info), (0, 0));
}

#[test]
fn simultaneous_effects_survive_stale_or_missing_icons() {
    let mut info = neutral();
    info[STATUS + 0x27] = 2;
    info[STATUS + 0x16] = 2;
    info[0x218] = 4 | 16;
    let both = C::POISON | C::CONFUSED;
    assert_eq!(read(&info), (both, both));
    for (selector, effect) in [(3, C::BADLY_POISONED), (1, C::BURN), (4, C::PARALYSIS)] {
        info[STATUS + 0x16] = selector;
        assert_eq!(read(&info), (effect | C::CONFUSED, C::CONFUSED));
    }
    info[STATUS + 0x16] = 0;
    info[STATUS + 0x27] = 0;
    info[STATUS + 0x17] = 8;
    info[STATUS + 0x28] = 2;
    assert_eq!(read(&info), (0, 0));
}

#[test]
fn all_documented_flags_are_distinct_except_shared_sleep() {
    for (offset, value, bit, effect) in [
        (0x16, 1, 1, C::BURN),
        (0x16, 2, 2, C::POISON),
        (0x16, 3, 3, C::BADLY_POISONED),
        (0x27, 2, 4, C::CONFUSED),
        (0x27, 4, 5, C::COWERING),
        (0x27, 5, 6, C::TAUNTED),
        (0x27, 6, 7, C::ENCORE),
        (0x2f, 1, 14, C::CURSED),
        (0x2f, 6, 15, C::EMBARGO),
        (0x43, 2, 17, C::WHIFFER),
        (0x48, 1, 20, C::BLINDED),
        (0x48, 2, 21, C::CROSS_EYED),
        (0x4a, 1, 23, C::MUZZLED),
        (0x2f, 5, 28, C::HEAL_BLOCK),
        (0x1b, 1, 32, C::FROZEN),
    ] {
        let mut info = neutral();
        info[STATUS + offset] = value;
        let flag = 1_u64 << bit;
        info[0x218..0x220].copy_from_slice(&flag.to_le_bytes());
        assert_eq!(read(&info), (effect, effect));
        info[0x218..0x220].copy_from_slice(&(!flag).to_le_bytes());
        assert_eq!(read(&info), (effect, 0));
    }
}

#[test]
fn non_icon_effects_do_not_inherit_other_flags() {
    for (offset, value, effect) in [
        (0x16, 4, C::PARALYSIS),
        (0x1b, 2, C::IMMOBILIZED),
        (0x1b, 4, C::WRAPPED),
        (0x1b, 6, C::PETRIFIED),
        (0x1b, 7, C::CONSTRICTION),
        (0x27, 1, C::FLINCHED),
        (0x27, 3, C::PAUSED),
        (0x27, 7, C::INFATUATED),
        (0x37, 1, C::LEECH_SEED),
        (0x48, 4, C::DROPEYE),
        (0x5b, 1, C::TERRIFIED),
        (0x5b, 2, C::TERRIFIED),
        (0x5d, 3, C::PERISH_SONG),
    ] {
        let mut info = neutral();
        info[STATUS + offset] = value;
        info[0x218..0x220].fill(0xff);
        assert_eq!(read(&info), (effect, 0));
    }
}

#[test]
fn ignored_effects_do_not_turn_into_impairments() {
    let mut info = neutral();
    info[0x218..0x220].fill(0xff);
    for (offset, value) in [
        (0x14, 2),
        (0x1b, 3),
        (0x1b, 5),
        (0x2f, 2),
        (0x2f, 3),
        (0x2f, 4),
        (0x37, 2),
        (0x43, 1),
        (0x43, 3),
        (0x43, 4),
        (0x48, 3),
    ] {
        info[STATUS + offset] = value;
        assert_eq!(read(&info), (0, 0));
    }
}

#[test]
fn lowered_stat_needs_an_actual_drop() {
    let mut info = neutral();
    info[0x21b] = 8;
    info[0x24] = 20;
    assert_eq!(read(&info), (0, 0));
    info[0x2c] = 9;
    assert_eq!(read(&info), (C::LOWERED_STAT, C::LOWERED_STAT));
    info[0x2c] = 10;
    info[0x40..0x44].copy_from_slice(&128_u32.to_le_bytes());
    info[0x21b] = 0;
    assert_eq!(read(&info), (C::LOWERED_STAT, 0));
}

#[test]
fn invalid_data_returns_unknown_instead_of_healthy() {
    assert!(C::decode(&neutral()[..RECORD - 1]).is_none());
    assert!(C::decode(&[0; RECORD]).is_none());
    for (offset, value) in [
        (0x14, 6),
        (0x14, 0x7f),
        (0x16, 5),
        (0x1b, 8),
        (0x27, 8),
        (0x2f, 7),
        (0x37, 3),
        (0x43, 5),
        (0x48, 5),
        (0x4a, 2),
        (0x5b, 3),
        (0x5d, 0xff),
    ] {
        let mut info = neutral();
        info[STATUS + offset] = value;
        assert!(C::decode(&info).is_none());
    }
    let mut info = neutral();
    info[0x28] = 21;
    assert!(C::decode(&info).is_none());
    info[0x28] = 10;
    info[0x3f] = 0x80;
    assert!(C::decode(&info).is_none());
}

#[test]
fn holes_and_invalid_members_never_shift_following_rows() {
    let member = Member {
        kind: 7,
        leader: false,
        level: 8,
        hp: 17,
        max_hp: 25,
    };
    let leader = Member {
        leader: true,
        ..member
    };
    let party = Party {
        floor: 3,
        members: [Some(leader), None, Some(member), Some(member)],
    };
    let mut data = [0; INFO + 4 * RECORD];
    let rows = data[INFO..].as_chunks_mut::<RECORD>().0;
    for (row, selector) in rows.iter_mut().zip([1, 3, 5, 4]) {
        row.copy_from_slice(&neutral());
        row[STATUS + 0x16] = selector;
    }
    let rows = C::rows(&data, &party).map(|row| row.map(|c| c.active));
    assert_eq!(rows, [Some(C::BURN), None, None, Some(C::PARALYSIS)]);
    assert!(C::rows(&data[..data.len() - 1], &party)[3].is_none());
}
