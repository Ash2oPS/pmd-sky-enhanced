//! The targeting grid raises idle bodies above BG2 but leaves their
//! shadows below. Never promote a shadow or reconstruct any masked pixels.
use super::super::{CAMERA, Live, Queue, shadow_shape};
use super::{
    COUNT, Dungeon, ENTITIES, ENTITY_SIZE, Footing, Fragment, Group, MONSTER_SIZE, MONSTERS,
    Subject, half, shadow,
};

type Pair = (Fragment, Fragment, Footing);

impl Dungeon<'_> {
    /// Annotate native, single-object actors only. Both commands
    /// must keep their actual priorities. The caller still requires the
    /// current owner tags for every visible pixel of each piece.
    pub(crate) fn menu_pairs(
        &self,
        attrs: &[[u16; 3]; 128],
        byte: impl Fn(usize) -> u8,
        mut add: impl FnMut(Fragment, Fragment, Footing),
    ) {
        if !self.scene.targeting()
            || self.terrain.is_none()
            || self.sprinting()
            || self.scene.data[CAMERA + 0x31] != 0
        {
            return;
        }
        let Some(live) = Live::read(self.ram, attrs, false) else {
            return;
        };
        let now = super::point(self.scene.data, CAMERA + 8);
        let pan = (now.0 - self.origin.0, now.1 - self.origin.1);
        if pan != (0, 0) && pan != (-24, 0) {
            return;
        }
        let pairs = core::array::from_fn::<_, COUNT, _>(|i| self.menu_member(i, &live, &byte));
        for &(body, ground, foot) in pairs.iter().flatten() {
            if pairs
                .iter()
                .flatten()
                .filter(|(b, g, _)| {
                    b.attributes == body.attributes || g.attributes == ground.attributes
                })
                .count()
                == 1
            {
                add(body, ground, foot);
            }
        }
    }

    fn menu_member(&self, i: usize, live: &Live<'_>, byte: &impl Fn(usize) -> u8) -> Option<Pair> {
        let d = self.scene.data;
        let e = ENTITIES + i * ENTITY_SIZE;
        let m = MONSTERS + i * MONSTER_SIZE;
        let camera = if live.queue == Queue::Cleared {
            self.origin
        } else {
            super::point(d, CAMERA + 8)
        };
        let actor = self.animation_at(i, camera).filter(|a| a.discovered)?;
        let c = actor.control;
        let team = d[m + 6] == 0;
        if !self.grounded(i)
            || d[e + 0xae] != 7
            || (c[0x41] & 16 != 0) != team
            || half(c, 0x1a) != 0x800
        {
            return None;
        }
        let pose = actor.pose(self.ram)?;
        let body = pose.body;
        let source = Subject::menu(self, body, camera)?;
        let ground = shadow(&actor, body, source.size, team);
        if !shadow_shape(ground, team, byte) {
            return None;
        }
        if self.origin != super::point(d, CAMERA + 8) {
            let (shown, foot) = self.idle_transition(&source, live, byte)?;
            return Some((shown.body, shown.ground, foot));
        }
        let mut group = Group {
            body,
            ground,
            strip: None,
        };
        if live.queue != Queue::Normal
            || !self.native_pair(&source, group, (pose.width, pose.height), live)
        {
            if let Some(resident) = self.resident(&source, live, byte) {
                (group.body, group.ground) = resident;
            } else if live.queue == Queue::Cleared {
                let (shown, foot) = self.idle_transition(&source, live, byte)?;
                return Some((shown.body, shown.ground, foot));
            } else {
                return None;
            }
        }
        let foot = self.verified_footing(group, &source, byte)?;
        (foot.member == team.then_some(i as u8)).then_some((group.body, group.ground, foot))
    }
}
