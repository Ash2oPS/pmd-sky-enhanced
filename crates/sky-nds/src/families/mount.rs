//! Materialize only the selected data tables into the cartridge's owned
//! buffer. The original file is never opened for writing or serialized.
use crate::{
    boot::{Cartridge, invalid, word},
    world::portrait::nitro,
};
use std::{io, ops::Range};

struct Row {
    at: usize,
    range: Range<usize>,
}

fn overlaps(a: &Range<usize>, b: &Range<usize>) -> bool {
    a.start < b.end && b.start < a.end
}

fn entry(cart: &Cartridge, directory: &[u8], name: &[u8]) -> io::Result<Row> {
    let b = &cart.bytes;
    let (at, range) =
        nitro::location(b, directory, name).ok_or_else(|| invalid("missing family resource"))?;
    let fat = word(b, 0x48) as usize;
    let size = word(b, 0x4c) as usize;
    if at < fat + 8 * cart.overlays.len()
        || overlaps(&range, &cart.arm9.source)
        || overlaps(&range, &cart.arm7.source)
        || range.start < word(b, 0x84) as usize
        || b[fat..fat + size]
            .as_chunks::<8>()
            .0
            .iter()
            .enumerate()
            .any(|(i, r)| {
                let other = word(r, 0) as usize..word(r, 4) as usize;
                fat + i * 8 != at && !other.is_empty() && overlaps(&range, &other)
            })
    {
        return Err(invalid("shared family resource"));
    }
    Ok(Row { at, range })
}

pub(super) fn table<'a>(
    cart: &'a mut Cartridge,
    dir: &[u8],
    name: &[u8],
) -> io::Result<&'a mut [u8]> {
    let row = entry(cart, dir, name)?;
    Ok(&mut cart.bytes[row.range])
}

fn put(data: &mut [u8], offset: usize, n: usize) {
    data[offset..offset + 4].copy_from_slice(&(n as u32).to_le_bytes());
}

/// Keep the original file ID. Reuse padding only when it is unclaimed;
/// larger replacements go to an erased, sector-aligned part of the tail.
pub(super) fn rebuild(
    cart: &mut Cartridge,
    dir: &[u8],
    name: &[u8],
    make: impl FnOnce(&[u8]) -> io::Result<Vec<u8>>,
) -> io::Result<()> {
    let Row { at, range } = entry(cart, dir, name)?;
    let b = &mut cart.bytes;
    let data = make(&b[range.clone()])?;
    if data.is_empty() || data.len() > 2 << 20 {
        return Err(invalid("family resource size"));
    }
    let used = word(b, 0x80) as usize;
    let fat = word(b, 0x48) as usize;
    let size = word(b, 0x4c) as usize;
    let extra = range.end..range.start + data.len();
    let fits = extra.is_empty()
        || (extra.end <= used.min(range.end.next_multiple_of(512))
            && b[extra.clone()].iter().all(|&x| x == 255)
            && b[fat..fat + size].as_chunks::<8>().0.iter().all(|r| {
                let other = word(r, 0) as usize..word(r, 4) as usize;
                other.is_empty() || !overlaps(&extra, &other)
            }));
    let start = if fits {
        range.start
    } else {
        used.next_multiple_of(512)
    };
    let end = start + data.len();
    let dst = b
        .get_mut(start..end)
        .ok_or_else(|| invalid("insufficient cartridge tail"))?;
    if !fits && !dst.iter().all(|&x| x == 255) {
        return Err(invalid("occupied cartridge tail"));
    }
    dst.copy_from_slice(&data);
    put(b, at, start);
    put(b, at + 4, end);
    if !fits {
        put(b, 0x80, end);
        // Header CRC in the virtual DS header, also read at cold boot.
        let mut crc = 0xffffu16;
        for &v in &b[..0x15e] {
            crc ^= u16::from(v);
            for _ in 0..8 {
                crc = if crc & 1 == 0 {
                    crc >> 1
                } else {
                    (crc >> 1) ^ 0xa001
                };
            }
        }
        b[0x15e..0x160].copy_from_slice(&crc.to_le_bytes());
    }
    Ok(())
}
