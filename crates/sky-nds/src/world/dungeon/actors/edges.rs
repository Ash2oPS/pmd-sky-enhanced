//! An ordinary monster can still have an active WAN pose when its OBJ
//! submission is clipped. Check the current guest data, never a cached pose.
use super::super::CAMERA;
use super::{
    CELLS, COUNT, Candidate, Dungeon, ENTITIES, ENTITY_SIZE, Fragment, MONSTER_SIZE, MONSTERS,
    Pose, cell, half, heap, point, word,
};

const GRAPHICS: usize = 0xb0508;
const WAN: usize = 0xb0524;
const SPECIES: usize = 0xb12d0;
const SPECIES_BYTES: usize = 68;
const SPECIES_COUNT: usize = 1155;
const SHADOW_TILE: u16 = 464;

#[path = "edges/border.rs"]
mod border;
#[path = "../motion.rs"]
pub(crate) mod motion;
#[path = "edges/split.rs"]
mod split;
#[path = "edges/strike.rs"]
mod strike;
pub(crate) use strike::Strike;
#[path = "edges/sprint.rs"]
mod sprint;

#[cfg(test)]
#[path = "edges/tests.rs"]
mod tests;

// A frame can be captured while the game prepares its next display list.
// A partial or cleared queue must never authorize off-panel drawing.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Queue {
    Normal,
    Partial,
    Cleared,
    BeforeHit,
}

struct Live<'a> {
    queue: Queue,
    ram: &'a [u8],
    sprites: &'a [u8],
    species: &'a [u8],
    submitted: &'a [[u16; 3]],
    grouped: &'a [u8],
}

impl<'a> Live<'a> {
    fn disabled(ram: &[u8], control: &[u8]) -> Option<bool> {
        heap(ram, word(control, 0x3c), 8 * 112).map(|group| {
            group
                .as_chunks::<8>()
                .0
                .iter()
                .all(|r| [half(r, 0), half(r, 2), half(r, 4)] == [0x200, 0, 0])
        })
    }

    fn read(ram: &'a [u8], attrs: &'a [[u16; 3]; 128], pending: bool) -> Option<Self> {
        Self::scan(ram, attrs, pending).filter(|live| live.queue != Queue::BeforeHit)
    }

    fn scan(ram: &'a [u8], attrs: &'a [[u16; 3]; 128], pending: bool) -> Option<Self> {
        // Check the grouping stage against hardware OAM. If the list was
        // full, an absent object may have lost arbitration, not been clipped.
        let control = heap(ram, word(ram, GRAPHICS), 0x68)?;
        let count = word(control, 0x40) as usize;
        let visible = attrs.iter().position(|a| a[0] & 0x0300 == 0x0200)?;
        if count >= 112
            || count == 1
            || (pending && count == 0)
            || !(2..112).contains(&visible)
            || word(control, 0x20) != 112
            || word(control, 0x38) != 0x0700_0000
            || word(control, 0x64) != 0x0640_0000
            || attrs[visible..].iter().any(|a| a[0] & 0x0300 != 0x0200)
        {
            return None;
        }
        let grouped = heap(ram, word(control, 0x3c), 8 * count)?;
        let submitted = &attrs[..visible];
        let rows = grouped.as_chunks::<8>().0;
        let queue = if pending
            || (count == visible
                && rows
                    .iter()
                    .zip(submitted)
                    .all(|(row, a)| [half(row, 0), half(row, 2), half(row, 4)] == *a))
        {
            Queue::Normal
        } else if (count == 0 || count == visible || count == visible + 4)
            && Self::disabled(ram, control)?
        {
            if count == visible + 4 {
                Queue::BeforeHit
            } else {
                Queue::Cleared
            }
        } else if count >= 2 && rows.iter().all(|row| half(row, 0) & 0x0300 != 0x0200) {
            Queue::Partial
        } else {
            return None;
        };
        let address = word(ram, SPECIES).checked_sub(8)?;
        let md = heap(ram, address, 8 + SPECIES_COUNT * SPECIES_BYTES)?;
        if &md[..4] != b"MD\0\0" || word(md, 4) != SPECIES_COUNT as u32 {
            return None;
        }
        let sprites = heap(ram, word(ram, WAN), 56 * 96)?;
        Some(Self {
            queue,
            ram,
            sprites,
            species: &md[8..],
            submitted,
            grouped,
        })
    }

    fn queued(&self, fragment: Fragment) -> bool {
        self.grouped
            .as_chunks::<8>()
            .0
            .iter()
            .filter(|row| {
                [half(&row[..], 0), half(&row[..], 2), half(&row[..], 4)] == fragment.attributes
            })
            .count()
            == 1
    }

    fn submitted(&self, fragment: Fragment) -> Option<bool> {
        let mut hits = self
            .submitted
            .iter()
            .filter(|row| **row == fragment.attributes);
        let hit = hits.next().is_some();
        hits.next().is_none().then_some(hit)
    }

    // Reject a repurposed species slot, a stale animation frame, or an
    // image whose sparse run list is no longer the one used by the control.
    fn graphics(&self, actor: &Candidate<'_>, pose: &Pose<'_>, size: u8) -> Option<()> {
        let c = actor.control;
        let md = self
            .species
            .as_chunks::<SPECIES_BYTES>()
            .0
            .get(usize::from(actor.actor.kind))?;
        let wan = self
            .sprites
            .as_chunks::<56>()
            .0
            .get(usize::from(half(c, 0x70)))?;
        if md[0x2e] != size
            || wan[0x21] != 2
            || half(wan, 0x22) != 0
            || half(wan, 0x24) != half(md, 0x10)
            || half(wan, 0x2c) as i16 <= 0
        {
            return None;
        }
        let asset = heap(self.ram, word(wan, 0x30), 10)?;
        let anim = heap(self.ram, word(asset, 0), 8)?;
        let image = heap(self.ram, word(asset, 4), 16)?;
        if half(asset, 8) != 1
            || word(anim, 0) != word(c, 0x54)
            || word(anim, 4) != word(c, 0x50)
            || word(image, 0) != word(c, 0x58)
            || word(image, 4) != word(c, 0x5c)
            || half(image, 10) != 0
            || half(pose.frame, 0) >= half(image, 14)
        {
            return None;
        }
        let advance = word(c, 0x4c).checked_sub(word(c, 0x48))?;
        if !(12..=504).contains(&advance) || !advance.is_multiple_of(12) {
            return None;
        }
        let current = heap(self.ram, word(c, 0x4c).checked_sub(12)?, 12)?;
        (half(current, 2) == half(c, 0x3a)
            && (1..=u16::from(current[0])).contains(&half(c, 6))
            && word(current, 4) == word(c, 0x20)
            && word(current, 8) == word(c, 0x24))
        .then_some(())
    }
}

// One sparse nibble stream, expanded to bytes for team allocations.
fn texture(ram: &[u8], c: &[u8], pose: &Pose<'_>, byte: &impl Fn(usize) -> u8) -> Option<()> {
    let index = usize::from(half(pose.frame, 0));
    if index >= 1024 {
        return None;
    }
    let table = heap(ram, word(c, 0x58), 4 * (index + 1))?;
    let runs = word(table, index * 4);
    let base = usize::from(pose.body.attributes[2] & 1023) * 128;
    let packed = (pose.width * pose.height / 2) as usize;
    let wide = c[0x41] & 16 != 0;
    if base + (packed << usize::from(wide)) > 128 * 1024 {
        return None;
    }
    let mut used = 0;
    let mut opaque = false;
    for n in 0..=64 {
        let run = heap(ram, runs.checked_add(12 * n)?, 12)?;
        let len = word(run, 4) as usize;
        if len == 0 {
            return (opaque && used == packed).then_some(());
        }
        if len > packed - used {
            return None;
        }
        let data = match word(run, 0) {
            0 => None,
            addr => Some(heap(ram, addr, len)?),
        };
        for j in 0..len {
            let px = data.map_or(0, |row| row[j]);
            opaque |= px != 0;
            let at = used + j;
            let mismatch = if wide {
                byte(base + 2 * at) != px & 15 || byte(base + 2 * at + 1) != px >> 4
            } else {
                byte(base + at) != px
            };
            if mismatch {
                return None;
            }
        }
        used += len;
    }
    None
}

fn colors(ram: &[u8], c: &[u8], color: &impl Fn(bool, usize) -> u16) -> Option<()> {
    let desc = heap(ram, word(c, 0x5c), 16)?;
    if word(desc, 4) != 0x0010_0000 || word(desc, 8) != 0x00ff_0000 {
        return None;
    }
    let src = heap(ram, word(desc, 0), 64)?;
    let wide = c[0x41] & 16 != 0;
    let base = usize::from(c[0x41] & 15) * if wide { 256 } else { 16 };
    for (n, &[r, g, b, _]) in src.as_chunks::<4>().0.iter().enumerate().skip(1) {
        let packed = u16::from(r >> 3) | (u16::from(g >> 3) << 5) | (u16::from(b >> 3) << 10);
        if color(wide, base + n) & 0x7fff != packed {
            return None;
        }
    }
    Some(())
}

fn shadow(actor: &Candidate<'_>, body: Fragment, size: u8, team: bool) -> Fragment {
    let c = actor.control;
    let (x, y) = point(c, 0x1c);
    let (dx, dy) = point(c, 0x24);
    let x = x + dx - if size == 0 { 4 } else { 8 };
    let y = y + dy - 4;
    let shape = if size == 0 { 0x2000 } else { 0x6000 };
    let tile = SHADOW_TILE + u16::from(size) + 4 * u16::from(team);
    Fragment {
        identity: body.identity | (1 << 62),
        attributes: [shape | (y as u16 & 255), x as u16 & 511, 0x0c00 | tile],
        x,
        y,
    }
}

// Do not treat arbitrary data in the shared shadow slots as scenery. The
// two regular sizes use a solid shadow, with a separate outline for allies.
fn shadow_shape(shade: Fragment, team: bool, byte: &impl Fn(usize) -> u8) -> bool {
    let wide = shade.attributes[0] & 0x4000 != 0;
    let base = usize::from(shade.attributes[2] & 1023) * 128;
    let len = if wide { 128 } else { 64 };
    let mut count = 0;
    let mut indices = [0_u8; 3];
    let mut used = 0;
    for n in 0..len {
        let value = byte(base + n);
        if value == 0 {
            continue;
        }
        count += 1;
        if !indices.contains(&value) {
            if used == indices.len() {
                return false;
            }
            indices[used] = value;
            used += 1;
        }
    }
    let expected = match (wide, team) {
        (false, false) => (28, 1),
        (true, false) => (64, 1),
        (false, true) => (36, 3),
        (true, true) => (96, 3),
    };
    (count, used) == expected
}

impl Dungeon<'_> {
    // Both observed two-piece layouts occupy six consecutive 128-byte
    // units. Check other live controls even if a body was never submitted.
    fn exclusive_parts(&self, actor: &Candidate<'_>) -> bool {
        self.exclusive_units(actor, 6)
    }

    fn exclusive_units(&self, actor: &Candidate<'_>, units: usize) -> bool {
        let start = usize::from(half(actor.control, 0x32));
        let end = start + units;
        let d = self.scene.data;
        end <= 1024
            && (0..COUNT).all(|i| {
                let e = ENTITIES + i * ENTITY_SIZE;
                if word(d, e) != 1 || half(d, e + 0x26) == actor.actor.id {
                    return true;
                }
                let c = e + 0x2c;
                let position = usize::from(half(d, c + 0x32));
                let bound = position + if d[c + 0x41] < 16 { 6 } else { 8 };
                end <= position || start >= bound
            })
    }

    fn grounded(&self, slot: usize) -> bool {
        let d = self.scene.data;
        let m = MONSTERS + slot * MONSTER_SIZE;
        let e = ENTITIES + slot * ENTITY_SIZE;
        d[m + 0x160] == 1
            && d[m + 0x220] <= 1
            && d[m + 0x165] == 0
            && d[m + 0x10b] == 0
            && d[m + 0x23f] == 0
            && d[e + 0xb3] == 0
            && word(d, e + 0x1c) == 0
            && d[m + 0x172] == 0
            && d[m + 0x174] == 0
    }

    /// On the first tick of a turn, the pixels can still be stationary.
    /// Require a real queued change to the object list, in addition to the
    /// adjacent reservation, before using the previous on-screen marker.
    pub(crate) fn check_step_start(&mut self, oam: &[u8]) {
        let d = self.scene.data;
        let old = point(d, CAMERA + 4);
        let at = (word(d, CAMERA + 16) - self.scene.address) as usize;
        if old == self.scene.focus
            || d[CAMERA + 0x2c] != 0
            || d[CAMERA + 0x2f] != 1
            || d[CAMERA + 0x35] != 0
            || self.origin != point(d, CAMERA + 8)
            || self.origin != point(d, CAMERA + 12)
            || self.origin != (old.0 * 24 - 116, old.1 * 24 - 92)
            || cell(old).is_none()
            || (self.scene.focus.0 - old.0).abs() > 1
            || (self.scene.focus.1 - old.1).abs() > 1
            || point(d, at + 8) != old
            || word(d, at + 12) != ((self.origin.0 + 128) << 8) as u32
            || word(d, at + 16) != ((self.origin.1 + 108) << 8) as u32
            || oam.len() < 1024
        {
            return;
        }
        let attrs =
            std::array::from_fn(|i| [half(oam, i * 8), half(oam, i * 8 + 2), half(oam, i * 8 + 4)]);
        self.awaiting_start =
            Live::read(self.ram, &attrs, false).is_some_and(|live| live.queue == Queue::Partial);
    }

    /// Return pairs in signed panel coordinates, without touching OAM. The
    /// caller independently checks overlap, palette mode and available slots.
    pub(crate) fn edge_pairs(
        &self,
        attrs: &[[u16; 3]; 128],
        byte: impl Fn(usize) -> u8,
        color: impl Fn(bool, usize) -> u16,
        mut add: impl FnMut(Fragment, Fragment, Option<Fragment>),
    ) {
        let d = self.scene.data;
        if !self.linear_objects || self.terrain.is_none() {
            return;
        }
        let pending = self.pending_scroll();
        let opening = d[CAMERA + 0x31] != 0;
        if opening
            && (d[CAMERA + 0x31] != 1
                || d[CAMERA + 0x20] != 3
                || d[CAMERA + 0x2f] != 1
                || d[CAMERA + 0x35] != 0
                || d[CAMERA + 0x2c] != 0
                || pending
                || self.origin != point(d, CAMERA + 8))
        {
            return;
        }
        let Some(live) = Live::scan(self.ram, attrs, pending) else {
            return;
        };
        if live.queue == Queue::BeforeHit {
            if !opening {
                self.impact_pairs(&live, &byte, &color, add);
            }
            return;
        }
        for slot in 0..COUNT {
            let Some(actor) = self.animation(slot) else {
                continue;
            };
            let c = actor.control;
            let Some(mut pose) = actor.first_part(self.ram, usize::from(half(c, 0x3a))) else {
                continue;
            };
            let e = ENTITIES + slot * ENTITY_SIZE;
            let m = MONSTERS + slot * MONSTER_SIZE;
            let team = d[m + 6] == 0;
            let size = d[m + 0x220];
            if !self.grounded(slot) || half(c, 0x1a) != 0xc00 {
                continue;
            }
            let mut shade = shadow(&actor, pose.body, size, team);
            let sw = if size == 0 { 8 } else { 16 };
            if !shadow_shape(shade, team, &byte) {
                continue;
            }
            // The floor tutorial can keep the camera in its opening state.
            // Only annotate fully submitted idle allies still in their
            // initial formation; never extend a clipped command.
            if opening {
                if team
                    && slot < 4
                    && point(d, e + 8) == (-2, -2)
                    && half(d, e + 0xae) == 0x0707
                    && let Some((body, ground)) = self.resident_pair(pose.body, &live, &byte)
                {
                    add(body, ground, None);
                }
                continue;
            }
            if slot == 0
                && team
                && size == 1
                && live.submitted(shade).is_none()
                && let Some((other, disk)) = self.crossing(&live, &byte, &color)
            {
                add(pose.body, shade, None);
                add(other, disk, None);
                continue;
            }
            if team
                && size == 1
                && d[e + 0xae] == 2
                && self.exclusive_parts(&actor)
                && colors(self.ram, c, &color).is_some()
                && let Some((main, ground, side)) = self.packed_attack(pose.body, &live, &byte)
            {
                add(main, ground, Some(side));
                continue;
            }
            if (pose.split() || half(c, 0) & 0x800 != 0)
                && let Some((main, ground, side)) =
                    self.border_group(&live, &actor, shade, &byte, &color)
            {
                add(main, ground, side);
                continue;
            }
            // The announced pose may be a single object while the resident
            // step still owns both a core and a strip. Require an exact
            // uploaded clock in addition to the complete hardware triple.
            let old_strip = team
                && size == 0
                && !pending
                && !pose.split()
                && live.queue != Queue::Partial
                && half(c, 0) & 0x800 != 0
                && matches!(d[e + 0xae], 0 | 7)
                && actor
                    .first_part(self.ram, usize::from(half(c, 0x3c)))
                    .is_some_and(|p| p.split());
            if old_strip
                && self.exclusive_parts(&actor)
                && live.graphics(&actor, &pose, size).is_some()
                && colors(self.ram, c, &color).is_some()
                && let Some((main, ground, side)) = live.split(&actor, shade, (0, 0), &byte)
                && self.motion(main, ground, Some(side), &byte).is_some()
            {
                add(main, ground, Some(side));
                continue;
            }
            // The WAN controller can already name the next frame before
            // the previous body and disk leave the hardware object list.
            if live.queue != Queue::Normal
                || (!pending
                    && half(c, 0) & 0x800 != 0
                    && (pose.split()
                        || live.submitted(pose.body) != Some(true)
                        || live.submitted(shade) != Some(true)))
            {
                if actor.discovered
                    && let Some((body, ground)) = self.resident_pair(pose.body, &live, &byte)
                {
                    add(body, ground, None);
                    continue;
                }
                if live.queue != Queue::Normal {
                    continue;
                }
            }
            if (pose.split() || pending)
                && team
                && size == 0
                && live.graphics(&actor, &pose, size).is_some()
                && colors(self.ram, c, &color).is_some()
            {
                let (nx, ny) = point(d, CAMERA + 8);
                let scroll = (nx - self.origin.0, ny - self.origin.1);
                if let Some((main, shadow, side)) = live.split(&actor, shade, scroll, &byte) {
                    add(main, shadow, Some(side));
                    continue;
                }
            }
            if pose.split() {
                continue;
            }
            if !pending
                && pose.intersects()
                && actor.discovered
                && live.submitted(pose.body) == Some(true)
                && live.submitted(shade) == Some(true)
            {
                add(pose.body, shade, None);
                continue;
            }
            if self.sprinting() || pending {
                if live.graphics(&actor, &pose, size).is_none()
                    || colors(self.ram, c, &color).is_none()
                {
                    continue;
                }
                let (nx, ny) = point(d, CAMERA + 8);
                let scroll = (nx - self.origin.0, ny - self.origin.1);
                if let Some((p, s)) = live.sprint_pair(&actor, pose.body, shade, scroll, &byte) {
                    add(p, s, None);
                    continue;
                }
                if pending {
                    if let Some((shown, disk)) = self.run_before_hit(&live, pose.body, shade, &byte)
                    {
                        add(shown, disk, None);
                        continue;
                    }
                    let (x, y) = point(d, e + 8);
                    let anchor = (x * 24 + 12 - self.origin.0, y * 24 + 16 - self.origin.1);
                    let Some(old) = live.previous(&actor, self.ram, shade, anchor) else {
                        continue;
                    };
                    (pose, shade) = old;
                }
            }
            let body = pose.body;
            let (Some(submitted), Some(grounded)) = (live.submitted(body), live.submitted(shade))
            else {
                continue;
            };
            // The whole room need not be visible on a dark floor. Neither
            // minimap powers nor a terrain-only extension grant actor sight.
            let (tx, ty) = point(d, e + 4);
            let Some(n) = cell((tx, ty)) else {
                continue;
            };
            let tile = CELLS + n * 20;
            if (!self.scene.lit && (self.scene.room >= 32 || d[tile + 7] != self.scene.room))
                || (actor.actor.x - 12 - tx * 24).abs() > 24
                || (actor.actor.y - 16 - ty * 24).abs() > 24
                || !matches!(
                    self.extension(actor.actor.x, actor.actor.y - 1),
                    Some((_, false))
                )
            {
                continue;
            }
            // In a naturally lit hallway, the live shadow can precede
            // exploration of its map cell. A map marker is never a witness.
            let surveyed = actor.discovered && half(d, tile + 2) == 3;
            let ahead = grounded
                && !submitted
                && d[CAMERA + 0x24] == 1
                && d[CAMERA + 0x23] == 0
                && d[CAMERA + 0x21] == 0
                && self.scene.room == 0xff
                && d[tile + 7] == 0xff
                && self.index(actor.actor.x, actor.actor.y - 1) == Some(n);
            if !(surveyed || ahead) || (pending && !ahead) {
                continue;
            }
            if !submitted || !grounded {
                if !submitted && pose.intersects() {
                    continue;
                }
                if !grounded
                    && shade.x < 256
                    && shade.y < 192
                    && shade.x + sw > 0
                    && shade.y + 8 > 0
                {
                    continue;
                }
                if !self.clipped(&actor, &pose, slot, &live)
                    || live.graphics(&actor, &pose, size).is_none()
                    || texture(self.ram, c, &pose, &byte).is_none()
                    || colors(self.ram, c, &color).is_none()
                {
                    continue;
                }
            }
            add(body, shade, None);
        }
    }

    fn clipped(
        &self,
        actor: &Candidate<'_>,
        pose: &Pose<'_>,
        slot: usize,
        live: &Live<'_>,
    ) -> bool {
        let d = self.scene.data;
        let e = ENTITIES + slot * ENTITY_SIZE;
        let m = MONSTERS + slot * MONSTER_SIZE;
        let c = actor.control;
        let (x, y) = point(d, e + 4);
        let target = word(d, CAMERA + 16);
        let Some(leader) = target.checked_sub(self.scene.address + ENTITIES as u32) else {
            return false;
        };
        let leader = leader as usize / ENTITY_SIZE;
        if leader >= COUNT
            || d[MONSTERS + MONSTER_SIZE * leader + 0xf1] != 0
            || d[MONSTERS + MONSTER_SIZE * leader + 7] != 1
            || !self
                .candidate(leader)
                .and_then(|a| a.pose(self.ram))
                .is_some_and(|p| p.intersects() && live.submitted(p.body) == Some(true))
            || (x - self.scene.focus.0).abs() > 6
            || (y - self.scene.focus.1).abs() > 5
            || d[e + 34] != 0
            || d[e + 0x28] != 0
            || d[m + 0x10a] != 99
            || d[m + 0xd8] != 0
            || d[m + 0x173] != 0
            || word(d, m + 0x218) != 0
            || word(d, m + 0x21c) != 0
            || half(d, m + 2) != half(d, m + 4)
            || half(d, e + 0xa8) != half(c, 0x70)
            || word(c, 0)
                != if self.pending_scroll() {
                    0x0231_8800
                } else {
                    0x0231_8000
                }
            || half(c, 4) != 1
            || (!self.pending_scroll() && half(c, 0x3a) != half(c, 0x3c))
            || word(c, 0x24) != 0
            || half(pose.frame, 8) != 0x0c00
            || half(pose.frame, 4) & 0x3f00 != 0x0100
            || (c[0x41] & 16 != 0) != (d[m + 6] == 0)
            || pose.width > 32
            || pose.height > 32
        {
            return false;
        }
        let (sx, sy) = if self.pending_scroll() {
            let (x, y) = point(d, e + 8);
            let (cx, cy) = point(d, CAMERA + 4);
            if cell((x, y)).is_none() || (x - cx).abs() > 6 || (y - cy).abs() > 5 {
                return false;
            }
            (x * 24 + 12 - self.origin.0, y * 24 + 16 - self.origin.1)
        } else {
            point(c, 0x1c)
        };
        if !(pose.body.x..pose.body.x + pose.width).contains(&sx)
            || !(pose.body.y..=pose.body.y + pose.height + 4).contains(&sy)
        {
            return false;
        }
        let base = usize::from(half(c, 0x32)) * 128;
        let end = base + (pose.width * pose.height) as usize / if c[0x41] < 16 { 2 } else { 1 };
        (0..COUNT).all(|other| {
            let at = ENTITIES + ENTITY_SIZE * other;
            if other == slot || word(d, at) != 1 {
                return true;
            }
            let ctrl = at + 0x2c;
            let start = usize::from(half(d, ctrl + 0x32)) * 128;
            let bound = start + if d[ctrl + 0x41] < 16 { 512 } else { 1024 };
            half(d, at + 0x26) != actor.actor.id
                && (end <= start || base >= bound)
                && point(d, ctrl + 0x1c) != (sx, sy)
        })
    }
}
