use super::*;
mod lab;
mod places;

fn put(data: &mut [u8], at: usize, n: u32) {
    data[at..at + 4].copy_from_slice(&n.to_le_bytes());
}

fn record() -> Vec<u8> {
    // Deliberately omit the outer checksums. These tests exercise the
    // display contract after the checks made by storage::catalog.
    let mut raw = vec![0; EEPROM_BYTES];
    for base in [0, PAGE] {
        raw[base + 4..base + 17].copy_from_slice(b"EXAMPLE_TITLE");
    }
    raw[PAGE + 0x28] = 6;
    put(&mut raw, 0x2c, 1);
    raw[TEAM..TEAM + 5].copy_from_slice(b"L\x92\xe9t\xe9");
    put(&mut raw, TIME, (60 * 83 + 59) * 64 + 59);
    raw[SCRIPT + 188..SCRIPT + 190].copy_from_slice(&[4, 3]);
    raw[SCRIPT + 52..SCRIPT + 54].copy_from_slice(&211u16.to_le_bytes());
    raw[SCRIPT + 54..SCRIPT + 56].copy_from_slice(&283u16.to_le_bytes());
    for (i, (kind, level, nick)) in [(27u16, 1u8, b"\xe9l\xe8ve".as_slice()), (733, 100, b"Rose")]
        .into_iter()
        .enumerate()
    {
        let at = SCRIPT + 134 + 2 * i;
        raw[at..at + 2].copy_from_slice(&kind.to_le_bytes());
        let at = SCRIPT + 263 + 10 * i;
        raw[at..at + nick.len()].copy_from_slice(nick);
        // Write one bit at a time to keep this independent of the reader.
        let mut set = |start: usize, width: usize, value: u16| {
            for bit in 0..width {
                let at = i * 362 + start + bit;
                let mask = 1u8 << (at % 8);
                let b = &mut raw[ROSTER + at / 8];
                *b = (*b & !mask) | (u8::from(value & (1 << bit) != 0) * mask);
            }
        };
        set(0, 1, 1);
        set(1, 7, level.into());
        set(8, 11, kind);
        // Set the neighbours of each field, including the next record.
        set(19, 13, 0x1fff);
        set(278, 4, 0xf);
        for (j, &b) in nick.iter().enumerate() {
            set(282 + 8 * j, 8, b.into());
        }
        set(362, 3, 7);
    }
    raw.copy_within(..0xb65c, 0xc800);
    raw
}

#[test]
fn roster_matches_independent_story_keys_and_guest_time() {
    let mut raw = record();
    let summary = read(&raw);
    assert!(can_copy(&raw));
    assert_eq!(summary.interruption, Interruption::Normal);
    assert_eq!(summary.team.as_deref(), Some("L’été"));
    assert_eq!(summary.chapter, Some(3));
    assert_eq!(summary.special_episode, None);
    assert_eq!(
        (summary.location_message, summary.map),
        (Some(GROUND_BASE + 283), Some(211))
    );
    assert_eq!(summary.play_minutes, Some(83));
    assert_eq!(
        summary.members,
        [
            Some(Member {
                kind: 27,
                level: 1,
                name: Some("élève".into())
            }),
            Some(Member {
                kind: 733,
                level: 100,
                name: Some("Rose".into())
            })
        ]
    );
    put(&mut raw, TIME, (60 * 84) * 64);
    assert_eq!(read(&raw).play_minutes, Some(84));
    put(&mut raw, TIME, (3600 * 1000 + 1) * 64);
    assert_eq!(read(&raw).play_minutes, Some(60_000));
    raw[SCRIPT + 134] ^= 1;
    raw[SCRIPT + 273] ^= 1;
    put(&mut raw, TIME, u32::MAX);
    let next = read(&raw);
    assert_eq!(next.members[0], None);
    let other = next.members[1].as_ref().unwrap();
    assert_eq!(
        (other.name.as_ref(), other.kind, other.level),
        (None, 733, 100)
    );
    assert_eq!(next.play_minutes, None);
    raw[ROSTER + 45] &= !4;
    let hidden = read(&raw);
    assert_eq!(hidden.members, [None, None]);
    assert!(hidden.team.is_none() && hidden.chapter.is_none() && hidden.map.is_none());
}

#[test]
fn consumed_quicksave_cannot_return_as_a_normal_save() {
    let mut raw = record();
    raw[SCRIPT + 188..SCRIPT + 190].copy_from_slice(&[2, 2]);
    raw[PAGE + 0x28] = 7;
    raw[PAGE + 0x2c..PAGE + 0x2e].copy_from_slice(&[3, 1]);
    raw[SCRIPT + 98] = 3;
    put(&mut raw, PAGE + 0xfc, i32::MAX as u32);
    put(&mut raw, 0x2c, 2);
    raw.copy_within(..0xb65c, 0xc800);
    assert_eq!(read(&raw), Summary::default());
    raw[0x19004] = 1;
    let before = read(&raw);
    assert_eq!(before.interruption, Interruption::Active);
    assert_eq!(before.location_message, Some(DUNGEON_BASE + 3));
    assert_eq!((before.team, before.map), (None, None));
    assert_eq!(before.chapter, Some(1));
    assert!(!can_copy(&raw));
    raw[SCRIPT + 98] = 4;
    assert_eq!(read(&raw).location_message, None);
    raw[PAGE + 0x28] = 8;
    assert_eq!(interruption(&raw), Interruption::Unknown);
    raw[PAGE + 0xf0] = 3;
    put(&mut raw, PAGE + 0xfc, 1);
    assert_eq!(interruption(&raw), Interruption::Consumed);
    assert!(!can_copy(&raw));
    raw[PAGE + 0x2d] = 0;
    assert_eq!(interruption(&raw), Interruption::Unknown);
    raw[PAGE + 0x2d] = 1;
    raw[PAGE + 0x28] = 6;
    put(&mut raw, 0x2c, 1);
    raw.copy_within(..0xb65c, 0xc800);
    assert!(!can_copy(&raw));
    raw[PAGE + 0x2e..PAGE + 256].fill(0);
    assert!(can_copy(&raw));
    raw[PAGE + 0x2d] = 100;
    assert!(!can_copy(&raw));
}

#[test]
fn incomplete_data_and_ambiguous_control_pages_are_not_copyable() {
    let raw = record();
    for n in [0, 1, PAGE, EEPROM_BYTES - 1] {
        assert_eq!(read(&raw[..n]), Summary::default());
        assert!(!can_copy(&raw[..n]));
    }
    for pos in [
        4,
        17,
        0x2c,
        0xc805,
        0xc82c,
        0x19004,
        PAGE + 4,
        PAGE + 0x28,
        PAGE + 0x2c,
        PAGE + 0xfc,
    ] {
        let mut bad = raw.clone();
        bad[pos] ^= 1;
        assert_eq!(read(&bad), Summary::default());
        assert!(!can_copy(&bad));
    }
    let mut erased = raw;
    erased[0x19000..0x1e800].fill(0xff);
    assert!(can_copy(&erased));
    erased.push(0);
    assert!(!can_copy(&erased));
}

#[test]
fn chapter_boundaries_do_not_guess_from_the_first_byte() {
    let starts = [
        (2, 2),
        (3, 1),
        (4, 1),
        (5, 1),
        (6, 0),
        (7, 1),
        (9, 2),
        (10, 1),
        (11, 1),
        (12, 1),
        (14, 1),
        (15, 4),
        (17, 1),
        (18, 1),
        (20, 0),
        (21, 1),
        (22, 1),
        (24, 0),
        (25, 1),
        (26, 2),
    ];
    for (i, start) in starts.into_iter().enumerate() {
        assert_eq!(chapter(start), Some(i as u16 + 1));
    }
    assert_eq!(chapter((9, 1)), Some(6));
    assert_eq!(chapter((26, 1)), Some(19));
    for invalid in [(0, 0), (1, 255), (3, 0), (15, 99), (29, 0), (255, 255)] {
        assert_eq!(chapter(invalid), None);
    }
}

#[test]
fn postgame_requires_a_documented_main_phase_without_a_side_branch() {
    let mut raw = record();
    raw[SCRIPT + 188] = 29;
    for (phase, expected) in [
        (0, false),
        (1, true),
        (33, true),
        (34, false),
        (35, true),
        (98, true),
        (99, false),
    ] {
        raw[SCRIPT + 189] = phase;
        raw[SCRIPT + 176] = if phase < 5 { 5 } else { 6 };
        let parsed = read(&raw);
        assert_eq!(parsed.postgame, expected);
        assert_eq!(parsed.chapter, None);
    }
    raw[SCRIPT + 189] = 12;
    raw[SCRIPT + 190] = 1;
    assert!(!read(&raw).postgame);
    raw[SCRIPT + 190] = 0;
    raw[PAGE + 0x28] = 255;
    assert!(!read(&raw).postgame);
}

#[test]
fn language_table_refuses_controls_markers_and_overruns() {
    for bad in [b"".as_slice(), b"   ", b"?????", b"A\x1bB", b"[x]", b"\x81"] {
        assert_eq!(name(bad), None);
    }
    assert_eq!(name(b"C\x9cur\0x").as_deref(), Some("Cœur"));
    let table = 4 * (18482 + 1);
    let mut text = vec![0; table + 5];
    put(&mut text, 0, table as u32);
    put(&mut text, 4 * 18482, table as u32 + 5);
    put(&mut text, 4 * GROUND_BASE, table as u32);
    put(&mut text, 4 * (GROUND_BASE + 1), table as u32 + 5);
    text[table..].copy_from_slice(b"Lune\0");
    assert_eq!(message(&text, GROUND_BASE).as_deref(), Some("Lune"));
    assert_eq!(message(&text, usize::MAX), None);
    for n in [0, 1, table, table + 2] {
        assert_eq!(message(&text[..n], GROUND_BASE), None);
    }
    for (offset, invalid) in [
        (0, 2),
        (4 * GROUND_BASE, 5),
        (4 * GROUND_BASE, table as u32 + 8),
        (4 * (GROUND_BASE + 1), u32::MAX),
    ] {
        let mut bad = text.clone();
        put(&mut bad, offset, invalid);
        assert_eq!(message(&bad, GROUND_BASE), None);
    }
    text[table + 2] = 0;
    assert_eq!(message(&text, GROUND_BASE), None);
}
