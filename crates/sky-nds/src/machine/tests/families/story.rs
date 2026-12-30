//! Five input-only runs: natural quiz, partner list, nickname, beach and first
//! dungeon. Unlike the independent encounter probes, no guest state is edited.
use super::{Machine, source};
use crate::{
    boot::{MAIN, half, word},
    machine::{
        shortcuts,
        tests::{french_start::script, menu_video::replay},
    },
    storage::NativeStore,
    summary::{self, Interruption},
};
use std::{env, path::PathBuf};

const PAIRS: [[u16; 2]; 5] = [
    [537, 1140],
    [1140, 543],
    [543, 546],
    [1146, 1150],
    [550, 537],
];

fn path(key: &str) -> PathBuf {
    let path = PathBuf::from(env::var_os(key).expect("missing local input"));
    assert!(path.is_absolute());
    path
}

fn floor(m: &Machine) -> &[u8] {
    let ram = &m.hw.mem.bytes;
    let addr = word(ram, 0x354138);
    assert_eq!(addr, word(ram, 0x35413c));
    assert_eq!(word(ram, 0xafad4), 14);
    assert!((0x02090000..0x022dcb80).contains(&addr));
    let d = &ram[(addr - MAIN) as usize..];
    assert_eq!(&d[0x748..0x74a], &[1, 1]);
    d
}

fn members(m: &Machine, expected: [u16; 2]) -> [[u16; 11]; 2] {
    let raw = script(&m.hw.mem.bytes);
    assert_eq!(raw.species, expected);
    let d = floor(m);
    std::array::from_fn(|i| {
        let entity = 0x12dcc + 184 * i;
        let at = 0x7f4 + i * 0x240;
        let row = &d[at..at + 0x240];
        assert_eq!(word(d, entity), 1);
        assert_eq!(half(row, 4), expected[i]);
        assert_eq!(half(row, 2), expected[i]);
        assert_eq!(row[6], 0);
        assert_eq!(row[7], u8::from(i == 0));
        assert_eq!(half(row, 12), i as u16);
        let md = crate::world::portrait::combat_row(&m.hw.cart.bytes, expected[i]).unwrap();
        assert_eq!(&row[0x5e..0x62], &[md[20], md[21], md[24], md[25]]);
        assert_eq!(row[10], 5);
        let mut data = [0; 11];
        data[0] = half(row, 16);
        data[1] = half(row, 18);
        data[2] = u16::from(row[10]);
        for j in 0..4 {
            let slot = 0x124 + j * 8;
            if row[slot] & 1 != 0 {
                data[3 + 2 * j] = half(row, slot + 4);
                data[4 + 2 * j] = u16::from(row[slot + 6]);
            }
        }
        assert!(data[0] > 0 && data[1] >= data[0] && data[3] > 0);
        data
    })
}

fn play(index: usize) {
    let pair = PAIRS[index];
    let root = tempfile::tempdir().unwrap();
    let mut m = Machine::new(source().for_player().unwrap());
    let mut slot = NativeStore::open(root.path(), "main", &mut m).unwrap();
    let route = path("SKY_FAMILIES_ROUTES").join(format!("{}.txt", pair[0] % 600));
    let mut prompts = Vec::new();
    for (keys, touch) in replay(&route, 26700) {
        m.frame(keys, touch, false).unwrap();
        slot.after_frame(&m).unwrap();
        let r = &m.hw.mem.bytes;
        if word(r, 0x38c038) == 0x0238d9e0
            && let Some(base) = word(r, 0x38d9e0).checked_sub(MAIN).map(|p| p as usize)
            && let Some(q) = r.get(base..base + 0x428)
            && q[0] == 13
            && word(q, 0x20) == 6
        {
            let id = half(q, 0x60);
            if prompts.last() != Some(&id) {
                prompts.push(id);
            }
        }
    }
    assert_eq!(prompts.len(), 12);
    assert_eq!(prompts[0], 1485);
    assert_eq!(prompts[11], 1483);
    assert!(prompts[9..11].iter().all(|&id| id > 16000));
    let _ = members(&m, pair);
    let before = suspend(&mut m, &mut slot, pair);
    drop(slot);
    drop(m);
    // A genuinely different source must still fail closed.
    let mut different = source();
    different.fingerprint[0] ^= 1;
    let mut wrong = Machine::new(different.for_player().unwrap());
    assert!(NativeStore::open(root.path(), "main", &mut wrong).is_err());
    drop(wrong);
    let mut m = Machine::new(source().for_player().unwrap());
    let mut slot = NativeStore::open(root.path(), "main", &mut m).unwrap();
    assert_eq!(slot.generation(), 1);
    for (keys, touch) in replay(&path("SKY_FAMILIES_RESUME"), 2651) {
        m.frame(keys, touch, false).unwrap();
        slot.after_frame(&m).unwrap();
    }
    slot.flush(&m).unwrap();
    assert_eq!(slot.generation(), 2);
    assert_eq!(summary::read(m.save()).interruption, Interruption::Consumed);
    assert_eq!(members(&m, pair), before);
    println!(
        "family pair {} quiz, floor and cold resume verified",
        index + 1
    );
}

pub(super) fn suspend(m: &mut Machine, slot: &mut NativeStore, pair: [u16; 2]) -> [[u16; 11]; 2] {
    // Let pending attack and menu transitions finish before requesting the
    // normal interruption from the DS menu. Do not select anything for the AI.
    for _ in 0..300 {
        if shortcuts::foreground(&m.hw.mem.bytes).is_some() && half(floor(m), 0x7f4 + 0x4a) == 0 {
            break;
        }
        m.frame(0, None, false).unwrap();
        slot.after_frame(m).unwrap();
    }
    let before = members(m, pair);
    for (key, touch, frames) in [
        (1024, None, 5),
        (0, None, 45),
        (0, Some((45, 91)), 5),
        (0, None, 45),
        (1, None, 4),
        (0, None, 152),
        (64, None, 5),
        (0, None, 22),
        (1, None, 5),
        (0, None, 703),
    ] {
        for _ in 0..frames {
            m.frame(key, touch, false).unwrap();
            slot.after_frame(m).unwrap();
        }
    }
    slot.flush(m).unwrap();
    let save = summary::read(m.save());
    assert_eq!(save.interruption, Interruption::Active);
    assert_eq!(slot.generation(), 1);
    assert_eq!(
        summary::members(m, &save).map(|s| s.map(|s| s.kind)),
        pair.map(Some)
    );
    before
}

#[test]
#[ignore = "requires a private Zorua quiz route"]
fn private_player_keeps_an_unused_illusion_across_auto_and_manual_saves() {
    use crate::{machine::autosave::dungeon, storage::catalog::Catalog};
    let root = tempfile::tempdir().unwrap();
    let mut m = Machine::new(source().for_player().unwrap());
    let catalog = Catalog::new(root.path(), m.fingerprint());
    let mut slot = catalog.open(None, &mut m).unwrap();
    let route = path("SKY_FAMILIES_ROUTES").join("550.txt");
    for (k, t) in replay(&route, 26700) {
        m.frame(k, t, false).unwrap();
        slot.after_frame(&m).unwrap();
        if dungeon::ready(&m) {
            break;
        }
    }
    assert!(dungeon::ready(&m));
    let pair = PAIRS[4];
    let before = members(&m, pair);
    let effects = |m: &Machine| m.hw.families.as_ref().unwrap().effects(&m.hw.mem).unwrap();
    let expected = effects(&m);
    assert_eq!(expected.available, 1);
    slot.flush(&m).unwrap();
    drop(slot);
    let mut cart = m.into_cartridge();
    for automatic in [true, false] {
        let row = catalog.list().unwrap().entries.remove(0);
        let mut m = Machine::new(cart);
        let mut slot = if automatic {
            catalog.open_auto(&row, &mut m).unwrap()
        } else {
            catalog.open(Some(&row), &mut m).unwrap()
        };
        assert_eq!(
            m.hw.families.as_ref().unwrap().pending,
            Some((0x101, expected))
        );
        for _ in 0..3500 {
            m.frame(0, None, false).unwrap();
            slot.after_frame(&m).unwrap();
            if dungeon::ready(&m) {
                break;
            }
        }
        assert!(dungeon::ready(&m));
        assert_eq!(effects(&m), expected);
        assert_eq!(members(&m, pair), before);
        // The player can enter the pause menu before handing over the
        // first turn. A pending charge must survive this second save too.
        if automatic {
            for _ in 0..100 {
                m.frame(0, None, false).unwrap();
                slot.after_frame(&m).unwrap();
            }
            assert_eq!(suspend(&mut m, &mut slot, pair), before);
        } else {
            // Passing the first turn enters the guest's action routine.
            // Stop at that boundary, before any enemy can consume Illusion.
            for n in 0..650 {
                if m.hw.families.as_ref().unwrap().pending.is_none() {
                    break;
                }
                let keys = if n % 120 < 4 { 3 } else { 0 };
                m.frame(keys, None, false).unwrap();
                slot.after_frame(&m).unwrap();
            }
            assert!(m.hw.families.as_ref().unwrap().pending.is_none());
            assert_eq!(effects(&m), expected);
        }
        slot.flush(&m).unwrap();
        drop(slot);
        cart = m.into_cartridge();
    }
}

macro_rules! route {
    ($name:ident,$n:literal) => {
        #[test]
        #[ignore = "requires verified local image, quiz route and resume inputs"]
        fn $name() {
            play($n);
        }
    };
}
route!(pair_one, 0);
route!(pair_two, 1);
route!(pair_three, 2);
route!(pair_four, 3);
route!(pair_five, 4);

#[test]
#[ignore = "requires a private quiz-to-guild replay and slot-one shortcut presses"]
fn private_guild_normal_save_and_cold_start() {
    let paths = path("SKY_FAMILIES_ROUTES");
    let presses = std::fs::read_to_string(paths.join("guild.moves")).unwrap();
    let mut presses = presses
        .split_ascii_whitespace()
        .map(|n| n.parse::<usize>().unwrap())
        .peekable();
    let root = tempfile::tempdir().unwrap();
    let mut m = Machine::new(source().for_player().unwrap());
    let mut slot = NativeStore::open(root.path(), "main", &mut m).unwrap();
    let mut controls = shortcuts::Shortcuts::new(&m);
    let mut seen = 0u32;
    let mut arena = false;
    for (i, (k, t)) in replay(&paths.join("guild.txt"), 66830)
        .into_iter()
        .enumerate()
    {
        let gesture = if presses.next_if_eq(&(i + 1)).is_some() {
            assert_eq!((k, t), (0, None));
            shortcuts::Gesture {
                pressed: true,
                held: true,
                slot: Some(0),
                cancelled: false,
            }
        } else {
            shortcuts::Gesture::default()
        };
        controls
            .frame(&mut m, k, t, gesture, |game, a, b| game.frame(a, b, false))
            .unwrap();
        slot.after_frame(&m).unwrap();
        if controls.in_dungeon(&m) {
            let ram = &m.hw.mem.bytes;
            let at = (word(ram, 0x354138) - MAIN) as usize;
            match ram[at + 0x748] {
                1 => seen |= 1u32.checked_shl(u32::from(ram[at + 0x749])).unwrap(),
                2 => arena = true,
                _ => {}
            }
        }
    }
    assert!(presses.next().is_none() && arena);
    assert_eq!(seen, 0b11110);
    slot.flush(&m).unwrap();
    assert_eq!(slot.generation(), 1);
    let save = summary::read(m.save());
    assert_eq!(save.interruption, Interruption::Normal);
    assert_eq!(save.chapter, Some(2));
    assert_eq!(
        summary::members(&m, &save).map(|s| s.map(|s| s.kind)),
        PAIRS[2].map(Some)
    );
    let bytes = m.save().to_vec();
    drop(slot);
    drop(m);
    let mut resumed = Machine::new(source().for_player().unwrap());
    let mut slot = NativeStore::open(root.path(), "main", &mut resumed).unwrap();
    assert!(resumed.save() == bytes);
    for (k, t) in replay(&path("SKY_FAMILIES_RESUME"), 3050) {
        resumed.frame(k, t, false).unwrap();
        slot.after_frame(&resumed).unwrap();
    }
    assert_eq!(script(&resumed.hw.mem.bytes).species, PAIRS[2]);
    slot.flush(&resumed).unwrap();
    assert_eq!(slot.generation(), 1);
    assert!(resumed.save() == bytes);
}
