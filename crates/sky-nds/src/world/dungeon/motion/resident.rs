//! An old pair is eligible only inside the original panel. There is no
//! temporal cache. Both commands, their pixels and the animation step are
//! checked in the current display interval.
use super::super::{Live, Queue};
use super::{
    COUNT, Dungeon, ENTITIES, ENTITY_SIZE, Fragment, Group, Sequence, Subject, half, point, shadow,
    shifted, word,
};

impl Dungeon<'_> {
    pub(in super::super) fn resident_pair(
        &self,
        body: Fragment,
        live: &Live<'_>,
        byte: &impl Fn(usize) -> u8,
    ) -> Option<(Fragment, Fragment)> {
        let source = Subject::read(self, body)?;
        self.resident(&source, live, byte).or_else(|| {
            let (group, _) = self.idle_transition(&source, live, byte)?;
            Some((group.body, group.ground))
        })
    }

    pub(super) fn resident(
        &self,
        source: &Subject<'_>,
        live: &Live<'_>,
        byte: &impl Fn(usize) -> u8,
    ) -> Option<(Fragment, Fragment)> {
        if self.pending_scroll() || !source.actor.discovered {
            return None;
        }
        let c = source.actor.control;
        let seq = Sequence::read(self.ram, source.header, source.animation, source.direction)?;
        let p = source.first_part(self.ram, usize::from(half(c, 0x3c)))?;
        if p.split() {
            return None;
        }
        let ground = shadow(&source.actor, p.body, source.size, source.member.is_some());
        let (ax, ay) = point(c, 0x20);
        let (sx, sy) = point(c, 0x24);
        let mut selected = None;
        for (i, _) in seq.uploaded(c)? {
            let step = &seq.steps[i];
            let (ox, oy) = point(step, 4);
            let (gx, gy) = point(step, 8);
            let pair = Group {
                body: shifted(p.body, ox - ax, oy - ay),
                ground: shifted(ground, gx - sx, gy - sy),
                strip: None,
            };
            if self.native_pair(source, pair, (p.width, p.height), live)
                && (live.queue != Queue::Partial || live.queue_slots(pair).is_some())
                && pair.confirms(self.ram, source, step, false, byte).is_some()
                && selected.replace((pair.body, pair.ground)).is_some()
            {
                return None;
            }
        }
        selected
    }

    pub(super) fn native_pair(
        &self,
        source: &Subject<'_>,
        pair: Group,
        size: (i32, i32),
        live: &Live<'_>,
    ) -> bool {
        live.submitted(pair.ground) == Some(true) && self.native_body(source, pair, size, live)
    }

    pub(super) fn native_body(
        &self,
        source: &Subject<'_>,
        pair: Group,
        size: (i32, i32),
        live: &Live<'_>,
    ) -> bool {
        let Group { body, ground, .. } = pair;
        let (w, h) = size;
        let disk = if source.size == 0 { 8 } else { 16 };
        let wide = source.member.is_some() && !matches!(source.animation, 1 | 2 | 4);
        // A short, horizontal ally can use a single 32×16 idle cell on
        // the targeting grid. Both the ground and the complete live body
        // still have to be present in their native hardware slots.
        let horizontal = size == (32, 16)
            && self.scene.targeting()
            && source.member.is_some()
            && source.animation == 7
            && pair.strip.is_none()
            && body.attributes[0] & 0xff00 == 0x6000
            && body.attributes[1] & 0xe000 == 0x8000
            && body.attributes[2] & 0x0c00 == 0x0800;
        if !(matches!(size, (16 | 32, 32)) || horizontal)
            || body.attributes[0] & 0x3f00 != if wide { 0x2000 } else { 0 }
            || body.x < 0
            || body.y < 0
            || body.x + w > 256
            || body.y + h > 192
            || ground.x < 0
            || ground.y < 0
            || ground.x + disk > 256
            || ground.y + 8 > 192
            || live.submitted(body) != Some(true)
        {
            return false;
        }
        let d = self.scene.data;
        let tile = body.attributes[2] & 1023;
        if (0..COUNT).any(|j| {
            let e = ENTITIES + j * ENTITY_SIZE;
            word(d, e) == 1
                && half(d, e + 0x26) != source.actor.actor.id
                && half(d, e + 0x2c + 0x32) == tile
        }) || live
            .submitted
            .iter()
            .filter(|a| a[2] & 1023 == tile)
            .count()
            != 1
        {
            return false;
        }
        live.hardware_slots(pair).is_some()
    }
}

impl Live<'_> {
    fn hardware_slots(&self, pair: Group) -> Option<(usize, usize)> {
        let find = |p: Fragment| self.submitted.iter().position(|a| *a == p.attributes);
        let first = find(pair.body)?;
        let second = find(pair.ground)?;
        (first < second).then_some((first, second))
    }

    fn queue_slots(&self, pair: Group) -> Option<(usize, usize)> {
        let rows = self.grouped.as_chunks::<8>().0;
        let find = |p: Fragment| {
            let mut candidates = rows
                .iter()
                .enumerate()
                .filter(|(_, r)| [half(*r, 0), half(*r, 2), half(*r, 4)] == p.attributes);
            let (slot, _) = candidates.next()?;
            candidates.next().is_none().then_some(slot)
        };
        let first = find(pair.body)?;
        let second = find(pair.ground)?;
        (first < second).then_some((first, second))
    }

    pub(super) fn same_slots(&self, shown: Group, prepared: Group) -> bool {
        self.grouped.len() == self.submitted.len() * 8
            && self
                .hardware_slots(shown)
                .is_some_and(|slots| self.queue_slots(prepared) == Some(slots))
    }
}
