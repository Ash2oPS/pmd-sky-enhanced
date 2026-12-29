//! Two allies can exchange adjacent cells and share a shadow position for
//! one interval. The two physical disks are indistinguishable. Submit the
//! leader first, but the hardware tags alone decide which disk has pixels.
use super::super::{Live, Queue, cell, colors};
use super::{Dungeon, ENTITIES, ENTITY_SIZE, Fragment, Group, Subject, point, shadow, word};

impl Dungeon<'_> {
    pub(in super::super) fn crossing(
        &self,
        live: &Live<'_>,
        byte: &impl Fn(usize) -> u8,
        color: &impl Fn(bool, usize) -> u16,
    ) -> Option<(Fragment, Fragment)> {
        if self.sprinting() || self.scene.targeting() || live.queue != Queue::Normal {
            return None;
        }
        let d = self.scene.data;
        let from = point(d, ENTITIES + 8);
        let to = point(d, ENTITIES + 4);
        cell(from)?;
        cell(to)?;
        let direction = match (to.0 - from.0, to.1 - from.1) {
            (-1, 0) => 6,
            (0, -1) => 4,
            (1, 0) => 2,
            (0, 1) => 0,
            _ => return None,
        };
        let mut partners = (1..4).filter(|i| {
            let e = ENTITIES + i * ENTITY_SIZE;
            word(d, e) == 1 && point(d, e + 4) == from && point(d, e + 8) == to
        });
        let ally = partners.next()?;
        if partners.next().is_some() {
            return None;
        }
        let anchor = (12 * (from.0 + to.0) + 12, 12 * (from.1 + to.1) + 16);
        if (anchor.0 - self.origin.0, anchor.1 - self.origin.1) != (128, 108) {
            return None;
        }
        let check = |i: usize, dir: u8| {
            let e = ENTITIES + i * ENTITY_SIZE;
            let actor = self.candidate(i)?;
            let c = actor.control;
            if !self.grounded(i)
                || actor.actor.direction != dir
                || word(c, 0) != 0x0231_8000
                || word(c, 0x20) != 0
                || word(c, 0x24) != 0
                || word(d, e + 12) != (anchor.0 as u32) << 8
                || word(d, e + 16) != (anchor.1 as u32) << 8
            {
                return None;
            }
            let p = actor.pose(self.ram)?;
            let source = Subject::read(self, p.body)?;
            if source.animation != 0
                || source.member != Some(i as u8)
                || source.leader != (i == 0)
                || source.size != 1
            {
                return None;
            }
            let ground = shadow(&actor, p.body, 1, true);
            let pair = Group {
                body: p.body,
                ground,
                strip: None,
            };
            if !self.native_body(&source, pair, (p.width, p.height), live)
                || live
                    .submitted
                    .iter()
                    .filter(|a| **a == ground.attributes)
                    .count()
                    != 2
            {
                return None;
            }
            // Opposite walks need not share an animation phase. Prove
            // each uploaded frame with its own clock, texture and offset.
            self.motion(p.body, ground, None, byte)?;
            colors(self.ram, c, color)?;
            Some(pair)
        };
        let a = check(0, direction)?;
        let b = check(ally, direction ^ 4)?;
        let distance = (a.body.attributes[2] & 1023).abs_diff(b.body.attributes[2] & 1023);
        (a.ground.attributes == b.ground.attributes
            && distance >= 8
            && a.body.identity != b.body.identity)
            .then_some((b.body, b.ground))
    }
}
