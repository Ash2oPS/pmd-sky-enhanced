//! Type 10 layouts contain terrain codes rather than final tile numbers.
//! A static preview needs the original dungeon bank and its initial palette,
//! but must not generate a floor or advance the guest's random sequence.
use super::{Bank, color, half};
use crate::{machine::Machine, selection::art::word, world::portrait::px};

#[cfg(test)]
mod tests;

const WIDTH: usize = 19;
const THEMES: usize = 170;

// C2SP rev 0. The private test resolves each pair independently through the
// level table, overlay 11 and the first or last floor in BALANCE/mappa_s.bin.
const CAMPS: [(u16, usize); 20] = [
    (27, 12),
    (30, 14),
    (35, 19),
    (48, 30),
    (56, 39),
    (60, 42),
    (68, 45),
    (90, 52),
    (97, 55),
    (98, 56),
    (102, 57),
    (157, 11),
    (158, 66),
    (159, 142),
    (160, 142),
    (161, 142),
    (162, 106),
    (163, 143),
    (165, 32),
    (177, 82),
];

pub(super) fn theme(map: u16) -> Option<usize> {
    CAMPS.iter().find(|&&(id, _)| id == map).map(|&(_, t)| t)
}

pub(super) fn template(bpc: &[u8]) -> bool {
    bpc.len() == 3640 && half(bpc, 4) == Some(107) && half(bpc, 14) == Some(18)
}

fn member(pack: &[u8], id: usize) -> Option<&[u8]> {
    const FILES: usize = 1036;
    if word(pack, 0)? != 0 || word(pack, 4)? != FILES || id >= FILES {
        return None;
    }
    let start = word(pack, 8 + 8 * id)?;
    let size = word(pack, 12 + 8 * id)?;
    if start < 8 + 8 * FILES || !start.is_multiple_of(16) || !(1..=65535).contains(&size) {
        return None;
    }
    pack.get(start..)?.get(..size)
}

fn sir0(data: &[u8]) -> Option<(&[u8], &[u8])> {
    if !data.starts_with(b"SIR0") || word(data, 12)? != 0 {
        return None;
    }
    let sub = word(data, 4)?;
    let end = word(data, 8)?;
    if sub < 16 || end >= data.len() || !sub.is_multiple_of(4) {
        return None;
    }
    Some((data.get(..sub)?, data.get(sub..end)?))
}

fn palette(dpl: &[u8], dpla: &[u8], out: &mut [u32; 256]) -> Option<()> {
    if dpl.len() != 192 * 4 {
        return None;
    }
    for (dst, rgba) in out.iter_mut().zip(dpl.as_chunks::<4>().0) {
        *dst = color(rgba);
    }
    let (frames, offsets) = sir0(dpla)?;
    if offsets.len() != 32 * 4 {
        return None;
    }
    for (i, dst) in out[160..192].iter_mut().enumerate() {
        let start = word(offsets, i * 4)?;
        if start < 16 || !start.is_multiple_of(4) {
            return None;
        }
        let colors = frames.get(start..)?;
        let count = half(colors, 0)?;
        if half(colors, 2)? == 0 || colors.len() < 4 + 4 * count {
            return None;
        }
        if count != 0 {
            *dst = color(&colors[4..8]);
        }
    }
    Some(())
}

// The three variants are equivalent for collision. Keep the primary one
// prevalent on open floor, with stable variation across neighboring blocks.
fn variation(map: u16, index: usize, flat: bool) -> usize {
    // Two stages can share both the same layout and the same tileset.
    let seed = u32::from(map) * 400 + index as u32;
    let mixed = seed.wrapping_mul(0x9e37_79b9);
    let sample = ((mixed ^ (mixed >> 13)).wrapping_mul(0x9e37_79b9) >> 21) as usize;
    if flat {
        (sample & 7).saturating_sub(5)
    } else {
        sample % 3
    }
}

fn patterns(map: u16, blocks: &mut [usize], dma: &[u8]) -> Option<()> {
    const PITCH: usize = WIDTH + 2;
    if !matches!(blocks.len(), 361 | 399) || dma.len() != 784 * 3 {
        return None;
    }
    // Pad the map with solid terrain. Number neighbors from south through
    // east, north and west.
    let mut terrain = [0u8; PITCH * 23];
    let center = |i: usize| (1 + i / WIDTH) * PITCH + 1 + i % WIDTH;
    for (i, &cell) in blocks.iter().enumerate() {
        if cell > 2 {
            return None;
        }
        terrain[center(i)] = cell as u8;
    }
    for (i, cell) in blocks.iter_mut().enumerate() {
        let c = center(i);
        let (s, n) = (c + PITCH, c - PITCH);
        let mut mask = 0;
        for (bit, j) in [s, s + 1, c + 1, n + 1, n, n - 1, c - 1, s - 1]
            .into_iter()
            .enumerate()
        {
            if terrain[j] == terrain[c] {
                mask |= 1 << bit;
            }
        }
        let row = [0, 512, 256][*cell] + mask;
        *cell = usize::from(dma[3 * row + variation(map, i, *cell == 1 && mask == 255)]);
    }
    Some(())
}

pub(super) fn bank(
    machine: &Machine,
    map: u16,
    theme: usize,
    blocks: &mut [usize],
    colors: &mut [u32; 256],
) -> Option<Bank> {
    let pack = machine.menu_file(b"DUNGEON", b"dungeon.bin")?;
    let get = |family| member(pack, family * THEMES + theme);
    let (_, mapping) = sir0(get(1)?)?;
    let packet = mapping.get(..half(mapping, 5)?)?;
    patterns(map, blocks, &px::tiles(packet)?)?;
    let chunks = px::tiles(get(2)?)?;
    if chunks.len() != 400 * 9 * 2 {
        return None;
    }
    let mut words = Vec::with_capacity(chunks.len() / 2);
    for &bytes in chunks.as_chunks::<2>().0 {
        let v = usize::from(u16::from_le_bytes(bytes));
        if v >> 12 >= 12 {
            return None;
        }
        words.push(v);
    }
    palette(get(4)?, get(0)?, colors)?;
    Bank::checked(px::tiles(get(3)?)?, words)
}
