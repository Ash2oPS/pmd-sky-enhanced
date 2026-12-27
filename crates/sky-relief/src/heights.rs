//! Exact vertical wall ramps. Only public geometry enters this stage.
//! A run can share its initial height even when the visible inks differ.
use super::{Field, LIMIT, NORTH, SIDE, Sample, Surface};

const MAX_STRIDE: usize = LIMIT + 2 * SIDE;
const OPEN: i16 = i16::MAX;

impl Field {
    pub(super) fn heights(&mut self, data: &[Sample], stride: usize, top: usize, rows: usize) {
        // Two columns can share a ramp if their wall predicates agree on every
        // row. Include the margins so even an off-screen break splits a run.
        let mut split = [false; MAX_STRIDE];
        for line in data.chunks_exact(stride) {
            for ((p, q), mark) in line[1..].iter().zip(line).zip(&mut split[1..stride]) {
                *mark |= (p.surface == Surface::Wall) != (q.surface == Surface::Wall);
            }
        }
        let mut cuts = [0usize; MAX_STRIDE + 1];
        let mut count = 1;
        for (x, &mark) in split[..stride].iter().enumerate() {
            if mark {
                cuts[count] = x;
                count += 1;
            }
        }
        cuts[count] = stride;
        let cuts = &cuts[..=count];

        // Only a preceding lane can be occluded at zero camera bearing.
        // A lateral path is not a height constraint on the adjacent wall.
        let mut distance = [NORTH as u8; MAX_STRIDE];
        self.relief.resize(rows * stride, OPEN);
        for (y, line) in data.chunks_exact(stride).enumerate() {
            for (d, span) in distance.iter_mut().zip(cuts.windows(2)) {
                let (start, end) = (span[0], span[1]);
                *d = if line[start].surface == Surface::Wall {
                    d.saturating_add(1)
                } else {
                    0
                };
                if y >= top {
                    let h = if *d == 0 {
                        OPEN
                    } else {
                        Surface::Wall.level(*d - 1)
                    };
                    let at = (y - top) * stride;
                    self.relief[at + start..at + end].fill(h);
                }
            }
        }

        for line in self.relief.chunks_exact_mut(stride) {
            // A forward ramp can only start at a run boundary. It stops
            // when the original constant height is low enough.
            for span in cuts.windows(2).skip(1) {
                let (start, end) = (span[0], span[1]);
                let left = line[start - 1];
                constrain(left, line[start..end].iter_mut());
            }
            // Each run is now nondecreasing. In reverse it is safe to
            // stop at the first unchanged pixel, including a non-wall.
            for span in cuts.windows(2).rev().skip(1) {
                let (start, end) = (span[0], span[1]);
                let right = line[end];
                constrain(right, line[start..end].iter_mut().rev());
            }
        }
        // The last sweep is ordered by row. Columns within a row are independent.
        for y in (0..rows - 1).rev() {
            let (above, below) = self.relief.split_at_mut((y + 1) * stride);
            for (p, next) in above[y * stride..].iter_mut().zip(&below[..stride]) {
                if *p != OPEN {
                    *p = (*p).min(next.saturating_add(14));
                }
            }
        }
    }
}

#[inline]
fn constrain<'a>(mut limit: i16, pixels: impl Iterator<Item = &'a mut i16>) {
    for h in pixels {
        limit = limit.saturating_add(26);
        if *h == OPEN || *h <= limit {
            break;
        }
        *h = limit;
    }
}
