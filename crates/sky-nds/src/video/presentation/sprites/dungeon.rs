//! Reunite qualified dungeon bodies with their shadows, including during
//! sprint scroll. Native pixels still come only from the scanout tags.
use super::{DisplayList, MAX_PIECES, MAX_SIDE, Memory, Piece, Pose, SIZES, Scene, word};
use crate::{
    video::memory::{OBJ, OBJ_EXT},
    world::dungeon::{Dungeon, Fragment},
};

pub(super) fn bounds(p: Fragment) -> Option<Pose> {
    let [a, b, c] = p.attributes;
    if a & 0x1f00 != 0
        || c & 0xc00 != 0xc00
        || a & 255 != p.y as u16 & 255
        || b & 511 != p.x as u16 & 511
    {
        return None;
    }
    let (w, h) = SIZES.get(usize::from(a >> 14))?[usize::from(b >> 14)];
    Some(Pose {
        id: p.identity,
        x: p.x,
        y: p.y,
        w,
        h,
        priority: 3,
    })
}

fn overlaps(a: Pose, b: Pose) -> bool {
    a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y
}

pub(super) fn inside(p: Pose) -> bool {
    p.x >= 0 && p.y >= 0 && p.x + p.w <= 256 && p.y + p.h <= 192
}

// A conflicting object may use a different starting tile in the same span.
// Do not infer the order of two unsorted bodies at an overlap.
fn independent(body: Fragment, pose: Pose, attrs: &[[u16; 3]; MAX_PIECES]) -> bool {
    let start = i32::from(body.attributes[2] & 1023) * 128;
    let end = start + pose.w * pose.h / if body.attributes[0] & 8192 != 0 { 1 } else { 2 };
    for &[a, b, c] in attrs {
        if a & 0x0300 == 0x0200 || [a, b, c] == body.attributes {
            continue;
        }
        let Some(row) = SIZES.get(usize::from(a >> 14)) else {
            return false;
        };
        let (w, h) = row[usize::from(b >> 14)];
        let at = i32::from(c & 1023) * 128;
        if a & 0xc00 == 0xc00 || at < end && start < at + w * h / if a & 8192 != 0 { 1 } else { 2 }
        {
            return false;
        }
    }
    true
}

impl DisplayList {
    // Identify and verify all sprites against the original OAM first. The
    // atlas then receives exactly the object coordinates used by scanout.
    pub(super) fn project_motion(
        &mut self,
        map: &Dungeon<'_>,
        memory: &Memory,
        display: u32,
        attrs: &[[u16; 3]; MAX_PIECES],
    ) {
        for (i, &attr) in attrs.iter().enumerate() {
            let (dx, dy) = memory.motion.offset(i);
            if (dx, dy) == (0, 0) {
                continue;
            }
            let mut piece = self.current[i];
            let Some(mut pose) = piece.pose.filter(|p| p.id >> 63 == 1) else {
                continue;
            };
            if piece.extra {
                // Discard the old exterior. Its texels could now be
                // covered by a different actor or by the native panel.
                for v in 0..pose.h as usize {
                    let at = (piece.src.1 + v) * self.width + piece.src.0;
                    self.pixels[at..at + pose.w as usize].fill(0);
                }
                piece.visible = false;
                piece.extra = false;
            }
            pose.x += dx;
            pose.y += dy;
            piece.pose = Some(pose);
            if !inside(pose) {
                self.complete_edges(&mut piece, pose, memory, display, attr);
                self.clip_edge(map, &mut piece, pose);
            }
            self.current[i] = piece;
        }
        if let Some(light) = self.light.as_mut() {
            light.project_motion(&*self.current, memory);
        }
    }

    pub(super) fn dungeon_edges(
        &mut self,
        scene: &Scene<'_>,
        memory: &Memory,
        io: &[u8],
        attrs: &[[u16; 3]; MAX_PIECES],
    ) {
        let Scene::Dungeon(map) = scene else {
            return;
        };
        let display = word(io, 0);
        if self.brightness & 31 != 0
            || display & 0x8030_1010 != 0x8020_1010
            || !io
                .get(0x245..=0x246)
                .is_some_and(|banks| banks.iter().filter(|&&reg| reg & 0x87 == 0x85).count() == 1)
        {
            return;
        }
        let mut next = MAX_PIECES;
        let mut cursor = (0, self.height);
        let native = self.view.native_offset();
        let area = Pose {
            x: -(native.0 as i32),
            y: -(native.1 as i32),
            w: self.view.source_width() as i32,
            h: self.view.source_height() as i32,
            ..Pose::default()
        };
        let center = Pose {
            w: 256,
            h: 192,
            ..Pose::default()
        };
        // Capture the unique hardware correlation before adding any
        // synthetic border commands. Owner tags decide visibility later.
        if let Some(light) = self.light.as_mut() {
            for (slot, native) in light.native.iter_mut().enumerate() {
                if let Some((body, leader)) = map.native_team_body(slot)
                    && let Some(p) = bounds(body).filter(|p| inside(*p))
                    && let Some(i) = attrs.iter().position(|a| *a == body.attributes)
                    && self.current[i].pose == Some(p)
                {
                    *native = Some((i, p, leader));
                }
            }
        }
        map.edge_pairs(
            attrs,
            |n| memory.byte(OBJ[0], n),
            |wide, n| {
                if wide {
                    memory.half(OBJ_EXT[0], 2 * n)
                } else {
                    memory.color(0, true, n)
                }
            },
            |body, shadow, strip| {
                let (Some(pose), Some(shade)) = (bounds(body), bounds(shadow)) else {
                    return;
                };
                let flank = strip.and_then(bounds);
                if !overlaps(pose, area)
                    && !overlaps(shade, area)
                    && !flank.is_some_and(|p| overlaps(p, area))
                {
                    return;
                }
                if (!inside(pose) || !inside(shade) || flank.is_some_and(|p| !inside(p)))
                    && (!independent(body, pose, attrs)
                        || strip
                            .zip(flank)
                            .is_some_and(|(f, p)| !independent(f, p, attrs)))
                {
                    return;
                }
                if let Some(lights) = self.light.as_mut() {
                    lights.track(map, memory, body, shadow, strip);
                }
                // Retain hardware order even when only the strip or disk
                // intersects the panel. Never split a triple into a pair.
                let submitted = overlaps(pose, center)
                    || strip.is_some()
                    || (attrs.contains(&body.attributes) && attrs.contains(&shadow.attributes));
                if submitted {
                    let Some(slot) = attrs.iter().position(|a| *a == body.attributes) else {
                        return;
                    };
                    if let Some(side) = strip {
                        let Some(i) = attrs.iter().position(|a| *a == shadow.attributes) else {
                            return;
                        };
                        if i <= slot + 1
                            || attrs[slot + 1] != side.attributes
                            || [slot, slot + 1, i]
                                .iter()
                                .any(|&n| self.current[n].pose.is_some())
                        {
                            return;
                        }
                        let old = (cursor, self.height);
                        let [Some(body), Some(extra), Some(ground)] = [body, side, shadow]
                            .map(|part| self.side_piece(map, memory, display, part, &mut cursor))
                        else {
                            (cursor, self.height) = old;
                            return;
                        };
                        self.current[slot] = body;
                        self.current[slot + 1] = extra;
                        self.current[i] = ground;
                        return;
                    }
                    if self.current[slot].pose.is_none()
                        && (map.sprinting()
                            || self.light.is_some()
                            || !inside(pose)
                            || !inside(shade))
                        && let Some(piece) =
                            self.side_piece(map, memory, display, body, &mut cursor)
                    {
                        self.current[slot] = piece;
                    }
                    if self.current[slot].pose != Some(pose) {
                        return;
                    }
                    if attrs.contains(&shadow.attributes) {
                        // At an exact cell exchange two qualified disks can
                        // share all attributes. Give each its own native slot.
                        if let Some(i) = (slot + 1..MAX_PIECES).find(|&i| {
                            attrs[i] == shadow.attributes && self.current[i].pose.is_none()
                        }) && let Some(piece) =
                            self.side_piece(map, memory, display, shadow, &mut cursor)
                        {
                            self.current[i] = piece;
                        }
                        return;
                    }
                } else if self
                    .current
                    .iter()
                    .filter_map(|piece| piece.pose)
                    .any(|p| p.id == pose.id || overlaps(p, pose))
                {
                    return;
                }
                // Consume only an unused suffix. The original loop draws high
                // indexes first, so even a new body is drawn above its shadow.
                let count = if submitted { 1 } else { 2 };
                if next < count
                    || attrs[next - count..next]
                        .iter()
                        .any(|a| a[0] & 0x0300 != 0x0200)
                    || self.current[next - count..next]
                        .iter()
                        .any(|p| p.pose.is_some())
                {
                    return;
                }
                let start = next - count;
                let old = cursor;
                let height = self.height;
                if !submitted {
                    let Some(piece) = self.side_piece(map, memory, display, body, &mut cursor)
                    else {
                        return;
                    };
                    if !piece.visible {
                        cursor = old;
                        self.height = height;
                        return;
                    }
                    self.current[start] = piece;
                }
                if let Some(piece) = self.side_piece(map, memory, display, shadow, &mut cursor)
                    && piece.visible
                {
                    self.current[next - 1] = piece;
                }
                next = start;
            },
        );
        self.menu_lighting(map, memory, attrs, display, &mut cursor);
        self.attack_contact(map, memory, attrs, display, &mut cursor);
        if self.light.is_some() {
            for slot in 0..4 {
                if let Some(strike) = map.strike(slot, attrs, |n| memory.byte(OBJ[0], n)) {
                    self.strike_contact(map, memory, display, &mut cursor, strike);
                }
            }
        }
    }

    pub(super) fn side_piece(
        &mut self,
        map: &Dungeon<'_>,
        memory: &Memory,
        display: u32,
        fragment: Fragment,
        cursor: &mut (usize, usize),
    ) -> Option<Piece> {
        let pose = bounds(fragment)?;
        let (w, h) = (pose.w as usize, pose.h as usize);
        let (mut u, mut v) = *cursor;
        if u + w > self.width {
            u = 0;
            v = self.height;
        }
        if v + h > MAX_SIDE {
            return None;
        }
        let height = self.height.max(v + h);
        self.pixels[self.width * self.height..self.width * height].fill(0);
        self.height = height;
        let mut piece = Piece {
            pose: Some(pose),
            src: (u, v),
            ..Piece::default()
        };
        if inside(pose) {
            *cursor = (u + w, v);
            return Some(piece); // Filled later from the native owner tags.
        }
        self.complete_edges(&mut piece, pose, memory, display, fragment.attributes);
        self.clip_edge(map, &mut piece, pose);
        *cursor = (u + w, v);
        Some(piece)
    }

    fn clip_edge(&mut self, map: &Dungeon<'_>, piece: &mut Piece, pose: Pose) {
        let (u, v) = piece.src;
        let (w, h) = (pose.w as usize, pose.h as usize);
        let (cx, cy) = map.camera();
        let mut visible = false;
        for row in 0..h {
            let at = self.width * (v + row) + u;
            for (col, pixel) in self.pixels[at..at + w].iter_mut().enumerate() {
                if *pixel == 0 {
                    continue;
                }
                let (x, y) = (cx + pose.x + col as i32, cy + pose.y + row as i32);
                if matches!(map.extension(x, y), Some((_, false))) {
                    visible = true;
                } else {
                    *pixel = 0;
                }
            }
        }
        piece.visible = visible;
        piece.extra = visible;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::video::presentation::{Frame, Surface};

    #[test]
    fn tile_spans_and_signed_extents_are_independent() {
        let p = Fragment {
            identity: 1,
            x: 264,
            y: 106,
            attributes: [106, 0x8108, 0xc10],
        };
        let pose = bounds(p).unwrap();
        let mut attrs = [[0x200, 0, 0]; MAX_PIECES];
        assert!(independent(p, pose, &attrs));
        attrs[0] = [0x2000, 0x8000, 0xc0e]; // an earlier 8 bpp slot reaches into this image
        assert!(!independent(p, pose, &attrs));
        attrs[0] = [0, 0x4000, 0xc13];
        assert!(!independent(p, pose, &attrs));
        attrs[0][2] = 0xc14;
        assert!(independent(p, pose, &attrs));
        assert!(bounds(Fragment { x: 265, ..p }).is_none());
        assert!(
            bounds(Fragment {
                attributes: [0x046a, 0x8108, 0xc10],
                ..p
            })
            .is_none()
        );
        assert!(!overlaps(
            pose,
            Pose {
                w: 256,
                h: 192,
                ..Pose::default()
            }
        ));
    }

    #[test]
    fn flipped_tiles_fill_only_the_three_outer_quadrants_at_each_corner() {
        let mut display = DisplayList::new();
        display.view =
            Frame::place((400, 240), (1344, 768), Surface::new(1920, 1080).unwrap()).unwrap();
        display.width = 512;
        display.occupied.fill(3);
        let mut memory = Memory::new();
        memory.assign(0, 0x82);
        memory.store(true, 0x0500_0202, 31);
        memory.store(true, 0x0500_0205, 124);
        for n in 0..32 {
            memory.store(true, 0x0640_0080 + n, if n % 4 < 2 { 0x11 } else { 0x22 });
        }
        for (x, y) in [(-4, -4), (252, -4), (-4, 188), (252, 188)] {
            let part = Fragment {
                x,
                y,
                identity: 2,
                attributes: [y as u16 & 255, 0x1000 | (x as u16 & 511), 0xc01],
            };
            let pose = bounds(part).unwrap();
            let mut piece = Piece {
                pose: Some(pose),
                ..Piece::default()
            };
            display.pixels[..8 * display.width].fill(0);
            display.complete_edges(&mut piece, pose, &memory, 0xc021_1f18, part.attributes);
            assert!(piece.extra && piece.visible);
            for j in 0..8 {
                for i in 0..8 {
                    let center = (0..256).contains(&(x + i)) && (0..192).contains(&(y + j));
                    let expected = if center {
                        0
                    } else if i < 4 {
                        0xff00_00ff
                    } else {
                        0xffff_0000
                    };
                    assert_eq!(
                        display.pixels[j as usize * display.width + i as usize],
                        expected
                    );
                }
            }
        }
    }

    #[test]
    fn extension_only_fills_uncovered_outside_pixels() {
        let mut display = DisplayList::new();
        display.view =
            Frame::place((400, 240), (1344, 768), Surface::new(1920, 1080).unwrap()).unwrap();
        display.width = 512;
        display.occupied.fill(3);
        let (x, y) = display.view.native_offset();
        display.occupied[(y + 96) * display.width + x + 256] = 2;
        let mut memory = Memory::new();
        memory.assign(0, 0x82);
        memory.store(true, 0x0500_0202, 31);
        for n in 0..32 {
            memory.store(true, 0x0640_0080 + n, 0x11);
        }
        let part = Fragment {
            identity: 2,
            x: 252,
            y: 96,
            attributes: [96, 252, 0xc01],
        };
        let pose = bounds(part).unwrap();
        let mut piece = Piece {
            pose: Some(pose),
            ..Piece::default()
        };
        display.complete_edges(&mut piece, pose, &memory, 0xc021_1f18, part.attributes);
        assert!(piece.extra && piece.visible);
        for j in 0..8 {
            for i in 0..8 {
                let expected = if i < 4 || (i == 4 && j == 0) {
                    0
                } else {
                    0xffff_0000
                };
                assert_eq!(display.pixels[j * display.width + i], expected);
            }
        }
    }
}
