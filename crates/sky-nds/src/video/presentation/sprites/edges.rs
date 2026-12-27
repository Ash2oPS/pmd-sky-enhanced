//! Bridge a fully clipped ground pose into the side margin only.
//! There is no OAM index for it. Never stamp it into the native image.
use super::{DisplayList, MAX_PIECES, MAX_SIDE, Memory, Part, Piece, Pose, SIZES, Scene};
use crate::{video::memory::OBJ, world::Pulse};

#[derive(Default)]
pub(in crate::video::presentation) struct Edges {
    pub(super) pulse: Option<Pulse>,
    pub(super) prior: Option<Pose>,
    pub(super) now: Piece,
    crossing: Option<Boundary>,
    held: [Option<Boundary>; 2],
    extended: bool,
}

// One slot per verified profile. No texture, palette or guest address is
// retained. A stopped clock must be preceded by an actual visible crossing.
#[derive(Clone, Copy)]
struct Boundary {
    step: u64,
    camera: (i32, i32),
    pulse: Pulse,
    body: Part,
    shadow: Option<Part>,
}

fn shifted(mut part: Part, delta: i32) -> Part {
    part.x += delta;
    part.attrs[1] = (part.attrs[1] & !511) | (part.x as u16 & 511);
    part
}

fn complete(attrs: &[[u16; 3]; MAX_PIECES], entries: &[Option<Part>; MAX_PIECES]) -> bool {
    entries
        .iter()
        .zip(attrs)
        .all(|(p, a)| p.is_some() == (a[0] & 0x0300 != 0x0200))
}

fn bounds(p: Part) -> Option<(i32, i32)> {
    let [a, b, _] = p.attrs;
    SIZES
        .get(usize::from(a >> 14))?
        .get(usize::from(b >> 14))
        .copied()
}

// Both slots and rectangles must be disjoint: a second owner can have
// different attributes and still refer to the same part of OBJ VRAM.
fn independent(body: Part, shadow: Option<Part>, entries: &[Option<Part>; MAX_PIECES]) -> bool {
    let Some((w, h)) = bounds(body) else {
        return false;
    };
    if body.x > -64 || body.x + w > 0 || body.y < 0 || body.y + h > 192 {
        return false;
    }
    let start = i32::from(body.attrs[2] & 1023) * 128;
    let mut matched_shadow = false;
    let mut submitted = false;
    for &other in entries.iter().flatten() {
        if body.x == -64 && body == other && !submitted {
            submitted = true;
            continue;
        }
        let Some((width, height)) = bounds(other) else {
            return false;
        };
        let at = i32::from(other.attrs[2] & 1023) * 128;
        let size = if other.attrs[0] & 8192 != 0 {
            width * height
        } else {
            width * height / 2
        };
        if body.key == other.key || (at < start + w * h / 2 && start < at + size) {
            return false;
        }
        if Some(other) == shadow {
            if matched_shadow || other.x >= 0 || other.x + width > 0 {
                return false;
            }
            matched_shadow = true;
        } else if body.x < other.x + width
            && other.x < body.x + w
            && body.y < other.y + height
            && other.y < body.y + h
        {
            return false;
        }
    }
    submitted == (body.x == -64) && matched_shadow == shadow.is_some()
}

fn disjoint(a: Pose, b: Pose) -> bool {
    a.id != b.id && (a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y)
}

fn pose(part: Part) -> Option<Pose> {
    let (w, h) = bounds(part)?;
    Some(Pose {
        id: part.key,
        x: part.x,
        y: part.y,
        w,
        h,
        priority: ((part.attrs[2] >> 10) & 3) as u8,
    })
}

// Another currently submitted shadow must still own the exact same live
// tile, color mode and priority. The old command alone is not sufficient.
fn shadow_live(shadow: Part, entries: &[Option<Part>; MAX_PIECES]) -> bool {
    let Some(s) = pose(shadow) else {
        return false;
    };
    if s.x + s.w > 0 || s.y < 0 || s.y + s.h > 192 {
        return false;
    }
    let mut present = false;
    for &other in entries.iter().flatten() {
        if !pose(other).is_some_and(|p| disjoint(s, p)) {
            return false;
        }
        present |= (other.key >> 36) & 127 == 127
            && other.attrs[0] & !255 == shadow.attrs[0] & !255
            && other.attrs[1] & !511 == shadow.attrs[1] & !511
            && other.attrs[2] == shadow.attrs[2];
    }
    present
}

impl DisplayList {
    pub(super) fn ground_edges(
        &mut self,
        scene: &Scene<'_>,
        memory: &Memory,
        attrs: &[[u16; 3]; MAX_PIECES],
        entries: &[Option<Part>; MAX_PIECES],
        display: u32,
    ) {
        let prior = std::mem::take(&mut self.edges.held);
        let Scene::Ground(g) = scene else { return };
        let extended = display & 0x8000_0000 != 0;
        let same_palette_mode = self.edges.extended == extended;
        self.edges.extended = extended;
        if let Some(b) = self.edges.crossing.take()
            && self.edges.now.visible
        {
            self.edges.held[usize::from(b.shadow.is_some())] = Some(b);
        }
        if !self.matched
            || !same_palette_mode
            || prior.iter().all(Option::is_none)
            || !complete(attrs, entries)
        {
            return;
        }
        for (index, old) in prior.into_iter().enumerate() {
            let Some(b) = old else { continue };
            let delta = b.camera.0 - g.camera().0;
            if self.edges.held[index].is_some()
                || b.step.checked_add(1) != Some(self.step)
                || b.camera.1 != g.camera().1
                || !(-64..0).contains(&delta)
            {
                continue;
            }
            let Some(fresh) = g.held_edge(
                b.pulse,
                b.shadow.is_some(),
                attrs,
                |at| memory.byte(OBJ[0], at),
                |idx| memory.color(0, true, idx),
            ) else {
                continue;
            };
            let body = Part {
                key: fresh.identity,
                x: fresh.x,
                y: fresh.y,
                attrs: fresh.attributes,
            };
            let shadow = b.shadow.map(|s| shifted(s, delta));
            if body != shifted(b.body, delta)
                || !independent(body, None, entries)
                || shadow.is_some_and(|s| !shadow_live(s, entries))
                || !self.add_held(memory, display, attrs, body, shadow)
            {
                continue;
            }
            self.edges.held[index] = Some(Boundary {
                step: self.step,
                ..b
            });
        }
    }

    fn add_held(
        &mut self,
        memory: &Memory,
        display: u32,
        attrs: &[[u16; 3]; MAX_PIECES],
        body: Part,
        shadow: Option<Part>,
    ) -> bool {
        // The last sixteen slots are outside the game's grouped list.
        // Recheck hardware disable bits and ownership before using a pair.
        let Some(slot) = (112..MAX_PIECES).step_by(2).find(|&at| {
            (at..at + 2).all(|i| attrs[i][0] & 0x0300 == 0x0200 && self.current[i].pose.is_none())
        }) else {
            return false;
        };
        let mut row = [Piece::default(); 2];
        let mut height = self.height;
        let mut x = 0;
        for (i, part) in [Some(body), shadow].into_iter().flatten().enumerate() {
            let Some(p) = pose(part) else { return false };
            if p.x + p.w > 0
                || self.current[112..]
                    .iter()
                    .chain([&self.edges.now])
                    .filter_map(|piece| piece.pose)
                    .any(|other| !disjoint(p, other))
            {
                return false;
            }
            let bottom = self.height + p.h as usize;
            if x + p.w as usize > self.width || bottom > MAX_SIDE {
                return false;
            }
            if bottom > height {
                self.pixels[self.width * height..self.width * bottom].fill(0);
                height = bottom;
            }
            let mut piece = Piece {
                pose: Some(p),
                src: (x, self.height),
                ..Default::default()
            };
            self.complete_edges(&mut piece, p, memory, display, part.attrs);
            if !piece.visible {
                return false;
            }
            row[i] = piece;
            x += p.w as usize;
        }
        // Lower index wins for equal priority. Publish both or neither.
        self.current[slot..slot + 2].copy_from_slice(&row);
        self.height = height;
        true
    }

    pub(super) fn left_edge(
        &mut self,
        scene: &Scene<'_>,
        memory: &Memory,
        attrs: &[[u16; 3]; MAX_PIECES],
        entries: &[Option<Part>; MAX_PIECES],
    ) -> Option<(Part, Option<u64>)> {
        let old = self.edges.pulse.take();
        self.edges.crossing = None;
        let Scene::Ground(g) = scene else { return None };
        if self.brightness & 31 != 0 {
            return None;
        }
        let candidate = g.left_edge(
            attrs,
            |at| memory.byte(OBJ[0], at),
            |idx| memory.color(0, true, idx),
        )?;
        if !complete(attrs, entries) {
            return None;
        }
        let part = candidate.body;
        let body = Part {
            key: part.identity,
            x: part.x,
            y: part.y,
            attrs: part.attributes,
        };
        let shadow = candidate.shadow.map(|p| Part {
            key: p.identity,
            x: p.x,
            y: p.y,
            attrs: p.attributes,
        });
        if !independent(body, shadow, entries) {
            return None;
        }
        if shadow.is_none() {
            self.edges.pulse = Some(candidate.pulse);
            let prior = self.edges.held[0]
                .filter(|b| b.step.checked_add(1) == Some(self.step))
                .map(|b| b.pulse);
            if body.x == -64
                || !self.matched
                || !old.or(prior).is_some_and(|p| candidate.pulse.follows(p))
            {
                return None;
            }
        }
        if candidate.pulse.at_boundary() {
            self.edges.crossing = Some(Boundary {
                step: self.step,
                camera: g.camera(),
                pulse: candidate.pulse,
                body,
                shadow,
            });
        }
        Some((body, shadow.map(|s| s.key)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alias_overlap_or_duplicate_ownership_vetoes_a_missing_body() {
        let body = Part {
            key: 1,
            x: -75,
            y: 41,
            attrs: [41, 0x8000, 7],
        };
        let shadow = Part {
            key: 2,
            x: -64,
            y: 63,
            attrs: [0x603f, 0, 961],
        };
        let other = Part {
            key: 3,
            x: 45,
            y: 52,
            attrs: [52, 0x8000, 20],
        };
        let mut entries = [None; MAX_PIECES];
        entries[0] = Some(other);
        assert!(!independent(body, Some(shadow), &entries));
        entries[1] = Some(shadow);
        assert!(independent(body, Some(shadow), &entries));
        for bad in [
            Part {
                key: body.key,
                ..other
            },
            Part { x: -45, ..other },
            Part {
                attrs: [52, 0x8000, 5],
                ..other
            },
            Part {
                attrs: [52, 0x8000, 10],
                ..other
            },
            shadow,
        ] {
            entries[0] = Some(bad);
            assert!(!independent(body, Some(shadow), &entries));
        }
    }
}
