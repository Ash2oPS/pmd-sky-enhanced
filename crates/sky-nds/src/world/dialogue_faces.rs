//! Read the requested C2SP portrait from a live window (EXP-0061).
//! No graphics, text, pointers or references escape this frame.
#![forbid(unsafe_code)]

use super::windows::{Kind, Window};

#[cfg(test)]
#[path = "dialogue_faces/tests.rs"]
mod tests;

const TABLE: usize = 0x2a_921c;
const STRIDE: usize = 0xe0;
const LIMIT: usize = 20;
const UPDATE: u32 = 0x0202_fa00;
const BOX_SIZE: usize = 0x380;
const HEADER: usize = 0x30;
const RAM_BASE: u32 = 0x0200_0000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Request {
    /// Full native monster record, before any form or secondary mapping.
    pub kind: u16,
    /// Requested emotion, even if the native loader needs a fallback.
    pub expression: u8,
    /// Desired orientation. A dedicated reversed image already satisfies it.
    pub mirrored: bool,
    /// The caller still has to check whether the requested image exists.
    pub allow_default: bool,
}

fn half(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn word(bytes: &[u8], at: usize) -> u32 {
    u32::from(half(bytes, at)) | u32::from(half(bytes, at + 2)) << 16
}

// Match the window reader's two heap regions, including the alternate
// ground allocation. Reject spans that cross their boundaries.
fn allocation(ram: &[u8], address: u32, length: usize) -> Option<std::ops::Range<usize>> {
    let start = address.checked_sub(RAM_BASE)? as usize;
    let end = start.checked_add(length)?;
    if start & 3 != 0 || end > ram.len() {
        return None;
    }
    let low = start >= 0x90000 && end <= TABLE;
    let high = start >= 0x370000 && end <= 0x3f0000;
    let ground = start >= 0x369000 && end <= 0x370000 && word(ram, 0xafad4) == 13;
    (low || high || ground).then_some(start..end)
}

/// Only call on the same frame and RAM as `Windows::iter()`. That reader
/// already checked all 25 map cells and their horizontal orientation.
pub(crate) fn request(ram: &[u8], window: &Window) -> Option<Request> {
    if window.kind != Kind::Portrait
        || window.box_type != -4
        || usize::from(window.id) >= LIMIT
        || window.engine > 1
    {
        return None;
    }
    let at = TABLE + STRIDE * usize::from(window.id);
    let slot = ram.get(at..at + STRIDE)?;
    if word(slot, 0) != UPDATE
        || slot[0xb6] != 2
        || slot[8] != window.engine
        || slot[9] as i8 != -4
        || slot[6..8] != [5, 5]
        || window.content != [8 * i32::from(slot[4]), 8 * i32::from(slot[5]), 40, 40]
        || half(slot, 0x12) != window.tile
        || word(slot, 0x18)
            != 0x0600_0000 + u32::from(window.engine) * 0x20_0000 + 64 * u32::from(window.tile)
        || word(slot, 0x1c) != 1600
    {
        return None;
    }
    // Validate both entire allocations but inspect only the fixed header.
    let context = allocation(ram, word(slot, 0xc), BOX_SIZE)?;
    let pixels = allocation(ram, word(slot, 0x14), 1600)?;
    if pixels.start < context.end && context.start < pixels.end {
        return None;
    }
    let header = ram.get(context.start..context.start + HEADER)?;
    parse(header, window.id, [slot[4], slot[5]], window.flipped)
}

fn parse(header: &[u8], id: u8, position: [u8; 2], flipped: bool) -> Option<Request> {
    let header = header.get(..HEADER)?;
    if header[0] != id
        || word(header, 4) != 3 // Only a stable, committed portrait.
        || header[0x28..0x2b] != [0, 0, 1]
        || word(header, 0x2c) != 3
    {
        return None;
    }

    let rendered = &header[0x08..0x18];
    let staged = &header[0x18..0x28];
    let kind = half(staged, 0);
    let expression = staged[2];
    let mirrored = staged[12] == 1;
    let allow_default = staged[15] == 1;
    if !matches!(kind, 1..=599 | 601..=1154)
        || expression >= 20
        || staged[3] >= 32
        || word(staged, 4) != u32::from(position[0])
        || word(staged, 8) != u32::from(position[1])
        || staged[12..].iter().chain(&rendered[12..]).any(|&v| v > 1)
        || rendered[..2] != staged[..2]
        || rendered[3..13] != staged[3..13]
        || rendered[15] != staged[15]
        || (staged[13..15] != [0, 0] && staged[13..15] != rendered[13..15])
        || (rendered[2] != expression && !(allow_default && rendered[2] == 0))
        || rendered[14] != u8::from(flipped)
        || rendered[13] + rendered[14] != u8::from(mirrored)
    {
        return None;
    }
    Some(Request {
        kind,
        expression,
        mirrored,
        allow_default,
    })
}
