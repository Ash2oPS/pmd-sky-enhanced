//! A ground actor's script kind is not a species. Bind the live species to
//! the active WAN, animation, facing and submitted shadow before offering a
//! walk or idle step. Never infer a timed step from a reused picture number.
use super::{
    ACTOR_BYTES, Actor, Fragment, Ground, Tables, active_frame, clock, colors_match, half, heap,
    heap_halfwords, pixels_match, word,
};
use crate::world::dungeon::motion::Motion;

impl Ground<'_> {
    /// The caller still matches both fragments and the shadow to unique OAM
    /// slots, and only replaces silhouettes actually visible at scanout.
    pub(crate) fn motions(
        &self,
        pixel: impl Fn(usize) -> u8,
        color: impl Fn(usize) -> u16,
        mut emit: impl FnMut(Motion, u64, Option<u64>),
    ) {
        let Some(tables) = Tables::read(self.ram) else {
            return;
        };
        for actor in self.actors() {
            if let Some((action, shadow, side)) = self.ground_motion(&tables, actor, &pixel, &color)
            {
                emit(action, shadow, side);
            }
        }
    }

    fn ground_motion(
        &self,
        tables: &Tables<'_>,
        actor: Actor,
        pixel: impl Fn(usize) -> u8,
        color: impl Fn(usize) -> u16,
    ) -> Option<(Motion, u64, Option<u64>)> {
        let start = usize::from(actor.id) * ACTOR_BYTES;
        let record = &self.actors[start..start + ACTOR_BYTES];
        let kind = half(record, 0x0a);
        let c = &record[0x198..];
        let animation = half(c, 0x76);
        if !matches!(kind, 1..=599 | 601..=1154)
            || !matches!(
                (animation, word(c, 0)),
                (0, 0x0231_8000) | (0 | 7, 0x0231_9000)
            )
            || half(c, 4) != 1
            || word(c, 8) != 0
            || half(c, 0x62) != 0
            || word(c, 0x68) != 0
            || word(c, 0x28) != 0
            || word(c, 0x2c) != 0
            || word(c, 0x6c) != 0
        {
            return None;
        }
        let frame = half(c, 0x3a);
        let duration = u16::from(heap_halfwords(self.ram, word(c, 0x4c).checked_sub(12)?, 12)?[0]);
        if frame != half(c, 0x3c) || !(1..=duration).contains(&half(c, 6)) {
            return None;
        }
        let step = clock(self.ram, c, duration, frame, 32, 32)?;
        let shadow = self.shadow(tables, actor)?;
        let (size, address) = tables.resource(self.ram, record)?;
        let asset = heap(self.ram, address, 10)?;
        let header = heap(self.ram, word(asset, 0), 14)?;
        let image = heap(self.ram, word(asset, 4), 16)?;
        if half(asset, 8) != 1
            || half(image, 10) != 0
            || word(image, 0) != word(c, 0x58)
            || word(image, 4) != word(c, 0x5c)
            || word(header, 4) != word(c, 0x50)
            || half(header, 12) != half(c, 0x30)
            || animation >= half(header, 12)
        {
            return None;
        }
        let at = usize::from(animation) * 8;
        let groups = heap(self.ram, word(header, 8), at + 8)?;
        let directions = heap(self.ram, word(groups, at), 32)?;
        if word(groups, at + 4) != 8
            || word(directions, usize::from(actor.direction) * 4) != word(c, 0x48)
        {
            return None;
        }
        let [Some(body), side] = self.candidates(actor, false)? else {
            return None;
        };
        if !tables.unique(body.attributes) || side.is_some_and(|s| !tables.unique(s.attributes)) {
            return None;
        }
        let front = active_frame(self.ram, c, frame)?;
        confirm(self.ram, image, body, front, &pixel)?;
        if let Some(part) = side {
            let table = heap(self.ram, word(c, 0x54), (usize::from(frame) + 1) * 4)?;
            let pieces = heap_halfwords(self.ram, word(table, usize::from(frame) * 4), 20)?;
            confirm(self.ram, image, part, &pieces[10..], pixel)?;
        }
        colors_match(self.ram, image, c[0x41], color)?;
        let action = Motion {
            id: body.identity,
            kind,
            member: None,
            leader: false,
            animation: animation as u8,
            direction: actor.direction,
            frame: step.index,
            frames: step.count,
            elapsed: step.elapsed,
            duration: step.duration,
            x: shadow.x + if size == 0 { 4 } else { 8 },
            y: shadow.y + 4,
        };
        Some((action, shadow.identity, side.map(|s| s.identity)))
    }
}

fn confirm(
    ram: &[u8],
    image: &[u8],
    body: Fragment,
    part: &[u8],
    pixel: impl Fn(usize) -> u8,
) -> Option<()> {
    let [a, b, d] = body.attributes;
    let size = usize::from(b >> 14);
    // Both rectangular OAM shapes share the same 4-bpp area.
    let bytes = match a >> 14 {
        0 => [32, 128, 512, 2048][size],
        1 | 2 => [64, 128, 256, 1024][size],
        _ => return None,
    };
    pixels_match(ram, image, half(part, 0), d & 1023, bytes, pixel)
}
