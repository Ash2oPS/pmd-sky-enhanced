//! Bounded PX decoder. Portraits use a fixed stack output. Only a selected
//! species without a bed animation needs a separate dungeon sprite packet.
use super::nitro::half;

const SIZE: usize = 800;

// Each variant adjusts one of four nibbles by one. In variants one and
// five the high nibble is fixed while its three neighbours change.
fn pattern(variant: usize, base: u8) -> Option<[u8; 2]> {
    let adjust = match variant {
        0 => 0,
        1 if base != 15 => 0x111,
        2..=4 if base != 0 => -(1 << ((4 - variant) * 4)),
        5 if base != 0 => -0x111,
        6..=8 if base != 15 => 1 << ((8 - variant) * 4),
        _ => return None,
    };
    let value = i32::from(base) * 0x1111 + adjust;
    Some(u16::try_from(value).ok()?.to_be_bytes())
}

pub(super) fn decode(packet: &[u8]) -> Option<[u8; SIZE]> {
    if !packet.starts_with(b"AT4PX")
        || usize::from(half(packet, 5)?) != packet.len()
        || usize::from(half(packet, 16)?) != SIZE
    {
        return None;
    }
    let mut out = [0; SIZE];
    expand(packet, 18, &mut out)?;
    Some(out)
}

/// The size of an AT4PX tile bank is a single 16-bit field.
pub(crate) fn tiles(packet: &[u8]) -> Option<Vec<u8>> {
    if !packet.starts_with(b"AT4PX") || usize::from(half(packet, 5)?) != packet.len() {
        return None;
    }
    let size = usize::from(half(packet, 16)?);
    if !(1..=32768).contains(&size) {
        return None;
    }
    let mut out = vec![0; size];
    expand(packet, 18, &mut out)?;
    Some(out)
}

pub(crate) fn monster(packet: &[u8]) -> Option<Vec<u8>> {
    if !packet.starts_with(b"PKDPX") || usize::from(half(packet, 5)?) != packet.len() {
        return None;
    }
    let size = super::nitro::word(packet, 16)?;
    if !(32..=256 * 1024).contains(&size) {
        return None;
    }
    let mut out = vec![0; size];
    expand(packet, 20, &mut out)?;
    Some(out)
}

fn expand(packet: &[u8], start: usize, out: &mut [u8]) -> Option<()> {
    let mut symbols = [None; 16];
    for (i, &n) in packet[7..16].iter().enumerate() {
        if symbols.get_mut(usize::from(n))?.replace(i).is_some() {
            return None;
        }
    }
    let mut input = packet.get(start..)?.iter().copied();
    let mut n = 0;
    while n < out.len() {
        let control = input.next()?;
        for bit in (0..8).rev() {
            if n == out.len() {
                break;
            }
            let command = input.next()?;
            let hi = usize::from(command >> 4);
            let lo = command & 15;
            if control & (1 << bit) != 0 {
                out[n] = command;
                n += 1;
            } else if let Some(variant) = symbols[hi] {
                let pair = pattern(variant, lo)?;
                out.get_mut(n..n + 2)?.copy_from_slice(&pair);
                n += 2;
            } else {
                let distance = 4096 - (usize::from(lo) * 256 + usize::from(input.next()?));
                let stop = n + hi + 3;
                if distance > n || stop > out.len() {
                    return None;
                }
                // History may overlap the destination of this command.
                while n < stop {
                    out[n] = out[n - distance];
                    n += 1;
                }
            }
        }
    }
    input.next().is_none().then_some(())
}
