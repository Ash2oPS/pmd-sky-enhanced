//! Resolve one support per connected piece of foreground ink. The floor
//! never inherits the silhouette or the contrast of a decoration.
use super::{Landscape, Patch, STEP, Shape, landmarks};

#[derive(Clone, Copy, Default)]
pub(super) struct Hint {
    pub patch: Patch,
    visited: bool,
    value: f32,
}

impl Landscape {
    pub(super) fn sculpt(&mut self, id: u16) {
        if let Some(theme) = landmarks::arenas::counterpart(id, self.size) {
            self.sculpt_arena(theme);
            return;
        }
        let pitch = self.pitch;
        let n = self.hints.len();
        // On a single painting a continuous rear band can stand up without
        // changing any traversable texel or stretching the floor sideways.
        // Leave an unknown or open boundary in its original plane.
        let sill = self
            .hints
            .iter()
            .position(|p| p.patch.blocked == Some(false))
            .map_or(0, |i| i / pitch);
        if sill >= 5 && sill * 2 <= n / pitch {
            let gain = 0.82_f32.min(58. / (sill * STEP) as f32);
            for (row, line) in self.points.chunks_exact_mut(pitch).take(sill).enumerate() {
                let height = ((sill - row) * STEP) as f32 * gain;
                for p in line {
                    p.shape = [Shape { height, offset: 0. }; 2];
                }
            }
        }
        if !self.has_front {
            return;
        }
        for seed in 0..n {
            if self.hints[seed].visited || self.hints[seed].patch.coverage < 2 {
                continue;
            }
            self.cluster.clear();
            self.cluster.push(seed);
            self.hints[seed].visited = true;
            let mut cursor = 0;
            let mut left = pitch;
            let mut right = 0;
            let mut bottom = 0;
            let mut open = 0;
            let mut reserved = 0;
            // Each 4x4 patch enters at most one queue. Diagonal leaves
            // belong to the same crown, irrespective of holes in the ink.
            while let Some(&i) = self.cluster.get(cursor) {
                cursor += 1;
                let x = i % pitch;
                let y = i / pitch;
                left = left.min(x);
                right = right.max(x + 1);
                bottom = bottom.max(y + 1);
                let patch = self.hints[i].patch;
                open += usize::from(patch.blocked == Some(false));
                reserved += usize::from(patch.reserved);
                for v in y.saturating_sub(1)..=(y + 1).min(n / pitch - 1) {
                    for u in x.saturating_sub(1)..=(x + 1).min(pitch - 1) {
                        let j = v * pitch + u;
                        let p = &mut self.hints[j];
                        if !p.visited && p.patch.coverage >= 2 {
                            p.visited = true;
                            self.cluster.push(j);
                        }
                    }
                }
            }
            // An opaque window cut into the underlying painting must stay
            // registered. The same applies to a path drawn in front of water.
            let rows = bottom - seed / pitch;
            if rows < 2 || reserved * 8 >= cursor || open * 3 > cursor * 2 {
                continue;
            }
            let gain = if rows > 24 || right - left > 36 {
                0.52_f32
            } else {
                0.95
            };
            let gain = gain.min(62. / (rows * STEP) as f32);
            for &i in &self.cluster {
                for j in [i, i + 1, i + pitch, i + pitch + 1] {
                    let h = ((bottom - j / pitch) * STEP) as f32 * gain;
                    let p = &mut self.points[j];
                    // Rigid supports avoid bumps even when a sign is full of
                    // small transparent holes or the wall is brightly tiled.
                    p.shape[1].height = p.shape[1].height.max(h);
                }
            }
        }
    }

    /// Propagate the light horizon along successive rows. This fills the
    /// entire footprint of spires and roofs, including gaps between vertices.
    pub(super) fn shadows(&mut self) {
        let stride = self.pitch;
        for (i, p) in self.points.iter().enumerate() {
            let horizon = if i >= stride {
                let prev = i - stride;
                let left = prev - usize::from(!prev.is_multiple_of(stride));
                self.hints[prev].value * 0.55 + self.hints[left].value * 0.45 - 2.85
            } else {
                0.
            };
            let mut z = p.shape[0].height;
            if self.hints[i].patch.coverage >= 4
                || (i % stride != 0 && self.hints[i - 1].patch.coverage >= 4)
            {
                z = z.max(p.shape[1].height);
            }
            self.hints[i].value = horizon.max(z).max(0.);
        }
        for (i, p) in self.points.iter_mut().enumerate() {
            let x = i % stride;
            let horizon = |j: usize| self.hints[j].value;
            let amount = if x > 0 && x + 1 < stride {
                (horizon(i - 1) + 2. * horizon(i) + horizon(i + 1)) * 0.25
            } else {
                horizon(i)
            };
            let receiver = p.shape[0].height.max(p.shape[1].height).max(0.);
            let occlusion = ((amount - receiver) * 15.).clamp(0., 255.) as u8;
            p.packed = p.shape.map(|s| s.pack(occlusion));
        }
    }
}

impl Shape {
    // Two signed displacements at 1/32 px and an 8-bit occlusion value.
    // Encode once per place, including the fractional rise of painted detail.
    fn pack(self, occlusion: u8) -> u32 {
        let z = ((self.height + 64.) * 32.).round().clamp(0., 8191.) as u32;
        let lift = ((self.offset + 16.) * 32.).round().clamp(0., 1023.) as u32;
        z | (lift << 13) | (u32::from(occlusion) << 24)
    }
}
