use super::{HEIGHT, MARGIN, MAX_SIDE, ONE, Scene, WIDTH};

/// Physical pixels in one output surface, after rotation.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Surface {
    pub(super) width: i32,
    pub(super) height: i32,
    pub(super) native_art: bool,
}

impl Surface {
    pub fn new(width: i32, height: i32) -> Option<Self> {
        ((1..=16_384).contains(&width) && (1..=16_384).contains(&height)).then_some(Self {
            width,
            height,
            native_art: false,
        })
    }

    /// Dedicated 1:1 composition for a host using the two native screens.
    /// A regular 4:3 surface still keeps the unmodified reference output.
    pub const fn native_art() -> Self {
        Self {
            width: WIDTH as i32,
            height: HEIGHT as i32,
            native_art: true,
        }
    }
    pub fn size(self) -> (i32, i32) {
        (self.width, self.height)
    }
    pub fn pixel_count(self) -> usize {
        self.width as usize * self.height as usize
    }
    pub(super) fn can_compose(self) -> bool {
        self.native_art
            || self.width >= WIDTH as i32
                && self.height >= HEIGHT as i32
                && self.width * 3 > self.height * 4
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Plane {
    World,
    Actor,
    Interface,
}

/// Source, previous destination, current destination, target dimensions.
/// All source rectangles have unscaled atlas coordinates.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Quad {
    pub plane: Plane,
    pub data: [i32; 10],
}

impl Quad {
    pub fn position(&self, phase: u32) -> (i32, i32) {
        let t = i64::from(phase.min(ONE));
        let axis =
            |a: i32, b: i32| ((i64::from(a) * (65536 - t) + i64::from(b) * t + 32768) >> 16) as i32;
        (
            axis(self.data[4], self.data[6]),
            axis(self.data[5], self.data[7]),
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) struct Frame {
    pub target: Surface,
    pub scale: i32,
    pub x: i32,
    pub y: i32,
    pub left: i32,
    pub top: i32,
    pub camera: (i32, i32),
    pub margin: i32,
    width: i32,
    height: i32,
}

// Prefer a centered viewport, then pin to the map. A native dungeon can
// already extend beyond the map; never cut any part of the original panel.
fn axis(target: i32, scale: i32, origin: i32, native: i32, limit: i32) -> (i32, i32, i32) {
    let extent = (target + scale - 1) / scale;
    let room = extent - native;
    let start = if extent > limit {
        (limit - extent).div_euclid(2)
    } else {
        (origin - room / 2).clamp(0, limit - extent)
    }
    .clamp(origin - room, origin);
    let offset = (origin - start) * scale;
    let padding = (target - extent * scale)
        .div_euclid(2)
        .clamp(-offset, target - native * scale - offset);
    (start, padding, extent)
}

impl Frame {
    pub fn fit(scene: &Scene<'_>, target: Surface) -> Option<Self> {
        let mut frame = Self::place(scene.camera(), scene.size(), target)?;
        if let Scene::Dungeon(dungeon) = scene {
            // Reserve a full tile only for the running path. Ordinary walks
            // and warps keep the conservative discontinuity threshold.
            if dungeon.sprinting() {
                frame.margin = super::SPRINT_MARGIN;
                if frame.source_width() > MAX_SIDE {
                    return None;
                }
            }
            // Dungeon exterior is real wall terrain. Keep the leader in
            // place, including at the native negative camera origin.
            frame.x = frame.camera.0 - (frame.width - WIDTH as i32) / 2;
            frame.y = frame.camera.1 - (frame.height - HEIGHT as i32) / 2;
            let ox = (frame.camera.0 - frame.x) * frame.scale;
            let oy = (frame.camera.1 - frame.y) * frame.scale;
            frame.left = (target.width - WIDTH as i32 * frame.scale) / 2 - ox;
            frame.top = (target.height - HEIGHT as i32 * frame.scale) / 2 - oy;
        }
        Some(frame)
    }
    pub(super) fn place(camera: (i32, i32), bounds: (i32, i32), target: Surface) -> Option<Self> {
        if !target.can_compose() {
            return None;
        }
        let ceiling = (target.width / WIDTH as i32).min(target.height / HEIGHT as i32);
        let fill = |size: i32, limit: i32| (size + limit - 1) / limit;
        if bounds.0 <= 0 || bounds.1 <= 0 {
            return None;
        }
        let preferred = (target.height + 108) / 216;
        let scale = preferred
            .max(fill(target.width, bounds.0))
            .max(fill(target.height, bounds.1))
            .min(ceiling)
            .max(1);
        let (x, left, width) = axis(target.width, scale, camera.0, WIDTH as i32, bounds.0);
        let (y, top, height) = axis(target.height, scale, camera.1, HEIGHT as i32, bounds.1);
        if width + 2 * MARGIN > MAX_SIDE as i32 || height > 384 {
            return None;
        }
        Some(Self {
            target,
            scale,
            x,
            y,
            left,
            top,
            camera,
            margin: MARGIN,
            width,
            height,
        })
    }
    pub fn source_width(self) -> usize {
        (self.width + self.margin * 2) as usize
    }
    pub fn source_height(self) -> usize {
        (self.height + self.margin * 2) as usize
    }
    pub fn native_offset(self) -> (usize, usize) {
        (
            (self.camera.0 - self.x + self.margin) as usize,
            (self.camera.1 - self.y + self.margin) as usize,
        )
    }
    pub fn original(self) -> [i32; 4] {
        let s = self.scale;
        [
            self.left + (self.camera.0 - self.x) * s,
            self.top + (self.camera.1 - self.y) * s,
            WIDTH as i32 * s,
            HEIGHT as i32 * s,
        ]
    }
    pub fn compatible(self, next: &Self) -> bool {
        self.target == next.target
            && self.scale == next.scale
            && (self.camera.0 - next.camera.0).abs() <= next.margin
            && (self.camera.1 - next.camera.1).abs() <= next.margin
            && (self.x - next.x).abs() <= next.margin
            && (self.y - next.y).abs() <= next.margin
    }
}
