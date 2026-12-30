use super::*;
use crate::families::roster;

mod native;

fn fixture(forms: &[Form]) -> Vec<u8> {
    let mut md = vec![0; 8 + ROW * ENTRIES];
    md[..4].copy_from_slice(b"MD\0\0");
    md[4..8].copy_from_slice(&(ENTRIES as u32).to_le_bytes());
    let rows = md[8..].as_chunks_mut::<ROW>().0;
    for form in forms {
        for side in 0..2 {
            let r = &mut rows[side * PAIR + usize::from(form.donor)];
            put(r, 4, form.donor);
            put(r, 16, 5 + side as u16);
            r[0x12] = side as u8 + 1;
            r[0x13] = 1;
            r[0x1a] = 0xf0;
            r[0x34..0x3c].fill(42);
        }
    }
    md
}

fn check_records(input: &[u8], forms: &[Form]) {
    let mut result = input.to_vec();
    apply(&mut result, forms).unwrap();
    let original = input[8..].as_chunks::<ROW>().0;
    let rows = result[8..].as_chunks::<ROW>().0;
    assert!(input[..8] == result[..8]);
    for (i, row) in rows.iter().enumerate() {
        let p = i % PAIR;
        if !(FIRST..FIRST + COUNT).contains(&p) {
            assert!(row == &original[i]);
            continue;
        }
        let bank = i - p;
        let f = &forms[p - FIRST];
        let donor = &original[bank + usize::from(f.donor)];
        assert_eq!(half(row, 0), f.dex);
        assert_eq!(half(row, 4), f.dex);
        assert_eq!(half(row, 6), 1);
        let parent = if f.parent == 0 {
            0
        } else {
            bank as u16 + f.parent
        };
        assert_eq!(half(row, 8), parent);
        let rule = match (p, parent) {
            (_, 0) => [0, 0, 0],
            (547, _) => [1, 25, 5],
            (548, _) => [1, 25, 6],
            (549, _) => [3, 162, 0],
            _ => [1, u16::from(f.level), 0],
        };
        assert_eq!([half(row, 10), half(row, 12), half(row, 14)], rule);
        assert_eq!(half(row, 16), half(donor, 16));
        assert_eq!(row[0x12], if bank == 0 { 1 } else { 2 });
        assert_eq!(row[0x13], 1);
        assert_eq!(row[0x14..0x16], f.types);
        assert_eq!(
            row[0x16],
            match p {
                540..=542 => 4,
                544 | 545 => 5,
                _ => 0,
            }
        );
        assert_eq!(row[0x17..0x1a], [f.iq, f.ability, 0]);
        let children = forms.iter().any(|g| g.parent == f.primary);
        assert_eq!(row[0x1a], if children { 0x70 } else { 0x30 });
        let rates = if parent == 0 { [82, 164] } else { [10, 10] };
        assert_eq!([half(row, 0x1e), half(row, 0x22)], rates);
        assert_eq!(half(row, 0x20), u16::from(f.stats[0]));
        assert_eq!(row[0x24..0x28], f.stats[1..]);
        assert_eq!(row[0x31], if parent == 0 { 3 } else { 5 });
        assert_eq!(half(row, 0x32), f.root);
        assert_eq!(row[0x34..0x3c], [0; 8]);
    }
    assert!(apply(&mut result, forms).is_err());
}

#[test]
fn both_banks_share_stats_but_follow_their_own_gender() {
    let forms = roster().unwrap();
    check_records(&fixture(&forms), &forms);
}

#[test]
fn reject_conflicts_and_invalid_evolutions_before_any_write() {
    let mut forms = roster().unwrap();
    let mut md = fixture(&forms);
    for at in [
        0,
        4,
        8 + ROW * (551 + 600) + 4,
        8 + ROW * (usize::from(forms[14].donor) + 600) + 18,
    ] {
        let mut data = md.clone();
        data[at] ^= 1;
        let unmodified = data.clone();
        assert!(apply(&mut data, &forms).is_err() && data == unmodified);
    }
    let original = md.clone();
    assert!(apply(&mut md[..18], &forms).is_err());
    assert!(apply(&mut md, &forms[..COUNT - 1]).is_err());
    forms[12].item = 56;
    forms[12].level = 1;
    assert!(apply(&mut md, &forms).is_err());
    forms[12].level = 25;
    forms[12].item = 999;
    assert!(apply(&mut md, &forms).is_err());
    forms[12].item = 162;
    forms[12].parent = 549;
    assert!(apply(&mut md, &forms).is_err());
    assert!(md == original);
}

#[test]
fn stone_requirement_is_conditional_on_both_records_and_live_item() {
    for (parent, target) in [(546u16, 549), (1146u16, 1149)] {
        let mut params = [0u8; 8];
        params[..2].copy_from_slice(&parent.to_le_bytes());
        params[2] = 3;
        params[4] = 162;
        for level in 0..=100 {
            let expected = (1..25).contains(&level).then_some([1, 25]);
            assert_eq!(dusk_gate(parent, target, level, &params), expected);
        }
        for i in 0..8 {
            assert_eq!(dusk_gate(parent, target, 1, &params[..i]), None);
            let mut other = params;
            other[i] ^= 1;
            assert_eq!(dusk_gate(parent, target, 1, &other), None);
        }
        assert_eq!(dusk_gate(parent, target - 1, 24, &params), None);
        assert_eq!(dusk_gate(parent - 1, target, 24, &params), None);
    }
}

fn check_other_tables(src: &[u8], arm9: &[u8], forms: &[Form]) {
    let mut groups = src.to_vec();
    let mut sizes = arm9.to_vec();
    talks(&mut groups, forms).unwrap();
    sprite_sizes(&mut sizes, forms).unwrap();
    let offset = usize::from(half(src, usize::from(half(src, 0)) - 2));
    let mut expected = src.to_vec();
    let mut expected_sizes = arm9.to_vec();
    for f in forms {
        let i = usize::from(f.primary);
        let j = usize::from(f.donor);
        for bank in [0, PAIR] {
            expected[offset + bank + i] = src[offset + bank + j];
        }
        let to = SIZES + i * 2;
        let from = SIZES + j * 2;
        expected_sizes[to..to + 2].copy_from_slice(&arm9[from..from + 2]);
    }
    assert!(expected == groups && expected_sizes == sizes);
    let mut bad = src.to_vec();
    bad[offset + PAIR + FIRST + COUNT - 1] = 3;
    let unchanged = bad.clone();
    assert!(talks(&mut bad, forms).is_err() && bad == unchanged);
    let mut bad = arm9.to_vec();
    bad[SIZES + 2 * (FIRST + COUNT) - 1] ^= 1;
    let unchanged = bad.clone();
    assert!(sprite_sizes(&mut bad, forms).is_err() && bad == unchanged);
}

#[test]
fn allocations_and_dialogue_groups_do_not_overwrite_unrelated_data() {
    let mut groups = vec![0; 4634];
    groups[..2].copy_from_slice(&830u16.to_le_bytes());
    groups[828..830].copy_from_slice(&3398u16.to_le_bytes());
    let mut sizes = vec![0; SIZES + PAIR * 2];
    for (i, at) in [0x52b50, 0x52b70].into_iter().enumerate() {
        sizes[at..at + 4].copy_from_slice(&(MAIN + SIZES as u32 + i as u32).to_le_bytes());
    }
    let forms = roster().unwrap();
    for (i, f) in forms.iter().enumerate() {
        let p = usize::from(f.primary);
        let d = usize::from(f.donor);
        groups[3398 + p] = 5;
        groups[3398 + PAIR + p] = 255;
        groups[3398 + d] = i as u8;
        groups[3398 + PAIR + d] = 15 - i as u8;
        sizes[SIZES + p * 2..SIZES + p * 2 + 2].copy_from_slice(&[6, 25]);
        sizes[SIZES + d * 2..SIZES + d * 2 + 2].copy_from_slice(&[6, 40 + i as u8]);
    }
    check_other_tables(&groups, &sizes, &forms);
    assert!(talks(&mut groups[..4000], &forms).is_err());
    assert!(sprite_sizes(&mut sizes[..SIZES], &forms).is_err());
    sizes[0x52b50] ^= 1;
    assert!(sprite_sizes(&mut sizes, &forms).is_err());
}

#[test]
#[ignore = "requires verified private C2SP cartridge"]
fn private_eu_tables() {
    use crate::world::portrait::nitro::file;
    let cart = crate::families::tests::source();
    let md = file(&cart.bytes, b"BALANCE", b"monster.md").unwrap();
    let tlk = file(&cart.bytes, b"MESSAGE", b"tbl_talk.tlk").unwrap();
    let forms = roster().unwrap();
    check_records(md, &forms);
    check_other_tables(tlk, &cart.bytes[cart.arm9.source.clone()], &forms);
}
