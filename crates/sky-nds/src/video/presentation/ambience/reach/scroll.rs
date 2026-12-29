//! Reuse an exact field while a moving crop loses and gains borders.
use super::{
    BASIN, BORDER, EDGE, EDGE_MASK, EDGE_RADIUS, FAR, GROUND, HEIGHT, HIDDEN, Line, MASK, MAX,
    OTHER, STRIDE, WET, WET_MASK, WIDTH, encode, envelope, target,
};

// A row or column facing the retained image. Distance to the departing
// line is monotonically less competitive as we move into that image.
pub(super) struct Side {
    start: i32, // first sample of new boundary
    step: i32,  // increasing position along boundary
    inc: i32,   // next line towards centre
    len: usize, // number of pixels per line
}
impl Side {
    // Shrink the cached frame to the shared rectangle before looking
    // up its texels. Grow the new frame in reverse order so a diagonal
    // motion sees each corner exactly once.
    pub(super) fn adjust<const ADD: bool>(
        dst: &mut [u32],
        delta: (i32, i32),
        scratch: &mut [Line],
    ) {
        let (dx, dy) = delta;
        let s = (if ADD { STRIDE } else { WIDTH }) as i32;
        let x = dx.unsigned_abs() as usize;
        let mut h = Side {
            start: if dx > 0 { WIDTH as i32 - 1 } else { 0 },
            step: s,
            inc: -dx.signum(),
            len: HEIGHT,
        };
        let mut v = Side {
            start: (if dy > 0 { s * (HEIGHT as i32 - 1) } else { 0 }) + (-dx).max(0),
            step: 1,
            inc: -dy.signum() * s,
            len: WIDTH - x,
        };
        let mut update = |side: &mut Side, n: i32| {
            for j in 0..n.abs() {
                let pos = side.start;
                side.start += (if ADD { n.abs() - 1 - j } else { j }) * side.inc;
                side.update::<GROUND, ADD>(dst, scratch);
                side.update::<OTHER, ADD>(dst, scratch);
                side.update::<BASIN, ADD>(dst, scratch);
                if ADD {
                    side.entered(dst);
                }
                side.start = pos;
            }
        };
        if ADD {
            update(&mut v, dy);
            update(&mut h, dx);
        } else {
            update(&mut h, dx);
            update(&mut v, dy);
        }
    }
    // The overlap is at least HEIGHT - MAX_SCROLL on either axis and updates
    // need at most twice the influence radius. No wrap at a row edge.
    fn at(&self, i: usize, v: usize) -> usize {
        (self.start + self.step * i as i32 + self.inc * v as i32) as usize
    }
    // Distance along a single line by two scans, clipped at MAX.
    fn targets<const KIND: u8>(&self, meta: &[u32], v: usize, out: &mut Line) {
        let mut nearest = MAX;
        for (i, d) in out[..self.len].iter_mut().enumerate() {
            let w = meta[self.at(i, v)];
            nearest = if target::<KIND>(w) {
                0
            } else {
                (nearest + 1).min(MAX)
            };
            *d = nearest;
        }
        nearest = MAX;
        for x in out[..self.len].iter_mut().rev() {
            nearest = (*x).min(nearest + 1);
            *x = nearest;
        }
    }
    // Only the entering line needs a fresh projection. Its normal
    // distances can be collected in one read of the boundary band.
    fn entered(&self, meta: &mut [u32]) {
        let mut ground = [MAX; WIDTH];
        let mut other = [MAX; WIDTH];
        let mut basin = [MAX; WIDTH];
        for v in (0..MAX as usize).rev() {
            for i in 0..self.len {
                let w = meta[self.at(i, v)];
                if target::<GROUND>(w) {
                    ground[i] = v as u8;
                }
                if target::<OTHER>(w) {
                    other[i] = v as u8;
                }
                if target::<BASIN>(w) {
                    basin[i] = v as u8;
                }
            }
        }
        let floor = envelope::<EDGE_RADIUS, WIDTH>(&ground);
        let opposite = envelope::<EDGE_RADIUS, WIDTH>(&other);
        let liquid = envelope::<BORDER, WIDTH>(&basin);
        for i in 0..self.len {
            let w = &mut meta[self.at(i, 0)];
            let d = if target::<GROUND>(*w) {
                opposite[i]
            } else {
                floor[i]
            };
            *w = (*w & !MASK)
                | if *w & HIDDEN == 0 {
                    ((EDGE[d as usize] as u32) << 11) | ((WET[liquid[i] as usize] as u32) << 17)
                } else {
                    0
                };
        }
    }
    fn update<const KIND: u8, const ENTER: bool>(&self, meta: &mut [u32], values: &mut [Line]) {
        let mut outer = [MAX; WIDTH];
        let mut inner = [MAX; WIDTH];
        self.targets::<KIND>(meta, 0, &mut outer);
        self.targets::<KIND>(meta, 1, &mut inner);
        let r = if KIND == BASIN { BORDER } else { EDGE_RADIUS };
        let m = if KIND == BASIN { WET_MASK } else { EDGE_MASK };
        let mut closest = [MAX; WIDTH];
        let mut last = 0;
        for i in 0..self.len {
            // The inner line alone may beat the outer one everywhere.
            if outer[i] >= inner[i] || outer[i] as usize > r {
                continue;
            }
            let dx = outer[i] as usize;

            for v in 1..=r {
                let n = self.at(i, v);
                let w = meta[n];
                if target::<KIND>(w) {
                    break;
                }
                if w & HIDDEN != 0 {
                    continue;
                }
                let dist = dx * dx + v * v;
                if dist >= FAR as usize {
                    break;
                }
                let val = encode::<KIND>(dist);
                // A strictly closer retained site wins for all larger v.
                // Quantized ties must be recomputed on withdrawal.
                if (KIND == BASIN && ((w & m) < val || val == m))
                    || (KIND != BASIN && ((w & m) > val || val == 0))
                {
                    break;
                }
                if ENTER {
                    meta[n] = (w & !m) | val;
                } else if w & m == val {
                    while last < r + v {
                        self.targets::<KIND>(meta, last + 1, &mut values[last]);
                        for (a, &b) in closest.iter_mut().zip(&values[last]) {
                            *a = (*a).min(b);
                        }
                        last += 1;
                    }
                    let mut best = FAR as usize;
                    // Dropping a long straight shore often leaves no other
                    // source at all in the entire band.
                    if closest[i] as usize <= r {
                        for (k, line) in values[..r + v].iter().enumerate() {
                            let y = k.abs_diff(v - 1);
                            let x = line[i] as usize;
                            best = best.min(x * x + y * y);
                        }
                    }
                    meta[n] = (w & !m) | encode::<KIND>(best);
                }
            }
        }
    }
}
