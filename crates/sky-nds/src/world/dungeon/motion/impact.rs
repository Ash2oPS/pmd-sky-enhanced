//! An impact can reserve four new commands while all 112 staging rows
//! are still disabled. Only the previous, fully submitted pairs survive.
use super::super::super::{CAMERA, GRAPHICS, Live, colors, heap, shadow_shape};
use super::super::{
    Dungeon, ENTITIES, ENTITY_SIZE, Fragment, Group, Sequence, Subject, half, point, shadow,
    shifted, word,
};
use super::Footing;

impl Dungeon<'_> {
    /// This fallback cannot issue an animation phase. The new clock proves
    /// the first hit tick, but OBJ still has to match the old idle picture.
    pub(super) fn idle_before_hit(
        &self,
        source: &Subject<'_>,
        byte: &impl Fn(usize) -> u8,
    ) -> Option<(Group, Footing)> {
        let c = source.actor.control;
        if source.animation != 6
            || self.pending_scroll()
            || self.sprinting()
            || source.leader
            || source.member.is_none()
            || source.size != 1
            || !source.actor.discovered
            || word(c, 0) != 0x0231_8000
            || half(c, 0x3a) != half(c, 0x3c)
            || point(c, 0x20) != (2, 0)
            || point(c, 0x24) != (2, 0)
            || Sequence::read(self.ram, source.header, 6, source.direction)?.clock(c)? != (0, 1)
        {
            return None;
        }
        // Footing is re-queried without the OAM slice. Keep this recovery
        // out of normal lists even if a different frame shares its pixels.
        let control = heap(self.ram, word(self.ram, GRAPHICS), 0x68)?;
        if !(6..112).contains(&word(control, 0x40)) || !Live::disabled(self.ram, control)? {
            return None;
        }
        let idle = Sequence::read(self.ram, source.header, 7, source.direction)?;
        let first = idle.steps.first()?;
        let index = half(first, 2);
        let pose = source.first_part(self.ram, usize::from(index))?;
        if word(first, 4) != 0
            || word(first, 8) != 0
            || index == half(c, 0x3a)
            || pose.split()
            || (pose.width, pose.height) != (32, 32)
        {
            return None;
        }
        let group = Group {
            body: shifted(pose.body, -2, 0),
            ground: shifted(shadow(&source.actor, pose.body, 1, true), -2, 0),
            strip: None,
        };
        // Recheck the attachment against all idle steps in the same WAN.
        let foot = self.verify_attachment(group, source, 7, byte)?;
        Some((group, foot))
    }

    pub(in super::super::super) fn impact_pairs(
        &self,
        live: &Live<'_>,
        byte: &impl Fn(usize) -> u8,
        color: &impl Fn(bool, usize) -> u16,
        mut add: impl FnMut(Fragment, Fragment, Option<Fragment>),
    ) {
        let d = self.scene.data;
        if self.pending_scroll()
            || d[CAMERA + 0x2c] != 0
            || d[CAMERA + 0x20] != 3
            || d[CAMERA + 0x35] != 0
            || d[CAMERA + 0x2f] != 1
            || point(d, CAMERA + 4) != self.scene.focus
            || point(d, CAMERA + 8) != self.origin
            || point(d, CAMERA + 12) != self.origin
        {
            return;
        }
        let mut hit = None;
        let mut pairs = [None; 4];
        for (i, result) in pairs.iter_mut().enumerate() {
            let at = ENTITIES + i * ENTITY_SIZE;
            let (x, y) = point(d, at + 4);
            let Some(actor) = self.candidate(i) else {
                continue;
            };
            if !self.grounded(i)
                || point(d, at + 8) != (x, y)
                || word(d, at + 12) != ((24 * x + 12) << 8) as u32
                || word(d, at + 16) != ((24 * y + 16) << 8) as u32
                || word(d, at + 20) != word(d, at + 12)
                || word(d, at + 24) != word(d, at + 16)
                || !self.exclusive_units(&actor, 8)
            {
                continue;
            }
            let Some(p) = actor.pose(self.ram) else {
                continue;
            };
            let Some(source) = Subject::read(self, p.body) else {
                continue;
            };
            if source.member != Some(i as u8)
                || source.size != 1
                || word(actor.control, 0) != 0x0231_8000
                || (p.width, p.height) != (32, 32)
                || colors(self.ram, actor.control, color).is_none()
            {
                continue;
            }
            let group = if source.animation == 6 {
                let Some((group, _)) = self.idle_before_hit(&source, byte) else {
                    continue;
                };
                if hit.replace(i).is_some() {
                    return;
                }
                group
            } else if source.animation == 7 {
                let Some((body, ground)) = self.resident(&source, live, byte) else {
                    continue;
                };
                Group {
                    body,
                    ground,
                    strip: None,
                }
            } else {
                continue;
            };
            if shadow_shape(group.ground, true, byte)
                && self.native_pair(&source, group, (32, 32), live)
            {
                *result = Some(group);
            }
        }
        if hit.is_some_and(|i| pairs[i].is_some()) {
            for pair in pairs.into_iter().flatten() {
                add(pair.body, pair.ground, None);
            }
        }
    }
}
