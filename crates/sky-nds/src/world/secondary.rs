//! Conservative C2SP secondary-screen identification. See EXP-0046.
#![forbid(unsafe_code)]

#[path = "secondary/party.rs"]
pub(crate) mod party;

#[cfg(test)]
#[path = "secondary/tests.rs"]
mod tests;

const GROUP: usize = 0x0a_fad4;
const TOP_OPTION: usize = 0x2a_b9e2;
const WORLD_MODE: usize = 0x32_5924;
const PLACEMENTS: usize = 0x0a_9d70;
const RECORDS: usize = 310;
const MAIN_MAP: u16 = 268;

// Each read below is relative to an already bounded slice.
fn half(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn word(bytes: &[u8], at: usize) -> u32 {
    u32::from(half(bytes, at)) | (u32::from(half(bytes, at + 2)) << 16)
}

/// Caller must first verify a complete B window list with no B windows.
/// `bg` reads a little-endian halfword at a byte offset in engine B's BG space.
/// A miss (including travel, fading, or an unfamiliar layout) keeps native B.
pub(crate) fn world_map(
    ram: &[u8],
    io: &[u8],
    oam: &[u8],
    mut bg: impl FnMut(usize) -> u16,
) -> bool {
    if ram.len() < WORLD_MODE + 4
        || io.len() < 0x106e
        || oam.len() < 2048
        || word(ram, GROUP) != 13
        || ram[TOP_OPTION] != 3
        || word(ram, WORLD_MODE) != 0
        || half(io, 0x304) & 0x8200 != 0x0200
        // BG B is supplied by C, extended palettes by H and objects by I.
        // A second OBJ B mapping from D would merge different graphics.
        || io[0x242] != 0x84
        || io[0x243] & 0x87 == 0x84
        || io[0x248] != 0x82
        || io[0x249] != 0x82
    {
        return false;
    }

    let b = &io[0x1000..];
    if word(b, 0) != 0x40a1_1f10
        || word(b, 8) != 0x1b8d_1a80
        || word(b, 12) != 0x5e1b_5c12
        || word(b, 0x10) != 0
        || word(b, 0x14) != 0
        || word(b, 0x18) != word(b, 0x1c)
        || word(b, 0x50) != 0x0808_3f40
        || half(b, 0x54) != 0
        || half(b, 0x6c) != 0
    {
        return false;
    }
    let u = half(b, 0x18) & 511;
    let v = half(b, 0x1a) & 255;
    let records = &ram[PLACEMENTS..PLACEMENTS + RECORDS * 8];
    markers(records, &oam[1024..2048], u, v) && layers(&mut bg, usize::from(u), usize::from(v))
}

fn markers(records: &[u8], objects: &[u8], u: u16, v: u16) -> bool {
    // Slot 0 is the animated location marker. All other enabled slots
    // must be distinct, fully visible 8x8 markers, with no extra sprites.
    let mut dots = [(0u16, 0u16); 127];
    let mut n = 0;
    for (i, o) in objects.as_chunks::<8>().0.iter().enumerate() {
        let a = half(o, 0);
        let b = half(o, 2);
        let c = half(o, 4);
        let x = b & 511;
        let y = a & 255;
        if i == 0 {
            if a & 0xff00 != 0 || b & 0xfe00 != 0x8000 || c != 0x0800 || x > 224 || y > 160 {
                return false;
            }
        } else if a & 0x300 != 0x200 {
            let center = (x + 4, y + 4);
            if a & 0xff00 != 0
                || b & 0xfe00 != 0
                || c != 0x1807
                || x > 248
                || y > 184
                || dots[..n].contains(&center)
            {
                return false;
            }
            dots[n] = center;
            n += 1;
        }
    }
    if n < 4 {
        return false;
    }

    // Direct placements on the main world use a four-pixel grid. Index
    // them locally, collapsing duplicate destinations at the same point.
    let mut grid = [0u128; 128];
    for row in records.as_chunks::<8>().0 {
        if half(row, 0) != MAIN_MAP || half(row, 2) != u16::MAX {
            continue;
        }
        let (x, y) = (half(row, 4), half(row, 6));
        if x >= 512 || y >= 512 || (x | y) & 3 != 0 {
            return false;
        }
        grid[usize::from(y / 4)] |= 1u128 << (x / 4);
    }

    // The BG ring and world origin can differ by whole tiles. Try every
    // valid translation of the first marker, requiring exactly one match.
    let (x0, y0) = dots[0];
    let mut found = false;
    for (row, &bits) in grid.iter().enumerate() {
        let mut bits = bits;
        while bits != 0 {
            let x = 4 * bits.trailing_zeros() as u16;
            let y = 4 * row as u16;
            bits &= bits - 1;
            if x < x0 || y < y0 {
                continue;
            }
            let (left, top) = (x - x0, y - y0);
            if left > 512 - 256 || top > 512 - 192 || ((left ^ u) | (top ^ v)) & 7 != 0 {
                continue;
            }
            if dots[1..n].iter().all(|&(px, py)| {
                let (x, y) = (left + px, top + py);
                (x | y) & 3 == 0 && grid[usize::from(y / 4)] & (1u128 << (x / 4)) != 0
            }) {
                if found {
                    return false;
                }
                found = true;
            }
        }
    }
    found
}

fn layers(bg: &mut impl FnMut(usize) -> u16, u: usize, v: usize) -> bool {
    // Both text layers must be empty, including the character at index 0.
    for at in (0..64).step_by(2) {
        if bg(at) != 0 || bg(0xc000 + at) != 0 {
            return false;
        }
    }
    for at in (0..32 * 24 * 2).step_by(2) {
        if bg(0xd000 + at) != 0 || bg(0xd800 + at) != 0 {
            return false;
        }
    }

    // Cover the complete visible 512x256 text-mode rings, including the
    // clipped edge tiles. Require two populated layers and live characters.
    let mut near_ink = false;
    for y in v / 8..=(v + 191) / 8 {
        let mut far_ink = false;
        for x in u / 8..=(u + 255) / 8 {
            let at = (x & 32) * 64 + (y & 31) * 64 + (x & 31) * 2;
            let near = bg(0xe000 + at);
            let far = bg(0xf000 + at);
            if near >> 12 != 13 || near & 1023 == 0 || far >> 12 > 13 || far & 1023 == 0 {
                return false;
            }
            near_ink = near_ink || bg(0x10000 + usize::from(near & 1023) * 32) != 0;
            far_ink = far_ink || bg(0x18000 + usize::from(far & 1023) * 32) != 0;
        }
        if !far_ink {
            return false;
        }
    }
    near_ink
}
