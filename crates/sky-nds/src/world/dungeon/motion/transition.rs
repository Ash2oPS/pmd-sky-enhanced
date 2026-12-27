//! Read a disk only when an idle animation has advanced during scanout.
//! No animation phase is exported from a targeting camera switch.
use super::super::{CAMERA, Live, Queue};
use super::{Dungeon, Footing, Group, Sequence, Subject, half, point, shadow, shifted, word};

impl Dungeon<'_> {
    pub(super) fn idle_transition(
        &self,
        source: &Subject<'_>,
        live: &Live<'_>,
        byte: &impl Fn(usize) -> u8,
    ) -> Option<(Group, Footing)> {
        if self.sprinting() || !source.actor.discovered || source.animation != 7 {
            return None;
        }
        let c = source.actor.control;
        let seq = Sequence::read(self.ram, source.header, source.animation, source.direction)?;
        let (index, time) = seq.clock(c)?;
        let current = source.first_part(self.ram, usize::from(half(c, 0x3a)))?;
        if current.split() || time.checked_sub(seq.interval(index)?.start)? > 1 {
            return None;
        }
        let team = source.member.is_some();
        let disk = shadow(&source.actor, current.body, source.size, team);
        let prepared = Group {
            body: current.body,
            ground: disk,
            strip: None,
        };
        let now = point(self.scene.data, CAMERA + 8);
        let partner = self.scene.partner_dialogue();
        let pan = (self.scene.targeting() || partner) && now != self.origin;
        let (cx, cy) = point(c, 0x1c);
        let sx = source.actor.actor.x - self.origin.0 - cx;
        let sy = source.actor.actor.y - self.origin.1 - cy;
        let steps = if pan {
            // The displayed scroll is independently proven against the BG
            // tilemap and a unique party member at that location.
            let scroll = (now.0 - self.origin.0, now.1 - self.origin.1);
            if index != 0 || (!partner && scroll != (-24, 0)) {
                return None;
            }
            let reset = live.queue == Queue::Cleared
                && (sx, sy) == (0, 0)
                && word(c, 0) == 0x0231_8800
                && half(c, 0x3c) == u16::MAX
                && time == 0;
            let prepared = live.queue == Queue::Partial
                && (sx, sy) == scroll
                && word(c, 0) == 0x0231_8000
                && half(c, 0x3a) == half(c, 0x3c);
            if !reset && !prepared {
                return None;
            }
            0..seq.steps.len()
        } else {
            // The next command was prepared in-place. Only a one-pixel
            // vertical change in an idle body with an unchanged disk.
            let expected = if self.scene.targeting() {
                Queue::Cleared
            } else {
                Queue::Partial
            };
            if live.queue != expected
                || (sx, sy) != (0, 0)
                || !team
                || word(c, 0) != 0x0231_8000
                || half(c, 0x3a) != half(c, 0x3c)
            {
                return None;
            }
            index.checked_sub(1)?..index
        };
        let (ax, ay) = point(c, 0x20);
        let (gx, gy) = point(c, 0x24);
        let mut witnessed = None;
        for i in steps {
            let step = &seq.steps[i];
            let p = source.first_part(self.ram, usize::from(half(step, 2)))?;
            if p.split() {
                continue;
            }
            let (ox, oy) = point(step, 4);
            let (dx, dy) = point(step, 8);
            let group = Group {
                body: shifted(p.body, ox - ax, oy - ay),
                ground: shifted(disk, dx - gx, dy - gy),
                strip: None,
            };
            let shown = Group {
                body: shifted(group.body, sx, sy),
                ground: shifted(group.ground, sx, sy),
                strip: None,
            };
            if !pan
                && (group.ground != disk
                    || group.body.x != current.body.x
                    || group.body.y.abs_diff(current.body.y) != 1)
            {
                continue;
            }
            if !self.native_pair(source, shown, (p.width, p.height), live)
                || (live.queue == Queue::Partial && !live.same_slots(shown, prepared))
                || group
                    .confirms(self.ram, source, step, false, byte)
                    .is_none()
            {
                continue;
            }
            if witnessed.is_some_and(|(old, _): (Group, Footing)| {
                old.body != shown.body || old.ground != shown.ground
            }) {
                return None;
            }
            if witnessed.is_none() {
                let mut foot = self.verified_footing(group, source, byte)?;
                (foot.x, foot.y) = shown.foot()?;
                witnessed = Some((shown, foot));
            }
        }
        witnessed
    }
}
