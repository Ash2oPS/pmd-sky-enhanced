//! Let the native prologue use the same local stand-in as the ground actor.
//! Keep the requested identity intact so a supplied exact pack wins.
use super::{Form, roster::FIRST};
use crate::boot::{half, invalid, word};
use std::io;

const ROW: usize = 40;
const TABLE: usize = 1155 * ROW * 4;

fn bounds(data: &[u8], index: usize) -> io::Result<(usize, usize)> {
    let pointer = |i| word(data, 4 * i) as i32;
    let p = pointer(index);
    let a = p.unsigned_abs() as usize;
    let b = if index + 1 == 1155 * ROW {
        data.len()
    } else {
        pointer(index + 1).unsigned_abs() as usize
    };
    let bytes = data
        .get(a..b)
        .ok_or_else(|| invalid("invalid portrait range"))?;
    if a < TABLE
        || p < 0 && a != b
        || p >= 0
            && (!(66..=966).contains(&bytes.len())
                || !bytes[48..].starts_with(b"AT4PX")
                || usize::from(half(bytes, 53)) + 48 != bytes.len())
    {
        return Err(invalid("invalid portrait record"));
    }
    Ok((a, b))
}

pub(super) fn apply(data: &[u8], forms: &[Form]) -> io::Result<Vec<u8>> {
    if data.len() < TABLE
        || data[..4 * ROW].iter().any(|&v| v != 0)
        || word(data, 4 * ROW) as usize != TABLE
        || forms.len() != 15
    {
        return Err(invalid("invalid portrait data"));
    }
    let mut out = vec![0; TABLE];
    out.reserve(data.len() - TABLE);
    for i in ROW..1155 * ROW {
        let selection = (i / ROW)
            .checked_sub(usize::from(FIRST))
            .and_then(|n| forms.get(n));
        let index = selection.map_or(i, |f| usize::from(f.donor) * ROW + i % ROW);
        let (a, b) = bounds(data, index)?;
        if selection.is_some() && i % ROW == 0 && a == b {
            return Err(invalid("absent neutral portrait"));
        }
        let pos = out.len() as i32;
        out[4 * i..4 * i + 4].copy_from_slice(&if a == b { -pos } else { pos }.to_le_bytes());
        out.extend_from_slice(&data[a..b]);
    }
    Ok(out)
}
