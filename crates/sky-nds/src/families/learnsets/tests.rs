use super::*;
use crate::families::roster;
#[path = "tests/reminder.rs"]
mod reminder;

fn put(data: &mut [u8], at: usize, n: usize) {
    data[at..at + 4].copy_from_slice(&(n as u32).to_le_bytes());
}

// Fabricate the whole container, including the null first row, the last
// non-target row and the relocation stream consumed by the guest.
fn fixture() -> Vec<u8> {
    let mut blob = vec![0; 19];
    let mut offsets = vec![0u32; 3];
    blob[..4].copy_from_slice(b"SIR0");
    for i in 1..=SPECIES {
        offsets.push(blob.len() as u32);
        blob.extend([42, 1, 0]);
        offsets.push(blob.len() as u32);
        if (FIRST..FIRST + SLOTS).contains(&i) {
            for n in 1..=88 {
                blob.extend([0x81, n]);
            }
        } else {
            blob.extend([1, 2, 127, 0x81, 0]);
        }
        blob.push(0);
        offsets.push(blob.len() as u32);
        blob.push(0);
    }
    blob.resize(blob.len().next_multiple_of(16), 0xaa);
    let moves = blob.len();
    for n in 0..MOVES {
        let mut row = [0; RECORD];
        row[8] = 15;
        row[22..24].copy_from_slice(&(n as u16).to_le_bytes());
        blob.extend(row);
    }
    blob.resize(blob.len().next_multiple_of(16), 0xaa);
    let table = blob.len();
    blob.extend(offsets.iter().flat_map(|x| x.to_le_bytes()));
    blob.extend([0xaa; 4]);
    let header = blob.len();
    put(&mut blob, 4, header);
    put(&mut blob, 8, header + 16);
    blob.extend((moves as u32).to_le_bytes());
    blob.extend((table as u32).to_le_bytes());
    blob.extend([0xaa; 8]);
    let gap = table + 4;
    blob.extend([
        4,
        4,
        0x80 | (gap >> 14) as u8,
        0x80 | (gap >> 7) as u8,
        (gap & 127) as u8,
    ]);
    blob.extend([4; SPECIES * 3 - 1]);
    blob.extend([8, 4, 0, 0xaa]);
    blob
}

// Read back from the guest's pointer triples, independently of next().
fn read(data: &[u8], pointer: usize) -> Vec<u16> {
    let mut offset = word(data, pointer) as usize;
    let mut out = Vec::new();
    while data[offset] != 0 {
        let first = data[offset];
        offset += 1;
        let id = if first < 128 {
            u16::from(first)
        } else {
            let second = data[offset];
            assert!(second < 128);
            offset += 1;
            (u16::from(first & 127) << 7) | u16::from(second)
        };
        out.push(id);
    }
    out
}

fn verify(src: &[u8], forms: &[Form]) {
    let mut result = src.to_vec();
    apply(&mut result, forms).unwrap();
    let table = word(src, word(src, 4) as usize + 4) as usize;
    let start = table + FIRST * 12;
    let end = start + SLOTS * 12;
    let from = word(src, start) as usize;
    let to = word(src, end) as usize;
    assert_eq!(definitions(&mut result).unwrap().len(), MOVES * RECORD);
    assert!(result[..from] == src[..from]);
    assert!(result[to..start] == src[to..start] && result[end..] == src[end..]);
    for form in forms {
        let pointer = table + 12 * usize::from(form.primary);
        let pairs = form
            .moves
            .iter()
            .flat_map(|&(level, id)| [id, u16::from(level)])
            .collect::<Vec<_>>();
        assert_eq!(read(&result, pointer), pairs);
        for (off, ids) in [(4, &form.machines), (8, &form.eggs)] {
            let mut sorted = ids.clone();
            sorted.sort_unstable();
            assert_eq!(read(&result, pointer + off), sorted);
        }
    }
}

fn example() -> Vec<Form> {
    let mut forms = roster().unwrap();
    for f in &mut forms {
        f.moves = vec![(1, 1), (1, 127), (1, 128), (1, 255), (100, f.primary)];
        f.machines = vec![128, 1, 216];
        f.eggs = vec![411, 3];
    }
    forms.reverse();
    forms
}

#[test]
fn primary_order_and_one_and_two_byte_ids_round_trip() {
    verify(&fixture(), &example());
}

#[test]
fn refusal_preserves_all_bytes_even_at_the_last_slot() {
    let original = fixture();
    let mut data = original.clone();
    let forms = example();
    let layout = layout(&original).unwrap();
    let first = layout.table + FIRST * 12;
    let last = layout.table + SPECIES * 12;
    let reloc = word(&original, 8) as usize;
    for at in [
        0,
        4,
        8,
        13,
        layout.moves + 42 * 26 + 22,
        first + 8,
        last,
        word(&original, first) as usize,
        reloc + 2,
        reloc + 121,
        original.len() - 2,
    ] {
        data[at] ^= 1;
        let before = data.clone();
        assert!(apply(&mut data, &forms).is_err());
        assert!(data == before);
        data[at] ^= 1;
    }
    for end in 0..original.len() {
        assert!(apply(&mut data[..end], &forms).is_err());
    }
    assert!(apply(&mut data, &forms[..SLOTS - 1]).is_err());
    for modify in [
        (|f: &mut Form| f.primary = 0) as fn(&mut Form),
        |f| f.primary = 538,
        |f| f.moves[1].0 = 0,
        |f| f.moves[4].0 = 1,
        |f| f.moves[4].0 = 101,
        |f| f.moves[4].1 = 559,
        |f| f.machines = vec![3],
        |f| f.machines = vec![1, 1],
        |f| f.machines = (129..=216).collect(),
        |f| f.eggs = vec![0],
        |f| f.eggs = vec![1, 1],
    ] {
        let mut forms = example();
        modify(forms.last_mut().unwrap());
        assert!(apply(&mut data, &forms).is_err());
        assert!(data == original);
    }
}

#[test]
#[ignore = "requires a verified C2SP cartridge"]
fn private_both_tables_preserve_unrelated_lists() {
    let cart = crate::families::tests::source();
    let forms = roster().unwrap();
    for name in [b"waza_p.bin".as_slice(), b"waza_p2.bin"] {
        let data = crate::world::portrait::nitro::file(&cart.bytes, b"BALANCE", name).unwrap();
        verify(data, &forms);
    }
}

#[test]
#[ignore = "requires a verified C2SP cartridge"]
fn private_native_learning_starters_and_signatures() {
    use crate::families::tests::{active, call, until, write};
    const MEMBER: u32 = 0x023d_0000;
    const ID: u32 = MEMBER + 0x200;
    let m = &mut active();
    assert!((0..68).all(|n| m.peek::<true>(MEMBER + n, 1) == Some(0)));
    assert_eq!(m.peek::<true>(ID, 2), Some(0));
    for (item, expected) in [(200, 345), (215, 8), (217, 127), (227, 179), (233, 214)] {
        assert_eq!(call(m, 0x0200_cb84, &[item]), expected);
    }
    for form in roster().unwrap() {
        let primary = u32::from(form.primary);
        for kind in [primary, primary + 600] {
            let mut list = call(m, 0x0201_392c, &[kind]);
            assert!((0x0209_0000..0x023d_0000).contains(&list));
            for &(level, id) in &form.moves {
                list = call(m, 0x0205_3bc8, &[list, ID]);
                assert_eq!(m.peek::<true>(ID, 2), Some(u32::from(id)));
                assert_eq!(m.peek::<true>(list, 1), Some(u32::from(level)));
                list += 1;
            }
            assert_eq!(m.peek::<true>(list, 1), Some(0));
            // The EU routine takes the move first and the species second.
            for id in form
                .moves
                .iter()
                .map(|&(_, id)| id)
                .chain(form.machines.iter().copied())
            {
                assert_eq!(call(m, 0x0205_4098, &[u32::from(id), kind]), 1);
            }
            for id in [8, 127, 179, 214, 345, 413, 414, 415, 416, 417] {
                let expected =
                    form.moves.iter().any(|&(_, x)| x == id) || form.machines.contains(&id);
                assert_eq!(
                    call(m, 0x0205_4098, &[u32::from(id), kind]),
                    u32::from(expected)
                );
            }
            if form.parent != 0 {
                continue;
            }
            write(m, MEMBER, &[0; 68]);
            write(m, MEMBER + 4, &(kind as u16).to_le_bytes());
            call(m, 0x0205_3278, &[MEMBER]);
            call(m, 0x0205_38e4, &[MEMBER]);
            let initial = form.moves.iter().take_while(|&&(n, _)| n == 1);
            let mut expected = initial.map(|&(_, id)| u32::from(id));
            for i in 0..4 {
                let at = MEMBER + 0x22 + 6 * i;
                let id = expected.next().unwrap_or(0);
                assert_eq!(m.peek::<true>(at, 1).unwrap() & 1, u32::from(id != 0));
                assert_eq!(m.peek::<true>(at + 2, 2), Some(id));
            }
        }
    }

    // Both the ID check and its caller must admit signatures but keep the
    // adjacent unused rows and alternate weather effects invalid.
    for id in [154u16, 412, 413, 414, 415, 416, 417, 418, 542, 543] {
        // Check the one-based French move name request before file I/O.
        let name = until(m, 0x0201_34fc, &[u32::from(id)], 0x0202_5b90);
        assert_eq!(name[0], 8176 + u32::from(id));
        let valid = u32::from(matches!(id, 154 | 413..=417 | 542));
        write(m, MEMBER, &[0; 24]);
        write(m, MEMBER, &[5]);
        write(m, MEMBER + 2, &id.to_le_bytes());
        assert_eq!(call(m, 0x0201_4f0c, &[u32::from(id)]), valid);
        assert_eq!(call(m, 0x0201_4fa0, &[MEMBER]), valid);
    }
}
