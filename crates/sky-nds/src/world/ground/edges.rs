//! C2SP evidence at the OBJ submission boundary (EXP-0043, EXP-0053, EXP-0082).
//! The texture, pose and actor always come from the current guest. A stopped
//! screen coordinate alone cannot authorize an actor outside the active area.
use super::{
    ACTOR_BYTES, Actor, Fragment, Ground, half, heap, heap_halfwords, shadows::Tables, word,
};

#[path = "edges/motion.rs"]
mod motion;
#[path = "edges/submitted.rs"]
mod submitted;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Pulse {
    key: u64,
    collision: [u32; 4],
    boundary: bool,
    direction: u8,
    species: u16,
    ticks: u16,
    remaining: u16,
    frame: u16,
}

impl Pulse {
    pub(crate) fn at_boundary(self) -> bool {
        self.boundary
    }

    pub(crate) fn follows(self, old: Self) -> bool {
        self.key == old.key
            && self.collision == old.collision
            && self.direction == old.direction
            && self.species == old.species
            && old.ticks.checked_add(1) == Some(self.ticks)
            && if old.remaining == 1 {
                self.remaining == 16 && self.frame != old.frame
            } else {
                self.remaining.checked_add(1) == Some(old.remaining) && self.frame == old.frame
            }
    }
}

pub(crate) struct Edge {
    pub body: Fragment,
    pub shadow: Option<Fragment>,
    pub pulse: Pulse,
}

// The current frame's fragment must reference exactly the bytes assigned to
// this 4 bpp OBJ. Validate sparse runs against VRAM without unpacking a copy.
fn pixels_match(
    ram: &[u8],
    image: &[u8],
    index: u16,
    tile: u16,
    bytes: usize,
    pixel: impl Fn(usize) -> u8,
) -> Option<()> {
    if index >= half(image, 14) || index >= 1024 {
        return None;
    }
    let base = usize::from(tile) * 128;
    if base + bytes > 128 * 1024 {
        return None;
    }
    let i = usize::from(index) * 4;
    let list = heap(ram, word(image, 0), i + 4)?;
    let address = word(list, i);
    let mut used = 0;
    let mut opaque = false;
    for run in 0..=64 {
        let data = heap(ram, address.checked_add(run * 12)?, 12)?;
        let len = word(data, 4) as usize;
        if len == 0 {
            return (opaque && used == bytes).then_some(());
        }
        if len > bytes - used {
            return None;
        }
        let src = match word(data, 0) {
            0 => None,
            addr => Some(heap(ram, addr, len)?),
        };
        for j in 0..len {
            let expected = src.map_or(0, |row| row[j]);
            if expected != pixel(base + used + j) {
                return None;
            }
            opaque |= expected != 0;
        }
        used += len;
    }
    None
}

// Compare all fifteen usable colors, including those absent from this pose.
// The first entry of each standard palette is transparent.
fn colors_match(ram: &[u8], image: &[u8], number: u8, color: impl Fn(usize) -> u16) -> Option<()> {
    let descriptor = heap(ram, word(image, 4), 16)?;
    if word(descriptor, 4) != 16 << 16 || word(descriptor, 8) != 0x00ff_0000 {
        return None;
    }
    let source = heap(ram, word(descriptor, 0), 64)?;
    for n in 1..16 {
        let [r, g, b, _] = source.as_chunks::<4>().0[n];
        let packed = u16::from(r >> 3) | (u16::from(g >> 3) << 5) | (u16::from(b >> 3) << 10);
        if color(usize::from(number) * 16 + n) & 0x7fff != packed {
            return None;
        }
    }
    Some(())
}

// Exclude alternate script modes, effects, elevation and blink states.
fn opaque_actor(record: &[u8]) -> bool {
    word(record, 0x128) == 0x0300_2358
        && word(record, 0x12c) == 9
        && word(record, 0x150) == 0x0001_ffff
        && word(record, 0x154) == 0x0001_ffff
        && half(record, 0x158) == 0
        && word(record, 0x16c) == 0
        && word(record, 0x170) == 0
        && record[0x174] == 0
        && half(record, 0x184) == 0
}

// The earlier left-edge path includes a stopped clock and a shadowless
// profile. Keep those cases restricted to a stationary actor and both players.
fn ordinary(record: &[u8]) -> bool {
    opaque_actor(record)
        && word(record, 0x17c) == 0
        && word(record, 0x180) == 0xffff_0807
        && word(record, 0x188) == 0
}

impl Ground<'_> {
    /// One candidate at most. Every actual submission, including the two
    /// active party actors, still has to be matched uniquely by the caller.
    pub(crate) fn left_edge(
        &self,
        attrs: &[[u16; 3]; 128],
        pixel: impl Fn(usize) -> u8,
        color: impl Fn(usize) -> u16,
    ) -> Option<Edge> {
        let mut candidate = None;
        for actor in self.actors().filter(|a| a.id >= 2) {
            let start = usize::from(actor.id) * ACTOR_BYTES;
            let record = &self.actors[start..start + ACTOR_BYTES];
            if (-64..-32).contains(&(actor.x - self.camera.0))
                && ordinary(record)
                && candidate.replace(actor).is_some()
            {
                return None;
            }
        }
        let actor = candidate?;
        let tables = self.edge_scene(attrs)?;
        let edge = self.edge_pose(&tables, actor, None, pixel, color)?;
        // The last submitted shadowless pose seeds the clock, but the
        // ordinary OAM path still draws it. Never add a second copy.
        if edge.body.x == -64 && (edge.shadow.is_some() || !attrs.contains(&edge.body.attributes)) {
            return None;
        }
        Some(edge)
    }

    fn edge_groups(&self, attrs: &[[u16; 3]; 128]) -> Option<Tables<'_>> {
        if self.camera != self.queued_camera {
            return None;
        }
        let tables = Tables::read(self.ram)?;
        let grouped = tables.grouped.as_chunks::<8>().0;
        if grouped.len() >= 112
            || !grouped.iter().zip(attrs).all(|(row, a)| {
                [half(row, 0), half(row, 2), half(row, 4)] == *a && a[0] & 0x1f00 == 0
            })
            || attrs[grouped.len()..]
                .iter()
                .any(|a| a[0] & 0x0300 != 0x0200)
        {
            return None;
        }
        Some(tables)
    }

    fn edge_scene(&self, attrs: &[[u16; 3]; 128]) -> Option<Tables<'_>> {
        let tables = self.edge_groups(attrs)?;
        let count = tables.grouped.len() / 8;
        let mut players = self.actors();
        for (id, mode) in [0x0300_0743, 0x0300_0002].into_iter().enumerate() {
            let player = players.next()?;
            if usize::from(player.id) != id || word(self.actors, id * ACTOR_BYTES + 0x128) != mode {
                return None;
            }
            let [Some(body), None] = self.candidates(player, true)? else {
                return None;
            };
            if !(0..256).contains(&body.x)
                || !(0..192).contains(&body.y)
                || !attrs[..count].contains(&body.attributes)
            {
                return None;
            }
        }
        Some(tables)
    }

    /// Only after observing the active boundary in this same presentation
    /// sequence. The actor must not move, change pose or resume its clock.
    pub(crate) fn held_edge(
        &self,
        pulse: Pulse,
        shadowed: bool,
        attrs: &[[u16; 3]; 128],
        pixel: impl Fn(usize) -> u8,
        color: impl Fn(usize) -> u16,
    ) -> Option<Fragment> {
        let id = (pulse.key >> 43 & 31) as u16;
        if !pulse.at_boundary() || id < 2 {
            return None;
        }
        let actor = self.actors().find(|a| a.id == id)?;
        let start = usize::from(id) * ACTOR_BYTES;
        let x = actor.x - self.camera.0;
        if !(-128..-64).contains(&x) || !ordinary(&self.actors[start..start + ACTOR_BYTES]) {
            return None;
        }
        let tables = self.edge_scene(attrs)?;
        let edge = self.edge_pose(&tables, actor, Some(shadowed), pixel, color)?;
        if edge.pulse != pulse {
            return None;
        }
        let mut body = edge.body;
        body.x += x + 64;
        body.attributes[1] = (body.attributes[1] & !511) | (body.x as u16 & 511);
        Some(body)
    }

    fn edge_pose(
        &self,
        tables: &Tables<'_>,
        actor: Actor,
        held: Option<bool>,
        pixel: impl Fn(usize) -> u8,
        color: impl Fn(usize) -> u16,
    ) -> Option<Edge> {
        let start = usize::from(actor.id) * ACTOR_BYTES;
        let record = &self.actors[start..start + ACTOR_BYTES];
        // Re-read the current layout at the exact screen coordinate the
        // guest latched. Never infer a different animation or a Y offset.
        let anchor = if held.is_some() {
            Actor {
                x: self.camera.0 - 64,
                ..actor
            }
        } else {
            actor
        };
        let [Some(body), None] = self.candidates(anchor, false)? else {
            return None;
        };
        // The entire verified interval starts at the game's group boundary.
        // Do not admit distant coordinates through the nine-bit OBJ wrap.
        if !(-84..=-64).contains(&body.x) || body.y < 0 {
            return None;
        }
        let c = &record[0x198..];
        let s = half(c, 0x3a);
        let ticks = half(c, 12);
        let remaining = half(c, 6);
        if word(c, 0) != 0x0231_9000
            || half(c, 4) != 1
            || half(c, 0x1a) != 0x0800
            || word(c, 0x20) != 0
            || word(c, 0x24) != 0
            || word(c, 0x28) != 0
            || word(c, 0x2c) != 0
            || word(c, 0x6c) != 0
            || half(c, 0x3c) != s
            || ticks == 0
            || remaining == 0
        {
            return None;
        }
        let frame = active_frame(self.ram, c, s)?;
        let (size, address) = tables.resource(self.ram, record)?;
        let asset = heap(self.ram, address, 10)?;
        let image = heap(self.ram, word(asset, 4), 16)?;
        if size != 1
            || half(asset, 8) != 1
            || half(image, 10) != 0
            || word(image, 0) != word(c, 0x58)
            || word(image, 4) != word(c, 0x5c)
        {
            return None;
        }
        let shadow = self.shadow(tables, actor);
        let shape = (half(frame, 4) & 0xff00, half(frame, 6) & 0xfe00);
        // Neither the shadow nor the animation clock is interchangeable
        // between these two observed formats.
        let (duration, height) = match (shape, held.unwrap_or(shadow.is_some())) {
            ((0x0100, 0x9800), true) => (40, 32),
            ((0x4100, 0x8800), false) => (16, 16),
            _ => return None,
        };
        if body.y + height > 192
            || !(body.x..body.x + 32).contains(&(anchor.x - self.camera.0))
            || !(body.y..body.y + height).contains(&(actor.y - self.camera.1))
            || half(frame, 8) != 0x0c00
            || remaining > duration
            || clock(self.ram, c, duration, s, 2, 8).is_none()
        {
            return None;
        }
        let tile = half(c, 0x32);
        // A live but unsubmitted actor can still own the same allocation,
        // including a fragment which starts below this tile and crosses it.
        let tiles = tile..tile + height as u16 / 8;
        if tiles.end > 960 {
            return None;
        }
        for other in self.actors().filter(|a| a.id != actor.id) {
            if self.aliases(other, &tiles)? {
                return None;
            }
        }
        pixels_match(
            self.ram,
            image,
            half(frame, 0),
            tile,
            height as usize * 16,
            pixel,
        )?;
        colors_match(self.ram, image, c[0x41], color)?;
        let pulse = Pulse {
            key: body.identity,
            collision: std::array::from_fn(|i| word(record, 0x15c + 4 * i)),
            boundary: anchor.x - self.camera.0 == -64,
            direction: actor.direction,
            species: half(record, 0x0a),
            ticks,
            remaining,
            frame: s,
        };
        Some(Edge {
            body,
            shadow,
            pulse,
        })
    }

    fn aliases(&self, actor: Actor, tiles: &std::ops::Range<u16>) -> Option<bool> {
        let at = usize::from(actor.id) * ACTOR_BYTES + 0x198;
        let start = half(self.actors, at + 0x32);
        if start >= tiles.end {
            return Some(false);
        }
        if start >= tiles.start {
            return Some(true);
        }
        // The stale origin is safe for this negative test only. Even a
        // wholly invisible sprite can prevent someone else using its bytes.
        let owner = Actor {
            x: self.camera.0 + i32::from(half(self.actors, at + 0x1c) as i16),
            y: self.camera.1 + actor.height + i32::from(half(self.actors, at + 0x1e) as i16),
            ..actor
        };
        for part in self.candidates(owner, false)?.into_iter().flatten() {
            let [a, b, c] = part.attributes;
            let first = c & 1023;
            // 4 bpp, 128-byte units, rounded up. Both non-square shapes
            // have the same area for each size field.
            let units = if a >> 14 == 0 {
                [1, 1, 4, 16]
            } else {
                [1, 1, 2, 8]
            };
            if first < tiles.end && first + units[usize::from(b >> 14)] > tiles.start {
                return Some(true);
            }
        }
        Some(false)
    }
}

fn active_frame<'a>(ram: &'a [u8], c: &[u8], frame: u16) -> Option<&'a [u8]> {
    let position = usize::from(frame) * 4;
    let entries = heap(ram, word(c, 0x54), position + 4)?;
    heap_halfwords(ram, word(entries, position), 10)
}

struct Step {
    index: u8,
    count: u8,
    elapsed: u16,
    duration: u16,
}

fn clock(
    ram: &[u8],
    c: &[u8],
    duration: u16,
    frame: u16,
    active_limit: u32,
    sequence_limit: u32,
) -> Option<Step> {
    let first = word(c, 0x48);
    let next = word(c, 0x4c);
    let advance = next.checked_sub(first)?;
    if advance == 0 || !advance.is_multiple_of(12) || advance > active_limit * 12 {
        return None;
    }
    let active = heap_halfwords(ram, next.checked_sub(12)?, 12)?;
    if u16::from(active[0]) != duration
        || half(active, 2) != frame
        || word(active, 4) != word(c, 0x20)
        || word(active, 8) != word(c, 0x24)
    {
        return None;
    }
    // The active duration is not the period. Shorter poses can follow the
    // current one. Stop at the first sentinel, including for a one-pose loop.
    let mut period = 0;
    let mut end = None;
    for offset in (0..=sequence_limit * 12).step_by(12) {
        let phase = heap_halfwords(ram, first.checked_add(offset)?, 12)?;
        if phase[0] == 0 {
            let elapsed = u32::from(half(c, 12)) + u32::from(half(c, 6));
            let end = end?;
            let delta = elapsed.checked_sub(end)?;
            if phase != [0; 12] || period == 0 || !delta.is_multiple_of(period) {
                return None;
            }
            return Some(Step {
                index: (advance / 12 - 1) as u8,
                count: (offset / 12) as u8,
                elapsed: end.checked_sub(u32::from(half(c, 6)))? as u16,
                duration: period as u16,
            });
        }
        if phase[1] != 0 || half(phase, 2) >= 1024 {
            return None;
        }
        period += u32::from(phase[0]);
        if offset + 12 == advance {
            end = Some(period);
        }
    }
    None
}
