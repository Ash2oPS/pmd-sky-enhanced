//! Narrow C2SP exception to the OBJ submission boundary (EXP-0043).
//! Only the current guest's live texture can pass. Never store any pixel or
//! synthesize a pose from a previously seen native object.
use super::{ACTOR_BYTES, Fragment, Ground, half, heap, heap_halfwords, shadows::Tables, word};

#[derive(Clone, Copy)]
pub(crate) struct Pulse {
    key: u64,
    world: (i32, i32),
    ticks: u16,
    remaining: u16,
    frame: u16,
}

impl Pulse {
    pub(crate) fn follows(self, old: Self) -> bool {
        self.key == old.key
            && self.world == old.world
            && old.ticks.checked_add(1) == Some(self.ticks)
            && if old.remaining == 1 {
                self.remaining == 16 && self.frame != old.frame
            } else {
                self.remaining + 1 == old.remaining && self.frame == old.frame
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

// A single, stationary non-player character, with both player characters
// actively submitted. Exclude alternate script modes, effects and blink states.
fn ordinary(record: &[u8]) -> bool {
    word(record, 0x128) == 0x0300_2358
        && word(record, 0x12c) == 9
        && word(record, 0x150) == 0x0001_ffff
        && word(record, 0x154) == 0x0001_ffff
        && half(record, 0x158) == 0
        && word(record, 0x16c) == 0
        && word(record, 0x170) == 0
        && record[0x174] == 0
        && word(record, 0x17c) == 0
        && word(record, 0x180) == 0xffff_0807
        && half(record, 0x184) == 0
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
        let mut party = 0;
        for actor in self.actors() {
            let start = usize::from(actor.id) * ACTOR_BYTES;
            let record = &self.actors[start..start + ACTOR_BYTES];
            if actor.id < 2 {
                let mode = [0x0300_0743, 0x0300_0002][usize::from(actor.id)];
                if word(record, 0x128) != mode {
                    return None;
                }
                party += 1;
            } else if (-64..-32).contains(&(actor.x - self.camera.0))
                && ordinary(record)
                && candidate.replace((actor, record)).is_some()
            {
                return None;
            }
        }
        let (actor, record) = candidate?;
        if party != 2 {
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
        for player in self.actors().take(2) {
            let [Some(body), None] = self.candidates(player, true)? else {
                return None;
            };
            if !(0..256).contains(&body.x)
                || !(0..192).contains(&body.y)
                || !attrs[..grouped.len()].contains(&body.attributes)
            {
                return None;
            }
        }
        let [Some(body), None] = self.candidates(actor, false)? else {
            return None;
        };
        // The entire verified interval starts at the game's group boundary.
        // Do not admit distant coordinates through the nine-bit OBJ wrap.
        if !(-84..-64).contains(&body.x) || body.y < 0 {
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
        let shadow = self.shadow(&tables, actor);
        let shape = (half(frame, 4) & 0xff00, half(frame, 6) & 0xfe00);
        // Neither the shadow nor the animation clock is interchangeable
        // between these two observed formats.
        let (duration, height) = match (shape, shadow.is_some()) {
            ((0x0100, 0x9800), true) => (40, 32),
            ((0x4100, 0x8800), false) => (16, 16),
            _ => return None,
        };
        if body.y + height > 192
            || !(body.x..body.x + 32).contains(&(actor.x - self.camera.0))
            || !(body.y..body.y + height).contains(&(actor.y - self.camera.1))
            || half(frame, 8) != 0x0c00
            || remaining > duration
            || (u32::from(ticks) + u32::from(remaining)) % u32::from(duration) != 0
            || !clock_matches(self.ram, c, duration, s)?
        {
            return None;
        }
        let tile = half(c, 0x32);
        // A live but unsubmitted actor can still own the same allocation.
        let tiles = tile..tile + height as u16 / 8;
        if self.actors().any(|other| {
            let at = usize::from(other.id) * ACTOR_BYTES + 0x198 + 0x32;
            other.id != actor.id && tiles.contains(&half(self.actors, at))
        }) {
            return None;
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
            world: (actor.x, actor.y),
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
}

fn active_frame<'a>(ram: &'a [u8], c: &[u8], frame: u16) -> Option<&'a [u8]> {
    let position = usize::from(frame) * 4;
    let entries = heap(ram, word(c, 0x54), position + 4)?;
    heap_halfwords(ram, word(entries, position), 10)
}

fn clock_matches(ram: &[u8], c: &[u8], duration: u16, frame: u16) -> Option<bool> {
    let first = word(c, 0x48);
    let next = word(c, 0x4c);
    let advance = next.checked_sub(first)?;
    if !matches!(advance, 12 | 24) {
        return None;
    }
    let slot = heap_halfwords(ram, next.checked_sub(12)?, 12)?;
    Some(
        u16::from(slot[0]) == duration
            && half(slot, 2) == frame
            && word(slot, 4) == word(c, 0x20)
            && word(slot, 8) == word(c, 0x24),
    )
}
