//! C2SP panel routing only. A role does not authorize an atlas, menu,
//! marker, portrait or readout. Never retain it across frames. See EXP-0067.
#![forbid(unsafe_code)]

use super::ground::Ground;

#[cfg(test)]
#[path = "role/tests.rs"]
mod tests;

const GROUP: usize = 0x0a_fad4;
const MODE: usize = 0x0b_088c;
const OPTION: usize = 0x2a_b9e2;
const DUNGEON: usize = 0x35_4138;
const TOP: usize = 0x35_4154;
const CAMERA: usize = 0x1a21c;
const ENTITIES: usize = 0x12dcc;
const TABLE: usize = 0x12b28;
const INFO: usize = 0x7f4;
const CELLS: usize = 0x40e0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Role {
    Ground,
    Dungeon,
}

fn half(data: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([data[at], data[at + 1]])
}

fn word(data: &[u8], at: usize) -> u32 {
    u32::from(half(data, at)) | (u32::from(half(data, at + 2)) << 16)
}

fn block(ram: &[u8], pointer: u32, size: usize) -> Option<&[u8]> {
    if pointer & 3 != 0 || !(0x0209_0000..0x022d_cb80).contains(&pointer) {
        return None;
    }
    let at = (pointer - 0x0200_0000) as usize;
    ram.get(..0x2d_cb80)?.get(at..at.checked_add(size)?)
}

fn fading(io: &[u8]) -> bool {
    // Master brightness and a BLDCNT brightness effect are independent.
    half(io, 0x6c) != 0 || (half(io, 0x50) & 0x80 != 0 && half(io, 0x54) & 31 != 0)
}

/// A successful match only routes the current native A image above native B.
/// No history or expansion result is required. A miss preserves native order.
pub(crate) fn detect(
    ram: &[u8],
    io: &[u8],
    oam: &[u8],
    bg: impl Fn(usize, usize) -> u16,
) -> Option<Role> {
    let ram = ram.get(..0x40_0000)?;
    let io = io.get(..0x106e)?;
    let objects = oam.get(..2048)?.get(..1024)?;
    // Normal play. Both engines on, A on the touch panel, no capture or A fade.
    if ram[MODE] != 2
        || half(io, 0x304) & 0x8203 != 0x0203
        || word(io, 0) != 0xc021_1f18
        || word(io, 0x1000) != 0x40a1_1f10
        || half(io, 0x0e) != 0x5e1b
        || half(io, 0x100e) != 0x5e1b
        || word(io, 0x64) >> 31 != 0
        || fading(io)
    {
        return None;
    }
    match word(ram, GROUP) {
        13 => {
            // B may intentionally be black throughout a running ground scene.
            // A title or a two-panel illustration can still own a valid map.
            let scene = Ground::probe(ram, io, |at| bg(0, at))?;
            scene
                .fragments()
                .any(|part| {
                    if !(0..256).contains(&part.x) || !(0..192).contains(&part.y) {
                        return false;
                    }
                    let [a, b, c] = part.attributes;
                    let position = u32::from(a) | (u32::from(b) << 16);
                    objects
                        .as_chunks::<8>()
                        .0
                        .iter()
                        .filter(|obj| word(&obj[..], 0) == position && half(&obj[..], 4) == c)
                        .take(2)
                        .count()
                        == 1
                })
                .then_some(Role::Ground)
        }
        14 if !fading(&io[0x1000..]) => dungeon(ram),
        _ => None,
    }
}

fn dungeon(ram: &[u8]) -> Option<Role> {
    // The top controller can outlive the room and an active HUD can disappear
    // during a menu. Require both a settled B profile and a live camera target.
    let top = block(ram, word(ram, TOP), 0x24)?;
    let handlers = match (ram[OPTION], word(top, 0x10)) {
        (0, 2) => [0x022e_8eb0, 0, 0x022e_8efc, 0x022e_8f38],
        (3, 3) => [0x022e_8944, 0x022e_89c8, 0x022e_8a04, 0x022e_8a80],
        _ => return None,
    };
    let address = word(ram, DUNGEON);
    if word(top, 4) != 5
        || handlers
            .iter()
            .enumerate()
            .any(|(i, &v)| word(top, 0x14 + 4 * i) != v)
        || address != word(ram, DUNGEON + 4)
    {
        return None;
    }
    let room = block(ram, address, CAMERA + 72)?;
    let view = &room[CAMERA..];
    let x = usize::from(half(view, 0));
    let y = usize::from(half(view, 2));
    if x >= 56
        || y >= 32
        || view[0x21] > 4
        || view[0x22] != 0
        || view[0x29] != 0
        || view[0x2f] > 1
        || view[0x34] != 0
    {
        return None;
    }

    // The camera can follow a teammate on a moves page.
    // A one-frame delay in the A3 scroll does not change the panel assignment.
    let target = word(view, 0x10);
    let offset = target.checked_sub(address + ENTITIES as u32)? as usize;
    if offset >= 4 * 184 || !offset.is_multiple_of(184) {
        return None;
    }
    let slot = offset / 184;
    let entity = ENTITIES + offset;
    let info = INFO + slot * 0x240;
    (word(room, entity) == 1
        && word(room, TABLE + 4 * slot) == target
        && word(room, CELLS + 20 * (y * 56 + x) + 12) == target
        && word(room, entity + 4) == word(view, 0)
        && word(room, entity + 0xb4) == address + info as u32
        && room[info + 6] == 0
        && usize::from(half(room, info + 12)) == slot
        && (1..=999).contains(&half(room, info + 16)))
    .then_some(Role::Dungeon)
}
