//! Borrow the verified 2D submission for the perspective renderer. There
//! are no pointers into guest memory and no retained pixels from a prior step.
use super::{DisplayList, Piece, Pose, effects};
use sky_relief::batch::Layer;

#[derive(Clone, Copy)]
pub(in super::super) struct Joined {
    pub base: u8,
    pub strips: [Option<u8>; 4],
}

#[derive(Clone, Copy)]
pub(in super::super) struct Ink {
    pub id: u64,
    pub layer: Layer,
    pub joined: Option<Joined>,
    pub pivot: Option<(i32, i32)>,
    pub substitute: bool,
    pub bounds: [i32; 4],
    src: (usize, usize),
}

impl Ink {
    #[inline]
    pub fn pixel(self, list: &DisplayList, x: i32, y: i32) -> u32 {
        let [l, t, r, b] = self.bounds;
        if x < l || y < t || x >= r || y >= b {
            return 0;
        }
        let (u, v) = self.src;
        list.pixels[(v + (y - t) as usize) * list.width + u + (x - l) as usize]
    }
}

fn center(p: Pose) -> (i32, i32) {
    (p.x + p.w / 2, p.y + p.h / 2)
}

impl Piece {
    pub(in super::super) fn impact(self) -> bool {
        self.visible
            && self.extra
            && self
                .pose
                .is_some_and(|p| effects::impact_center(p.id).is_some())
    }

    pub(in super::super) fn relief_ink(self, list: &DisplayList) -> Option<Ink> {
        if !self.visible || (!self.extra && self.joined.is_none() && self.patch.is_none()) {
            return None;
        }
        let p = self.pose?;
        let (layer, pivot) = match p.id >> 62 {
            0 => (Layer::Effect, Some(effects::impact_center(p.id)?)),
            1 => (Layer::Item, Some((p.x + 8, p.y + 12))),
            2 => {
                let ground = if let Some(join) = self.joined {
                    list.current[usize::from(join.base)].pose
                } else {
                    list.current
                        .iter()
                        .filter_map(|s| s.pose)
                        .find(|q| q.id == p.id | (1 << 62))
                };
                (Layer::Body, ground.map(center))
            }
            // The perspective renderer projects the silhouette onto the
            // floor itself. Never transfer an already projected 2D patch.
            _ if self.patch.is_none() => (Layer::Shadow, Some(center(p))),
            _ => return None,
        };
        let (src, bounds) = self
            .patch
            .map_or((self.src, [p.x, p.y, p.x + p.w, p.y + p.h]), |r| {
                (
                    (r.u as usize, r.v as usize),
                    [r.x, r.y, r.x + r.w, r.y + r.h],
                )
            });
        Some(Ink {
            id: p.id,
            layer,
            pivot,
            joined: self.joined,
            src,
            bounds,
            substitute: self.anchor.is_some(),
        })
    }
}

#[cfg(test)]
impl Piece {
    pub(in super::super) fn example(id: u64, bounds: [i32; 4], joined: Option<Joined>) -> Self {
        let [x, y, w, h] = bounds;
        Self {
            pose: Some(Pose {
                id,
                x,
                y,
                w,
                h,
                priority: 3,
            }),
            joined,
            visible: true,
            extra: true,
            ..Default::default()
        }
    }
}
