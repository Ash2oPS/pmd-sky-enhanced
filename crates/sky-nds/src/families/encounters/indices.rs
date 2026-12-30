//! C2SP interruptions store the indices of up to sixteen encounter rows.
//! The live list is ordered by cumulative weight, so inserting a row would
//! otherwise silently change the species of a previously saved floor.
//!
//! Use the original row numbers for all old entries and give the additions
//! the consecutive unused numbers at the end. Translate only around the
//! guest's table lookup. Both save writers always see the same stable keys.
use super::{LISTS, ROW};
use crate::{
    boot::{Cartridge, MAIN, half, invalid, word},
    families::main_ram,
    memory::Memory,
};
use std::io;

pub(in crate::families) const READ: u32 = 0x022e_7b70;
pub(in crate::families) const READY: u32 = 0x022e_8184;
const MARKERS: [(u32, u32); 4] = [
    (READ, 0xe3550000),
    (0x022e_7b74, 0x1a00012a),
    (0x022e_809c, 0xe19230b0),
    (READY, 0xeb013b06),
];
const INDEX: usize = 0x2c9ea;
const COUNT: usize = 16;
const LIMIT: usize = 64;

pub(in crate::families) fn verify(cart: &Cartridge) -> io::Result<()> {
    let overlay = &cart.overlays[29];
    let code = cart
        .bytes
        .get(overlay.source.clone())
        .ok_or_else(|| invalid("missing dungeon module"))?;
    if overlay.id != 29
        || overlay.target.start != 0x022d_cb80
        || code.len() < (READY - overlay.target.start) as usize + 4
        || MARKERS
            .iter()
            .any(|&(pc, op)| word(code, (pc - overlay.target.start) as usize) != op)
    {
        return Err(invalid("unexpected floor loading code"));
    }
    Ok(())
}

fn mapping(rows: &[[u8; ROW]], resume: bool) -> Option<[u16; LIMIT]> {
    if rows.len() > LIMIT {
        return None;
    }
    let is_new = |r: &[u8; ROW]| (537..=551).contains(&half(r, 6));
    let mut extra = rows.iter().filter(|r| !is_new(r)).count();
    if extra == rows.len() || extra < 3 || rows.len() - extra > 3 {
        return None;
    }
    let mut original = 0;
    let mut map = [u16::MAX; LIMIT];
    for (pos, row) in rows.iter().enumerate() {
        let next = if is_new(row) {
            &mut extra
        } else {
            &mut original
        };
        let key = *next;
        *next += 1;
        if resume {
            map[key] = pos as u16;
        } else {
            map[pos] = key as u16;
        }
    }
    Some(map)
}

pub(in crate::families) fn dispatch(mem: &mut Memory, r: &[u32; 16]) -> Option<()> {
    let resume = r[15] == READ;
    let b = &mem.bytes;
    if (resume && r[5] == 0)
        || word(b, 0xafad4) != 14
        || MARKERS
            .iter()
            .any(|&(pc, op)| word(b, (pc - MAIN) as usize) != op)
    {
        return None;
    }
    let dungeon = word(b, 0x354138);
    if dungeon != word(b, 0x35413c) || !(0x0209_0000..=0x022d_cb80 - 0x2ca0c).contains(&dungeon) {
        return None;
    }
    let d = main_ram(dungeon, INDEX + COUNT * 2)?;
    // r6 is the current floor descriptor. r9 points to the relocated
    // mappa_s header. All reads are bounded and precede the first write.
    let floor = main_ram(r[6], 18)?;
    let header = main_ram(r[9], 20)?;
    let id = usize::from(half(b, floor + 2));
    if id >= LISTS {
        return None;
    }
    let table = main_ram(word(b, header + 12), LISTS * 4)?;
    let start = main_ram(word(b, table + id * 4), ROW)?;
    let end = if id + 1 == LISTS {
        table
    } else {
        main_ram(word(b, table + (id + 1) * 4), ROW)?
    };
    let (rows, tail) = b.get(start..end)?.as_chunks::<ROW>();
    let (sentinel, body) = rows.split_last()?;
    if !tail.is_empty() || *sentinel != [0; ROW] {
        return None;
    }
    let map = mapping(body, resume)?;
    let at = d + INDEX;
    let mut translated = [u16::MAX; COUNT];
    for (i, key) in translated.iter_mut().enumerate() {
        let value = half(b, at + i * 2);
        if value == u16::MAX {
            break;
        }
        *key = *map.get(usize::from(value))?;
        if *key == u16::MAX {
            return None;
        }
    }
    for (i, &key) in translated
        .iter()
        .take_while(|&&v| v != u16::MAX)
        .enumerate()
    {
        mem.store::<2>(at + 2 * i, u32::from(key));
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn row(id: u16) -> [u8; ROW] {
        let mut row = [0; ROW];
        row[6..].copy_from_slice(&id.to_le_bytes());
        row
    }

    #[test]
    fn original_indices_survive_every_placement_and_keep_both_special_rows() {
        let old = [1, 383, 12, 17, 553];
        for mask in 1u32..256 {
            if mask.count_ones() != 3 {
                continue;
            }
            let mut rows = vec![];
            let mut originals = old.into_iter();
            let mut extras = 537..=539;
            for k in 0..8 {
                rows.push(row(if mask & (1 << k) == 0 {
                    originals.next().unwrap()
                } else {
                    extras.next().unwrap()
                }));
            }
            let encode = mapping(&rows, false).unwrap();
            let decode = mapping(&rows, true).unwrap();
            for (key, id) in old.into_iter().chain(537..=539).enumerate() {
                let position = usize::from(decode[key]);
                assert_eq!(rows[position], row(id));
                assert_eq!(usize::from(encode[position]), key);
            }
            assert!(decode[8..].iter().all(|&v| v == u16::MAX));
        }
    }

    #[test]
    fn unrelated_or_oversized_lists_need_no_translation() {
        assert!(mapping(&[row(1); LIMIT], true).is_none());
        assert!(mapping(&[row(537); LIMIT + 1], false).is_none());
        assert!(mapping(&[row(1), row(537)], true).is_none());
    }
}
