//! Read-only C2SP dungeon background for a single frame. See EXP-0034.
//! Compare the resolved RAM table to the native A3 map before exposing it.
#![forbid(unsafe_code)]

#[path = "dungeon/actors.rs"]
mod actors;
mod anchors;
pub(crate) use actors::motion;
#[path = "dungeon/conditions.rs"]
pub(crate) mod conditions;
#[path = "dungeon/contact.rs"]
mod contact;
#[path = "dungeon/decor.rs"]
pub(crate) mod decor;
#[path = "dungeon/emission.rs"]
pub(crate) mod emission;
#[path = "dungeon/items.rs"]
mod items;
#[path = "dungeon/minimap.rs"]
pub(crate) mod minimap;
#[path = "moves.rs"]
pub(crate) mod moves;
#[path = "dungeon/party.rs"]
pub(crate) mod party;
#[path = "dungeon/relief.rs"]
pub(crate) mod relief;
#[path = "dungeon/scanout.rs"]
mod scanout;
#[path = "dungeon/stairs.rs"]
mod stairs;
#[path = "dungeon/terrain.rs"]
pub(crate) mod terrain;
mod weather;

#[cfg(test)]
#[path = "dungeon/tests.rs"]
mod tests;

const RAM_BASE: u32 = 0x0200_0000;
const OVERLAY_GROUP: usize = 0x000a_fad4;
const DUNGEON_PTR: usize = 0x0035_4138;
const GEN: usize = 0x40c4;
const CELLS: usize = GEN + 0x1c;
const POINTERS: usize = 0xd2e4;
const PATTERNS: usize = 0x102a8;
const SPECIAL: usize = 0x11ec8;
const ORDINARY: usize = (SPECIAL - PATTERNS) / 18;
const ENTITIES: usize = 0x12b28 + 0x2a4;
const ENTITY_SIZE: usize = 184;
const CAMERA: usize = 0x1a21c;
const WIDTH: usize = 56;
const HEIGHT: usize = 32;
const CELL_COUNT: usize = WIDTH * HEIGHT;
const HIDDEN: u16 = 0x8000;
const TERRAIN_ONLY: u16 = 0x4000;
const PATTERN_MASK: u16 = 0x3fff;

// All callers check their slices once. Dynamic indices are validated separately.
#[inline]
fn half(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

#[inline]
fn word(bytes: &[u8], at: usize) -> u32 {
    u32::from(half(bytes, at)) | (u32::from(half(bytes, at + 2)) << 16)
}

fn point(bytes: &[u8], at: usize) -> (i32, i32) {
    (
        i32::from(half(bytes, at) as i16),
        i32::from(half(bytes, at + 2) as i16),
    )
}

fn cell((x, y): (i32, i32)) -> Option<usize> {
    if (x as u32) < WIDTH as u32 && (y as u32) < HEIGHT as u32 {
        Some(y as usize * WIDTH + x as usize)
    } else {
        None
    }
}

#[inline]
fn descriptor(data: &[u8], slot: u16, x: usize, y: usize) -> u16 {
    let pattern = PATTERNS + 18 * usize::from(slot & PATTERN_MASK);
    half(data, pattern + 2 * (3 * (y % 3) + x % 3))
}

struct Scene<'a> {
    data: &'a [u8],
    address: u32,
    focus: (i32, i32),
    room: u8,
    range: i32,
    lit: bool,
    revealed: bool,
    resetting: bool,
}

impl<'a> Scene<'a> {
    fn read(ram: &'a [u8]) -> Option<Self> {
        let header = ram.get(..DUNGEON_PTR + 8)?;
        let address = word(header, DUNGEON_PTR);
        if word(header, OVERLAY_GROUP) != 14
            || word(header, DUNGEON_PTR + 4) != address
            || !(0x0209_0000..0x022d_cb80).contains(&address)
            || address & 3 != 0
        {
            return None;
        }
        let start = (address - RAM_BASE) as usize;
        let data = header.get(..0x2d_cb80)?.get(start..start + CAMERA + 72)?;
        let focus = point(data, CAMERA);
        let location = CELLS + 20 * cell(focus)?;
        let target = word(data, CAMERA + 0x10);
        let entity = target.checked_sub(address)? as usize;
        let index = entity.checked_sub(ENTITIES)?;
        if index >= 20 * ENTITY_SIZE
            || !index.is_multiple_of(ENTITY_SIZE)
            || word(data, entity) != 1
            || data[CAMERA + 0x22] != 0
            || data[CAMERA + 0x29] != 0
            || data[CAMERA + 0x34] != 0
        {
            return None;
        }
        let range = match data[CAMERA + 0x21] {
            0 => 2,
            n @ 1..=4 => i32::from(n),
            _ => return None,
        };
        let luminous = data[CAMERA + 0x23];
        let natural = data[CAMERA + 0x24];
        if luminous > 1 || natural > 1 {
            return None;
        }
        let revealed =
            luminous == 1 && (0..CELL_COUNT).all(|n| half(data, CELLS + 20 * n + 2) & 1 != 0);
        let scene = Self {
            data,
            address,
            focus,
            room: data[location + 7],
            range,
            lit: luminous == 1 || natural == 1,
            revealed,
            resetting: scanout::cleared_queue(ram),
        };
        if (word(data, location + 12) != target || point(data, entity + 4) != focus)
            && !scene.incoming_step(entity, location)
        {
            return None;
        }
        match data[CAMERA + 0x2f] {
            1 => Some(scene),
            0 if scene.targeting() && scene.team(true).is_some() => Some(scene),
            // A level-up message can focus a partner. The only admitted
            // blank interval still has the leader on the physical scanout.
            0 if scene.partner_dialogue() && scene.team(true).is_some() => Some(scene),
            _ => None,
        }
    }

    fn partner_dialogue(&self) -> bool {
        let d = self.data;
        (d[CAMERA + 0x2f] == 0
            || (self.resetting
                && d[CAMERA + 0x2f] == 1
                && d[CAMERA + 0x3c..CAMERA + 0x44] == [0xff; 8]))
            && d[CAMERA + 0x20] == 3
            && d[CAMERA + 0x35] == 0
            && d[CAMERA + 0x2c] == 0
            && point(d, CAMERA + 8) == (self.focus.0 * 24 - 116, self.focus.1 * 24 - 92)
    }

    fn targeting(&self) -> bool {
        self.data[CAMERA + 0x35] == 1 && self.data[CAMERA + 0x20] == 2
    }

    fn in_sight(&self, n: usize) -> bool {
        self.lit
            || (self.room < 32 && self.data[CELLS + 20 * n + 7] == self.room)
            || ((self.focus.0 - (n % WIDTH) as i32).abs() <= self.range
                && (self.focus.1 - (n / WIDTH) as i32).abs() <= self.range)
    }

    // Only the regular staircase and visible Wonder Tile are qualified.
    // Unknown special graphics fall back to terrain, checked against A3 below.
    fn graphic(&self, n: usize, at: usize, texture: u16) -> Option<u16> {
        let data = self.data;
        let object = word(data, at + 16);
        if object == 0 {
            if half(data, at) & 0x200 != 0 && cell(point(data, GEN + 0x8c20)) == Some(n) {
                let graphic = half(data, GEN + 0x14);
                if matches!(graphic, 27 | 28) {
                    return Some(ORDINARY as u16 + graphic);
                }
            }
            return Some(texture);
        }
        let entity = object.checked_sub(self.address)? as usize;
        let index = entity.checked_sub(ENTITIES)?;
        if index >= 149 * ENTITY_SIZE || !index.is_multiple_of(ENTITY_SIZE) {
            return None;
        }
        if word(data, entity) != 2 || data[entity + 0x20] != 1 {
            return Some(texture);
        }
        let info = word(data, entity + 0xb4).checked_sub(self.address)? as usize;
        if !(0x3fc4..GEN).contains(&info)
            || info & 3 != 0
            || cell(point(data, entity + 4)) != Some(n)
        {
            return None;
        }
        Some(if data[info] == 17 {
            ORDINARY as u16 + 17
        } else {
            texture
        })
    }

    fn pattern(&self, n: usize) -> Option<u16> {
        let at = CELLS + n * 20;
        let texture = half(self.data, at + 4);
        let flags = half(self.data, at + 2);
        if word(self.data, POINTERS + 4 * n) != self.address + at as u32
            || usize::from(texture) >= ORDINARY
            || flags > 3
        {
            return None;
        }
        let mut slot = self.graphic(n, at, texture)?;
        if slot != texture && !self.in_sight(n) {
            slot |= TERRAIN_ONLY;
        }
        if flags != 3 && !(flags == 1 && self.revealed) {
            slot |= HIDDEN;
        }
        Some(slot)
    }
}

/// Eligible monster with a world-space foot position. Never a drawing authorization.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Actor {
    pub id: u16,
    pub kind: u16,
    pub x: i32,
    pub y: i32,
    pub direction: u8,
    pub height: i32,
}

/// A candidate native OBJ. The caller must require a unique live OAM match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Fragment {
    pub identity: u64,
    pub attributes: [u16; 3],
    pub x: i32,
    pub y: i32,
}

/// A frame-local view. Never retain this across a guest write or a frame advance.
pub(crate) struct Dungeon<'a> {
    scene: Scene<'a>,
    ram: &'a [u8],
    linear_objects: bool,
    terrain: Option<terrain::Terrain>,
    origin: (i32, i32),
    awaiting_start: bool,
    slots: [u16; CELL_COUNT],
}

impl<'a> Dungeon<'a> {
    /// When moving, the next cell can be ready in RAM one VBlank before
    /// the scroll registers and OAM latch it. Select the scanout time, never
    /// the future cell. Both candidates still need an exact native tile match.
    fn displayed_origin(scene: &Scene<'_>, io: &[u8]) -> Option<(i32, i32)> {
        let data = scene.data;
        let now = point(data, CAMERA + 8);
        let matches = |(x, y): (i32, i32)| {
            half(io, 0x1c) & 511 == x as u16 & 511 && half(io, 0x1e) & 255 == y as u16 & 255
        };
        let partner = scene.partner_dialogue();
        let cleared = partner && data[CAMERA + 0x3c..CAMERA + 0x44] == [0xff; 8];
        if matches(now) {
            return (!cleared || scene.stationary_fade(io)).then_some(now);
        }
        let previous = point(data, CAMERA + 12);
        let before = point(data, CAMERA + 4);
        let aligned = |(x, y): (i32, i32)| (24 * x - 116, 24 * y - 92);
        // A page switch can advance both software cameras before A2/A3
        // change. Accept only the unique live party member at the actual
        // hardware scroll. Check every exposed tile again below.
        if (scene.targeting() || (partner && scene.lit)) && aligned(scene.focus) == now {
            let party = scene.team(true)?;
            let mut found = None;
            for (slot, member) in party.members.iter().enumerate() {
                let Some(member) = member else { continue };
                let position = point(data, ENTITIES + ENTITY_SIZE * slot + 4);
                let candidate = aligned(position);
                if matches(candidate) {
                    if partner
                        && (member.leader == (data[CAMERA + 0x2f] == 1)
                            || (cleared && (before != position || previous != candidate)))
                    {
                        return None;
                    }
                    if found.replace(candidate).is_some() {
                        return None;
                    }
                }
            }
            return found;
        }
        // The last walking tick can still be displayed two pixels short
        // of the previous cell while the next run instruction is pending.
        let last = aligned(before);
        let walked = |delta: i32| matches!(delta, -2 | 0 | 2);
        if before == scene.focus
            || !matches(previous)
            || cell(before).is_none()
            || (scene.focus.0 - before.0).abs() > 1
            || (scene.focus.1 - before.1).abs() > 1
            || !walked(last.0 - previous.0)
            || !walked(last.1 - previous.1)
        {
            return None;
        }
        match data[CAMERA + 0x2c] {
            1 if aligned(scene.focus) == now => Some(previous),
            // Fast travel may finish before VBlank and clear the running
            // flag. The saved fixed-point position still identifies the
            // exact cell being scanned out.
            0 if scene.final_run_step(previous) => Some(previous),
            // Finishing a normal step can also span a VBlank. The next
            // destination is already reserved but the leader's feet have
            // just reached the old tile. The last two pixels (even on a
            // turn) are still in flight. Confirm both the tile and the
            // fixed-point position, not merely a small scroll delta.
            0 if last == now
                && last != previous
                && data[CAMERA + 0x2f] == 1
                && data[CAMERA + 0x35] == 0 =>
            {
                let entity = (word(data, CAMERA + 16) - scene.address) as usize;
                (point(data, entity + 8) == before
                    && word(data, entity + 12) == ((now.0 + 128) << 8) as u32
                    && word(data, entity + 16) == ((now.1 + 108) << 8) as u32)
                    .then_some(previous)
            }
            _ => None,
        }
    }

    pub(crate) fn sprinting(&self) -> bool {
        self.scene.data[CAMERA + 0x2c] == 1
    }

    pub(crate) fn pending_scroll(&self) -> bool {
        !self.scene.resetting && self.delayed_marker()
    }

    pub(crate) fn delayed_marker(&self) -> bool {
        let data = self.scene.data;
        self.awaiting_start
            || self.origin != point(data, CAMERA + 8)
                && (self.sprinting()
                    || (data[CAMERA + 0x2f] == 1
                        && data[CAMERA + 0x35] == 0
                        && self.origin == point(data, CAMERA + 12)))
    }

    /// The callback reads a little-endian halfword at a byte offset in engine A BG memory.
    pub(crate) fn probe(
        ram: &'a [u8],
        io: &[u8],
        mut bg: impl FnMut(usize) -> u16,
    ) -> Option<Self> {
        let scene = Scene::read(ram)?;
        let data = scene.data;
        io.get(..0x20)?;
        let origin = Self::displayed_origin(&scene, io)?;
        let logical = point(data, CAMERA + 8);
        let display = word(io, 0);
        let ctrl = usize::from(half(io, 0x0e));
        let map = ((display as usize >> 27) & 7) * 65536 + ((ctrl >> 8) & 31) * 2048;
        let chars = ((display as usize >> 24) & 7) * 65536 + ((ctrl >> 2) & 15) * 16384;
        // Only the observed text mode, 512 by 256, four bits per pixel.
        if display & 0x0003_0887 != 0x0001_0800
            || ctrl & 0xc0c0 != 0x4000
            || map + 4096 > 0x80000
            || chars + 32768 > 0x80000
            || (scene.focus.0 * 24 - 116 - logical.0).abs() > 24
            || (scene.focus.1 * 24 - 92 - logical.1).abs() > 24
        {
            return None;
        }
        let mut slots = [0; CELL_COUNT];
        for (n, slot) in slots.iter_mut().enumerate() {
            *slot = scene.pattern(n)?;
        }
        if slots[cell(scene.focus)?] & HIDDEN != 0 {
            return None;
        }

        // Include both partial edges. Never identify an empty map as a live scene.
        let left = origin.0.max(0) as usize / 8;
        let top = origin.1.max(0) as usize / 8;
        let right = ((origin.0 + 256) as usize).div_ceil(8).min(WIDTH * 3);
        let bottom = ((origin.1 + 192) as usize).div_ceil(8).min(HEIGHT * 3);
        let mut first = None;
        let mut varied = false;
        for y in top..bottom {
            for x in left..right {
                let slot = slots[(y / 3) * WIDTH + x / 3];
                let expected = descriptor(data, slot, x, y);
                let offset = map + ((x & 32) << 6) + (y & 31) * 64 + (x & 31) * 2;
                if bg(offset) != expected {
                    return None;
                }
                varied |= *first.get_or_insert(expected) != expected;
            }
        }
        if !varied {
            return None;
        }
        Some(Self {
            terrain: terrain::Terrain::read(&scene, io, &mut bg),
            scene,
            ram,
            linear_objects: display & 0x0030_1010 == 0x0020_1010,
            origin,
            awaiting_start: false,
            slots,
        })
    }

    pub(crate) fn camera(&self) -> (i32, i32) {
        self.origin
    }

    pub(crate) fn bounds(&self) -> (i32, i32) {
        (WIDTH as i32 * 24, HEIGHT as i32 * 24)
    }

    /// Place, floor, tileset and initial spawn/stairs. The caller also checks motion.
    pub(crate) fn identity(&self) -> u64 {
        let data = self.scene.data;
        let spawn = cell(point(data, GEN + 0x8c1c)).unwrap_or(CELL_COUNT);
        let stairs = cell(point(data, GEN + 0x8c20)).unwrap_or(CELL_COUNT);
        (u64::from(half(data, 0x748)) << 48)
            | (u64::from(half(data, GEN + 0x10)) << 32)
            | (u64::from(data[GEN + 0x16]) << 24)
            | ((spawn as u64) << 12)
            | stairs as u64
    }

    #[inline]
    fn index(&self, x: i32, y: i32) -> Option<usize> {
        let (w, h) = self.bounds();
        if (x as u32) < w as u32 && (y as u32) < h as u32 {
            Some(y as usize / 24 * WIDTH + x as usize / 24)
        } else {
            None
        }
    }

    /// World pixels. The visited flag includes the discovered outer walls of a room.
    #[inline]
    pub(crate) fn known(&self, x: i32, y: i32) -> bool {
        self.index(x, y)
            .is_some_and(|n| self.slots[n] & HIDDEN == 0)
    }

    /// A3 text descriptor, including the native palette and both flips.
    #[inline]
    pub(crate) fn entry(&self, x: i32, y: i32) -> Option<u16> {
        let n = self.index(x, y)?;
        let mut slot = self.slots[n];
        if slot & HIDDEN != 0 {
            return None;
        }
        if slot & TERRAIN_ONLY != 0 {
            slot = half(self.scene.data, CELLS + 20 * n + 4);
        }
        Some(descriptor(
            self.scene.data,
            slot,
            x as usize / 8,
            y as usize / 8,
        ))
    }
}
