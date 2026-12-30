use super::super::{
    compositor,
    memory::Memory,
    objects::{SIZES, Sprite},
};
use super::{
    DisplayList, HEIGHT, History, MAX_PIECES, MAX_SIDE, Plane, Quad, Scene, WIDTH, half, word,
};
use crate::world::Part;

mod dungeon;
mod edges;
mod effects;
pub(super) use effects::flash;
#[path = "relief/ground_cast/source.rs"]
mod ground_ink;
pub(super) mod ink;
pub(super) mod lighting;
pub(super) use edges::Edges;
pub(super) use effects::ItemWitnesses;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Pose {
    id: u64,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    priority: u8,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Piece {
    pose: Option<Pose>,
    src: (usize, usize),
    patch: Option<lighting::Patch>,
    joined: Option<ink::Joined>,
    anchor: Option<Pose>,
    visible: bool,
    extra: bool,
}

impl Piece {
    #[inline]
    pub(super) fn stamp(
        &mut self,
        buffer: &mut [u32],
        stride: usize,
        x: i32,
        y: i32,
        pixel: u32,
    ) -> bool {
        let Some(pose) = self.pose else {
            return false;
        };
        let u = x - pose.x;
        let v = y - pose.y;
        if (u as u32) >= pose.w as u32 || (v as u32) >= pose.h as u32 {
            return false;
        }
        self.visible = true;
        buffer[(self.src.1 + v as usize) * stride + self.src.0 + u as usize] = pixel;
        true
    }
}

fn correlate(
    attrs: &[[u16; 3]; MAX_PIECES],
    add: impl FnOnce(&mut dyn FnMut(Part)),
) -> [Option<Part>; MAX_PIECES] {
    let mut matched = [None; MAX_PIECES];
    let mut conflicts = [false; MAX_PIECES];
    add(&mut |part| {
        let mut found = None;
        for (i, &entry) in attrs.iter().enumerate() {
            if entry != part.attrs {
                continue;
            }
            if found.replace(i).is_some() {
                return;
            }
        }
        let Some(i) = found else {
            return;
        };
        if matched[i].replace(part).is_some() {
            conflicts[i] = true;
        }
    });
    for i in 0..MAX_PIECES {
        if let Some(p) = matched[i] {
            for j in 0..i {
                if matched[j].is_some_and(|q| q.key == p.key) {
                    conflicts[i] = true;
                    conflicts[j] = true;
                }
            }
        }
    }
    for (piece, conflict) in matched.iter_mut().zip(conflicts) {
        if conflict {
            *piece = None;
        }
    }
    matched
}

impl DisplayList {
    // Both wide presentations borrow these already clipped texels. Never
    // paint a hole, a shadow, a marker or a second copy of native pixels.
    pub(super) fn warn_exterior(&mut self, warnings: &[crate::video::Warning]) {
        for &piece in self.current.iter().filter(|p| p.visible && p.extra) {
            let Some(p) = piece.pose.filter(|p| p.id >> 62 == 2) else {
                continue;
            };
            let id = (p.id >> 46) as u16;
            let Some(signal) = warnings.iter().find(|w| w.id == id && w.intensity != 0) else {
                continue;
            };
            for y in 0..p.h {
                let at = (piece.src.1 + y as usize) * self.width + piece.src.0;
                for x in 0..p.w {
                    if (0..256).contains(&(p.x + x)) && (0..192).contains(&(p.y + y)) {
                        continue;
                    }
                    let pixel = &mut self.pixels[at + x as usize];
                    if *pixel >> 24 == 255 {
                        *pixel = crate::video::warnings::warm(*pixel, signal.intensity, false);
                    }
                }
            }
        }
    }

    pub(super) fn prepare_sprites(
        &mut self,
        scene: &Scene<'_>,
        memory: &Memory,
        io: &[u8],
    ) -> bool {
        self.current.fill(Piece::default());
        self.edges.now = Piece::default();
        let display = word(io, 0);
        if display & 4096 == 0 {
            self.edges.pulse = None;
            return true;
        }
        let attrs =
            std::array::from_fn(|i| std::array::from_fn(|n| half(&memory.oam, 8 * i + n * 2)));
        let matched = correlate(&attrs, |visit| scene.parts(visit));
        let edge = self.left_edge(scene, memory, &attrs, &matched);
        let extra = edge.map(|(body, _)| body);
        let shadow = edge.and_then(|(_, shadow)| shadow);
        let (mut u, mut v) = (0, self.height);
        for (i, part) in matched.into_iter().chain([extra]).enumerate() {
            let Some(part) = part else {
                continue;
            };
            let [a, b, c] = part.attrs;
            let priority = ((c >> 10) & 3) as u8;
            // Skip effects, invalid shapes, affine matrices and mosaics.
            if a & 0x1f00 != 0
                || a >> 14 == 3
                || priority < 2
                || (!(-64..256).contains(&part.x) && i != MAX_PIECES && Some(part.key) != shadow)
                || !(-64..192).contains(&part.y)
                || a & 255 != part.y as u16 & 255
                || b & 511 != part.x as u16 & 511
            {
                continue;
            }
            let (w, h) = SIZES[usize::from(a >> 14)][usize::from(b >> 14)];
            if u + w as usize > self.width {
                u = 0;
                v = self.height;
            }
            if v + h as usize > MAX_SIDE {
                return false;
            }
            let height = self.height.max(v + h as usize);
            self.pixels[self.width * self.height..self.width * height].fill(0);
            self.height = height;
            let pose = Pose {
                id: part.key,
                x: part.x,
                y: part.y,
                w,
                h,
                priority,
            };
            let mut piece = Piece {
                pose: Some(pose),
                src: (u, v),
                ..Default::default()
            };
            if part.x < 0 || part.y < 0 || part.x + w > WIDTH as i32 || part.y + h > HEIGHT as i32 {
                self.complete_edges(&mut piece, pose, memory, display, part.attrs);
            }
            if i == MAX_PIECES {
                if shadow.is_none_or(|key| {
                    self.current
                        .iter()
                        .any(|p| p.visible && p.pose.is_some_and(|s| s.id == key))
                }) {
                    self.edges.now = piece;
                }
            } else {
                self.current[i] = piece;
            }
            u += w as usize;
        }
        self.ground_edges(scene, memory, &attrs, &matched, display);
        self.dungeon_edges(scene, memory, io, &attrs);
        self.dungeon_effects(scene, memory, io, &attrs);
        if memory.motion.active()
            && let Scene::Dungeon(map) = scene
        {
            self.project_motion(map, memory, display, &attrs);
        }
        true
    }

    /// Sample only the current OBJ outside the native panel. The separate
    /// ground exception has already checked its complete allocation.
    fn complete_edges(
        &mut self,
        piece: &mut Piece,
        pose: Pose,
        memory: &Memory,
        display: u32,
        attrs: [u16; 3],
    ) {
        let [a, b, c] = attrs;
        let sprite = Sprite {
            tile: usize::from(c & 1023),
            mode: 0,
            wide: a & 8192 != 0,
            width: pose.w as usize,
            palette: usize::from(c >> 12),
        };
        let start = self.view.native_offset();
        for v in 0..pose.h {
            let y = pose.y + v;
            let row = start.1 as i32 + y;
            if !(0..self.view.source_height() as i32).contains(&row) {
                continue;
            }
            for u in 0..pose.w {
                let x = pose.x + u;
                if (0..256).contains(&x) && (0..192).contains(&y) {
                    continue;
                }
                let col = start.0 as i32 + x;
                if !(0..self.view.source_width() as i32).contains(&col)
                    || self.occupied[row as usize * self.width + col as usize] < pose.priority
                {
                    continue;
                }
                let tx = if b & 4096 == 0 { u } else { pose.w - u - 1 };
                let ty = if b & 8192 == 0 { v } else { pose.h - v - 1 };
                let color = sprite.sample(memory, 0, display, tx as usize, ty as usize);
                if color & 0x8000 != 0 {
                    piece.stamp(
                        &mut self.pixels,
                        self.width,
                        x,
                        y,
                        compositor::output(color, self.brightness),
                    );
                    piece.extra = true;
                }
            }
        }
    }

    pub(super) fn commit_sprites(&mut self) {
        let history = self.history.get_or_insert_with(|| {
            Box::new(History {
                visible: self.view,
                key: self.current_key,
                step: u64::MAX,
                pieces: [None; MAX_PIECES],
            })
        });
        let [x, y, _, _] = self.view.original();
        let [px, py, _, _] = history.visible.original();
        let s = self.view.scale;
        let mut next = [None; MAX_PIECES];
        let mut next_edge = None;
        for priority in (2..=3).rev() {
            // The extra body is disjoint from every object except its own
            // shadow. It never claims an OAM index or any native pixels.
            for (i, piece) in self
                .current
                .iter()
                .enumerate()
                .rev()
                .chain([(MAX_PIECES, &self.edges.now)])
            {
                let Some(p) = piece
                    .pose
                    .filter(|p| p.priority == priority && piece.visible)
                else {
                    continue;
                };
                if i == MAX_PIECES {
                    next_edge = Some(p);
                } else {
                    next[i] = Some(p);
                }
                // An optional local sheet has its own trim and foot offsets.
                // Its motion is the submitted ground motion, never the drift
                // of a different native animation's bounding rectangle.
                let p = piece.anchor.unwrap_or(p);
                let (tx, ty) = (x + p.x * s, y + p.y * s);
                let mut from = (tx, ty);
                if self.matched
                    && let Some(prev) = history
                        .pieces
                        .iter()
                        .flatten()
                        .chain(self.edges.prior.iter())
                        .find(|other| {
                            other.id == p.id
                                && p.w == other.w
                                && p.h == other.h
                                && p.priority == other.priority
                        })
                {
                    let before = (px + prev.x * s, py + prev.y * s);
                    // An enemy and the camera may travel one cell in
                    // opposite directions. Bound that motion in world space.
                    let within = |screen: i32, pan: i32| {
                        screen.abs() <= self.view.margin * s
                            || (self.view.margin == super::SPRINT_MARGIN
                                && (screen - pan * s).abs() <= self.view.margin * s)
                    };
                    if within(before.0 - tx, self.delta.0) && within(before.1 - ty, self.delta.1) {
                        from = before;
                        self.stats.aligned += 1;
                        self.stats.moving += usize::from(from != (tx, ty));
                    }
                }
                self.stats.extra_objects += usize::from(piece.extra);
                // An outline or projected shadow changes the ink rectangle,
                // never the original pose used to match two scene samples.
                let (u, v, ox, oy, w, h) = piece.patch.map_or(
                    (piece.src.0 as i32, piece.src.1 as i32, 0, 0, p.w, p.h),
                    |r| (r.u, r.v, (r.x - p.x) * s, (r.y - p.y) * s, r.w, r.h),
                );
                self.quads.push(Quad {
                    plane: Plane::Actor,
                    data: [
                        u,
                        v,
                        w,
                        h,
                        from.0 + ox,
                        from.1 + oy,
                        tx + ox,
                        ty + oy,
                        w * s,
                        h * s,
                    ],
                });
            }
        }
        self.edges.prior = next_edge;
        history.pieces = next;
        history.key = self.current_key;
        history.visible = self.view;
        history.step = if self.brightness & 31 == 0 {
            self.step
        } else {
            u64::MAX
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn warnings_color_only_verified_exterior_body_ink() {
        let mut list = DisplayList::new();
        list.width = 512;
        let id = (1 << 63) | (7 << 46);
        let original = 0xff00_88aa;
        for (i, key) in [id, id | (1 << 62), (1 << 63) | (8 << 46)]
            .into_iter()
            .enumerate()
        {
            list.current[i] = Piece {
                visible: true,
                extra: true,
                pose: Some(Pose {
                    id: key,
                    x: 255,
                    y: 80,
                    w: 4,
                    h: 1,
                    ..Pose::default()
                }),
                src: (4 * i, 0),
                ..Piece::default()
            };
            list.pixels[4 * i..4 * i + 4].copy_from_slice(&[original, original, 0, 0xa6ff_c442]);
        }
        let before = list.pixels[..12].to_vec();
        list.warn_exterior(&[crate::video::Warning {
            id: 7,
            intensity: 255,
        }]);
        assert_ne!(list.pixels[1], original);
        assert_eq!(list.pixels[0], original);
        assert_eq!(list.pixels[2..12], before[2..]);
    }

    #[test]
    fn ambiguous_address_or_identity_never_grants_motion() {
        let mut attrs = [[0; 3]; 128];
        let p = Part {
            attrs: [1, 2, 3],
            key: 71,
            x: 2,
            y: 1,
        };
        attrs[5] = p.attrs;
        assert!(correlate(&attrs, |q| q(p))[5].is_some());
        assert!(
            correlate(&attrs, |q| {
                q(p);
                q(p)
            })[5]
                .is_none()
        );
        attrs[45] = p.attrs;
        assert!(correlate(&attrs, |q| q(p)).iter().all(Option::is_none));
        attrs[45] = [5, 2, 3];
        let r = Part {
            attrs: attrs[45],
            ..p
        };
        assert!(
            correlate(&attrs, |q| {
                q(p);
                q(r)
            })
            .iter()
            .all(Option::is_none)
        );
    }
}
