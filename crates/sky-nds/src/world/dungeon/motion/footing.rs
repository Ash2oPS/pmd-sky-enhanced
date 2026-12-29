//! An attachment can be unique even when several animation steps use the
//! very same artwork. This observation never grants a replacement frame.
#[path = "impact.rs"]
mod impact;
#[path = "run.rs"]
mod run;
use super::super::{CAMERA, sprint::stride};
use super::{Dungeon, Fragment, Group, Motion, Sequence, Subject, half, point, shadow, shifted};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Footing {
    pub id: u64,
    pub kind: u16,
    pub member: Option<u8>,
    pub leader: bool,
    pub x: i32,
    pub y: i32,
}

impl Motion {
    pub(crate) fn footing(self) -> Footing {
        Footing {
            id: self.id,
            kind: self.kind,
            member: self.member,
            leader: self.leader,
            x: self.x,
            y: self.y,
        }
    }
}

impl Dungeon<'_> {
    /// Only for an already admitted edge_pairs group from this same scanout.
    /// No time, action or direction is inferred. A hidden or unpaired disk
    /// must never be added by a caller on the strength of this result.
    pub(crate) fn footing(
        &self,
        body: Fragment,
        ground: Fragment,
        strip: Option<Fragment>,
        byte: impl Fn(usize) -> u8,
    ) -> Option<Footing> {
        let group = Group {
            body,
            ground,
            strip,
        };
        let source = Subject::read(self, body)?;
        if source.animation == 2 && strip.is_some() {
            return self.packed_footing(&source, group, &byte);
        }
        // A partner’s level-up can advance the idle control before the
        // physical camera moves. Test the group against that control, but
        // always keep its verified *displayed* contact for the projection.
        if self.scene.partner_dialogue() && source.animation == 7 && strip.is_none() {
            let origin = point(self.scene.data, CAMERA + 8);
            let offset = point(source.actor.control, 0x1c);
            if origin != self.origin
                && offset
                    == (
                        source.actor.actor.x - origin.0,
                        source.actor.actor.y - origin.1,
                    )
            {
                let (dx, dy) = (self.origin.0 - origin.0, self.origin.1 - origin.1);
                let logical = Group {
                    body: shifted(body, dx, dy),
                    ground: shifted(ground, dx, dy),
                    strip: None,
                };
                let mut foot = self.verified_footing(logical, &source, &byte)?;
                (foot.x, foot.y) = group.foot()?;
                return Some(foot);
            }
        }
        self.verified_footing(group, &source, &byte).or_else(|| {
            let (old, foot) = self.idle_before_hit(&source, &byte)?;
            (strip.is_none() && old.body == body && old.ground == ground).then_some(foot)
        })
    }

    pub(super) fn verified_footing(
        &self,
        group: Group,
        source: &Subject<'_>,
        byte: &impl Fn(usize) -> u8,
    ) -> Option<Footing> {
        self.verify_attachment(group, source, source.animation, byte)
    }

    fn verify_attachment(
        &self,
        group: Group,
        source: &Subject<'_>,
        animation: u8,
        byte: &impl Fn(usize) -> u8,
    ) -> Option<Footing> {
        let Group {
            body,
            ground,
            strip,
        } = group;
        let (x, y) = group.foot()?;
        let c = source.actor.control;
        let pending = self.pending_scroll();
        let now = point(self.scene.data, CAMERA + 8);
        let scroll = (now.0 - self.origin.0, now.1 - self.origin.1);
        let (ax, ay) = point(c, 0x20);
        let (sx, sy) = point(c, 0x24);
        let bx = i32::from(i16::try_from(body.x).ok()?);
        let by = i32::from(i16::try_from(body.y).ok()?);
        let anchor = shadow(&source.actor, body, source.size, source.member.is_some());
        // Only prior walk or idle frames are candidates. A hit can have
        // started in RAM while the old walk remains on the hardware.
        let prior = if pending {
            self.prior_anchor(source)
        } else {
            None
        };
        let groups = if pending {
            if prior.is_none() && !matches!(source.animation, 0 | 7) {
                return None;
            }
            &[0, 7][..]
        } else {
            core::slice::from_ref(&animation)
        };
        let directions = if pending {
            0..8
        } else {
            source.direction..source.direction + 1
        };
        let mut proven = false;
        for &animation in groups {
            for direction in directions.clone() {
                let seq = Sequence::read(self.ram, source.header, animation, direction)?;
                for step in seq.steps {
                    let Some(p) = source.first_part(self.ram, usize::from(half(step, 2))) else {
                        continue;
                    };
                    if p.body.identity != body.identity || p.split() != strip.is_some() {
                        continue;
                    }
                    // Derive the disk from the body alone, before comparing
                    // against the candidate disk supplied by edge_pairs.
                    let (ox, oy) = point(step, 4);
                    let (gx, gy) = point(step, 8);
                    let (dx, dy) = (bx - p.body.x + ax - ox, by - p.body.y + ay - oy);
                    let reachable = if let Some((x, y)) = prior {
                        let (cx, cy) = point(c, 0x1c);
                        run::residual((cx + dx - x, cy + dy - y))
                    } else if pending {
                        stride((dx, dy), scroll)
                    } else {
                        (dx, dy) == (0, 0)
                    };
                    if !reachable {
                        continue;
                    }
                    let candidate = shifted(anchor, dx + gx - sx, dy + gy - sy);
                    if proven && candidate == ground {
                        continue;
                    }
                    let test = Group {
                        ground: candidate,
                        ..group
                    };
                    if test
                        .confirms(self.ram, source, step, pending, byte)
                        .is_some()
                    {
                        // Even a second *possible* attachment invalidates
                        // this reading, whether or not its disk was submitted.
                        if candidate != ground {
                            return None;
                        }
                        proven = true;
                    }
                }
            }
        }
        proven.then_some(Footing {
            id: body.identity,
            kind: source.actor.actor.kind,
            member: source.member,
            leader: source.leader,
            x,
            y,
        })
    }
}
