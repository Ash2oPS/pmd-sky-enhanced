//! Additional cuts require an entire, unambiguous group in this submission.
//! Coordinate comparisons are modulo the two hardware fields. A wholly
//! offscreen member can witness a group but never authorizes its own pixels.
use super::{Attr, Kind, Memory, Pose, Profile, impact_prefix, peer, profile, resident};

pub(super) mod proof;

#[cfg(test)]
mod tests;

pub(super) fn corner(p: Pose) -> bool {
    (p.x < 0 || p.x + p.w > 256) && (p.y < 0 || p.y + p.h > 192)
}

// Screen particles may continue onto the exterior wall (EXP-0057), which
// has no world cell. Never use that exception inside unexplored terrain.
// The caller still needs a validated background and its per-pixel shade.
pub(super) fn allowed(kind: Kind, known: bool, (x, y): (i32, i32), (w, h): (i32, i32)) -> bool {
    known || (kind == Kind::Particle && (!(0..w).contains(&x) || !(0..h).contains(&y)))
}

// Return the unflipped member's coordinates. The four flips must each
// occur exactly once and imply the same origin, irrespective of OAM order.
fn quadrants(group: &[Attr], code: u16, dx: i32, dy: i32) -> Option<(i32, i32)> {
    let mut origin = None;
    let mut seen = 0u8;
    for &[a, b, c] in group.get(..4)? {
        if c != code || profile([a, b, c]).is_none() {
            return None;
        }
        let flip = (b >> 12) & 3;
        let x = (i32::from(b) - if flip & 1 != 0 { dx } else { 0 }) & 511;
        let y = (i32::from(a) - if flip & 2 != 0 { dy } else { 0 }) & 255;
        if origin
            .replace((x, y))
            .is_some_and(|previous| previous != (x, y))
        {
            return None;
        }
        seen |= 1 << flip;
    }
    origin.filter(|_| seen == 15)
}

fn impact(group: &[Attr]) -> Option<usize> {
    let code = group.first()?[2];
    let (dx, dy) = match code {
        0x4e21 | 0x4e23 | 0x4e25 | 0x4e29 => (-16, -16),
        0x4e27 => (-16, 16),
        0x0e18 | 0x0e14 | 0x0e4e | 0x0e4c | 0x0e4a => (16, 16),
        0x0e01 | 0x0e00 => (8, 8),
        0x0e50 => {
            // Two outer columns and two shorter inner columns.
            let (x, y) = quadrants(group, code, 24, 16)?;
            let inner = quadrants(group.get(4..)?, 0x0e51, 8, 24)?;
            return (inner == ((x + 8) & 511, y)).then_some(8);
        }
        _ => return impact_prefix(group),
    };
    quadrants(group, code, dx, dy).map(|_| 4)
}

// A trail may follow a sprite whose *box* protrudes above the panel,
// even though its first rows are entirely transparent. Release that one
// reservation only for the verified middle of a complete nine-part wave.
pub(super) fn transparent_leader(active: &[Attr], slot: usize, memory: &Memory) -> Option<usize> {
    use crate::video::memory::OBJ;
    let member = |a: &Attr| matches!(a[2], 0x6f40 | 0x6f42);
    let first = active.iter().position(member)?;
    let relative = slot.checked_sub(first)?;
    if !(3..6).contains(&relative) || active.iter().rposition(member)? != first + 8 {
        return None;
    }
    let wave = active.get(first..first + 9)?;
    let (x, y) = (wave[0][1] & 511, wave[0][0] & 255);
    for (i, &a) in wave.iter().enumerate() {
        let row = i / 3;
        let col = i % 3;
        let code = if row < 2 { 0x6f40 } else { 0x6f42 };
        let dy = [0, 40, 16][col] + 256 - 6 * row as u16;
        if a[2] != code || a[1] & 511 != (x + 16 * col as u16) & 511 || a[0] & 255 != (y + dy) & 255
        {
            return None;
        }
        profile(a)?;
    }
    let leader = slot - 3;
    let head = active[leader];
    let left = head[1] & 511;
    let top = head[0] & 255;
    if left > 240 || !(241..256).contains(&top) {
        return None;
    }
    // Both live textures have exactly the same nonzero support. Check it
    // directly, without storing a template, and reject any ink in the gap.
    let tail = wave[6];
    if !resident(memory, tail, profile(tail)?, false) {
        return None;
    }
    let start = usize::from(head[2] & 1023) * 128;
    let end = usize::from(tail[2] & 1023) * 128;
    for offset in 0..256 {
        let solid = memory.byte(OBJ[0], start + offset) != 0;
        let row = 8 * (offset / 128) + (offset / 8) % 8;
        if solid != (memory.byte(OBJ[0], end + offset) != 0)
            || (solid && row < usize::from(256 - top))
        {
            return None;
        }
    }
    Some(leader)
}

fn triangle(group: &[Attr]) -> bool {
    let [a, b, c] = group else {
        return false;
    };
    let side = |a: &Attr, b: &Attr| {
        let dx = ((i32::from(a[1]) - i32::from(b[1]) + 256) & 511) - 256;
        let dy = ((i32::from(a[0]) - i32::from(b[0]) + 128) & 255) - 128;
        dx * dx + dy * dy
    };
    let mut sides = [side(a, b), side(b, c), side(c, a)];
    sides.sort_unstable();
    sides == [136, 136, 144]
}

pub(super) fn bound_group(active: &[Attr], slot: usize, p: Profile, memory: &Memory) -> bool {
    let candidate = active[slot];
    if p.kind == Kind::Particle && candidate[2] != 0x6f44 {
        return peer(active, candidate);
    }
    let belongs = |&a: &Attr| {
        if p.kind == Kind::Particle {
            a[2] == 0x6f44
        } else {
            profile(a).is_some_and(|v| v.kind == Kind::Impact)
        }
    };
    let Some(first) = active.iter().position(belongs) else {
        return false;
    };
    let Some(last) = active.iter().rposition(belongs) else {
        return false;
    };
    let group = &active[first..=last];
    if !group.iter().all(belongs) {
        return false;
    }
    if p.kind == Kind::Particle {
        return triangle(group)
            && group.iter().all(|&a| profile(a).is_some())
            && peer(active, candidate);
    }
    if impact(group) != Some(group.len()) {
        return false;
    }
    // A group can reference several distinct resident textures. Validate
    // all of them, including those in the wholly external quadrants.
    group.iter().enumerate().all(|(i, &a)| {
        a[2] == candidate[2]
            || group[..i].iter().any(|b| b[2] == a[2])
            || profile(a).is_some_and(|part| resident(memory, a, part, false))
    })
}
