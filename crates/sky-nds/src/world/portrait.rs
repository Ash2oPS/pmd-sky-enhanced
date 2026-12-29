//! C2SP portraits from a caller-verified, immutable cartridge. No file I/O,
//! image cache, species-name data or graphics survive a call.
#![forbid(unsafe_code)]

#[path = "portrait/nitro.rs"]
pub(crate) mod nitro;
#[path = "portrait/px.rs"]
pub(crate) mod px;

const COUNT: usize = 1155;
const ROW: usize = 40 * 4;
const TABLE: usize = COUNT * ROW;
const SIDE: usize = 40;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Identity {
    pub national: u16,
    /// Primary MD record. The index distinguishes forms and special characters.
    pub primary: u16,
    pub kind: u16,
}

fn primary(kind: u16) -> Option<u16> {
    match kind {
        1..=599 => Some(kind),
        601..=1154 => Some(kind - 600),
        _ => None,
    }
}

/// A national number alone is not a form key. Record zero and placeholders
/// without a national number have no such identity.
pub(crate) fn identity(rom: &[u8], kind: u16) -> Option<Identity> {
    let primary = primary(kind)?;
    let table = nitro::file(rom, b"BALANCE", b"monster.md")?;
    if table.len() != 8 + 68 * COUNT
        || !table.starts_with(b"MD\0\0")
        || nitro::word(table, 4)? != COUNT
    {
        return None;
    }
    let number = |id: u16| nitro::half(table, 8 + 68 * usize::from(id) + 4);
    let national = number(kind)?;
    // Extended forms must be declared in both records. Never reinterpret
    // a stock species, a blank slot or a script actor as a new form.
    let extra = (537..=551).contains(&primary)
        && (493..=1025).contains(&national)
        && number(primary + 600)? == national;
    if national != number(primary)? || (!(1..=492).contains(&national) && !extra) {
        return None;
    }
    Some(Identity {
        national,
        primary,
        kind,
    })
}

/// The test harness uses the same verified MD rows as the identity reader.
#[cfg(test)]
pub(crate) fn combat_row(rom: &[u8], kind: u16) -> Option<&[u8]> {
    let id = identity(rom, kind)?;
    let start = 8 + 68 * usize::from(id.kind);
    nitro::file(rom, b"BALANCE", b"monster.md")?.get(start..start + 68)
}

/// Write exactly 40 × 40 straight-alpha ARGB pixels on success.
pub(crate) fn read(rom: &[u8], kind: u16, output: &mut [u32]) -> bool {
    emotion(rom, kind, 0, output)
}

/// Expressions 0..20 use even KAO slots. A missing expression is not an
/// invitation to substitute another pose. On failure the output is intact.
pub(crate) fn emotion(rom: &[u8], kind: u16, expression: u8, output: &mut [u32]) -> bool {
    if output.len() != SIDE * SIDE || expression >= 20 {
        return false;
    }
    let Some(record) = record(rom, kind, expression) else {
        return false;
    };
    let Some((rgb, body)) = record.split_at_checked(48) else {
        return false;
    };
    let Some(tiles) = px::decode(body) else {
        return false;
    };
    let mut colors = [0u32; 16];
    for (dst, &[r, g, b]) in colors.iter_mut().zip(rgb.as_chunks::<3>().0).skip(1) {
        *dst = u32::from_be_bytes([255, r, g, b]);
    }
    for (index, tile) in tiles.as_chunks::<32>().0.iter().enumerate() {
        let start = index / 5 * 8 * SIDE + index % 5 * 8;
        for (row, data) in tile.as_chunks::<4>().0.iter().enumerate() {
            let line = start + row * SIDE;
            for (pair, &n) in data.iter().enumerate() {
                output[line + pair * 2] = colors[usize::from(n & 15)];
                output[line + pair * 2 + 1] = colors[usize::from(n >> 4)];
            }
        }
    }
    true
}

fn record(rom: &[u8], kind: u16, expression: u8) -> Option<&[u8]> {
    let base = primary(kind)?;
    let kao = nitro::file(rom, b"FONT", b"kaomado.kao")?;
    let offset = |n: usize| Some(i32::from_le_bytes(*kao.get(n..)?.first_chunk::<4>()?));
    if !kao.get(..ROW)?.iter().all(|&b| b == 0)
        || nitro::word(kao, ROW)? != TABLE
        || offset(TABLE - 4)? != -i32::try_from(kao.len()).ok()?
    {
        return None;
    }
    // A previous entry gives the boundary either directly (negative
    // marker), or by the size of its own palette and AT4PX packet.
    let boundary = |at: usize| {
        if at == ROW {
            return Some(TABLE);
        }
        let prev = offset(at - 4)?;
        if prev < 0 {
            return Some(prev.unsigned_abs() as usize);
        }
        let from = usize::try_from(prev).ok()?;
        if from < TABLE || !kao.get(from + 48..)?.starts_with(b"AT4PX") {
            return None;
        }
        Some(from + 48 + usize::from(nitro::half(kao, from + 53)?))
    };
    let row = usize::from(kind) * ROW;
    let col = usize::from(expression) * 8;
    let mut at = row + col;
    let mut pointer = offset(at)?;
    if pointer < 0 && kind != base {
        // Require an entirely absent secondary row with one coherent marker.
        // Never mix expressions when the secondary has its own artwork.
        let marker = pointer.unsigned_abs() as usize;
        if !(TABLE..=kao.len()).contains(&marker)
            || boundary(row)? != marker
            || (row + ROW < TABLE && offset(row + ROW)?.unsigned_abs() as usize != marker)
            || kao
                .get(row..row + ROW)?
                .as_chunks::<4>()
                .0
                .iter()
                .any(|bytes| *bytes != pointer.to_le_bytes())
        {
            return None;
        }
        at = usize::from(base) * ROW + col;
        pointer = offset(at)?;
    }
    let start = usize::try_from(pointer).ok()?;
    if boundary(at)? != start {
        return None;
    }
    let end = offset(at + 4)?.unsigned_abs() as usize;
    if start < TABLE || !matches!(end.checked_sub(start)?, 66..=966) {
        return None;
    }
    kao.get(start..end)
}

#[cfg(test)]
#[path = "portrait/tests.rs"]
mod tests;
