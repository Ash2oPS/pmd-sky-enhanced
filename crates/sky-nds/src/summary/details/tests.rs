use super::*;
use crate::summary::{NAME_OFFSET, ROSTER, ROSTER_BITS};

fn character(kind: u16, level: u8) -> Member {
    Member {
        kind,
        level,
        name: Some("Élève".to_owned()),
    }
}

#[test]
fn exact_metadata_bounds_and_unknown_versions() {
    let original = SaveDetails {
        party: [
            Some(character(1, 37)),
            Some(character(2, 1)),
            None,
            Some(character(1154, 100)),
        ],
        dungeon: Some(8),
        floor: Some(-42),
        ground: None,
        effects: None,
    };
    let mut bytes = original.encode();
    assert_eq!(SaveDetails::decode(&bytes), Some(original));
    for size in 0..bytes.len() {
        assert!(SaveDetails::decode(&bytes[..size]).is_none());
    }
    for (index, value) in [
        (0, 2),
        (1, 0),
        (1, 229),
        (2, 0),
        (4, 1),
        (9, 5),
        (10, 0),
        (10, 101),
        (11, 50),
        (12, 255),
        (12, 0),
    ] {
        let mut bad = bytes.clone();
        bad[index] = value;
        assert!(SaveDetails::decode(&bad).is_none());
    }
    bytes.push(0);
    assert!(SaveDetails::decode(&bytes).is_none());
    let place = SaveDetails {
        ground: Some((260, 188)),
        ..Default::default()
    };
    assert_eq!(SaveDetails::decode(&place.encode()), Some(place));
}

#[test]
fn family_annex_is_bounded_and_only_valid_on_a_floor() {
    let mut sample = SaveDetails {
        dungeon: Some(44),
        floor: Some(13),
        effects: Some(crate::families::Effects {
            available: 9,
            reductions: std::array::from_fn(|i| (i + 1) as u8),
        }),
        ..Default::default()
    };
    let bytes = sample.encode();
    assert_eq!(bytes[0], 2);
    assert_eq!(SaveDetails::decode(&bytes).as_ref(), Some(&sample));
    for size in 0..bytes.len() {
        assert!(SaveDetails::decode(&bytes[..size]).is_none());
    }
    for (index, replacement) in [(0, 1), (0, 3), (16, 16), (17, 21), (36, 255)] {
        let mut bad = bytes.clone();
        bad[index] = replacement;
        assert!(SaveDetails::decode(&bad).is_none());
    }
    sample.dungeon = None;
    sample.floor = None;
    assert!(SaveDetails::decode(&sample.encode()).is_none());
}

fn put(out: &mut [u8], start: usize, width: usize, value: u32) {
    for i in 0..width {
        let n = start + i;
        let mask = 1 << (n % 8);
        out[n / 8] = (out[n / 8] & !mask) | if value & (1 << i) != 0 { mask } else { 0 };
    }
}

#[test]
fn old_main_save_uses_the_party_lineup_and_requires_the_assembly_record() {
    let mut f = vec![0; sky_saves::EEPROM_BYTES];
    f[0x43c] = 3;
    let group = 0x83cf * 8;
    for (pos, (at, id)) in [(13, 210), (42, 71), (2, 215), (554, 18)]
        .into_iter()
        .enumerate()
    {
        let base = group + 81 + pos * 546;
        put(&mut f, group + 17 + pos * 16, 16, at);
        put(&mut f, base, 4, 1);
        put(&mut f, base + 4, 1, u32::from(pos == 2));
        put(&mut f, base + 5, 7, 36);
        put(&mut f, base + 38, 16, at);
        put(&mut f, base + 54, 16, pos as u32);
        put(&mut f, base + 70, 11, id);
        let member = 8 * ROSTER + (at as usize) * ROSTER_BITS;
        put(&mut f, member, 1, 1);
        put(&mut f, member + 8, 11, id);
        for (i, &c) in b"Nom".iter().enumerate() {
            put(&mut f, base + 466 + i * 8, 8, u32::from(c));
            put(&mut f, member + NAME_OFFSET + i * 8, 8, u32::from(c));
        }
    }
    let team = saved_party(&f).unwrap();
    assert_eq!(
        team.each_ref().map(|m| m.as_ref().unwrap().kind),
        [71, 210, 215, 18]
    );
    assert!(
        team.iter()
            .flatten()
            .all(|m| m.name.as_deref() == Some("Nom"))
    );
    for (offset, width, value) in [
        (group + 81 + 546 * 3 + 38, 16, 555),
        (group + 81 + 546 * 3 + 70, 11, 15),
        (group + 81 + 546 * 3 + 54, 16, 2),
        (group + 81 + 546 * 3 + 5, 7, 110),
        (group + 81 + 4, 1, 1),
        (group + 17, 16, 1),
        (8 * ROSTER + 554 * ROSTER_BITS, 1, 0),
    ] {
        let mut bad = f.clone();
        put(&mut bad, offset, width, value);
        assert!(saved_party(&bad).is_none())
    }
    put(&mut f, group + 81 + 3 * 546, 4, 0);
    assert!(saved_party(&f).unwrap()[3].is_none());
}

#[test]
fn only_the_active_team_is_displayed() {
    let mut table = vec![0u8; 0x99a8];
    table[0x9877] = 1;
    let at = 0x936c + 416;
    table[0x984c..0x9850].copy_from_slice(&(0x022a_c720u32 + at as u32).to_le_bytes());
    for i in 0..4 {
        let row = &mut table[at + i * 104..];
        row[0] = 1;
        row[2] = 15 + i as u8;
        row[10] = i as u8;
        row[12] = 19 + i as u8;
    }
    let party = roster(&table).unwrap();
    assert_eq!(party.map(|m| m.unwrap().kind), [20, 19, 21, 22]);
    table[at + 104 + 10] = 2;
    assert!(roster(&table).unwrap()[0].is_none());
    table[0x9877] = 0;
    assert!(roster(&table).is_none());
}
