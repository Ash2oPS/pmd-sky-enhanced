//! Draw from an observed silhouette and a verified contact point only.
//! All changes occur in the presentation atlas after native verification.
use super::{DisplayList, MAX_PIECES, MAX_SIDE, Memory, Piece, Scene};
use crate::{
    video::memory::{BG, OBJ},
    world::dungeon::{
        Dungeon, Fragment,
        motion::{Footing, Motion},
    },
};

mod latch;
pub(in crate::video) use latch::Contact;
#[cfg(test)]
mod tests;

const SUBJECTS: usize = 24;
const SHADOW_COLOR: u32 = 0x1c1b40;
const AMBIENT: [u8; 7] = [112, 85, 62, 40, 24, 13, 6];
const GROUND: u8 = 128;
const LEADER: u32 = 0xa6ffc442;
const ALLY: u32 = 0xa656e5f4;
// A 128-pixel sheet can project 82 pixels to either side.
const MAX_SPAN: usize = 240;

/// Source pixels may vary with animation, but movement still uses the
/// original stable actor ID, geometry, depth and two camera samples.
#[derive(Clone, Copy)]
pub(super) struct Patch {
    pub u: i32,
    pub v: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

#[derive(Clone, Copy)]
struct Subject {
    foot: Footing,
    motion: Option<Motion>,
    shadow: u64,
    strips: [Option<u64>; 4],
}

pub(in crate::video::presentation) struct Lighting {
    subjects: Vec<Subject>,
    last: Vec<Motion>,
    latch: latch::Contact,
    pub(super) native: [Option<(usize, super::Pose, bool)>; 4],
    floor: [u64; 512],
    mask: Box<[u8]>,
    shade: Box<[u8]>,
    cursor: (usize, usize),
    live: bool,
    art: Option<Box<dyn DungeonArt>>,
}

impl Lighting {
    pub(in crate::video::presentation) fn new(art: Option<Box<dyn DungeonArt>>) -> Self {
        Self {
            subjects: Vec::with_capacity(SUBJECTS),
            last: Vec::with_capacity(SUBJECTS),
            latch: latch::Contact::default(),
            native: [None; 4],
            floor: [0; 512],
            mask: vec![0; MAX_SIDE * (384 + 2 * super::super::SPRINT_MARGIN as usize)]
                .into_boxed_slice(),
            shade: vec![0; MAX_SPAN * MAX_SPAN].into_boxed_slice(),
            cursor: (0, 0),
            live: false,
            art,
        }
    }

    pub(super) fn begin(&mut self, matched: bool) {
        self.latch.advance(matched);
        self.native.fill(None);
        self.last.clear();
        if matched {
            self.last
                .extend(self.subjects.iter().filter_map(|s| s.motion));
        }
        self.subjects.clear();
        self.live = false;
    }

    pub(super) fn project_motion(&mut self, pieces: &[Piece], memory: &Memory) {
        for (slot, pose, _) in self.native.iter_mut().flatten() {
            let (dx, dy) = memory.motion.offset(*slot);
            pose.x += dx;
            pose.y += dy;
        }
        // Keep the sampled animation clock in native coordinates for
        // held_motion on the next step. Move only this frame's contact.
        for s in &mut self.subjects {
            if let Some(i) = find(pieces, s.shadow) {
                let (dx, dy) = memory.motion.offset(i);
                s.foot.x += dx;
                s.foot.y += dy;
            }
        }
    }

    pub(super) fn track(
        &mut self,
        map: &Dungeon<'_>,
        memory: &Memory,
        body: Fragment,
        shadow: Fragment,
        strip: Option<Fragment>,
    ) {
        if self.subjects.len() >= SUBJECTS {
            return;
        }
        let byte = |n| memory.byte(OBJ[0], n);
        let motion = if map.pending_scroll() {
            self.last
                .iter()
                .find(|m| m.id == body.identity)
                .and_then(|&m| map.held_motion(m, body, shadow, strip, byte))
        } else {
            map.motion(body, shadow, strip, byte)
        };
        if let Some(foot) = motion
            .map(Motion::footing)
            .or_else(|| map.footing(body, shadow, strip, byte))
        {
            if foot.leader && strip.is_none() {
                self.latch.record(memory, body, shadow, foot);
            }
            self.subjects.push(Subject {
                foot,
                motion,
                shadow: shadow.identity,
                strips: [strip.map(|s| s.identity), None, None, None],
            });
        }
    }
}

impl DisplayList {
    pub(in crate::video::presentation) fn has_costumes(&self) -> bool {
        self.light.as_ref().is_some_and(|light| light.art.is_some())
    }

    /// A native order can lag the animation controls. Allocate only the
    /// command validated by menu_pairs and let actual owner tags fill it.
    fn targeting_piece(&mut self, body: Fragment, cursor: &mut (usize, usize)) -> Option<Piece> {
        let [a, b, c] = body.attributes;
        let (w, h) = super::SIZES.get(usize::from(a >> 14))?[usize::from(b >> 14)];
        if a & 0x1f00 != 0
            || c & 0xc00 != 0x800
            || body.x < 0
            || body.y < 0
            || body.x > 256 - w
            || body.y > 192 - h
            || a & 255 != body.y as u16
            || b & 511 != body.x as u16
        {
            return None;
        }
        let dest = reserve(cursor, self, body.x, body.y, w, h)?;
        Some(Piece {
            pose: Some(super::Pose {
                id: body.identity,
                x: body.x,
                y: body.y,
                w,
                h,
                priority: 2,
            }),
            src: (dest.u as usize, dest.v as usize),
            ..Piece::default()
        })
    }

    pub(super) fn menu_lighting(
        &mut self,
        map: &Dungeon<'_>,
        memory: &Memory,
        attrs: &[[u16; 3]; MAX_PIECES],
        display: u32,
        cursor: &mut (usize, usize),
    ) {
        if self.light.is_none() {
            return;
        }
        map.menu_pairs(
            attrs,
            |n| memory.byte(OBJ[0], n),
            |body, shadow, foot| {
                let [Some(b), Some(i)] =
                    [body, shadow].map(|p| attrs.iter().position(|a| *a == p.attributes))
                else {
                    return;
                };
                if i <= b
                    || self.current[i].pose.is_some()
                    || self
                        .light
                        .as_ref()
                        .is_none_or(|l| l.subjects.len() >= SUBJECTS)
                {
                    return;
                }
                let old = (*cursor, self.height);
                let actor = if let Some(p) = self.current[b].pose {
                    if p.id != body.identity || p.priority != 2 || (p.x, p.y) != (body.x, body.y) {
                        return;
                    }
                    self.current[b]
                } else if let Some(actor) = self.targeting_piece(body, cursor) {
                    actor
                } else {
                    return;
                };
                if let Some(piece) = self.side_piece(map, memory, display, shadow, cursor)
                    && let Some(lights) = self.light.as_mut()
                {
                    self.current[b] = actor;
                    self.current[i] = piece;
                    lights.subjects.push(Subject {
                        foot,
                        motion: None,
                        shadow: shadow.identity,
                        strips: [None; 4],
                    });
                } else {
                    (*cursor, self.height) = old;
                }
            },
        );
    }

    pub(in crate::video::presentation) fn prepare_light(
        &mut self,
        scene: &Scene<'_>,
        memory: &Memory,
        io: &[u8],
    ) {
        let Some(lights) = self.light.as_mut() else {
            return;
        };
        lights.begin(self.matched);
        if let Scene::Ground(map) = scene {
            if lights.art.is_some() && self.brightness & 31 == 0 {
                map.motions(
                    |n| memory.byte(OBJ[0], n),
                    |n| memory.color(0, true, n),
                    |motion, shadow, side| {
                        lights.subjects.push(Subject {
                            foot: motion.footing(),
                            motion: Some(motion),
                            shadow,
                            strips: [side, None, None, None],
                        });
                    },
                );
            }
            return;
        }
        if self.view.target.native_art {
            return;
        }
        let Scene::Dungeon(room) = scene else { return };
        let frame = self.view;
        let (ox, oy) = frame.native_offset();
        let stride = self.width;
        let w = frame.source_width();
        let h = frame.source_height();
        let Some(mask) = lights.mask.get_mut(..stride * h) else {
            return;
        };
        mask.fill(0);
        let x = -(ox as i32);
        let y = -(oy as i32);
        room.contacts(
            io,
            [x, y, x + w as i32, y + h as i32],
            |at| memory.tile_row(BG[0], at, false) as u32,
            |index| memory.color(0, false, index),
            &mut lights.floor,
            |u, v, d| {
                let index = (v - y) as usize * stride + (u - x) as usize;
                mask[index] = mask[index].max(AMBIENT[usize::from(d)]);
            },
        );
        lights.live = lights.floor.iter().any(|&v| v != 0);
    }

    /// Current scene underlay only. This occurs after the emulated frame has
    /// been checked, before the final layer order and movement are committed.
    pub(in crate::video::presentation) fn light_scene(&mut self) {
        let Some(mut lights) = self.light.take() else {
            return;
        };
        lights.cursor = (0, self.height);
        if lights.live {
            lights.ambient(self);
        }
        // A painted arena lacks modular floor samples. Its independently
        // verified team silhouettes still own their drawings and rims.
        for i in 0..lights.subjects.len() {
            lights.paint(self, lights.subjects[i]);
        }
        if !self.view.target.native_art {
            for (slot, pose, leader) in lights.native.into_iter().flatten() {
                if self.current[slot].pose == Some(pose) {
                    lights.native_rim(self, slot, if leader { LEADER } else { ALLY });
                }
            }
        }
        self.light = Some(lights);
    }

    /// Shade only the final, opaque actor silhouette. The relief renderer
    /// has already taken its copy, and team outlines keep their own ink.
    pub(in super::super) fn tint_bodies(
        &mut self,
        mut tint: impl FnMut(i32, i32, bool, u32) -> u32,
    ) {
        let stride = self.width;
        for &piece in self.current.iter() {
            if !piece.visible || piece.pose.is_none_or(|p| p.id >> 62 != 2) {
                continue;
            }
            let Some(body) = piece.patch.or_else(|| Patch::from_piece(piece)) else {
                continue;
            };
            for j in 0..body.h {
                for i in 0..body.w {
                    let at = body.at(stride, i, j);
                    let ink = self.pixels[at];
                    let (x, y) = (body.x + i, body.y + j);
                    if ink >> 24 != 255 || !unmasked(self, x, y) {
                        continue;
                    }
                    let edge = i == 0
                        || j == 0
                        || i + 1 == body.w
                        || j + 1 == body.h
                        || [at - 1, at + 1, at - stride, at + stride]
                            .iter()
                            .any(|&n| self.pixels[n] >> 24 != 255);
                    self.pixels[at] = tint(x, y, edge, ink);
                }
            }
        }
    }
}

fn darken(p: u32, alpha: u8) -> u32 {
    let a = u32::from(alpha);
    let channel = |shift: u32| {
        ((((p >> shift) & 255) * (255 - a) + 127) / 255
            + (((SHADOW_COLOR >> shift) & 255) * a + 127) / 255)
            << shift
    };
    0xff000000 | channel(16) | channel(8) | channel(0)
}

fn find(current: &[Piece], id: u64) -> Option<usize> {
    let mut list = current
        .iter()
        .enumerate()
        .filter(|(_, part)| part.pose.is_some_and(|p| p.id == id));
    let (index, _) = list.next()?;
    list.next().is_none().then_some(index)
}

impl Lighting {
    // Native scanout remains the only source for an airborne or struck
    // teammate without a qualified contact. Never erase a disk or a strip.
    fn native_rim(&mut self, list: &mut DisplayList, slot: usize, tint: u32) {
        let piece = list.current[slot];
        if !piece.visible || piece.patch.is_some() || piece.joined.is_some() {
            return;
        }
        let Some(p) = Patch::from_piece(piece) else {
            return;
        };
        let Some(dest) = reserve(&mut self.cursor, list, p.x - 1, p.y - 1, p.w + 2, p.h + 2) else {
            return;
        };
        dest.copy::<false>(list, p);
        rim(list, dest, tint);
        list.current[slot].patch = Some(dest);
        list.stats.outlines += 1;
    }

    fn ambient(&mut self, list: &mut DisplayList) {
        let size = list.width * list.view.source_height();
        let mut applied = 0;
        for (i, p) in list.pixels[..size].iter_mut().enumerate() {
            let alpha = self.mask[i];
            if alpha == 0 {
                continue;
            }
            if list.occupied[i] == 3 && Dungeon::on_floor(&self.floor, *p) {
                *p = darken(*p, alpha);
                self.mask[i] = GROUND | alpha;
                applied += 1;
            } else {
                self.mask[i] = 0;
            }
        }
        list.stats.ambient = applied;
    }

    fn floor_at(&self, list: &DisplayList, x: i32, y: i32) -> Option<u8> {
        let (x0, y0) = list.view.native_offset();
        let col = (x + x0 as i32) as usize;
        let row = (y + y0 as i32) as usize;
        if col >= list.view.source_width() || row >= list.view.source_height() {
            return None;
        }
        let i = row * list.width + col;
        let a = self.mask[i];
        if a & GROUND != 0 {
            Some(a & !GROUND)
        } else if list.occupied[i] == 3 && Dungeon::on_floor(&self.floor, list.pixels[i]) {
            Some(0)
        } else {
            None
        }
    }
}
fn reserve(
    cursor: &mut (usize, usize),
    list: &mut DisplayList,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> Option<Patch> {
    if w <= 0 || h <= 0 || w > MAX_SPAN as i32 || h > MAX_SPAN as i32 {
        return None;
    }
    let (mut u, mut v) = *cursor;
    if u + w as usize > list.width {
        u = 0;
        v = list.height;
    }
    if v + h as usize > MAX_SIDE {
        return None;
    }
    let end = list.height.max(v + h as usize);
    // A previous subject can be rolled back after writing into an existing
    // atlas row. No subsequent transparent edge may inherit those pixels.
    for row in v..list.height.min(v + h as usize) {
        let start = row * list.width + u;
        list.pixels[start..start + w as usize].fill(0);
    }
    list.pixels[list.width * list.height..list.width * end].fill(0);
    list.height = end;
    *cursor = (u + w as usize, v);
    Some(Patch {
        u: u as i32,
        v: v as i32,
        x,
        y,
        w,
        h,
    })
}
/// External frames are optional. The provider cannot choose an entity, timing,
/// orientation, location or layer, and has no access to the guest or its saves.
#[derive(Clone, Copy, Debug)]
pub struct Action {
    pub kind: u16,
    /// Validated dungeon party index. An enemy of the same kind has none.
    pub member: Option<u8>,
    pub animation: u8,
    pub direction: u8,
    pub frame: u8,
    pub frames: u8,
    pub elapsed: u16,
    pub duration: u16,
}
pub struct Drawing<'a> {
    pub width: usize,
    pub height: usize,
    pub anchor_x: i32,
    pub anchor_y: i32,
    pub pixels: &'a [u8],
}
pub trait DungeonArt: Send + Sync {
    fn drawing(&self, action: Action) -> Option<Drawing<'_>>;
}
impl DisplayList {
    /// Opt in per host. Native comparison and diagnostics keep the unmodified
    /// command list unless they request the same presentation as the player.
    pub fn dungeon_lighting(&mut self, enabled: bool, art: Option<Box<dyn DungeonArt>>) {
        // A pack update or a portrait-only toggle can happen between two
        // guest steps. Keep the existing working buffers but no stale pose.
        if !enabled {
            self.light = None;
        } else if let Some(light) = &mut self.light {
            light.begin(false);
            light.art = art;
        } else {
            self.light = Some(Box::new(Lighting::new(art)));
        }
        self.discontinuity();
    }
}

impl Patch {
    fn from_piece(piece: Piece) -> Option<Self> {
        let pose = piece.pose?;
        Some(Self {
            u: piece.src.0 as i32,
            v: piece.src.1 as i32,
            x: pose.x,
            y: pose.y,
            w: pose.w,
            h: pose.h,
        })
    }
    fn at(self, stride: usize, x: i32, y: i32) -> usize {
        (self.v + y) as usize * stride + (self.u + x) as usize
    }
    fn copy<const BEHIND: bool>(self, list: &mut DisplayList, other: Self) {
        for j in 0..other.h {
            let from = other.at(list.width, 0, j);
            let to = self.at(list.width, other.x - self.x, other.y - self.y + j);
            if BEHIND {
                // Both fragments are already clipped by native ownership. A
                // transparent texel in the rear strip must not erase the body.
                for i in 0..other.w as usize {
                    if list.pixels[to + i] >> 24 == 0 {
                        list.pixels[to + i] = list.pixels[from + i];
                    }
                }
            } else {
                list.pixels.copy_within(from..from + other.w as usize, to);
            }
        }
    }
}

impl Lighting {
    fn paint(&mut self, list: &mut DisplayList, subject: Subject) {
        let foot = subject.foot;
        let Some(body) = find(&*list.current, foot.id) else {
            return;
        };
        let Some(base) = find(&*list.current, subject.shadow) else {
            return;
        };
        let piece = list.current[body];
        let Some(original) = Patch::from_piece(piece) else {
            return;
        };
        let strips = subject
            .strips
            .map(|part| part.and_then(|id| find(&*list.current, id)));
        if strips.map(|s| s.is_some()) != subject.strips.map(|s| s.is_some())
            || !piece.visible
                && !strips
                    .into_iter()
                    .flatten()
                    .any(|i| list.current[i].visible)
        {
            return;
        }
        let extras = strips.map(|slot| slot.and_then(|i| Patch::from_piece(list.current[i])));
        let Some(ground) = Patch::from_piece(list.current[base]) else {
            return;
        };
        if (ground.x + ground.w / 2, ground.y + ground.h / 2) != (foot.x, foot.y) {
            return;
        }
        // Both components are reserved before removing a single native pixel.
        // Animation substitutions never promote an actor from the targeting grid.
        let town = list.stats.kind == super::super::Kind::Ground;
        let priority = if town {
            piece.pose.map_or(3, |p| p.priority)
        } else {
            1
        };
        let replacement = self
            .art
            .as_ref()
            .zip(subject.motion)
            .and_then(|(provider, m)| {
                provider.drawing(Action {
                    kind: m.kind,
                    member: m.member,
                    animation: m.animation,
                    direction: m.direction,
                    frame: m.frame,
                    frames: m.frames,
                    elapsed: m.elapsed,
                    duration: m.duration,
                })
            })
            .filter(|d| {
                d.width > 0
                    && d.height > 0
                    && d.width <= 128
                    && d.height <= 128
                    && (-127..=127).contains(&d.anchor_x)
                    && (-127..=127).contains(&d.anchor_y)
                    && d.pixels.len() == 4 * d.width * d.height
                    // A trimmed replacement can be wholly under a window
                    // while the original pose still has visible pixels.
                    && d.pixels.as_chunks::<4>().0.iter().enumerate().any(|(i, v)| {
                        v[3] == 255 && accepts(
                            list,
                            foot.x - d.anchor_x + (i % d.width) as i32,
                            foot.y - d.anchor_y + (i / d.width) as i32,
                            priority,
                        )
                    })
            });
        if (town || list.view.target.native_art) && replacement.is_none() {
            return;
        }
        let (left, top, right, bottom) = if let Some(d) = &replacement {
            let l = foot.x - d.anchor_x;
            let t = foot.y - d.anchor_y;
            (l, t, l + d.width as i32, t + d.height as i32)
        } else {
            let bounds = (
                original.x,
                original.y,
                original.x + original.w,
                original.y + original.h,
            );
            extras
                .into_iter()
                .flatten()
                .fold(bounds, |(l, t, r, b), p| {
                    (l.min(p.x), t.min(p.y), r.max(p.x + p.w), b.max(p.y + p.h))
                })
        };
        let outline = !list.view.target.native_art && foot.member.is_some();
        let substitute = replacement.is_some();
        // Allocate through a local cursor to avoid borrowing a drawing provider mutably.
        let old = (self.cursor, list.height);
        let result = if outline || strips[0].is_some() || substitute {
            let Some(dest) = reserve(
                &mut self.cursor,
                list,
                left - 1,
                top - 1,
                right - left + 2,
                bottom - top + 2,
            ) else {
                return;
            };
            if let Some(draw) = replacement {
                for (j, row) in draw.pixels.chunks_exact(draw.width * 4).enumerate() {
                    let at = dest.at(list.width, 1, 1 + j as i32);
                    for (i, p) in row.as_chunks::<4>().0.iter().enumerate() {
                        if p[3] == 255 && accepts(list, left + i as i32, top + j as i32, priority) {
                            list.pixels[at + i] = u32::from_le_bytes(*p);
                        }
                    }
                }
            } else {
                dest.copy::<false>(list, original);
                for extra in extras.into_iter().flatten() {
                    dest.copy::<true>(list, extra);
                }
            }
            dest
        } else {
            original
        };
        if self.live && list.current[base].visible {
            if let Some(shade) = self.projection(list, result, foot) {
                list.current[base].patch = Some(shade);
                list.stats.shadows += 1;
            } else {
                (self.cursor, list.height) = old;
                return;
            }
        }
        if outline {
            let tint = if foot.leader { LEADER } else { ALLY };
            rim(list, result, tint);
            list.stats.outlines += 1;
        }
        if substitute {
            list.current[body].anchor = list.current[base].pose;
            list.stats.costumes += 1;
        }
        list.current[body].joined = Some(super::ink::Joined {
            base: base as u8,
            strips: strips.map(|part| part.map(|i| i as u8)),
        });
        list.current[body].patch = Some(result);
        list.current[body].visible = true;
        for i in strips.into_iter().flatten() {
            list.current[i].visible = false;
        }
    }

    fn projection(&mut self, list: &mut DisplayList, body: Patch, foot: Footing) -> Option<Patch> {
        let gx = foot.x;
        let gy = foot.y;
        let depth = (gy - body.y).max(0);
        use super::super::ambience::offset;
        let (sx, sy) = list.shadow_vector(gx, gy, (63, 34));
        let end = offset(sx, depth);
        let left = (gx - 11).min(body.x - 2 + end.min(0));
        let right = (gx + 12).max(body.x + body.w + 2 + end.max(0));
        let up = -offset(sy, depth).min(0);
        let height = depth * sy.abs() / 100 + 10;
        let dst = reserve(
            &mut self.cursor,
            list,
            left,
            gy - 5 - up,
            right - left,
            height,
        )?;
        let w = dst.w as usize;
        let h = dst.h as usize;
        let shadow = &mut self.shade[..w * h];
        shadow.fill(0);
        let mut lo = i32::MAX;
        let mut hi = i32::MIN;
        for y in 0..body.h {
            let row = body.at(list.width, 0, y);
            let d = (gy - body.y - y).max(0);
            let v = 5 + up + offset(sy, d);
            let dx = offset(sx, d);
            let strength = ((1173 * (1000 - 11 * d).max(0) + 5000) / 10000) as u8;
            for x in 0..body.w {
                if list.pixels[row + x as usize] >> 24 != 255 {
                    continue;
                }
                let u = body.x + x;
                lo = lo.min(u);
                hi = hi.max(u);
                let at = v as usize * w + (u + dx - left) as usize;
                shadow[at] = shadow[at].max(strength);
            }
        }
        if lo > hi {
            return None;
        }
        let radius = ((hi - lo + 1) as f32 * 0.49).clamp(5.5, 9.5);
        let width2 = radius * radius;
        for y in 1..h - 1 {
            let j = y as i32 - 5 - up;
            for x in 1..w - 1 {
                let i = left + x as i32 - gx;
                let k = y * w + x;
                let line = |at: usize| {
                    u32::from(self.shade[at - 1])
                        + 4 * u32::from(self.shade[at])
                        + u32::from(self.shade[at + 1])
                };
                let cast = (line(k - w) + 4 * line(k) + line(k + w) + 18) / 36;
                let contact = if j.abs() <= 3 && i.abs() <= 10 {
                    let a = (1.0 - (i * i) as f32 / width2 - (j * j) as f32 / 11.0).max(0.);
                    (140.25 * a.sqrt() + 0.5) as u32
                } else {
                    0
                };
                let opacity = cast.max(contact);
                if opacity == 0 {
                    continue;
                }
                if let Some(ambient) = self.floor_at(list, gx + i, gy + j) {
                    // The stronger contact wins at a wall. Do not apply two
                    // independent darkening operations to the same corner.
                    let old = u32::from(ambient);
                    let level = list.shadow_level(gx + i, gy + j);
                    let a = (opacity.saturating_sub(old) * level + (255 - old) / 2) / (255 - old);
                    if a != 0 {
                        list.pixels[dst.at(list.width, x as i32, y as i32)] =
                            (a << 24) | SHADOW_COLOR;
                    }
                }
            }
        }
        Some(dst)
    }
}

fn unmasked(list: &DisplayList, x: i32, y: i32) -> bool {
    accepts(list, x, y, 1)
}

fn accepts(list: &DisplayList, x: i32, y: i32, priority: u8) -> bool {
    if list.view.target.native_art && (!(0..256).contains(&x) || !(0..192).contains(&y)) {
        return false;
    }
    let (a, b) = list.view.native_offset();
    let col = (a as i32 + x) as usize;
    let row = (b as i32 + y) as usize;
    col < list.view.source_width()
        && row < list.view.source_height()
        && list.occupied[row * list.width + col] >= priority
}

fn rim(list: &mut DisplayList, body: Patch, tint: u32) {
    let pitch = list.width;
    for y in 1..body.h - 1 {
        for x in 1..body.w - 1 {
            let at = body.at(pitch, x, y);
            if list.pixels[at] >> 24 != 255 {
                continue;
            }
            for (p, u, v) in [
                (at - 1, x - 1, y),
                (at + 1, x + 1, y),
                (at - pitch, x, y - 1),
                (at + pitch, x, y + 1),
            ] {
                if list.pixels[p] == 0 && unmasked(list, body.x + u, body.y + v) {
                    list.pixels[p] = tint;
                }
            }
        }
    }
}
