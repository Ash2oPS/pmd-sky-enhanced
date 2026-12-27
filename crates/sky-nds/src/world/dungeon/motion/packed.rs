//! An observed four-bit attack is a 16x32 core and a 32x32 second part.
//! They overlap by fourteen columns. Both are entirely native and retain
//! hardware ownership. This profile never grants an animation substitution.
use super::super::{Live, Queue};
use super::{
    Dungeon, Footing, Fragment, Group, Pose, Sequence, Subject, half, heap, point, shadow, shifted,
    texture, word,
};

impl Dungeon<'_> {
    pub(in super::super) fn packed_attack(
        &self,
        body: Fragment,
        live: &Live<'_>,
        byte: &impl Fn(usize) -> u8,
    ) -> Option<(Fragment, Fragment, Fragment)> {
        if live.queue != Queue::Normal {
            return None;
        }
        let source = Subject::read(self, body)?;
        let pair = self.packed_contact(&source, byte)?;
        let side = pair.strip?;
        if !self.native_pair(&source, pair, (16, 32), live) || live.submitted(side) != Some(true) {
            return None;
        }
        let i = live
            .submitted
            .iter()
            .position(|a| *a == pair.body.attributes)?;
        let j = live
            .submitted
            .iter()
            .position(|a| *a == pair.ground.attributes)?;
        let first = pair.body.attributes[2] & 1023;
        let other = live
            .submitted
            .iter()
            .filter(|a| (first..first + 6).contains(&(a[2] & 1023)))
            .count();
        (other == 2 && j > i + 1 && live.submitted[i + 1] == side.attributes).then_some((
            pair.body,
            pair.ground,
            side,
        ))
    }

    pub(super) fn packed_footing(
        &self,
        source: &Subject<'_>,
        group: Group,
        byte: &impl Fn(usize) -> u8,
    ) -> Option<Footing> {
        let verified = self.packed_contact(source, byte)?;
        if verified.body != group.body
            || verified.ground != group.ground
            || verified.strip != group.strip
        {
            return None;
        }
        let (x, y) = group.foot()?;
        Some(Footing {
            id: group.body.identity,
            kind: source.actor.actor.kind,
            member: source.member,
            leader: source.leader,
            x,
            y,
        })
    }

    fn packed_contact(&self, source: &Subject<'_>, byte: &impl Fn(usize) -> u8) -> Option<Group> {
        let c = source.actor.control;
        let tile = half(c, 0x32);
        if self.sprinting()
            || self.scene.targeting()
            || !source.actor.discovered
            || source.animation != 2
            || source.member.is_none()
            || source.size != 1
            || c[0x41] >= 16
            || tile > 1018
            || tile & 1 != 0
            || word(c, 0) != 0x0231_8800
        {
            return None;
        }
        let seq = Sequence::contact(self.ram, source.header, source.direction)?;
        let mut uploaded = seq.uploaded(c)?;
        let (index, _) = uploaded.next()?;
        if uploaded.next().is_some() {
            return None;
        }
        let step = &seq.steps[index];
        let image = usize::from(half(step, 2));
        let p = source.first_part(self.ram, image)?;
        let table = heap(self.ram, word(c, 0x54), 4 * (image + 1))?;
        let data = heap(self.ram, word(table, 4 * image), 20)?;
        let side = &data[10..];
        if (p.width, p.height) != (16, 32)
            || !p.split()
            || half(data, 4) & 0xff00 != 0x8100
            || half(data, 6) & !511 != 0x9000
            || half(data, 8) != 0xc00
            || half(side, 0) != half(data, 0).checked_add(1)?
            || half(side, 0) >= source.pictures
            || half(side, 4) != (half(data, 4) & 0x3fff)
            || half(side, 6) & !511 != 0x9800
            || (half(side, 6) & 511) + 18 != half(data, 6) & 511
            || half(side, 8) != 0xc02
        {
            return None;
        }
        let (ox, oy) = point(step, 4);
        let (gx, gy) = point(step, 8);
        let (ax, ay) = point(c, 0x20);
        let (sx, sy) = point(c, 0x24);
        let body = shifted(p.body, ox - ax, oy - ay);
        let ground = shifted(shadow(&source.actor, body, 1, true), gx - sx, gy - sy);
        let mut extra = shifted(body, -18, 0);
        extra.identity |= 32;
        extra.attributes[0] &= 0x3fff;
        extra.attributes[2] += 2;
        if extra.x < 0 || extra.x + 32 > 256 || extra.y < 0 || extra.y + 32 > 192 {
            return None;
        }
        texture(self.ram, c, &p, byte)?;
        texture(
            self.ram,
            c,
            &Pose {
                body: extra,
                frame: side,
                width: 32,
                height: 32,
            },
            byte,
        )?;
        Some(Group {
            body,
            ground,
            strip: Some(extra),
        })
    }
}
