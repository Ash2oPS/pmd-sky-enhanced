//! Read the current 2D ground submission from the sprites module. The final
//! slot is reserved for the independently verified left-hand continuation.
use super::{DisplayList, MAX_PIECES};

pub(in super::super) struct GroundPatch {
    pub id: u64,
    pub bounds: [i32; 4],
    pub offset: usize,
    pub side: Option<u8>,
}

impl DisplayList {
    // Only the verified 2D submission can replace a body. Its one-pixel
    // safety border carries no town ink. Keep the shadow on its own card.
    pub(in super::super) fn ground_patch(&self, slot: usize) -> Option<GroundPatch> {
        let piece = self.current.get(slot)?;
        piece.anchor?;
        let r = piece.patch?;
        Some(GroundPatch {
            id: piece.pose?.id,
            bounds: [r.x + 1, r.y + 1, r.x + r.w - 1, r.y + r.h - 1],
            offset: (r.v as usize + 1) * self.width + r.u as usize + 1,
            side: piece.joined?.strips[0],
        })
    }

    /// Actor key, native bounds, and first texel in this frame's 2D atlas.
    /// No ground identity is interpreted as a dungeon effect.
    pub(in super::super) fn ground_ink(&self, slot: usize) -> Option<(u64, [i32; 4], usize)> {
        let piece = if slot == MAX_PIECES {
            &self.edges.now
        } else {
            self.current.get(slot)?
        };
        let pose = piece.pose?;
        let (u, v) = piece.src;
        Some((
            pose.id,
            [pose.x, pose.y, pose.x + pose.w, pose.y + pose.h],
            v * self.width + u,
        ))
    }
}
