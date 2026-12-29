//! Combine only this step's qualified exterior with the current native
//! ownership plane. A whole silhouette replaces its constituent slots at
//! once. The normal native path remains available on any failed preflight.
use super::{ALPHA, Batch, Card, Cast, Layer, Planes, STRIDE, Shadow, Stamp};
use crate::video::presentation::{DisplayList, sprites::ink::Ink};
use sky_relief::batch::{CARDS, HEIGHT, LEFT, TOP, WIDTH};

#[derive(Clone, Copy)]
pub(in super::super) struct Coverage {
    source: Ink,
    owner: u8,
}

// On split axes, reserve the two outer texels for the shader's rim probe.
fn tile_size(span: i32) -> i32 {
    if span > 32 { 30 } else { 32 }
}

fn cards([l, t, r, b]: [i32; 4]) -> usize {
    let count = |n: i32| (n as usize).div_ceil(tile_size(n) as usize);
    count(r - l) * count(b - t)
}

impl Coverage {
    fn pixel(self, planes: &Planes, list: &DisplayList, x: i32, y: i32) -> u32 {
        let source = self.source;
        if !(0..256).contains(&x) || !(0..192).contains(&y) {
            return source.pixel(list, x, y);
        }
        let i = (256 * y + x) as usize;
        let native = planes.scene[i];
        let tag = (native >> 24) as u8;
        let own = tag == self.owner
            || source
                .joined
                .is_some_and(|j| j.strips.into_iter().flatten().any(|s| tag == s + 128));
        if own && planes.shaded(i) {
            let alpha = if source.layer == Layer::Body {
                super::DIMMED
            } else {
                ALPHA
            };
            return (native & super::RGB) | alpha;
        }
        if own && !source.substitute {
            return native | ALPHA;
        }
        // The contact disk is retired with this body. It may receive new
        // ink, but must never contribute its old colour to the silhouette.
        let disk = source.joined.is_some_and(|j| tag == j.base + 128);
        if !own && !disk && native != 0 {
            return 0;
        }
        let p = source.pixel(list, x, y);
        if source.substitute || p >> 24 == 166 {
            p
        } else {
            0
        }
    }

    fn measure(self, planes: &Planes, list: &DisplayList, cast: &Cast) -> Option<Stamp> {
        let slot = usize::from(self.owner - 128);
        let source = self.source;
        let old = cast[slot];
        let pivot = source
            .pivot
            .or_else(|| old.filter(|s| s.id != u64::MAX).map(|s| s.anchor));
        let [mut x, mut y, mut r, mut b] = source.bounds;
        let mut include = |slot: usize| {
            if let Some(s) = cast[slot].filter(|s| s.visible()) {
                x = x.min(s.bounds[0]);
                y = y.min(s.bounds[1]);
                r = r.max(s.bounds[2]);
                b = b.max(s.bounds[3]);
            }
        };
        include(slot);
        if let Some(group) = source.joined {
            for i in group.strips.into_iter().flatten() {
                include(usize::from(i));
            }
        }
        let mut result = Stamp::new(source.layer, pivot.unwrap_or_default(), source.id);
        result.marker =
            source.layer == Layer::Effect || (source.layer == Layer::Body && pivot.is_none());
        for row in y..b {
            for col in x..r {
                if self.pixel(planes, list, col, row) != 0 {
                    result.add(col, row);
                }
            }
        }
        if !result.visible() {
            return None;
        }
        let [l, t, r, b] = result.bounds;
        if pivot.is_none() {
            result.anchor = ((l + r) / 2, b - 2);
        }
        let (ax, ay) = result.anchor;
        // Preflight before suppressing the corresponding ground marker.
        if ((r - l > 32 || b - t > 32) && (source.pivot.is_none() || source.layer != Layer::Body))
            || !(-(LEFT as i32)..(WIDTH - LEFT) as i32).contains(&ax)
            || !(-(TOP as i32)..(HEIGHT - TOP) as i32).contains(&ay)
            || [l - ax, t - ay, r - ax, b - ay]
                .iter()
                .any(|a| a.unsigned_abs() > 64)
        {
            return None;
        }
        Some(result)
    }

    pub(in super::super) fn emit(
        self,
        planes: &Planes,
        list: &DisplayList,
        batch: &mut Batch,
        s: Stamp,
        previous: (i32, i32),
        shadow: Shadow,
    ) -> Option<()> {
        let [l, t, r, b] = s.bounds;
        let (x, y) = s.anchor;
        let (w, h) = (tile_size(r - l), tile_size(b - t));
        for top in (t..b).step_by(h as usize) {
            for left in (l..r).step_by(w as usize) {
                let right = (left + w).min(r);
                let bottom = (top + h).min(b);
                let card = Card {
                    layer: s.layer,
                    anchor: s.anchor,
                    previous,
                    bounds: [left - x, top - y, right - x, bottom - y],
                    lift: 0,
                };
                let (u, v) = batch.bordered_card(card, [w < 32, h < 32])?;
                let atlas = batch.atlas_mut();
                for row in (top - 1).max(t)..(bottom + 1).min(b) {
                    let at = (v as i32 + row - top) as usize * STRIDE;
                    for col in (left - 1).max(l)..(right + 1).min(r) {
                        let p = self.pixel(planes, list, col, row);
                        atlas[at + (u as i32 + col - left) as usize] = p;
                        if !s.marker
                            && matches!(s.layer, Layer::Body | Layer::Item)
                            && p >> 24 == 255
                            && (left..right).contains(&col)
                            && (top..bottom).contains(&row)
                        {
                            shadow.cast(atlas, col, row, y);
                        }
                    }
                }
            }
        }
        Some(())
    }
}

impl Planes {
    pub(in super::super) fn extend(
        &self,
        list: &DisplayList,
        cast: &mut Cast,
    ) -> [Option<Coverage>; 128] {
        let mut selected = [None; 128];
        let mut consumed = [false; 128];
        let mut cost = cast
            .each_ref()
            .map(|s| usize::from(s.is_some_and(Stamp::visible)));
        let mut count = cost.iter().sum::<usize>();
        if count > CARDS {
            return selected;
        }
        for (i, piece) in list.current.iter().enumerate() {
            // A strip or disk may also have an independent exterior
            // witness in a later slot. Ownership has already transferred.
            if consumed[i] {
                continue;
            }
            let Some(source) = piece.relief_ink(list) else {
                continue;
            };
            let candidate = Coverage {
                source,
                owner: i as u8 + 128,
            };
            let Some(stamp) = candidate.measure(self, list, cast) else {
                continue;
            };
            let parts = source.joined.map_or([None; 5], |g| {
                let [a, b, c, d] = g.strips;
                [Some(g.base), a, b, c, d]
            });
            let retired = parts.into_iter().flatten().map(usize::from);
            if parts
                .iter()
                .enumerate()
                .any(|(i, p)| p.is_some() && parts[..i].contains(p))
                || retired.clone().any(|k| k == i || consumed[k])
            {
                continue;
            }
            let needed = cards(stamp.bounds);
            let next = count - cost[i] - retired.clone().map(|k| cost[k]).sum::<usize>() + needed;
            if next > CARDS {
                continue;
            }
            count = next;
            for k in retired {
                cost[k] = 0;
                cast[k] = None;
                selected[k] = None;
                consumed[k] = true;
            }
            cost[i] = needed;
            cast[i] = Some(stamp);
            selected[i] = Some(candidate);
        }
        selected
    }
}

#[cfg(test)]
mod tests;
