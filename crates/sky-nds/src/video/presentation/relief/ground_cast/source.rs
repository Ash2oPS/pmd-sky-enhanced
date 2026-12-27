//! Read the current 2D ground submission from the sprites module. The final
//! slot is reserved for the independently verified left-hand continuation.
use super::{DisplayList, MAX_PIECES};

impl DisplayList {
    /// Actor key, native bounds, and first texel in this frame's 2D atlas.
    /// No ground identity is interpreted as a dungeon effect or costume.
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
