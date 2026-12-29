//! Opt-in tests against locally generated story routes. They neither open a
//! player slot nor persist the guest's changes to the EEPROM in memory.
use super::*;
use crate::{boot::Cartridge, storage};
use sha2::{Digest, Sha256};
use std::{
    env,
    io::Read,
    path::{Path, PathBuf},
};
mod route;
mod shelters;

fn input(key: &str) -> PathBuf {
    env::var_os(key)
        .expect("missing explicit local fixture")
        .into()
}

fn fixture(key: &str, fingerprint: [u8; 32], slot: &str, number: u64) -> Vec<u8> {
    let path = input(key);
    assert!(path.ends_with(format!(
        "target/evidence/qa-slot/profiles/local/saves/{slot}/g{number:020}/save.sav"
    )));
    let result = storage::check_trial(&path).unwrap();
    let raw = result.raw();
    let mut meta = String::new();
    sky_inspect::open_read_only(path.with_file_name("metadata.json"))
        .unwrap()
        .take(2049)
        .read_to_string(&mut meta)
        .unwrap();
    let ctx = storage::context(fingerprint)
        .map(|v| v.to_string())
        .join(",");
    let digest = Sha256::digest(raw);
    let expected = format!(
        r#"{{"schema":1,"profile":"local","slot":"{slot}","context_sha256":[{ctx}],"generation":{number},"format":"raw","sha256":"{digest:x}"}}"#
    );
    assert!(meta == expected, "lab generation or context mismatch");
    raw.to_vec()
}

fn buttons(path: &Path, frames: usize) -> Vec<u16> {
    let mut pulses = vec![0; frames];
    let mut text = String::new();
    sky_inspect::open_read_only(path)
        .unwrap()
        .take(65536)
        .read_to_string(&mut text)
        .unwrap();
    assert!(text.len() < 65536);
    for row in text.split_ascii_whitespace() {
        let fields: Vec<_> = row
            .split(',')
            .map(|s| s.parse::<usize>().unwrap())
            .collect();
        assert!(matches!(fields.len(), 3 | 5));
        if fields[0] > frames {
            continue;
        }
        let [lo, hi, keys] = fields[..] else {
            panic!("button intervals only")
        };
        assert!(lo > 0 && hi >= lo && keys < 4096);
        for value in pulses.iter_mut().take(hi).skip(lo - 1) {
            *value |= keys as u16;
        }
    }
    pulses
}

fn live(machine: &Machine, offset: usize) -> u8 {
    machine
        .peek::<true>(0x0200_0000 + offset as u32, 1)
        .unwrap() as u8
}

fn roster(machine: &Machine, raw: &[u8], parsed: &Summary) {
    let script = &raw[SCRIPT..SCRIPT + 1024];
    for range in [52..56, 98..104, 134..138, 188..192, 263..283] {
        assert!(
            range
                .into_iter()
                .all(|i| script[i] == live(machine, 0x2ab9ec + i))
        );
    }
    for (i, p) in parsed.members.iter().enumerate() {
        let m = p.as_ref().unwrap();
        let record = 0x2ac720 + 68 * i;
        assert_ne!(live(machine, record) & 1, 0);
        assert!(live(machine, record + 1) == m.level);
        assert!(machine.peek::<true>(0x0200_0000 + record as u32 + 4, 2) == Some(m.kind.into()));
        assert!(m.name.is_some() && species(machine, m.kind).is_some());
        let stored: [u8; 10] = std::array::from_fn(|j| live(machine, record + 58 + j));
        assert!(name(&stored) == m.name);
        let mut pixels = [0; 1600];
        assert!(machine.portrait(m.kind, 0, &mut pixels));
    }
    let team: [u8; 10] = std::array::from_fn(|j| live(machine, 0x2ac258 + j));
    if parsed.team.is_some() {
        assert!(name(&team) == parsed.team);
    }
}

// Recreate one foreground mask from the verified in-game font. A direct
// comparison with the native screen also checks the units of the play clock
// and the place lookup, independently of our RAM and file interpretations.
fn drawn(machine: &Machine, text: &str, x: usize, y: usize, color: u32) {
    let font = machine.menu_file(b"FONT", b"kanji_rd.dat").unwrap();
    let screen = machine.screens().1;
    let mut pen = x;
    for c in text.chars() {
        let glyph = font[4..]
            .as_chunks::<28>()
            .0
            .iter()
            .map(|g| g.as_slice())
            .find(|g| {
                let code = half(g, 0);
                Glyph {
                    code,
                    ..Glyph::default()
                }
                .character()
                    == Some(c)
            })
            .expect("missing local glyph");
        let width = glyph[2] as usize;
        assert!(pen + width <= 256 && y + 12 <= 192);
        for row in 0..12 {
            let bits = half(glyph, 4 + 2 * row);
            for col in 0..width {
                assert!(
                    (screen[(y + row) * 256 + pen + col] == color) == (bits & (1 << col) != 0),
                    "native label mismatch at column {} row {}",
                    pen + col,
                    y + row
                );
            }
        }
        pen += width;
    }
    assert!(pen > x);
}

#[test]
#[ignore = "read-only generated EU prologue, late, guild and native quicksave generations"]
fn private_save_labels_match_native_confirmation() {
    let image = input("SKY_MENU_IMAGE");
    let hash = env::var("SKY_MENU_SHA").unwrap();
    let inputs = buttons(&input("SKY_NATIVE_INPUTS"), 891);
    let settings = [
        (
            "SKY_SUMMARY_FIRST",
            "normal1",
            1,
            Interruption::Normal,
            0xffff_ffff,
        ),
        (
            "SKY_SUMMARY_LATE",
            "late1",
            1,
            Interruption::Normal,
            0xffff_ffff,
        ),
        (
            "SKY_SUMMARY_SECOND",
            "story",
            2,
            Interruption::Normal,
            0xffff_c663,
        ),
        (
            "SKY_SUMMARY_QUICK",
            "cut1",
            1,
            Interruption::Active,
            0xffff_c663,
        ),
        ("SKY_SUMMARY_USED", "cut1", 2, Interruption::Consumed, 0),
    ];
    for (key, slot, g, state, place_color) in settings {
        let mut machine = Machine::new(Cartridge::open(&image, &hash).unwrap());
        let origin = fixture(key, machine.fingerprint(), slot, g);
        let parsed = read(&origin);
        assert_eq!(parsed.interruption, state);
        assert_eq!(
            parsed.rest,
            match state {
                Interruption::Normal => Some(Rest::Guild),
                Interruption::Active => Some(Rest::Beach),
                _ => None,
            }
        );
        assert!(!parsed.postgame);
        assert!(members(&machine, &parsed) == parsed.members);
        assert_eq!(can_copy(&origin), state == Interruption::Normal);
        assert_eq!(parsed.team.is_some(), state == Interruption::Normal);
        assert_eq!(parsed.map.is_some(), state == Interruption::Normal);
        assert_eq!(
            parsed.location_message.is_some(),
            state != Interruption::Consumed
        );
        assert_eq!(
            parsed.chapter,
            Some(if state == Interruption::Normal { 2 } else { 1 })
        );
        assert_eq!(parsed.special_episode, Some(false));
        assert!(machine.load_save(&origin));
        for (i, &pressed) in inputs.iter().take(711).enumerate() {
            machine.frame(pressed, None, i == 710).unwrap();
        }
        assert!(machine.save() == origin);
        roster(&machine, &origin, &parsed);
        let hero = parsed.members[0].as_ref().unwrap();
        drawn(&machine, hero.name.as_deref().unwrap(), 96, 31, 0xffff_ffff);
        if let Some(team) = parsed.team.as_deref() {
            drawn(&machine, team, 160, 31, 0xffff_a5ff);
        }
        if let Some(index) = parsed.location_message {
            let label = place(&machine, index).unwrap();
            drawn(&machine, &label, 96, 44, place_color);
        }
        let minutes = parsed.play_minutes.unwrap();
        let seconds = (word(&origin, TIME) >> 6) % 60;
        let clock = format!("{}:{:02}:{seconds:02}", minutes / 60, minutes % 60);
        drawn(&machine, &clock, 96, 70, 0xffff_ffff);
        if state == Interruption::Active {
            let used = fixture("SKY_SUMMARY_USED", machine.fingerprint(), "cut1", 2);
            for &pressed in inputs.iter().skip(711) {
                machine.frame(pressed, None, false).unwrap();
            }
            assert!(machine.save() == used);
        }
        assert!(origin == fixture(key, machine.fingerprint(), slot, g));
    }
}
