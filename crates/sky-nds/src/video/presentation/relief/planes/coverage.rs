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
                .and_then(|j| j.strip)
                .is_some_and(|s| tag == s + 128);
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
        if !own && native != 0 {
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
        if let Some(i) = source.joined.and_then(|j| j.strip) {
            include(usize::from(i));
        }
        let mut result = Stamp::new(source.layer, pivot.unwrap_or_default(), source.id);
        result.marker = source.layer == Layer::Effect;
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
        if r - l > 32
            || b - t > 32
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
        let (u, v) = batch.extended_card(Card {
            layer: s.layer,
            anchor: s.anchor,
            previous,
            bounds: [l - x, t - y, r - x, b - y],
            lift: 0,
        })?;
        let atlas = batch.atlas_mut();
        for row in t..b {
            for col in l..r {
                let p = self.pixel(planes, list, col, row);
                if p == 0 {
                    continue;
                }
                atlas[(v + (row - t) as usize) * STRIDE + u + (col - l) as usize] = p;
                // Outlines and luminous impacts must never create a second
                // silhouette. The floor takes its occlusion from solid ink.
                if matches!(s.layer, Layer::Body | Layer::Item) && p >> 24 == 255 {
                    shadow.cast(atlas, col, row, y);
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
        let mut count = cast.iter().flatten().filter(|s| s.visible()).count();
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
            let next = count + usize::from(!cast[i].is_some_and(Stamp::visible));
            if next > CARDS {
                continue;
            }
            count = next;
            if let Some(group) = source.joined {
                for part in [Some(group.base), group.strip].into_iter().flatten() {
                    let k = usize::from(part);
                    count -= usize::from(cast[k].take().is_some_and(Stamp::visible));
                    selected[k] = None;
                    consumed[k] = true;
                }
            }
            cast[i] = Some(stamp);
            selected[i] = Some(candidate);
        }
        selected
    }
}

#[cfg(test)]
mod tests;
