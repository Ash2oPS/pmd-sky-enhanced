//! An animation annotation for an already qualified dungeon body. This
//! reader cannot grant visibility, create a sprite, or inspect a new cell.
use super::{
    COUNT, Candidate, Dungeon, ENTITIES, ENTITY_SIZE, Fragment, MONSTER_SIZE, MONSTERS, Pose,
    SPECIES, SPECIES_BYTES, SPECIES_COUNT, WAN, half, heap, point, shadow, sprint::shifted,
    texture, word,
};
#[path = "motion/exchange.rs"]
mod exchange;
#[path = "motion/footing.rs"]
mod footing;
pub(crate) use super::Strike;
pub(crate) use footing::Footing;
#[path = "motion/menu.rs"]
mod menu;
#[path = "motion/packed.rs"]
mod packed;
#[path = "motion/resident.rs"]
mod resident;
#[path = "motion/sequence.rs"]
mod sequence;
#[path = "motion/subject.rs"]
mod subject;
#[path = "motion/transition.rs"]
mod transition;

#[cfg(test)]
#[path = "motion/tests.rs"]
mod tests;
use sequence::Sequence;
use subject::Subject;

/// Map a verified stock pose to a local animation with the same explicit
/// index. Never identify an animation by the sprite-file slot or its name.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Motion {
    pub id: u64,
    pub kind: u16,
    pub member: Option<u8>,
    pub leader: bool,
    pub animation: u8,
    /// Down, down-right, right, up-right, up, up-left, left, down-left.
    pub direction: u8,
    /// Zero-based displayed step and total number of steps in its sequence.
    pub frame: u8,
    pub frames: u8,
    /// Nominal WAN clock limited to the interval of the proven step.
    pub elapsed: u16,
    pub duration: u16,
    /// Center of the submitted shadow in signed panel coordinates.
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy)]
struct Group {
    body: Fragment,
    ground: Fragment,
    strip: Option<Fragment>,
}

impl Group {
    fn foot(self) -> Option<(i32, i32)> {
        let x = i16::try_from(self.ground.x).ok()?;
        let y = i16::try_from(self.ground.y).ok()?;
        Some((
            i32::from(x)
                + if self.ground.attributes[0] & 0x4000 == 0 {
                    4
                } else {
                    8
                },
            i32::from(y) + 4,
        ))
    }

    fn confirms(
        self,
        ram: &[u8],
        source: &Subject<'_>,
        step: &[u8],
        latched: bool,
        byte: &impl Fn(usize) -> u8,
    ) -> Option<()> {
        let c = source.actor.control;
        let index = usize::from(half(step, 2));
        let p = source.first_part(ram, index)?;
        if p.body.identity != self.body.identity
            || p.split() != self.strip.is_some()
            || half(p.frame, 0) >= source.pictures
        {
            return None;
        }
        let (x, y) = self.foot()?;
        let (px, py) = point(c, 0x1c);
        let (ax, ay) = point(c, 0x20);
        let (sx, sy) = point(c, 0x24);
        let (ox, oy) = point(step, 4);
        let (gx, gy) = point(step, 8);
        let (dx, dy) = (x - gx - px, y - gy - py);
        if !latched && (dx != 0 || dy != 0) {
            return None;
        }
        let expected = shadow(&source.actor, p.body, source.size, source.member.is_some());
        if shifted(expected, dx + gx - sx, dy + gy - sy) != self.ground
            || shifted(p.body, dx + ox - ax, dy + oy - ay) != self.body
        {
            return None;
        }
        texture(ram, c, &p, byte)?;
        // Both actual commands already passed the two-part qualification.
        // Reconfirm the second run belongs to this animation step as well.
        if let Some(strip) = self.strip {
            let table = heap(ram, word(c, 0x54), 4 * (index + 1))?;
            let data = heap(ram, word(table, 4 * index), 20)?;
            let frame = &data[10..];
            let flip = half(frame, 6) & 0x1000;
            let shift = if flip == 0 { 16 } else { -8 };
            if strip.identity != (self.body.identity | 32)
                || (p.width, p.height) != (16, 32)
                || half(frame, 0) >= source.pictures
                || half(frame, 0) != half(data, 0).checked_add(1)?
                || half(frame, 4) != half(data, 4)
                || half(frame, 6) & !511 != 0x4800 | flip
                || half(frame, 8) != 0xc02
                || half(data, 6) & 0x1000 != flip
                || i32::from(half(frame, 6) & 511) - i32::from(half(data, 6) & 511) != shift
                || strip.x != self.body.x + shift
                || strip.y != self.body.y
                || strip.attributes[0] != self.body.attributes[0]
                || strip.attributes[1] != (0x4000 | flip | (strip.x as u16 & 511))
                || self.body.attributes[2].checked_add(4)? != strip.attributes[2]
            {
                return None;
            }
            texture(
                ram,
                c,
                &Pose {
                    body: strip,
                    frame,
                    width: 8,
                    height: 32,
                },
                byte,
            )?;
        }
        Some(())
    }
}

impl Dungeon<'_> {
    /// Only call from edge_pairs on the same display interval. A pending
    /// camera can already name the next movement. Use held_motion instead.
    pub(crate) fn motion(
        &self,
        body: Fragment,
        ground: Fragment,
        strip: Option<Fragment>,
        byte: impl Fn(usize) -> u8,
    ) -> Option<Motion> {
        if self.pending_scroll() {
            return None;
        }
        let group = Group {
            body,
            ground,
            strip,
        };
        let source = Subject::read(self, body)?;
        // Groups 2 and 3 can prove a native attachment. They have no
        // corresponding external frame contract and never drive a swap.
        if matches!(source.animation, 2 | 3) {
            return None;
        }
        let c = source.actor.control;
        let sequence = Sequence::read(self.ram, source.header, source.animation, source.direction)?;
        let mut displayed = None;
        for (i, elapsed) in sequence.uploaded(c)? {
            if group
                .confirms(self.ram, &source, &sequence.steps[i], false, &byte)
                .is_some()
                && displayed.replace((i, elapsed)).is_some()
            {
                return None;
            }
        }
        let (frame, elapsed) = displayed?;
        let (x, y) = group.foot()?;
        Some(Motion {
            id: body.identity,
            kind: source.actor.actor.kind,
            member: source.member,
            leader: source.leader,
            animation: source.animation,
            direction: source.direction,
            frame: frame as u8,
            frames: sequence.steps.len() as u8,
            elapsed,
            duration: sequence.duration,
            x,
            y,
        })
    }

    /// The caller also proves immediate frame adjacency and scene continuity.
    /// No earlier framebuffer or guest memory is retained. Verify the same
    /// offsets and pixels against the old group in today's active resource.
    pub(crate) fn held_motion(
        &self,
        previous: Motion,
        body: Fragment,
        ground: Fragment,
        strip: Option<Fragment>,
        byte: impl Fn(usize) -> u8,
    ) -> Option<Motion> {
        let group = Group {
            body,
            ground,
            strip,
        };
        if !self.pending_scroll()
            || previous.id != body.identity
            || group.foot()? != (previous.x, previous.y)
        {
            return None;
        }
        let source = Subject::read(self, body)?;
        if source.actor.actor.kind != previous.kind
            || source.member != previous.member
            || source.leader != previous.leader
        {
            return None;
        }
        let sequence = Sequence::read(
            self.ram,
            source.header,
            previous.animation,
            previous.direction,
        )?;
        let index = usize::from(previous.frame);
        if sequence.steps.len() != usize::from(previous.frames)
            || sequence.duration != previous.duration
            || !sequence.interval(index)?.contains(&previous.elapsed)
        {
            return None;
        }
        group.confirms(self.ram, &source, &sequence.steps[index], true, &byte)?;
        Some(previous)
    }
}
