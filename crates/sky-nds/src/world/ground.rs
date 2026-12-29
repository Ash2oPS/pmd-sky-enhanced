//! Read-only C2SP ground map (EXP-0035). References live for this frame only.
//! The caller owns the texture, palette, composition, cutscene and visibility rules.
#![forbid(unsafe_code)]

#[path = "ground/edges.rs"]
mod edges;
#[path = "ground/fragments.rs"]
mod fragments;
#[path = "ground/relief.rs"]
mod relief;
#[path = "ground/shadows.rs"]
mod shadows;
#[cfg(test)]
#[path = "ground/tests.rs"]
mod tests;

pub(crate) use edges::Pulse;
use std::ops::Range;

const OVERLAY_GROUP: usize = 0x000a_fad4;
const MAP_POINTER: usize = 0x0032_5800;
const ACTOR_POINTER: usize = 0x0032_583c;
const ACTOR_BYTES: usize = 0x250;
const ACTORS: usize = 24;
const STRIDE: usize = 64;
const SCENE_BYTES: usize = 0x55c;
const PANEL: (i32, i32) = (256, 192);

// All fixed offsets below are inside a slice whose full length was checked.
#[inline]
fn half(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

#[inline]
fn word(bytes: &[u8], at: usize) -> u32 {
    u32::from(half(bytes, at)) | (u32::from(half(bytes, at + 2)) << 16)
}

fn pair(bytes: &[u8], at: usize) -> (i32, i32) {
    (word(bytes, at) as i32, word(bytes, at + 4) as i32)
}

// Reject the program, overlay code, address mirrors, and misaligned heap pointers.
fn heap(ram: &[u8], pointer: u32, length: usize) -> Option<&[u8]> {
    if pointer & 3 != 0 {
        return None;
    }
    heap_halfwords(ram, pointer, length)
}

fn heap_halfwords(ram: &[u8], pointer: u32, length: usize) -> Option<&[u8]> {
    if !(0x0209_0000..0x022d_cb80).contains(&pointer) || pointer & 1 != 0 {
        return None;
    }
    let start = (pointer - 0x0200_0000) as usize;
    ram.get(..0x2d_cb80)?.get(start..start.checked_add(length)?)
}

#[derive(Clone, Copy, Default)]
struct Layer<'a> {
    layout: &'a [u8],
    chunks: &'a [u8],
    tiles: u16,
}

impl<'a> Layer<'a> {
    fn read(ram: &'a [u8], scene: &[u8], slot: usize, bg: usize, rows: usize) -> Option<Self> {
        let spec = 0x1c8 + 12 * slot;
        let mut tiles = half(scene, spec);
        if tiles == 0 {
            return None;
        }
        // Animated BPA tiles follow the ordinary BPC characters in VRAM.
        for n in 1..=4 {
            tiles = tiles.checked_add(half(scene, spec + 2 * n))?;
        }
        let count = usize::from(half(scene, spec + 10));
        let capacity = if bg == 2 { 512 } else { 1024 };
        if tiles > 1024 || !(1..=capacity).contains(&count) {
            return None;
        }

        // The scene and active renderer must refer to the same resolved tables.
        let table = |offset, length| {
            let at = offset + slot * 4;
            let source = word(scene, at);
            if source != word(scene, at - 0xb0) {
                return None;
            }
            heap(ram, source, length)
        };
        let chunks = table(0x2dc, count * 18)?;
        let layout = table(0x2e4, rows * STRIDE * 2)?;
        if chunks[..18] != [0; 18] {
            return None;
        }
        Some(Self {
            layout,
            chunks,
            tiles,
        })
    }

    #[inline]
    fn tile(&self, x: usize, y: usize) -> Option<u16> {
        let slot = (y / 3) * STRIDE + x / 3;
        let chunk = usize::from(half(self.layout, 2 * slot));
        let at = chunk * 18 + 2 * (3 * (y % 3) + x % 3);
        if at >= self.chunks.len() {
            return None;
        }
        let entry = half(self.chunks, at);
        ((entry & 1023) < self.tiles).then_some(entry)
    }
}

/// Positions are collision centers in world pixels, independent of OAM culling.
/// Presence in this iterator does not grant permission to display the actor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Actor {
    pub id: u16,
    pub kind: u16,
    pub x: i32,
    pub y: i32,
    pub direction: u8,
    pub height: i32,
}

/// Correlation candidate only. Require a unique exact match to the current
/// OAM in both directions. Never enqueue this prediction for display.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Fragment {
    pub identity: u64,
    pub attributes: [u16; 3],
    pub x: i32,
    pub y: i32,
}

pub(crate) struct Ground<'a> {
    ram: &'a [u8],
    camera: (i32, i32),
    queued_camera: (i32, i32),
    bounds: (i32, i32),
    identity: u64,
    first: usize,
    layers: [Layer<'a>; 2],
    actors: &'a [u8],
    actor_base: u32,
    linear_objects: bool,
}

impl<'a> Ground<'a> {
    // Panel assignment only. These story inserts use a single painting or
    // dialogue on A. The host must still verify that B is entirely black.
    pub(crate) fn story_insert(ram: &[u8], io: &[u8]) -> bool {
        if ram.len() < MAP_POINTER + 4
            || io.len() < 0x306
            || word(ram, OVERLAY_GROUP) != 13
            || word(io, 0) != 0xc021_1f18
            || half(io, 0x304) & 0x8203 != 0x0203
            || word(io, 0x64) >> 31 != 0
        {
            return false;
        }
        let Some(scene) = heap(ram, word(ram, MAP_POINTER), SCENE_BYTES) else {
            return false;
        };
        half(scene, 0) == 1
            && matches!(
                (half(scene, 0x1be), scene[0x1e0], scene[0x1e1]),
                (337, 78, 30) | (287, 66, 24) | (344, 33, 24) | (211 | 212, 48, 39)
            )
    }

    /// Probe EU revision 0 with a reader of halfwords at BG-A byte offsets.
    /// Supports regular, bounded maps with one shared camera on engine A.
    pub(crate) fn probe(ram: &'a [u8], io9: &[u8], bg: impl FnMut(usize) -> u16) -> Option<Self> {
        Self::scanout(ram, io9, bg, None)
    }

    pub(super) fn scanout(
        ram: &'a [u8],
        io9: &[u8],
        mut bg: impl FnMut(usize) -> u16,
        previous: Option<(u64, (i32, i32))>,
    ) -> Option<Self> {
        let ram = ram.get(..0x40_0000)?;
        let io = io9.get(..0x20)?;
        let display = word(io, 0);
        if word(ram, OVERLAY_GROUP) != 13 || display & 0x0003_0087 != 0x0001_0000 {
            return None;
        }
        let scene = heap(ram, word(ram, MAP_POINTER), SCENE_BYTES)?;
        let count = usize::from(half(scene, 0x1e4));
        let routine = match count {
            1 => 0x022e_f3ec,
            2 => 0x022e_f6d8,
            _ => return None,
        };
        let width = i32::from(scene[0x1e0]);
        let height = i32::from(scene[0x1e1]);
        let cols = i32::from(scene[0x1e2]);
        let rows = i32::from(scene[0x1e3]);
        let bounds = (width * 8, height * 8);
        let limit = (bounds.0 - PANEL.0, bounds.1 - PANEL.1);
        let camera = pair(scene, 0x200);
        let location = half(scene, 0x1be);
        if half(scene, 0) != 1
            || location == u16::MAX
            || cols > 62
            || rows > 62
            // A screen-wide corridor uses only two columns of its last
            // three-tile chunk. Never expose the padded 33rd column.
            || (cols * 3 != width && (width, cols) != (32, 11))
            || rows * 3 != height
            || half(scene, 0x210) != 1
            || half(scene, 0x214) as usize != count
            || scene[0x216] != 0
            || pair(scene, 0x218) != (cols, rows)
            || pair(scene, 0x220) != limit
            || word(scene, 0x228) != routine
            || !(0..=limit.0).contains(&camera.0)
            || !(0..=limit.1).contains(&camera.1)
            || pair(scene, 0x244) != camera
        {
            return None;
        }

        // The script can commit the next camera a VBlank before the two
        // hardware planes move. Require the previous origin, the same map
        // and a full tile check. Never carry pixels or actors between frames.
        let queued = pair(scene, 0x25c);
        let scroll = (
            i32::from(half(io, 0x1c) & 511),
            i32::from(half(io, 0x1e) & 255),
        );
        let delayed = scroll != queued;
        let queued_camera = camera;
        let camera = if delayed {
            let (_, old) = previous?;
            if old.0.abs_diff(camera.0) > 2
                || old.1.abs_diff(camera.1) > 2
                || !(0..=limit.0).contains(&old.0)
                || !(0..=limit.1).contains(&old.1)
                || !(0..512).contains(&queued.0)
                || !(0..256).contains(&queued.1)
                || (queued.0 + old.0 - camera.0) & 511 != scroll.0
                || (queued.1 + old.1 - camera.1) & 255 != scroll.1
            {
                return None;
            }
            old
        } else {
            camera
        };
        let first = 4 - count;
        let mut layers = [Layer::default(); 2];
        let mut visible = false;
        for (slot, index) in (first..4).enumerate() {
            let layer = Layer::read(ram, scene, slot, index, rows as usize)?;
            // 512 x 256 text plane, 4 bpp. Both the character and map bases
            // have to agree with the sampled layout before using its entries.
            let control = half(io, 8 + 2 * index);
            let format = if index == 2 { 0x5c10 } else { 0x5e18 };
            let x = i32::from(half(io, 0x10 + 4 * index) & 511);
            let y = i32::from(half(io, 0x12 + 4 * index) & 255);
            if display & (1 << (8 + index)) == 0
                || display & 0x3f00_0000 != 0
                || control & !3 != format
                || (x, y) != scroll
                || (x - camera.0) & 7 != 0
                || (y - camera.1) & 7 != 0
            {
                return None;
            }
            let base = usize::from((control >> 8) & 31) * 2048;
            let mut occupied = false;
            let mut check = |dx: i32, dy: i32| -> Option<bool> {
                let col = ((x + dx) as usize / 8) & 63;
                let row = ((y + dy) as usize / 8) & 31;
                let at = base + (col / 32) * 2048 + row * 64 + col % 32 * 2;
                let tile =
                    layer.tile((camera.0 + dx) as usize / 8, (camera.1 + dy) as usize / 8)?;
                (bg(at) == tile).then_some(tile & 1023 != 0)
            };
            for dy in [0, 95, 191] {
                for dx in [0, 127, 255] {
                    occupied |= check(dx, dy)?;
                }
            }
            // Some corners, including the damaged tower, are painted
            // entirely on BG2. Others have only a narrow strip on BG3.
            // Check every visible back tile when all nine anchors are empty.
            if delayed || (index == 3 && !occupied) {
                for j in (0..PANEL.1 + (y & 7)).step_by(8) {
                    for i in (0..PANEL.0 + (x & 7)).step_by(8) {
                        occupied |= check((i - (x & 7)).max(0), (j - (y & 7)).max(0))?;
                    }
                }
            }
            visible |= occupied;
            layers[index - 2] = layer;
        }
        if !visible {
            return None;
        }
        // Distinguish variants sharing dimensions and tile counts. Never use
        // camera coordinates, palette animation, or recycled heap addresses.
        let identity = u64::from(location) << 48
            | u64::from(layers[0].tiles) << 32
            | u64::from(layers[1].tiles) << 16
            | u64::from(half(scene, 0x1e0));
        if delayed && previous?.0 != identity {
            return None;
        }
        let actor_base = word(ram, ACTOR_POINTER);
        let actors = heap(ram, actor_base, ACTORS * ACTOR_BYTES).unwrap_or_default();
        Some(Self {
            ram,
            camera,
            queued_camera,
            bounds,
            identity,
            first,
            layers,
            actors,
            actor_base,
            linear_objects: display & 0x0030_1010 == 0x0020_1010,
        })
    }

    pub(crate) fn camera(&self) -> (i32, i32) {
        self.camera
    }

    pub(crate) fn pending_pan(&self) -> bool {
        self.camera != self.queued_camera
    }

    pub(crate) fn bounds(&self) -> (i32, i32) {
        self.bounds
    }

    /// A frame-pair continuity hint. The caller must also reject camera jumps.
    pub(crate) fn identity(&self) -> u64 {
        self.identity
    }

    pub(crate) fn layers(&self) -> Range<usize> {
        self.first..4
    }

    /// Resolved layout and dictionary, excluding changing tile pixels and
    /// palette entries. A variant may replace blocks without moving the camera.
    pub(crate) fn relief_tables(&self) -> [&[u8]; 4] {
        let [near, far] = self.layers;
        [near.layout, near.chunks, far.layout, far.chunks]
    }

    /// Raw DS text entry at world pixel (x, y). The low three position bits
    /// address the texel within this tile before the entry's two flips.
    #[inline]
    pub(crate) fn entry(&self, bg: usize, x: i32, y: i32) -> Option<u16> {
        if !self.layers().contains(&bg)
            || !(0..self.bounds.0).contains(&x)
            || !(0..self.bounds.1).contains(&y)
        {
            return None;
        }
        self.layers[bg - 2].tile(x as usize / 8, y as usize / 8)
    }

    pub(crate) fn actors(&self) -> impl Iterator<Item = Actor> + '_ {
        let (width, height) = self.bounds;
        let base = self.actor_base;
        self.actors
            .as_chunks::<ACTOR_BYTES>()
            .0
            .iter()
            .enumerate()
            .filter_map(move |(n, data)| {
                // The enabled byte can outlive the routine. Require a live actor
                // dispatch, a self-reference, and two consistent slot numbers.
                let id = half(data, 0);
                if data[4] != 1
                    || usize::from(id) != n
                    || word(data, 0x38) != 0x0232_23ac
                    || word(data, 0x3c) != base + (n * ACTOR_BYTES) as u32
                    || half(data, 0x40) != 3
                    || half(data, 0x42) != id
                    || data[0x15a] >= 8
                {
                    return None;
                }
                let low = pair(data, 0x15c);
                let high = pair(data, 0x164);
                let midpoint = |a: i32, b: i32, size: i32| {
                    let v = ((i64::from(a) + i64::from(b)) >> 9) as i32;
                    (a <= b && (0..size).contains(&v)).then_some(v)
                };
                Some(Actor {
                    id,
                    kind: half(data, 2),
                    x: midpoint(low.0, high.0, width)?,
                    y: midpoint(low.1, high.1, height)?,
                    direction: data[0x15a],
                    height: word(data, 0x16c) as i32 >> 8,
                })
            })
    }
}
