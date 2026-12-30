//! Replace the fifteen reserved level curves in an in-memory m_level.bin.
//! Other SIR0 blocks are moved as opaque bytes, never recompressed.
use super::Form;
use crate::{
    boot::{half, invalid, word},
    world::portrait::px,
};
use std::io;

const COUNT: usize = 571;
const HEADER: usize = 0x1200;
const FIRST: usize = 537;
const SLOTS: usize = 15;
const MAX_BLOCK: usize = 0x300;
const RAW: usize = 100 * 12;

// PKDPX reserves nine nibbles for special pairs. Use the other seven
// lengths for whole or partial repetitions of the 12-byte growth row.
const FLAGS: [u8; 9] = [2, 5, 8, 9, 10, 11, 12, 13, 14];
const LENGTHS: [usize; 7] = [18, 10, 9, 7, 6, 4, 3];

fn history(raw: &[u8]) -> [u16; RAW] {
    let mut previous = [u16::MAX; RAW];
    let mut heads = [u16::MAX; 256];
    for (i, three) in raw.windows(3).enumerate() {
        let bucket =
            (usize::from(three[0]) * 3 + usize::from(three[1]) * 5 + usize::from(three[2]) * 11)
                & 255;
        previous[i] = heads[bucket];
        heads[bucket] = i as u16;
    }
    previous
}

fn run(raw: &[u8], previous: &[u16; RAW], at: usize) -> Option<(usize, u16)> {
    let mut best = 2;
    let mut distance = 0;
    let mut candidate = previous[at];
    while candidate != u16::MAX {
        let old = usize::from(candidate);
        // Never reference future or overlapping data, even for long zero runs.
        let matched = raw[old..at]
            .iter()
            .zip(&raw[at..])
            .take(18)
            .take_while(|(a, b)| a == b)
            .count();
        if matched > best {
            distance = at - old;
            best = matched;
            if best == 18 {
                break;
            }
        }
        candidate = previous[old];
    }
    let len = LENGTHS.into_iter().find(|&n| n <= best)?;
    // The full uncompressed curve fits inside the 4096-byte history window.
    let code = ((len - 3) << 12) | (4096 - distance);
    Some((len, code as u16))
}

fn packet(block: &[u8]) -> Option<&[u8]> {
    if !(64..=MAX_BLOCK).contains(&block.len())
        || !block.len().is_multiple_of(16)
        || !block.starts_with(b"SIR0")
        || word(block, 4) != 16
        || word(block, 12) != 0
        || &block[16..21] != b"PKDPX"
        || word(block, 32) as usize != RAW
    {
        return None;
    }
    let end = 16 + usize::from(half(block, 21));
    let reloc = block.len() - 16;
    if end <= 36
        || end.next_multiple_of(16) != reloc
        || word(block, 8) as usize != reloc
        || block[reloc..reloc + 3] != [4, 4, 0]
        || !block[end..reloc]
            .iter()
            .chain(&block[reloc + 3..])
            .all(|&b| b == 0xaa)
    {
        return None;
    }
    Some(&block[16..end])
}

fn encode(rows: &[[u8; 12]; 100]) -> io::Result<Vec<u8>> {
    let raw = rows.as_flattened();
    let previous = history(raw);
    let mut out = Vec::with_capacity(MAX_BLOCK);
    out.extend_from_slice(b"SIR0");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.resize(16, 0);
    out.extend_from_slice(b"PKDPX\0\0");
    out.extend_from_slice(&FLAGS);
    out.extend_from_slice(&(RAW as u32).to_le_bytes());
    let mut i = 0;
    while i < RAW {
        let control = out.len();
        out.push(0);
        for bit in (0..8).rev() {
            if let Some((len, code)) = run(raw, &previous, i) {
                out.extend_from_slice(&code.to_be_bytes());
                i += len;
            } else {
                out[control] |= 1 << bit;
                out.push(raw[i]);
                i += 1;
            }
            if i == RAW {
                break;
            }
        }
        if out.len() > MAX_BLOCK - 16 {
            return Err(invalid("level curve exceeds the guest buffer"));
        }
    }
    let size = (out.len() - 16) as u16;
    out[21..23].copy_from_slice(&size.to_le_bytes());
    let reloc = out.len().next_multiple_of(16);
    out[8..12].copy_from_slice(&(reloc as u32).to_le_bytes());
    out.resize(reloc, 0xaa);
    out.extend([4, 4, 0]);
    out.resize(reloc + 16, 0xaa);
    if packet(&out).and_then(px::monster).as_deref() != Some(raw) {
        return Err(invalid("level curve did not round-trip"));
    }
    Ok(out)
}

pub(super) fn apply(data: &[u8], forms: &[Form]) -> io::Result<Vec<u8>> {
    if data.len() < HEADER
        || data.len() > HEADER + COUNT * MAX_BLOCK
        || word(data, 0) != 0
        || word(data, 4) as usize != COUNT
        || data[8 * (COUNT + 1)..8 * (COUNT + 2)] != [0; 8]
        || data[8 * (COUNT + 2)..HEADER].iter().any(|&v| v != 0xff)
        || forms.len() != SLOTS
        || forms
            .iter()
            .enumerate()
            .any(|(i, f)| usize::from(f.primary) != FIRST + i)
    {
        return Err(invalid("incompatible level directory"));
    }
    let mut out = Vec::with_capacity(data.len() + SLOTS * MAX_BLOCK);
    out.extend_from_slice(&data[..HEADER]);
    let mut position = HEADER;
    let mut blank = None;
    let mut previous = None;
    // BinPack starts at cell one, unlike the zero-indexed species table.
    for index in 1..=COUNT {
        let slot = 8 * index;
        let size = word(data, slot + 4) as usize;
        if word(data, slot) as usize != position || size > data.len() - position {
            return Err(invalid("invalid level block extent"));
        }
        let block = &data[position..position + size];
        let packed = packet(block).ok_or_else(|| invalid("invalid level block"))?;
        position += size;
        let start = out.len();
        if (FIRST..FIRST + SLOTS).contains(&index) {
            if let Some(template) = blank {
                if template != block {
                    return Err(invalid("level slot already in use"));
                }
            } else {
                px::monster(packed).ok_or_else(|| invalid("invalid reserved level curve"))?;
                blank = Some(block);
            }
            let rows = &forms[index - FIRST].growth;
            if let Some((prior, offset)) = previous
                && prior == rows
            {
                out.extend_from_within(offset..start);
            } else {
                out.extend_from_slice(&encode(rows)?);
            }
            previous = Some((rows, start));
        } else {
            out.extend_from_slice(block);
        }
        let len = out.len() - start;
        out[slot..slot + 4].copy_from_slice(&(start as u32).to_le_bytes());
        out[slot + 4..slot + 8].copy_from_slice(&(len as u32).to_le_bytes());
    }
    if position != data.len() {
        return Err(invalid("trailing level archive data"));
    }
    Ok(out)
}

#[cfg(test)]
#[path = "growth/tests.rs"]
mod tests;
