use super::*;
use crate::{
    families::{
        roster,
        tests::{active, call, source, until},
    },
    machine::Machine,
    world::portrait::nitro,
};

#[test]
fn refuse_collisions_controls_and_invalid_boundaries() {
    let mut changes = Changes::default();
    assert!(changes.set(37, "données").is_ok());
    assert!(changes.set(37, "doublon").is_err());
    assert!(changes.set(COUNT, "hors table").is_err());
    assert!(changes.set(1, "nul\0").is_err());
    assert!(changes.set(3, "").is_err());
    assert!(message(&[], 0).is_err());
    let mut bad = vec![0; TABLE];
    bad[..4].copy_from_slice(&(TABLE as u32).to_le_bytes());
    bad[TABLE - 4..].copy_from_slice(&(TABLE as u32).to_le_bytes());
    assert!(message(&bad, 2).is_err());
    assert_eq!(encode("œâÉ").unwrap(), [0x9c, 0xe2, 0xc9]);
}

#[test]
#[ignore = "requires a verified local C2SP source"]
fn private_french_content_and_stable_native_order() {
    let original = source();
    let mounted = source().for_player().unwrap();
    assert!(mounted.has_families() && !original.has_families());
    assert_eq!(original.fingerprint, mounted.fingerprint);
    assert!(original.bytes != mounted.bytes);
    let report = sky_inspect::inspect(&mut std::io::Cursor::new(&mounted.bytes)).unwrap();
    assert_eq!(report.fat_entries, word(&mounted.bytes, 0x4c) as usize / 8);
    let table = |cart: &Cartridge, name: &[u8]| {
        nitro::file(&cart.bytes, b"BALANCE", name).unwrap().to_vec()
    };
    let order = table(&mounted, b"st_n2m_f.bin");
    let inverse = table(&mounted, b"st_m2n_f.bin");
    let existing = |list: &[u8]| {
        (0..554)
            .map(|i| half(list, 2 * i))
            .filter(|n| !(537..=551).contains(n))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        existing(&order),
        existing(&table(&original, b"st_n2m_f.bin"))
    );
    for i in 0..554 {
        assert_eq!(
            usize::from(half(&order, 2 * usize::from(half(&inverse, 2 * i)))),
            i
        );
    }
    let texts = nitro::file(&mounted.bytes, b"MESSAGE", b"text_f.str").unwrap();
    let stock = nitro::file(&original.bytes, b"MESSAGE", b"text_f.str").unwrap();
    let mut differences = 0;
    for i in 0..COUNT {
        if message(texts, i).unwrap() != message(stock, i).unwrap() {
            differences += 1;
        }
    }
    // Thirty names/categories, ten move labels/help pages, four ability
    // strings, forty quiz labels and ten result messages.
    assert_eq!(differences, 94);
    for (i, spec) in signatures::MOVES.iter().enumerate() {
        assert_eq!(
            message(texts, 8175 + 413 + i).unwrap(),
            encode(spec.name).unwrap()
        );
        assert!(
            message(texts, 10147 + 413 + i)
                .unwrap()
                .windows(12)
                .any(|s| s == b"[move_power]")
        );
    }
    assert!(crate::world::moves::Catalog::new(&mounted.bytes).is_some());
    let mut pixels = [0; 1600];
    let m = Machine::new(mounted);
    for form in roster().unwrap() {
        for id in [form.primary, form.primary + 600] {
            let identity = m.art_identity(id).unwrap();
            assert_eq!(
                (identity.primary, identity.national),
                (form.primary, form.dex)
            );
            let name = crate::summary::species(&m, id).unwrap();
            assert!(form.name.starts_with(&name));
            assert!(m.portrait(id, 0, &mut pixels));
            assert!(pixels.iter().any(|&v| v != 0));
        }
    }
    assert!(m.into_cartridge().for_player().is_err());
    assert_eq!(original.fingerprint, source().fingerprint);
}

#[test]
#[ignore = "requires a verified local C2SP source"]
fn private_ability_labels_are_distinct_from_generic_text() {
    let m = &mut active();
    for (id, name, description) in [
        (116, 13791 + 116, 13915 + 116),
        (124, CLAWS_NAME, CLAWS_INFO),
        (0, 13791, 13915),
        (123, 13791 + 123, 13915 + 123),
    ] {
        let args = until(m, 0x0205_0c54, &[0x023d0000, id], 0x0202_5bd8);
        assert_eq!(args[1], name + 1);
        assert_eq!(call(m, 0x0205_0c74, &[id]), description + 1);
    }
}
