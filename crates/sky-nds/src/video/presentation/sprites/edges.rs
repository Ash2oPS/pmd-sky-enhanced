//! Bridge clipped ground poses into the outer margins only. Never stamp
//! an inferred part into the native image.
use super::{DisplayList, MAX_PIECES, MAX_SIDE, Memory, Part, Piece, Pose, SIZES, Scene};
use crate::{video::memory::OBJ, world::Pulse};

#[path = "ground_right.rs"]
mod right;

#[derive(Default)]
pub(in crate::video::presentation) struct Edges {
    pub(super) pulse: Option<Pulse>,
    pub(super) prior: Option<Pose>,
    pub(super) now: Piece,
    crossing: Option<Boundary>,
    held: [Option<Boundary>; 2],
    right: Option<right::Still>,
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

fn outside(p: Pose) -> bool {
    p.x + p.w <= 0 || p.x >= 256 || p.y + p.h <= 0 || p.y >= 192
}

// A negative coordinate can wrap into the native panel on the other side.
// Never relocate a command that the scanline renderer may actually use.
fn reaches_native(p: Pose) -> bool {
    let x = p.x & 511;
    let y = p.y & 255;
    (x < 256 || x + p.w > 512) && (y < 192 || y + p.h > 256)
}

fn slots(a: [u16; 3]) -> Option<std::ops::Range<i32>> {
    let (w, h) = SIZES.get(usize::from(a[0] >> 14))?[usize::from(a[1] >> 14)];
    let base = i32::from(a[2] & 1023) * 128;
    let bytes = if a[0] & 8192 != 0 { w * h } else { w * h / 2 };
    Some(base..base + bytes)
}

// Identify a live shadow in both lists. A submitted body still belongs to
// its normal path. An absent body is eligible only beyond the origin cutoff.
fn witnessed(
    body: Part,
    shadow: Part,
    attrs: &[[u16; 3]; MAX_PIECES],
    entries: &[Option<Part>; MAX_PIECES],
) -> Option<(usize, bool)> {
    let b = pose(body)?;
    let s = pose(shadow)?;
    let missing = !(-64..256).contains(&b.x) || !(-64..192).contains(&b.y);
    if !outside(s) || reaches_native(s) || (missing && !outside(b)) {
        return None;
    }
    let body_bytes = slots(body.attrs)?;
    let shadow_bytes = slots(shadow.attrs)?;
    let mut stamp = None;
    let mut submitted = None;
    for (i, &attr) in attrs.iter().enumerate() {
        if attr[0] & 0x300 == 0x200 {
            continue;
        }
        if entries[i] == Some(shadow) {
            if stamp.replace(i).is_some() {
                return None;
            }
            continue;
        }
        if entries[i] == Some(body) {
            if submitted.replace(i).is_some() {
                return None;
            }
            continue;
        }
        let allocation = slots(attr)?;
        if (allocation.start < body_bytes.end && body_bytes.start < allocation.end)
            || (allocation.start < shadow_bytes.end
                && shadow_bytes.start < allocation.end
                && !(entries[i].is_some_and(|p| (p.key >> 36) & 127 == 127)
                    && allocation == shadow_bytes))
        {
            return None;
        }
        if let Some(other) = entries[i] {
            let other = pose(other)?;
            if !disjoint(s, other) || (missing && !disjoint(b, other)) {
                return None;
            }
        } else {
            // A central uncorrelated OBJ (e.g. an effect) is harmless only
            // if its complete rectangle and its allocation stay separate.
            let (w, h) = SIZES[usize::from(attr[0] >> 14)][usize::from(attr[1] >> 14)];
            if i32::from(attr[1] & 511) + w > 256 || i32::from(attr[0] & 255) + h > 192 {
                return None;
            }
        }
    }
    let stamp = stamp?;
    if missing != submitted.is_none() || submitted.is_some_and(|i| i >= stamp) {
        return None;
    }
    Some((stamp, missing))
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
        let last = self.edges.right.take();
        let Scene::Ground(g) = scene else { return };
        let extended = display & 0x8000_0000 != 0;
        let same_palette_mode = self.edges.extended == extended;
        let last = last.filter(|_| self.matched && same_palette_mode && self.brightness & 31 == 0);
        self.edges.extended = extended;
        if let Some(b) = self.edges.crossing.take()
            && self.edges.now.visible
        {
            self.edges.held[usize::from(b.shadow.is_some())] = Some(b);
        }
        // Only inspect outlying witnesses. The validated footprint contains
        // the actor centre and measures at most 16 x 8, the body 32 x 32.
        if self.brightness & 31 == 0
            && entries.iter().flatten().any(|p| {
                (p.key >> 36) & 127 == 127
                    && (!(-32..=240).contains(&p.x) || !(-32..=184).contains(&p.y))
            })
        {
            g.witnessed_edges(
                attrs,
                |at| memory.byte(OBJ[0], at),
                |idx| memory.color(0, true, idx),
                |b, s, still| {
                    let body = Part {
                        key: b.identity,
                        x: b.x,
                        y: b.y,
                        attrs: b.attributes,
                    };
                    let shadow = Part {
                        key: s.identity,
                        x: s.x,
                        y: s.y,
                        attrs: s.attributes,
                    };
                    if self.edges.now.pose.is_some_and(|p| p.id == body.key) {
                        return;
                    }
                    let Some((index, missing)) = witnessed(body, shadow, attrs, entries) else {
                        return;
                    };
                    if !missing && self.current[index].pose.is_some() {
                        return;
                    }
                    // The rear part can be outside the expanded view even
                    // when the top of the body is visible. Keep either one.
                    if let Some(slot) = self.add_outside(
                        memory,
                        display,
                        attrs,
                        [missing.then_some(body), Some(shadow)],
                        false,
                    ) {
                        self.current[index] = Piece::default();
                        if let Some(pulse) = still {
                            let event = Boundary {
                                step: self.step,
                                camera: g.camera(),
                                pulse,
                                body,
                                shadow: Some(shadow),
                            };
                            self.edges.right =
                                self.observe_right(last, event, slot, memory, display);
                        }
                    }
                },
            );
        }
        if let Some(last) = last
            && self.edges.right.is_none()
        {
            self.continue_right(last, scene, memory, attrs, entries, display);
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
                || self
                    .add_outside(memory, display, attrs, [Some(body), shadow], true)
                    .is_none()
            {
                continue;
            }
            self.edges.held[index] = Some(Boundary {
                step: self.step,
                ..b
            });
        }
    }

    fn add_outside(
        &mut self,
        memory: &Memory,
        display: u32,
        attrs: &[[u16; 3]; MAX_PIECES],
        parts: [Option<Part>; 2],
        require_all: bool,
    ) -> Option<usize> {
        // The last sixteen slots are outside the game's grouped list.
        // Recheck hardware disable bits and ownership before using a pair.
        let slot = (112..MAX_PIECES).step_by(2).find(|&at| {
            (at..at + 2).all(|i| attrs[i][0] & 0x0300 == 0x0200 && self.current[i].pose.is_none())
        })?;
        let mut row = [Piece::default(); 2];
        let mut height = self.height;
        let mut x = 0;
        for (i, part) in parts.into_iter().enumerate() {
            let Some(part) = part else {
                continue;
            };
            let p = pose(part)?;
            if !outside(p)
                || self.current[112..]
                    .iter()
                    .chain([&self.edges.now])
                    .filter_map(|piece| piece.pose)
                    .any(|other| !disjoint(p, other))
            {
                return None;
            }
            let bottom = self.height + p.h as usize;
            if x + p.w as usize > self.width || bottom > MAX_SIDE {
                return None;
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
            if require_all && !piece.visible {
                return None;
            }
            if piece.visible {
                row[i] = piece;
            }
            x += p.w as usize;
        }
        // Lower index wins for equal priority. A held pair remains atomic.
        if !row.iter().any(|p| p.visible) {
            return None;
        }
        self.current[slot..slot + 2].copy_from_slice(&row);
        self.height = height;
        Some(slot)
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
