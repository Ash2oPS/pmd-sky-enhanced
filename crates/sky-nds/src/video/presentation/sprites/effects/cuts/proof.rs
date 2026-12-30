//! A cut cannot be approved by a nonzero texel alone. Check this scanout
//! before publishing any exterior ink, including beneath a translucent GX veil.
use super::super::{Attr, DisplayList, Kind, Piece, cut_pose, profile, texture, veil};
use crate::video::{Video, WIDTH, compositor, half, objects::Sprite, presentation, word};

const EFFECT: u64 = 1 << 61;
const CHECK_VEIL: u64 = 1 << 56;
const DISPLAY: u32 = 0xc021_1f18;

// No additional history buffer. The low byte records the OAM slot and
// alternating guest step. Bits 8..55 carry the original six-byte submission.
// An adjacent animation can never match, even when reusing the same slot.
pub(in super::super) fn key([a, b, c]: Attr, slot: usize, step: u64, io: &[u8]) -> u64 {
    let checked = word(io, 0) == DISPLAY
        && word(io, 8) == 0x1b80_0001
        && word(io, 12) == 0x5e1b_5c12
        && half(io, 0x10) & 511 == 0
        && word(io, 0x18) == 0
        && half(io, 0x4c) == 0
        && word(io, 0x50) == 0x0808_3e41;
    EFFECT
        | if checked { CHECK_VEIL } else { 0 }
        | u64::from(a) << 8
        | u64::from(b) << 24
        | u64::from(c) << 40
        | (step & 1) << 7
        | slot as u64
}

// A GX owner at priority 1 rules out BG1 and higher-priority OBJ. BG3
// cannot cover a priority-3 OBJ. Re-evaluate the *actual* remaining
// competitors (BG2 and OBJ) only on rows with a possible dimmed witness.
fn underlay(video: &Video, y: usize) -> [u8; WIDTH] {
    let mut regs = [0u8; 0x58];
    regs[..4].copy_from_slice(&(DISPLAY & !0xb00).to_le_bytes());
    regs[12..14].copy_from_slice(&0x5c12u16.to_le_bytes());
    let mut owners = [0; WIDTH];
    compositor::compose::<2>(
        &video.memory,
        0,
        y,
        &regs,
        &video.transforms[0],
        None,
        compositor::Sources::only(&mut owners),
    );
    owners
}

pub(super) fn witnessed(
    video: &Video,
    slot: usize,
    id: u64,
    gx: impl Fn(usize, usize) -> (u16, u8),
) -> bool {
    let Some(owners) = video.owners.as_deref() else {
        return false;
    };
    let a: Attr = std::array::from_fn(|i| half(&video.memory.oam, 8 * slot + 2 * i));
    let submitted = [(id >> 8) as u16, (id >> 24) as u16, (id >> 40) as u16];
    if a != submitted {
        return false;
    }
    let Some(p) = profile(a).filter(|p| p.kind != Kind::Item) else {
        return false;
    };
    let Some(pose) = cut_pose(a, p, id) else {
        return false;
    };
    if !texture(&video.memory, a, p) {
        return false;
    }
    let [_, b, c] = a;
    let sprite = Sprite {
        tile: usize::from(c & 1023),
        mode: 0,
        wide: true,
        width: p.w as usize,
        palette: usize::from(c >> 12),
    };
    let owner = 128 + slot as u8;
    let screen = &video.panels[1];
    for y in pose.y.max(0)..(pose.y + p.h).min(192) {
        let mut under = None;
        for x in pose.x.max(0)..(pose.x + p.w).min(256) {
            let at = y as usize * WIDTH + x as usize;
            let tag = owners[at];
            let dim =
                tag == 1 && id & CHECK_VEIL != 0 && gx(x as usize, y as usize) == (0x8000, 16);
            if tag != owner && !dim {
                continue;
            }
            let u = if b & 0x1000 == 0 {
                x - pose.x
            } else {
                p.w - 1 - (x - pose.x)
            };
            let v = if b & 0x2000 == 0 {
                y - pose.y
            } else {
                p.h - 1 - (y - pose.y)
            };
            let color = sprite.sample(&video.memory, 0, DISPLAY, u as usize, v as usize);
            if color == 0 {
                continue;
            }
            let expected = if dim { veil(color) } else { color };
            if screen[at] == compositor::output(expected, 0)
                && (!dim
                    || under.get_or_insert_with(|| underlay(video, y as usize))[x as usize]
                        == owner)
            {
                return true;
            }
        }
    }
    false
}

impl DisplayList {
    pub(in crate::video::presentation) fn verify_effects(&mut self, video: &Video) {
        if self.stats.kind != presentation::Kind::Dungeon {
            return;
        }
        for (slot, piece) in self.current.iter_mut().enumerate() {
            if let Some(p) = piece.pose
                && p.id >> 57 == EFFECT >> 57
                && !witnessed(video, slot, p.id, |x, y| video.raster.pixel(x, y))
            {
                *piece = Piece::default();
            }
        }
    }
}
