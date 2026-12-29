//! Read a disk only when an idle animation has advanced during scanout.
//! No animation phase is exported from a targeting camera switch.
use super::super::{CAMERA, Live, Queue};
use super::{
    Dungeon, ENTITIES, Footing, Group, Sequence, Subject, half, point, shadow, shifted, word,
};

impl Dungeon<'_> {
    // At action start the active file switches to attack art while OAM can
    // still reference the idle file. Never authorize a new pose or an
    // off-panel pixel. The caller must also prove unchanged resident texels.
    pub(crate) fn queued_attack(
        &self,
        body: super::Fragment,
        disk: super::Fragment,
        foot: Footing,
        attrs: &[[u16; 3]; 128],
    ) -> Option<(usize, usize)> {
        if self.pending_scroll() || self.sprinting() || self.scene.targeting() {
            return None;
        }
        let current = Subject::read(self, body)?;
        let actor = current.actor.actor;
        if !current.actor.discovered
            || !current.leader
            || current.member != foot.member
            || actor.kind != foot.kind
            || (actor.x - self.origin.0, actor.y - self.origin.1) != (foot.x, foot.y)
            || actor.height != 0
            || !matches!(current.animation, 1 | 4)
        {
            return None;
        }
        let live = Live::scan(self.ram, attrs, false)?;
        let next = current.actor.pose(self.ram)?.body;
        let contact = shadow(&current.actor, next, current.size, true);
        if live.queue != Queue::Partial
            || !live.queued(next)
            || !live.queued(contact)
            || live.submitted(body) != Some(true)
            || live.submitted(disk) != Some(true)
        {
            return None;
        }
        let b = attrs.iter().position(|a| *a == body.attributes)?;
        let s = attrs.iter().position(|a| *a == disk.attributes)?;
        (b < s).then_some((b, s))
    }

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
            // The next command was prepared in-place. The body may bob
            // between idle frames, but the submitted disk must not move.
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
            // At the end of a floor tip the leader can rise two pixels
            // just as one command is inserted. Keep only the old verified
            // pixels in their physical slots until the upload completes.
            let rising = !pan
                && live.queue == Queue::Partial
                && source.leader
                && source.member == Some(0)
                && point(self.scene.data, ENTITIES + 8) == (-2, -2)
                && group.body.y == current.body.y + 2
                && live.inserted_slot(shown, prepared);
            if !pan
                && (group.ground != disk
                    || group.body.x != current.body.x
                    || (!rising && group.body.y.abs_diff(current.body.y) != 1))
            {
                continue;
            }
            if !self.native_pair(source, shown, (p.width, p.height), live)
                || (live.queue == Queue::Partial && !rising && !live.same_slots(shown, prepared))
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
