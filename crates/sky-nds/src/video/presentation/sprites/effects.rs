//! Qualify native effects and stationary items against the live floor.
use super::super::stage::veil;
use super::{
    DisplayList, MAX_PIECES, MAX_SIDE, Memory, Piece, Pose, SIZES, Scene, compositor, word,
};
use crate::{
    video::memory::{OBJ, OBJ_EXT},
    world::dungeon::Fragment,
};

type Attr = [u16; 3];

mod cuts;
pub(crate) mod flash;
mod floor;
pub(crate) use floor::ItemWitnesses;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Item,
    Impact,
    Particle,
}

#[derive(Clone, Copy)]
struct Profile {
    kind: Kind,
    w: i32,
    h: i32,
    opaque: usize,
    indices: u32,
}

// These are descriptors and population counts, never pixel or palette data.
// In particular no HUD marker, glyph, shadow or actor allocation is eligible.
fn profile([a, b, c]: Attr) -> Option<Profile> {
    use Kind::*;
    let (kind, w, h, opaque, indices) = match c {
        0xbd12 => (Item, 16, 16, 86, 5),
        0x1d28 => (Item, 16, 16, 136, 11),
        0x3d1c => (Item, 16, 16, 126, 5),
        0x6d32 => (Item, 16, 16, 91, 5),
        0x0e00 => (Impact, 8, 8, 41, 3),
        0x0e37 => (Impact, 16, 8, 40, 3),
        0x5e38 => (Impact, 8, 8, 4, 2),
        0x5e39 => (Impact, 16, 8, 35, 3),
        0x4e3a => (Impact, 8, 8, 13, 2),
        0x4e3b => (Impact, 8, 8, 12, 2),
        0x4e3c => (Impact, 16, 8, 63, 3),
        0x4e21 => (Impact, 16, 16, 179, 4),
        0x4e23 => (Impact, 16, 16, 195, 4),
        0x4e25 => (Impact, 16, 16, 192, 3),
        0x4e27 => (Impact, 16, 16, 149, 3),
        0x4e29 => (Impact, 16, 16, 110, 2),
        0x0e18 => (Impact, 16, 16, 9, 1),
        0x0e14 => (Impact, 16, 16, 22, 1),
        0x0e50 => (Impact, 8, 16, 26, 2),
        0x0e51 => (Impact, 8, 8, 12, 2),
        0x0e4e => (Impact, 16, 16, 81, 3),
        0x0e4c => (Impact, 16, 16, 113, 3),
        0x0e4a => (Impact, 16, 16, 100, 3),
        0x0e01 => (Impact, 8, 8, 56, 3),
        0x6f40 | 0x6f42 => (Particle, 16, 16, 76, 2),
        0x6f44 => (Particle, 16, 16, 100, 2),
        _ => return None,
    };
    let shape = match (w, h) {
        (16, 8) => 0x6000,
        (8, 16) => 0xa000,
        _ => 0x2000,
    };
    let size = if w == 16 && h == 16 { 0x4000 } else { 0 };
    let ignored = if kind == Impact { 0x31ff } else { 0x01ff };
    (a & 0xff00 == shape && b & !ignored == size).then_some(Profile {
        kind,
        w,
        h,
        opaque,
        indices,
    })
}

// Verify the currently bound graphics. A recycled tile number, blank bank
// or uninitialized extended palette must never be enough to expand a sprite.
fn texture(memory: &Memory, attr: Attr, p: Profile) -> bool {
    resident(memory, attr, p, p.kind != Kind::Item)
}

fn resident(memory: &Memory, attr: Attr, p: Profile, require_interior: bool) -> bool {
    let start = usize::from(attr[2] & 1023) * 128;
    let palette = usize::from(attr[2] >> 12) * 512;
    let mut mask = [0u64; 4];
    let mut opaque = 0;
    let mut colors = 0;
    let mut interior = false;
    for offset in start..start + (p.w * p.h) as usize {
        let index = usize::from(memory.byte(OBJ[0], offset));
        if index != 0 {
            opaque += 1;
            if require_interior && !interior {
                let at = (offset - start) as i32;
                let mut x = ((at / 64) % (p.w / 8)) * 8 + at % 8;
                let mut y = (at / (8 * p.w)) * 8 + (at / 8) % 8;
                if attr[1] & 0x1000 != 0 {
                    x = p.w - 1 - x
                }
                if attr[1] & 0x2000 != 0 {
                    y = p.h - 1 - y
                }
                interior =
                    (x + i32::from(attr[1])) & 511 < 256 && (y + i32::from(attr[0])) & 255 < 192;
            }
            let bit = 1u64 << (index & 63);
            if mask[index >> 6] & bit == 0 {
                mask[index >> 6] |= bit;
                colors += u32::from(memory.half(OBJ_EXT[0], palette + index * 2) & 0x7fff != 0);
            }
        }
    }
    (!require_interior || interior)
        && opaque == p.opaque
        && mask.iter().map(|m| m.count_ones()).sum::<u32>() == p.indices
        && colors
            == p.indices - u32::from(p.kind == Kind::Item || matches!(attr[2], 0x6f40 | 0x6f44))
}

// The measured impacts consist of a complete prefix of opposing flipped
// pairs around one common point. Derive that point from hardware coordinates.
fn impact_prefix(active: &[Attr]) -> Option<usize> {
    let tiles: &[u16] = match active.first()?[2] {
        0x0e00 => &[0x0e00, 0x0e00],
        0x0e37 => &[0x0e37],
        0x5e38 => &[0x5e38, 0x5e39],
        0x4e3a => &[0x4e3a, 0x4e3b, 0x4e3c],
        _ => return None,
    };
    let n = 2 * tiles.len();
    let batch = active.get(..n)?;
    let mut pivot = None;
    for (i, &tile) in tiles.iter().enumerate() {
        let mirror = if tile == 0x0e00 {
            n - i - 1
        } else {
            i + tiles.len()
        };
        let (a, b) = (batch[i], batch[mirror]);
        let p = profile(a)?;
        let flips = if tile == 0x0e00 && i == 1 {
            0x2000
        } else {
            0x3000
        };
        if a[2] != tile
            || b[2] != tile
            || profile(b).is_none()
            || a[1] & 0x3000 != flips
            || b[1] & 0x3000 != flips ^ 0x3000
        {
            return None;
        }
        let (ax, ay) = (i32::from(a[1] & 511), i32::from(a[0] & 255));
        let (bx, by) = (i32::from(b[1] & 511), i32::from(b[0] & 255));
        let center = ((ax + bx + p.w) & 511, (ay + by + p.h) & 255);
        if ((ax - bx + 32) & 511) > 64
            || ((ay - by + 32) & 255) > 64
            || pivot.replace(center).is_some_and(|old| old != center)
        {
            return None;
        }
    }
    Some(n)
}

// Recover the pivot of the original command, even when only a strip
// survived. The preceding verification rechecked the descriptor and scanout.
pub(super) fn impact_center(id: u64) -> Option<(i32, i32)> {
    if id >> 57 != 1 << 4 {
        return None;
    }
    let a = [(id >> 8) as u16, (id >> 24) as u16, (id >> 40) as u16];
    let pose = cut_pose(a, profile(a).filter(|p| p.kind != Kind::Item)?, id)?;
    Some((pose.x + pose.w / 2, pose.y + pose.h / 2))
}

fn cut_pose(attr: Attr, p: Profile, id: u64) -> Option<Pose> {
    let x = ((i32::from(attr[1]) + 256) & 511) - 256;
    let y = ((i32::from(attr[0]) + 64) & 255) - 64;
    let (right, bottom) = (x + p.w, y + p.h);
    // Effects have no world anchor. A wholly external command is ambiguous.
    (right > 0 && bottom > 0 && (x < 0 || y < 0 || right > 256 || bottom > 192)).then_some(Pose {
        id,
        x,
        y,
        w: p.w,
        h: p.h,
        priority: 3,
    })
}

fn peer(active: &[Attr], attr: Attr) -> bool {
    active
        .iter()
        .any(|&a| a[2] == attr[2] && a[0] & 255 <= 176 && a[1] & 511 <= 240 && profile(a).is_some())
}

impl DisplayList {
    pub(super) fn dungeon_effects(
        &mut self,
        scene: &Scene<'_>,
        memory: &Memory,
        io: &[u8],
        attrs: &[[u16; 3]; MAX_PIECES],
    ) {
        let Scene::Dungeon(map) = scene else {
            self.floor = ItemWitnesses::default();
            return;
        };
        self.floor.begin(map, self.step);
        let display = word(io, 0);
        if self.brightness & 31 != 0
            || display != 0xc021_1f18
            || io.get(0x245..=0x246) != Some(&[0x83, 0x85][..])
            || (self.floor.empty()
                && !attrs.iter().any(|&a| {
                    profile(a).is_some() || (self.ambience.is_some() && flash::candidate(a))
                }))
        {
            return;
        }
        let Some(count) = map.submitted_count(attrs) else {
            return;
        };
        let active = &attrs[..count];
        let impacts = impact_prefix(active).unwrap_or(0);
        if let Some(light) = &mut self.ambience {
            light.flash = flash::observe(active, memory);
            if light.flash.is_some() {
                light.sources = map.emissions();
            }
        }
        // Defer extra cases until all previously retained pieces, including
        // floor witnesses, have their atlas space and reservations.
        let mut later = [0u64; 2];
        let stage = |list: &mut Self, i: usize, pose: Pose, p: Profile, leader| {
            let a = active[i];
            let fragment = Fragment {
                identity: pose.id,
                x: pose.x,
                y: pose.y,
                attributes: a,
            };
            if list.reserved_except(active, i, fragment, p, leader) || !texture(memory, a, p) {
                return None;
            }
            let (cx, cy) = map.camera();
            list.effect_strip(pose, memory, display, a, |x, y| {
                let (wx, wy) = (cx + x, cy + y);
                if !cuts::allowed(p.kind, map.known(wx, wy), (wx, wy), map.bounds()) {
                    return None;
                }
                Some(map.extension(wx, wy)?.1)
            })
        };
        // Alternating identities never match consecutive guest steps.
        let step = self.step;
        let candidate =
            |i: usize, p: Profile| cut_pose(active[i], p, cuts::proof::key(active[i], i, step, io));
        let mut cursor = (0, self.height);
        for (i, &a) in active.iter().enumerate() {
            let Some(p) = profile(a) else { continue };
            if self.current[i].pose.is_some() || active.iter().filter(|&&b| a == b).count() != 1 {
                continue;
            }
            if p.kind == Kind::Item {
                if let Some(item) = map.floor_item(a)
                    && !self.reserved(active, i, item, p)
                    && texture(memory, a, p)
                    && let Some(piece) = self.side_piece(map, memory, display, item, &mut cursor)
                {
                    self.floor.observe(map, memory, item, active);
                    self.current[i] = piece;
                }
                continue;
            }
            let Some(pose) = candidate(i, p) else {
                continue;
            };
            if map.pending_scroll() || (p.kind == Kind::Particle && !peer(active, a)) {
                continue;
            }
            if cuts::corner(pose) || (p.kind == Kind::Impact && i >= impacts) || a[2] == 0x6f44 {
                later[i / 64] |= 1 << (i % 64);
                continue;
            }
            if let Some(piece) = stage(self, i, pose, p, None) {
                self.current[i] = piece;
                cursor = (0, self.height);
            } else if a[2] == 0x6f40 && pose.y < 0 {
                later[i / 64] |= 1 << (i % 64);
            }
        }
        if !self.floor.empty() {
            self.extend_items(map, memory, io, active);
        }
        for (block, mut bits) in later.into_iter().enumerate() {
            while bits != 0 {
                let i = block * 64 + bits.trailing_zeros() as usize;
                bits &= bits - 1;
                let Some(p) = profile(active[i]) else {
                    continue;
                };
                let Some(pose) = candidate(i, p) else {
                    continue;
                };
                let leader = if active[i][2] == 0x6f40 && !cuts::corner(pose) {
                    let Some(leader) = cuts::transparent_leader(active, i, memory) else {
                        continue;
                    };
                    Some(leader)
                } else {
                    None
                };
                if cuts::bound_group(active, i, p, memory)
                    && let Some(piece) = stage(self, i, pose, p, leader)
                {
                    self.current[i] = piece;
                }
            }
        }
    }

    // The disabled OAM suffix can already contain guarded monster parts.
    // Their priority relative to the live list was never submitted.
    fn reserved(&self, active: &[Attr], slot: usize, item: Fragment, p: Profile) -> bool {
        self.reserved_except(active, slot, item, p, None)
    }

    fn reserved_except(
        &self,
        active: &[Attr],
        slot: usize,
        item: Fragment,
        p: Profile,
        leader: Option<usize>,
    ) -> bool {
        let overlap = |x: i32, y: i32, w: i32, h: i32| {
            let (l, t) = (x.max(item.x), y.max(item.y));
            let (r, b) = ((x + w).min(item.x + p.w), (y + h).min(item.y + p.h));
            l < r && t < b && (l < 0 || t < 0 || r > 256 || b > 192)
        };
        if self.current[active.len()..]
            .iter()
            .filter_map(|piece| piece.pose)
            .any(|s| overlap(s.x, s.y, s.w, s.h))
        {
            return true;
        }
        // A higher-priority OBJ without a retained piece still blocks the
        // extension. Use the nearest possible lift of its wrapped bounds.
        active.iter().enumerate().any(|(i, &[a, b, c])| {
            if i == slot
                || leader == Some(i)
                || self.current[i].pose.is_some()
                || (i > slot && c & 0xc00 == 0xc00)
            {
                return false;
            }
            let Some(row) = SIZES.get(usize::from(a >> 14)) else {
                return true;
            };
            let (w, h) = row[usize::from(b >> 14)];
            let scale = if a & 0x300 == 0x300 { 2 } else { 1 };
            let x = item.x + ((i32::from(b) - item.x + 256) & 511) - 256;
            let y = item.y + ((i32::from(a) - item.y + 128) & 255) - 128;
            overlap(x, y, w * scale, h * scale)
        })
    }

    /// Keep the native stamping rectangle disjoint from the panel, even if
    /// the draw patch covers two strips on opposite sides of a corner.
    fn effect_strip(
        &mut self,
        pose: Pose,
        memory: &Memory,
        display: u32,
        a: Attr,
        mut shade: impl FnMut(i32, i32) -> Option<bool>,
    ) -> Option<Piece> {
        let mut strip = pose;
        let side = pose.x < 0 || pose.x + pose.w > 256;
        let vertical = pose.y < 0 || pose.y + pose.h > 192;
        if !(side || vertical) || self.height + pose.h as usize > MAX_SIDE {
            return None;
        }
        if pose.x < 0 {
            strip.w = -pose.x;
        } else if pose.y < 0 {
            strip.h = -pose.y;
        } else if side {
            strip.x = 256;
            strip.w = pose.x + pose.w - 256;
        } else {
            strip.y = 192;
            strip.h = pose.y + pose.h - 192;
        }
        let mut piece = Piece {
            pose: Some(pose),
            src: (0, self.height),
            ..Piece::default()
        };
        let end = self.height + pose.h as usize;
        self.pixels[self.width * self.height..self.width * end].fill(0);
        self.complete_edges(&mut piece, pose, memory, display, a);
        if !piece.visible {
            return None;
        }
        let ink = if side && vertical {
            // complete_edges left the entire interior transparent. One
            // L-shaped patch keeps the original OBJ slot and priority.
            piece.patch = Some(super::lighting::Patch {
                u: 0,
                v: self.height as i32,
                x: pose.x,
                y: pose.y,
                w: pose.w,
                h: pose.h,
            });
            pose
        } else {
            strip
        };
        piece.src.0 += (strip.x - pose.x) as usize;
        piece.src.1 += (strip.y - pose.y) as usize;
        piece.pose = Some(strip);
        let mut visible = false;
        for row in 0..ink.h {
            let at = (self.height + (ink.y - pose.y + row) as usize) * self.width
                + (ink.x - pose.x) as usize;
            for (col, pixel) in self.pixels[at..at + ink.w as usize].iter_mut().enumerate() {
                if *pixel == 0 {
                    continue;
                }
                match shade(ink.x + col as i32, ink.y + row) {
                    None => {
                        *pixel = 0;
                        continue;
                    }
                    Some(false) => (),
                    Some(true) => {
                        // Brightness was checked above, so expansion to RGB8
                        // kept all five native bits in the high bits.
                        let rgb5 = ((*pixel >> 19) & 31)
                            | ((*pixel >> 6) & 0x3e0)
                            | ((*pixel << 7) & 0x7c00);
                        *pixel = compositor::output(veil(rgb5 as u16), 0);
                    }
                }
                visible = true;
            }
        }
        if !visible {
            return None;
        }
        self.height = end;
        Some(piece)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::video::presentation::{Frame, Plane, Surface};

    const DISPLAY: u32 = 0xc021_1f18;
    const TILE: u32 = 0x0640_0000 + 512 * 128;

    fn panel() -> DisplayList {
        let mut list = DisplayList::new();
        list.view =
            Frame::place((400, 240), (1344, 768), Surface::new(1920, 1080).unwrap()).unwrap();
        list.width = 512;
        list.height = list.view.source_height() + 192;
        list.occupied.fill(3);
        list
    }

    fn memory() -> Memory {
        let mut memory = Memory::new();
        memory.assign(1, 0x82);
        memory.assign(6, 0x80);
        for (i, color) in [31u16 | (17 << 5) | (6 << 10), 1, 2]
            .into_iter()
            .enumerate()
        {
            let address = 0x0689_4002 + 2 * i as u32;
            memory.store(true, address, color as u8);
            memory.store(true, address + 1, (color >> 8) as u8);
        }
        memory.assign(6, 0x85);
        memory
    }

    fn attr(x: i32, y: i32, flip: u16) -> Attr {
        [0x2000 | (y as u16 & 255), flip | (x as u16 & 511), 0x0e00]
    }

    #[test]
    fn only_a_complete_live_family_or_particle_with_a_peer_qualifies() {
        let mut impact = [
            attr(3, 83, 0x3000),
            attr(-5, 83, 0x2000),
            attr(3, 75, 0x1000),
            attr(-5, 75, 0),
        ];
        assert_eq!(impact_prefix(&impact), Some(4));
        assert_eq!(impact_prefix(&impact[..3]), None);
        impact[2][1] += 1;
        assert_eq!(impact_prefix(&impact), None);
        impact[2][1] -= 1;
        impact[3][1] |= 0x1000;
        assert_eq!(impact_prefix(&impact), None);
        let mut pair = [[0x6061, 0x30fc, 0x0e37], [0x6059, 0x00f6, 0x0e37]];
        assert_eq!(impact_prefix(&pair), Some(2));
        pair[1][1] = 100;
        assert_eq!(impact_prefix(&pair), None);

        let edge = [0x20f8, 0x4064, 0x6f40];
        let inside = [0x200a, 0x4050, 0x6f40];
        assert!(!peer(&[edge], edge));
        assert!(peer(&[edge, inside], edge));
        assert!(!peer(&[edge, [inside[0], inside[1], 0x6f42]], edge));
        for bad in [
            [0x2008, 0x004c, 0x01dd], // marker
            [0x6000, 0x0010, 0x0dd5], // shadow
            [0x21f8, 0x4064, 0x6f40], // affine
            [0x22f8, 0x4064, 0x6f40], // disabled
            [0x24f8, 0x4064, 0x6f40], // blend
            [0x30f8, 0x4064, 0x6f40], // mosaic
            [0x20f8, 0x4064, 0x6b40], // another priority
            [0x20f8, 0x4064, 0x7f40], // another palette
        ] {
            assert!(profile(bad).is_none());
        }
    }

    #[test]
    fn recycled_blank_unbound_or_wholly_external_graphics_are_rejected() {
        let mut m = memory();
        let a = attr(50, -6, 0);
        let p = profile(a).unwrap();
        assert!(!texture(&m, a, p));
        for i in 0..41 {
            m.store(true, TILE + i, 1 + (i % 3) as u8);
        }
        assert!(!texture(&m, a, p)); // all opaque rows lie above the panel
        let b = attr(50, -6, 0x2000);
        assert!(texture(&m, b, p));
        m.store(true, TILE + 50, 1);
        assert!(!texture(&m, b, p));
        m.store(true, TILE + 50, 0);
        m.assign(6, 0);
        assert!(!texture(&m, b, p));
        for (x, y) in [(-8, 100), (256, 100), (80, -8), (80, 192), (248, 184)] {
            assert!(cut_pose(attr(x, y, 0), p, 0).is_none());
        }
    }

    #[test]
    fn four_cut_directions_respect_masks_fog_and_native_ownership() {
        let mut m = memory();
        for n in 0..64 {
            m.store(true, TILE + n, 1);
        }
        for (x, y, sx, sy, w, h) in [
            (-4, 60, -4, 60, 4, 8),
            (252, 60, 256, 60, 4, 8),
            (60, -4, 60, -4, 8, 4),
            (60, 188, 60, 192, 8, 4),
        ] {
            let mut list = panel();
            let a = attr(x, y, 0);
            let p = cut_pose(a, profile(a).unwrap(), 1).unwrap();
            let (left, top) = list.view.native_offset();
            let at = (top as i32 + sy) as usize * list.width + (left as i32 + sx) as usize;
            list.occupied[at] = 2;
            let mut piece = list
                .effect_strip(p, &m, DISPLAY, a, |u, _| {
                    if u == sx + 1 { None } else { Some(u == sx + 2) }
                })
                .unwrap();
            let q = piece.pose.unwrap();
            assert_eq!((q.x, q.y, q.w, q.h), (sx, sy, w, h));
            let row = piece.src.1 * list.width + piece.src.0;
            assert_eq!(
                &list.pixels[row..row + 4],
                &[0, 0, 0xff73_3910, 0xffff_8c31]
            );
            assert!(!piece.stamp(
                &mut list.pixels,
                list.width,
                x.max(0),
                y.max(0),
                0xff00_ff00
            ));
            assert!(piece.extra && piece.visible);
            let height = list.height;
            assert!(list.effect_strip(p, &m, DISPLAY, a, |_, _| None).is_none());
            assert_eq!(list.height, height);
            list.occupied.fill(1);
            assert!(
                list.effect_strip(p, &m, DISPLAY, a, |_, _| Some(false))
                    .is_none()
            );
            assert_eq!(list.height, height);
        }
    }

    #[test]
    fn empty_corners_capacity_and_other_objects_fail_closed() {
        let mut list = panel();
        let m = memory();
        let a = attr(-4, -4, 0);
        let p = profile(a).unwrap();
        let pose = cut_pose(a, p, 3).unwrap();
        assert!(
            list.effect_strip(pose, &m, DISPLAY, a, |_, _| Some(false))
                .is_none()
        );
        let b = attr(-4, 110, 0);
        let pose = cut_pose(b, p, 3).unwrap();
        list.height = MAX_SIDE - 7;
        assert!(
            list.effect_strip(pose, &m, DISPLAY, b, |_, _| Some(false))
                .is_none()
        );
        assert_eq!(list.height, MAX_SIDE - 7);
        let fragment = Fragment {
            identity: 3,
            x: pose.x,
            y: pose.y,
            attributes: b,
        };
        assert!(!list.reserved(&[b], 0, fragment, p));
        let obstacle = [110, 510, 0x801];
        assert!(list.reserved(&[b, obstacle], 0, fragment, p));
        assert!(!list.reserved(&[b, [110, 510, 0xc01]], 0, fragment, p));
        assert!(list.reserved(&[[110, 510, 0xc01], b], 1, fragment, p));
        list.current[127].pose = Some(Pose { x: -9, ..pose });
        assert!(list.reserved(&[b], 0, fragment, p));
        list.current[127].pose = Some(Pose { x: 0, ..pose });
        assert!(!list.reserved(&[b], 0, fragment, p));
    }

    #[test]
    fn sprint_crossing_interpolates_by_identity_and_keeps_native_oam_order() {
        let mut list = panel();
        list.view.margin = super::super::super::SPRINT_MARGIN;
        let item = Pose {
            id: 1 << 62,
            x: 53,
            y: 0,
            w: 16,
            h: 16,
            priority: 3,
        };
        let part = |p| Piece {
            pose: Some(p),
            visible: true,
            ..Piece::default()
        };
        list.current[8] = part(item);
        list.commit_sprites();
        list.quads.clear();
        list.current.fill(Piece::default());
        list.current[3] = part(Pose { y: -24, ..item });
        list.current[5] = part(Pose {
            id: 1 << 61,
            x: 54,
            y: -24,
            ..item
        });
        list.matched = true;
        list.commit_sprites();
        let [left, top, _, _] = list.original_rect();
        let s = list.scale();
        assert_eq!(list.quads.len(), 2);
        let q = list.quads[1];
        assert_eq!(q.plane, Plane::Actor);
        assert_eq!(q.position(0), (left + 53 * s, top));
        assert_eq!(q.position(32768), (left + 53 * s, top - 12 * s));
        assert_eq!(q.position(65536), (left + 53 * s, top - 24 * s));
        assert_eq!(list.quads[0].position(0), (left + 54 * s, top - 24 * s));
    }
}
