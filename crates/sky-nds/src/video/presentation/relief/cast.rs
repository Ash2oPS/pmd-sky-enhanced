//! Match only independently identified, uniquely submitted body/shadow pairs
//! and floor objects. Final colour and coverage belong to scanout.
use crate::{
    video::{
        half,
        memory::{Memory, OBJ, OBJ_EXT},
    },
    world::dungeon::{Dungeon, Fragment},
};
use sky_relief::batch::Layer;

#[derive(Clone, Copy, Debug)]
pub(super) struct Stamp {
    pub layer: Layer,
    pub anchor: (i32, i32),
    pub id: u64,
    pub bounds: [i32; 4],
    pub lift: i32,
    pub marker: bool,
}
impl Stamp {
    pub fn new(layer: Layer, anchor: (i32, i32), id: u64) -> Self {
        Self {
            layer,
            anchor,
            id,
            bounds: [i32::MAX, i32::MAX, i32::MIN, i32::MIN],
            lift: 0,
            marker: false,
        }
    }
    pub fn visible(self) -> bool {
        self.bounds[0] < self.bounds[2] && self.bounds[1] < self.bounds[3]
    }
    pub fn add(&mut self, x: i32, y: i32) {
        let [a, b, c, d] = &mut self.bounds;
        *a = (*a).min(x);
        *b = (*b).min(y);
        *c = (*c).max(x + 1);
        *d = (*d).max(y + 1);
    }
}
pub(super) type Cast = [Option<Stamp>; 128];

fn unique(mut it: impl Iterator<Item = usize>) -> Option<usize> {
    let i = it.next()?;
    it.next().is_none().then_some(i)
}
fn same_frame(a: [u16; 3], b: [u16; 3]) -> bool {
    a[0] & !255 == b[0] & !255
        && a[1] & !511 == b[1] & !511
        && a[2] == b[2]
        && (a[0] & 255).abs_diff(b[0] & 255) <= 2
        && (a[1] & 511).abs_diff(b[1] & 511) <= 2
}

pub(super) fn identify(map: &Dungeon<'_>, memory: &Memory) -> Cast {
    let attrs: [[u16; 3]; 128] =
        std::array::from_fn(|i| std::array::from_fn(|n| half(&memory.oam, 8 * i + n * 2)));
    let mut set = [None; 128];
    let find = |f: Fragment| unique((0..128).filter(|&i| attrs[i] == f.attributes));
    map.edge_pairs(
        &attrs,
        |n| memory.byte(OBJ[0], n),
        |wide, n| {
            if wide {
                memory.half(OBJ_EXT[0], 2 * n)
            } else {
                memory.color(0, true, n)
            }
        },
        |body, shadow, side| {
            let (Some(b), Some(s)) = (find(body), find(shadow)) else {
                return;
            };
            let x = shadow.x
                + if shadow.attributes[0] >> 14 == 1 {
                    8
                } else {
                    4
                };
            let anchor = (x, shadow.y + 4);
            set[b] = Some(Stamp::new(Layer::Body, anchor, body.identity));
            set[s] = Some(Stamp::new(Layer::Shadow, anchor, shadow.identity));
            if let Some(i) = side.and_then(find) {
                set[i] = Some(Stamp::new(Layer::Body, anchor, body.identity))
            }
        },
    );
    // A walking pose may bob by two native pixels. Require both the unique
    // animation identity and its separately submitted contact at the exact
    // foot. Never choose a character by its colour or its nearest neighbour.
    let (cx, cy) = map.camera();
    for body in map.fragments() {
        let Some(b) = find(body).or_else(|| {
            let i = unique((0..128).filter(|&n| same_frame(body.attributes, attrs[n])))?;
            (map.fragments()
                .filter(|f| same_frame(f.attributes, attrs[i]))
                .count()
                == 1)
                .then_some(i)
        }) else {
            continue;
        };
        if set[b].is_some() {
            continue;
        }
        let id = (body.identity >> 46) as u16;
        let mut actors = map.actors().filter(|a| a.id == id && a.height == 0);
        let Some(actor) = actors.next() else { continue };
        if actors.next().is_some() {
            continue;
        }
        let (x, y) = (actor.x - cx, actor.y - cy);
        let Some(s) = unique((b + 1..128).filter(|&j| {
            let [a, b, c] = attrs[j];
            let dx = match (a & 0xff00, c) {
                (0x6000, 0x0dd5 | 0x0dd1) => 8,
                (0x2000, 0x0dd4 | 0x0dd0) => 4,
                _ => return false,
            };
            ((y - 4) & 255) == i32::from(a & 255) && ((x - dx) & 511) == i32::from(b)
        })) else {
            continue;
        };
        if set[s].is_some() {
            continue;
        }
        set[b] = Some(Stamp::new(Layer::Body, (x, y), body.identity));
        set[s] = Some(Stamp::new(Layer::Shadow, (x, y), body.identity));
    }
    for (i, &att) in attrs.iter().enumerate() {
        // The small downward pointer immediately precedes its subject.
        // Treat it as a rigid part of that card, without casting a shadow.
        if let [a, b, 0x3da8] = att
            && a & 0xff00 == 0x2000
            && b & 0xfe00 == 0x4000
            && set[i].is_none()
            && let Some(Some(s)) = set.get(i + 1)
            && s.layer == Layer::Body
            && ((s.anchor.0 - 9) & 511) == i32::from(b & 511)
            && ((s.anchor.1 - 31) & 255) == i32::from(a & 255)
        {
            set[i] = Some(Stamp { marker: true, ..*s });
            continue;
        }
        if set[i].is_none()
            && let Some(item) = map.floor_item(att)
        {
            set[i] = Some(Stamp::new(
                Layer::Item,
                (item.x + 8, item.y + 12),
                item.identity,
            ));
        }
    }
    set
}

/// Preserve a native pixel of clearance between adjacent, overlapping body
/// silhouettes. Both feet share the offset, including their separate shadows.
/// The nominal camera compresses the vertical grid by exactly one sixth.
pub(super) fn separate(set: &mut Cast) {
    let before = *set;
    for s in set
        .iter_mut()
        .flatten()
        .filter(|s| s.visible() && matches!(s.layer, Layer::Shadow | Layer::Body))
    {
        let (x, y) = s.anchor;
        let (mut lo, mut hi) = (y, y);
        for b in before
            .iter()
            .flatten()
            .filter(|b| b.visible() && b.layer == Layer::Body)
        {
            if x.abs_diff(b.anchor.0) < 12 && y.abs_diff(b.anchor.1) <= 24 {
                lo = lo.min(b.anchor.1);
                hi = hi.max(b.anchor.1);
            }
        }
        s.lift = ((2 * y - lo - hi) / 2).clamp(-12, 12);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vertical_clearance_tracks_feet_and_never_moves_items() {
        let mut set = [None; 128];
        for (slot, (layer, x, y)) in [
            (Layer::Body, 100, 92),
            (Layer::Shadow, 100, 92),
            (Layer::Body, 100, 116),
            (Layer::Shadow, 100, 116),
            (Layer::Item, 100, 92),
            (Layer::Body, 124, 116),
        ]
        .into_iter()
        .enumerate()
        {
            let mut s = Stamp::new(layer, (x, y), slot as u64);
            s.add(x, y - 2);
            set[slot] = Some(s);
        }
        separate(&mut set);
        for (slot, lift) in [-12, -12, 12, 12, 0, 0].into_iter().enumerate() {
            assert_eq!(set[slot].unwrap().lift, lift);
        }
    }
}
