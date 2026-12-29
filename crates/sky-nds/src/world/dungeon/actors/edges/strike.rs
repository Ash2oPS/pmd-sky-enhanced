//! Some spell poses use up to five consecutive four-bit objects. Match
//! their complete resident allocation before joining their native ink.
use super::{
    Dungeon, ENTITIES, ENTITY_SIZE, Fragment, Live, MONSTER_SIZE, MONSTERS, Pose, Queue, half,
    heap, motion::Footing, shadow, shadow_shape, texture, word,
};

pub(crate) struct Strike {
    pub body: usize,
    pub disk: usize,
    pub parts: [Fragment; 5],
    pub count: usize,
    pub ground: Fragment,
    pub foot: Footing,
}

fn shape(a: u16, b: u16) -> Option<(i32, i32)> {
    match (a & 0xff00, b & 0xc000) {
        (0x0100, 0x8000) => Some((32, 32)),
        (0x8100, 0x8000) => Some((16, 32)),
        (0x8100, 0x4000) => Some((8, 32)),
        (0x4100, 0) => Some((16, 8)),
        _ => None,
    }
}

impl Dungeon<'_> {
    pub(crate) fn strike(
        &self,
        slot: usize,
        attrs: &[[u16; 3]; 128],
        byte: impl Fn(usize) -> u8,
    ) -> Option<Strike> {
        if slot >= 4 || self.sprinting() || self.scene.resetting {
            return None;
        }
        let e = ENTITIES + ENTITY_SIZE * slot;
        let animation = self.scene.data[e + 0xae];
        if !matches!(animation, 3 | 4 | 11)
            || self.scene.data[MONSTERS + MONSTER_SIZE * slot + 0x220] != 1
        {
            return None;
        }
        let (actor, leader) = self.team_candidate(slot)?;
        let c = actor.control;
        if half(c, 0x76) != u16::from(animation)
            || half(c, 0x1a) != 0xc00
            || c[0x41] != 0
            || !matches!(word(c, 0), 0x0231_8000 | 0x0231_8800)
        {
            return None;
        }
        let live = Live::read(self.ram, attrs, false)?;
        if live.queue != Queue::Normal && !(animation == 11 && live.queue == Queue::Partial) {
            return None;
        }
        let image = usize::from(half(c, 0x3c));
        let first = actor.first_part(self.ram, image)?;
        if !first.split() && animation != 11 {
            return None;
        }
        let table = heap(self.ram, word(c, 0x54), (image + 1) * 4)?;
        let address = word(table, image * 4);
        let tile = first.body.attributes[2];
        let body = live.submitted.iter().position(|a| a[2] == tile)?;
        let mut parts = [first.body; 5];
        let mut units = 0;
        let mut count = 0;
        let mut anchor = None;
        for (i, dst) in parts.iter_mut().enumerate() {
            let frame = heap(self.ram, address.checked_add(10 * i as u32)?, 10)?;
            let a = half(frame, 4);
            let b = half(frame, 6);
            let (width, height) = shape(a, b)?;
            let cmd = *live.submitted.get(body + i)?;
            if cmd[0] & 0xff00 != a & 0xc000
                || cmd[1] & !511 != b & 0xf000
                || half(frame, 8) != 0xc00 + units
                || cmd[2] != tile.checked_add(units)?
            {
                return None;
            }
            let x = i32::from(cmd[1] & 511);
            let y = i32::from(cmd[0] & 255);
            let foot = (x + 256 - i32::from(b & 511), y - i32::from(a as u8 as i8));
            if x + width > 256
                || y + height > 192
                || anchor.replace(foot).is_some_and(|p| p != foot)
            {
                return None;
            }
            *dst = Fragment {
                identity: first.body.identity ^ ((i as u64) << 5),
                x,
                y,
                attributes: cmd,
            };
            texture(
                self.ram,
                c,
                &Pose {
                    body: *dst,
                    frame,
                    width,
                    height,
                },
                &byte,
            )?;
            units += ((width * height) as u16).div_ceil(256);
            if b & 0x800 != 0 {
                count = i + 1;
                break;
            }
        }
        let (x, y) = anchor?;
        if !matches!((animation, count), (3, 2) | (4, 3..=5) | (11, 1))
            || !self.exclusive_units(&actor, usize::from(units))
            || live
                .submitted
                .iter()
                .filter(|a| (tile..tile + units).contains(&(a[2] & 0xfff)))
                .count()
                != count
        {
            return None;
        }
        let ground = shadow(&actor, first.body, 1, true);
        let (dx, dy) = (x - 8 - ground.x, y - 4 - ground.y);
        if dx.abs() > 2 || dy.abs() > 2 || !(8..=248).contains(&x) || !(4..=188).contains(&y) {
            return None;
        }
        let ground = super::sprint::shifted(ground, dx, dy);
        let disk = live
            .submitted
            .iter()
            .position(|a| *a == ground.attributes)?;
        if disk < body + count
            || live.submitted(ground) != Some(true)
            || (live.queue == Queue::Partial && (!live.queued(parts[0]) || !live.queued(ground)))
            || !shadow_shape(ground, true, &byte)
        {
            return None;
        }
        let foot = Footing {
            id: first.body.identity,
            kind: actor.actor.kind,
            member: Some(slot as u8),
            leader,
            x,
            y,
        };
        Some(Strike {
            body,
            disk,
            parts,
            count,
            ground,
            foot,
        })
    }
}
