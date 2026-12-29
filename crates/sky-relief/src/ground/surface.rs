//! Derive independent supports from foreground coverage, never from colour.
use super::{Landscape, Patch, STEP, Shape, landmarks};

const MAX_RISE: f32 = 62.;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Site {
    #[default]
    Empty,
    Edge,
    Core,
    Assigned,
    Queued,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Hint {
    pub patch: Patch,
    site: Site,
    // Per-row rise during reconstruction, then the shadow accumulator.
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
        if self.has_front && self.supports() {
            self.outlines();
        }
    }

    fn supports(&mut self) -> bool {
        let pitch = self.pitch;
        let n = self.hints.len();
        // A core vertex lies inside a two-by-two block of at least half
        // covered patches. A diagonal contact or a thin line of grass cannot
        // join two trees here. Keep the original alpha for the draw pass.
        for i in 0..n - pitch - 1 {
            if self.hints[i].patch.coverage == 0 {
                continue;
            }
            for j in [i, i + 1, i + pitch, i + pitch + 1] {
                self.hints[j].site = Site::Edge;
            }
            // This patch is the last to touch its upper left corner. The
            // empty final column prevents any wrap to the preceding row.
            if i > pitch
                && [i - pitch - 1, i - pitch, i - 1, i]
                    .into_iter()
                    .all(|j| self.hints[j].patch.coverage >= 8)
            {
                self.hints[i].site = Site::Core;
            }
        }
        // One queue for all components, followed by their outer rings.
        // Core vertices always have four neighbours inside the padded grid.
        self.cluster.clear();
        let mut raised = false;
        for seed in 0..n {
            if self.hints[seed].site != Site::Core {
                continue;
            }
            let start = self.cluster.len();
            self.cluster.push(seed);
            self.hints[seed].site = Site::Assigned;
            let mut cursor = start;
            let mut left = pitch;
            let mut right = 0;
            let mut bottom = 0;
            let mut open = 0;
            let mut known = false;
            let mut reserved = 0;
            while let Some(&i) = self.cluster.get(cursor) {
                cursor += 1;
                let x = i % pitch;
                let y = i / pitch;
                left = left.min(x - 1);
                right = right.max(x + 1);
                bottom = bottom.max(y + 1);
                let patch = self.hints[i].patch;
                known |= patch.blocked.is_some();
                open += usize::from(patch.blocked == Some(false));
                reserved += usize::from(patch.reserved);
                for j in [i - 1, i + 1, i - pitch, i + pitch] {
                    if self.hints[j].site == Site::Core {
                        self.hints[j].site = Site::Assigned;
                        self.cluster.push(j);
                    }
                }
            }
            // Avoid lifting a screen-sized cutscene mask as a single prop.
            // Roads, cut-out windows and small trim also stay registered.
            let rows = bottom + 1 - seed / pitch;
            let count = cursor - start;
            let width = right - left;
            let sheet = !known
                && width * STEP >= 256
                && rows * STEP >= 192
                && count * STEP * STEP >= 256 * 192;
            if sheet || count < 16 || reserved * 8 >= count || open * 3 > count {
                // Keep this core in the queue with zero rise. Its boundary
                // must not be lifted by an adjacent object.
                continue;
            }
            // A broad island of ink without a collision hint may be a
            // ground effect. Keep it close to the receiver.
            let gain = if !known && width * 10 >= rows * 11 {
                0.12
            } else if rows > 24 || width > 36 {
                0.52
            } else {
                0.74
            };
            let rise = (STEP as f32 * gain).min(MAX_RISE / rows as f32);
            raised = true;
            for &i in &self.cluster[start..] {
                self.hints[i].value = rise;
                let z = &mut self.points[i].shape[1].height;
                *z = z.max((bottom - i / pitch) as f32 * rise);
            }
        }
        raised
    }

    fn outlines(&mut self) {
        let w = self.pitch;
        let n = self.points.len();
        self.cluster.retain(|&i| {
            [i - 1, i + 1, i - w, i + w]
                .iter()
                .any(|&j| self.hints[j].site == Site::Edge)
        });
        let mut start = 0;
        // Restore the contour and fine leaves from the nearest core. Never
        // extend a support along an arbitrarily long strand of thin ink.
        for _ in 0..4 {
            let end = self.cluster.len();
            for k in start..end {
                let i = self.cluster[k];
                let (x, y) = (i % w, i / w);
                let rise = self.hints[i].value;
                for v in y.saturating_sub(1)..=(y + 1).min(n / w - 1) {
                    let h = self.points[i].shape[1].height + (y as f32 - v as f32) * rise;
                    for u in x.saturating_sub(1)..=(x + 1).min(w - 1) {
                        let j = v * w + u;
                        if self.hints[j].site == Site::Edge {
                            self.hints[j].site = Site::Assigned;
                            self.hints[j].value = rise;
                            if rise > 0. {
                                let z = &mut self.points[j].shape[1].height;
                                *z = z.max(h.min(MAX_RISE));
                            }
                            self.cluster.push(j);
                        }
                    }
                }
            }
            start = end;
        }
        // Keep all four corners pinned over a hole in the receiving plane,
        // including small holes sharing an edge with a lifted silhouette.
        for i in 0..n - w - 1 {
            if self.hints[i].patch.reserved {
                for j in [i, i + 1, i + w, i + w + 1] {
                    self.points[j].shape[1] = self.points[j].shape[0];
                }
            }
        }
        self.limit_slopes();
    }

    // A tall crown touching a low root shares the vertex at the junction.
    // Limit the grade to one pixel per map pixel, only over active faces.
    // Heights only decrease and each site can enter the stack at most once
    // at a time. No correction can travel farther than MAX_RISE / STEP.
    fn limit_slopes(&mut self) {
        self.cluster.clear();
        let n = self.hints.len();
        for i in 0..n {
            if self.hints[i].site != Site::Empty && self.hints[i].site != Site::Queued {
                self.limit(i);
            }
        }
        while let Some(i) = self.cluster.pop() {
            self.hints[i].site = Site::Assigned;
            self.limit(i);
        }
    }

    fn limit(&mut self, i: usize) {
        let w = self.pitch;
        let bound = self.points[i].shape[1].height + STEP as f32;
        let x = i % w;
        let left = i - usize::from(x > 0);
        let right = i + usize::from(x + 1 < w);
        let above = if i < w { i } else { i - w };
        for j in [left, right, above, i + w] {
            if j < self.hints.len()
                && self.hints[j].site != Site::Empty
                && self.points[j].shape[1].height > bound
            {
                self.points[j].shape[1].height = bound;
                if self.hints[j].site != Site::Queued {
                    self.hints[j].site = Site::Queued;
                    self.cluster.push(j);
                }
            }
        }
    }

    /// Detached silhouettes cast onto a separate receiver. Continuous
    /// surfaces (including arenas) use their original light horizon.
    pub(super) fn shadows(&mut self) {
        if self.has_front
            && self
                .points
                .iter()
                .any(|p| p.shape[1].height > p.shape[0].height)
        {
            self.cast();
            return;
        }
        let stride = self.pitch;
        for (i, p) in self.points.iter().enumerate() {
            let horizon = if i >= stride {
                let prev = i - stride;
                let left = prev - usize::from(!prev.is_multiple_of(stride));
                self.hints[prev].value * 0.55 + self.hints[left].value * 0.45 - 2.85
            } else {
                0.
            };
            self.hints[i].value = horizon.max(p.shape[0].height).max(0.);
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

    fn cast(&mut self) {
        let w = self.pitch;
        let n = self.points.len();
        for hint in &mut self.hints {
            hint.value = 0.;
        }
        // Project patch centres onto the floor. The front projection moves
        // elevated ink along the camera ray by sqrt(11)/5 per unit rise,
        // before the light adds another 0.62 along the map's y axis.
        let height = |i: usize| self.points[i].shape[1].height - self.points[i].shape[0].height;
        for i in 0..n - w - 1 {
            let coverage = self.hints[i].patch.coverage;
            if coverage < 2 {
                continue;
            }
            let z = (height(i) + height(i + w + 1)) * 0.5;
            if z <= 0. {
                continue;
            }
            let x = (i % w) as f32 + 0.5 + 0.35 * z / STEP as f32;
            let y = (i / w) as f32 + 0.5 + 1.28 * z / STEP as f32;
            let (u, v) = (x.fract(), y.fract());
            let shade = (z * 4.5 + 6.).min(110.) * f32::from(coverage) / 16.;
            for (row, wy) in [(y as usize, 1. - v), (y as usize + 1, v)] {
                for (col, wx) in [(x as usize, 1. - u), (x as usize + 1, u)] {
                    if col < w && row < n / w {
                        self.hints[row * w + col].value += shade * wx * wy;
                    }
                }
            }
        }
        // Slide three taps in place. Limit overlap before filtering so a
        // compact shadow softens at its edges instead of saturating them.
        for row in self.hints.chunks_exact_mut(w) {
            let mut here = row[0].value.min(155.);
            let mut left = here;
            for x in 0..w {
                let right = row[(x + 1).min(w - 1)].value.min(155.);
                row[x].value = (left + 2. * here + right) * 0.25;
                left = here;
                here = right;
            }
        }
        for (i, p) in self.points.iter_mut().enumerate() {
            let at = |j: usize| self.hints[j].value;
            let above = if i < w { i } else { i - w };
            let below = if i + w >= n { i } else { i + w };
            let shade = (at(above) + 2. * at(i) + at(below)) * 0.25;
            let [floor, front] = p.shape;
            let contact = (1. - (front.height - floor.height) / 8.).clamp(0., 1.);
            p.packed = [floor.pack(shade as u8), front.pack((contact * shade) as u8)];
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
