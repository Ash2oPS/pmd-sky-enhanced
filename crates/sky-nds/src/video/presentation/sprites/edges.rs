//! Bridge a fully clipped ground pose into the side margin only.
//! There is no OAM index for it. Never stamp it into the native image.
use super::{DisplayList, MAX_PIECES, Memory, Part, Piece, Pose, SIZES, Scene};
use crate::{video::memory::OBJ, world::Pulse};

#[derive(Default)]
pub(in crate::video::presentation) struct Edges {
    pub(super) pulse: Option<Pulse>,
    pub(super) prior: Option<Pose>,
    pub(super) now: Piece,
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
    if body.x >= -64 || body.x + w > 0 || body.y < 0 || body.y + h > 192 {
        return false;
    }
    let start = i32::from(body.attrs[2] & 1023) * 128;
    let mut matched_shadow = false;
    for &other in entries.iter().flatten() {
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
    matched_shadow == shadow.is_some()
}

impl DisplayList {
    pub(super) fn left_edge(
        &mut self,
        scene: &Scene<'_>,
        memory: &Memory,
        attrs: &[[u16; 3]; MAX_PIECES],
        entries: &[Option<Part>; MAX_PIECES],
    ) -> Option<(Part, Option<u64>)> {
        let old = self.edges.pulse.take();
        let Scene::Ground(g) = scene else { return None };
        if self.brightness & 31 != 0 {
            return None;
        }
        let candidate = g.left_edge(
            attrs,
            |at| memory.byte(OBJ[0], at),
            |idx| memory.color(0, true, idx),
        )?;
        if entries
            .iter()
            .zip(attrs)
            .any(|(p, a)| p.is_some() != (a[0] & 0x0300 != 0x0200))
        {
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
            if !self.matched || !old.is_some_and(|p| candidate.pulse.follows(p)) {
                return None;
            }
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
