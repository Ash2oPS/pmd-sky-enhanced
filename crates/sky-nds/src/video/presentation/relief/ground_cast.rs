//! Upright ground actors and a separate native window plane. Actor records
//! supply the pivot only. A record alone never contributes a visible texel.
use super::{Batch, Camera, Card, DisplayList, Layer, Memory, STRIDE, Scene, Stamp, Video};
use crate::video::{
    half,
    presentation::{WindowKind, layers},
};
use sky_relief::batch::{HEIGHT, LEFT, PANEL, TOP, WIDTH};

const OBJECTS: usize = 128;
// One additional body can be independently verified at the left edge.
const SLOTS: usize = OBJECTS + 1;
const OPAQUE: u32 = 0xff00_0000;

#[cfg(test)]
mod tests;

#[derive(Clone, Copy)]
struct Foot {
    kind: u16,
    anchor: (i32, i32),
}

pub(super) struct GroundCast {
    // The high byte stores the winning object slot. The window plane uses
    // straight alpha instead, including text and a portrait's native pixels.
    scene: Box<[u32]>,
    front: Box<[u32]>,
    ink: bool,
    modal: bool,
    screen: [bool; OBJECTS],
    feet: [Option<Foot>; 32],
    last: [Option<Stamp>; SLOTS],
    oam: [u8; OBJECTS * 8],
    held: bool,
}

impl Default for GroundCast {
    fn default() -> Self {
        Self {
            scene: vec![0; PANEL].into_boxed_slice(),
            front: vec![0; PANEL].into_boxed_slice(),
            ink: false,
            modal: false,
            screen: [false; OBJECTS],
            feet: [None; 32],
            last: [None; SLOTS],
            oam: [0; OBJECTS * 8],
            held: false,
        }
    }
}

impl GroundCast {
    pub(super) fn clear(&mut self) {
        self.ink = false;
        self.modal = false;
        self.last.fill(None);
        self.held = false;
        self.feet.fill(None);
    }

    pub(super) fn prepare(&mut self, scene: &Scene<'_>, memory: &Memory, matched: bool) {
        let Scene::Ground(map) = scene else {
            self.clear();
            return;
        };
        if !matched {
            self.last.fill(None);
        }
        let current = &memory.oam[..OBJECTS * 8];
        self.held = matched && map.pending_pan() && self.oam == current;
        self.oam.copy_from_slice(current);
        self.ink = false;
        self.modal = false;
        self.screen = std::array::from_fn(|i| half(&memory.oam, i * 8 + 4) & 0x0c00 < 0x0800);
        self.feet.fill(None);
        let (x, y) = map.camera();
        for actor in map.actors() {
            self.feet[usize::from(actor.id)] = Some(Foot {
                kind: actor.kind,
                anchor: (actor.x - x, actor.y - y),
            });
        }
    }

    pub(super) fn overlay(&self) -> Option<(&[u32], bool)> {
        self.ink.then_some((&self.front, self.modal))
    }

    fn actor(&self, id: u64) -> Option<Stamp> {
        // Ground fragments and their own shadows share the upper 21 bits.
        // Slot 127 in the WAN field is reserved for the contact shadow.
        let foot = self.feet[((id >> 43) & 31) as usize]?;
        if foot.kind != (id >> 48) as u16 {
            return None;
        }
        let role = if (id >> 36) & 127 == 127 {
            Layer::Shadow
        } else {
            Layer::Body
        };
        Some(Stamp::new(role, foot.anchor, id))
    }

    pub(super) fn compose(
        &mut self,
        video: &Video,
        display: &DisplayList,
        camera: Camera,
        batch: &mut Batch,
    ) -> Option<()> {
        let mut cast = [None; SLOTS];
        let mut outside = [None; SLOTS];
        for (i, dst) in cast.iter_mut().enumerate() {
            // While the script queues the next pan, the hardware can still
            // own the entire previous object list. Keep only the pivot and
            // role of a confirmed nearby actor, never its pixels or bounds.
            if self.held
                && i < OBJECTS
                && let Some(old) = self.last[i].filter(|s| s.visible() && s.id != u64::MAX)
                && let Some(now) = self.actor(old.id)
                && old.anchor.0.abs_diff(now.anchor.0) <= 2
                && old.anchor.1.abs_diff(now.anchor.1) <= 2
            {
                *dst = Some(Stamp::new(now.layer, old.anchor, old.id));
                continue;
            }
            let Some((id, bounds, offset)) = display.ground_ink(i) else {
                continue;
            };
            let Some(mut actor) = self.actor(id) else {
                continue;
            };
            let edge = Edge {
                bounds,
                offset,
                costume: false,
            };
            if edge.extend(display, &mut actor) {
                outside[i] = Some(edge);
            }
            *dst = Some(actor);
        }
        self.split(video, display, &mut cast)?;
        // The native split establishes occlusion before changing any
        // geometry. A two-piece actor must not keep its original flank.
        if display.stats().costumes != 0 {
            for i in 0..OBJECTS {
                let Some(patch) = display.ground_patch(i) else {
                    continue;
                };
                let Some(mut body) = cast[i].filter(|s| s.layer == Layer::Body && s.id == patch.id)
                else {
                    continue;
                };
                let (x, y) = body.anchor;
                let [l, t, r, b] = patch.bounds;
                if [l - x, t - y, r - x, b - y]
                    .iter()
                    .any(|n| n.unsigned_abs() > 64)
                    || !(-(LEFT as i32)..(WIDTH - LEFT) as i32).contains(&x)
                    || !(-(TOP as i32)..(HEIGHT - TOP) as i32).contains(&y)
                {
                    continue;
                }
                if let Some(side) = patch.side.map(usize::from) {
                    if cast[side].is_none_or(|s| s.id != (patch.id | 1) || s.layer != Layer::Body) {
                        continue;
                    }
                    cast[side] = None;
                }
                body.bounds = patch.bounds;
                cast[i] = Some(body);
                outside[i] = Some(Edge {
                    bounds: patch.bounds,
                    offset: patch.offset,
                    costume: true,
                });
            }
        }
        for role in [Layer::Shadow, Layer::Body, Layer::Effect] {
            for i in (0..SLOTS).rev() {
                let Some(s) = cast[i].filter(|s| s.visible() && s.layer == role) else {
                    continue;
                };
                let (x, y) = s.anchor;
                let previous = super::previous_anchor(s, &self.last)
                    .unwrap_or((x + camera.delta.0, y + camera.delta.1));
                self.emit(batch, display, i, s, previous, outside[i])?;
            }
        }
        self.last = cast;
        Some(())
    }

    fn split(
        &mut self,
        video: &Video,
        display: &DisplayList,
        cast: &mut [Option<Stamp>; SLOTS],
    ) -> Option<()> {
        let owners = video.owners.as_deref()?;
        let native = video.screens().1;
        let mut windows = display
            .transcript
            .windows()
            .iter()
            .filter(|w| w.engine == 0)
            .peekable();
        let mut modal = windows.peek().is_none()
            || windows.any(|w| !matches!(w.kind, WindowKind::Alert | WindowKind::AreaName));
        self.front.fill(0);
        self.scene.fill(0);
        self.ink = false;
        for (i, &tag) in owners.iter().enumerate() {
            let (x, y) = (i % 256, i / 256);
            let screen =
                matches!(tag, 1 | 2) || (tag >= 128 && self.screen[usize::from(tag - 128)]);
            let (owner, color) = if screen {
                // Capture keeps priority 2/3 even when the ordinary 2D
                // window layout rejected a moving or partially masked frame.
                let under = display.layers.underneath(i);
                let mut rgba = native[i];
                if tag == 1 {
                    let (gx, alpha) = video.raster.pixel(x, y);
                    if (1..31).contains(&alpha) {
                        rgba = layers::unmixed(gx, alpha, under.1, rgba).unwrap_or(rgba);
                    }
                }
                self.front[i] = rgba;
                self.ink = true;
                under
            } else {
                (tag, native[i])
            };
            if owner >= 128 {
                let slot = usize::from(owner - 128);
                let s =
                    cast[slot].get_or_insert_with(|| Stamp::new(Layer::Effect, (0, 0), u64::MAX));
                s.add(x as i32, y as i32);
                self.scene[i] = (u32::from(owner) << 24) | (color & !OPAQUE);
            } else if !matches!(owner, 4 | 8 | 32) && !screen {
                // Unknown native content is never interpreted as an actor.
                self.front[i] = native[i];
                self.ink = true;
                modal = true;
            }
        }
        self.modal = modal && self.ink;
        for s in cast.iter_mut().flatten().filter(|s| s.id == u64::MAX) {
            let [l, t, r, b] = s.bounds;
            s.anchor = ((l + r) / 2, (t + b) / 2);
        }
        Some(())
    }

    fn emit(
        &self,
        batch: &mut Batch,
        display: &DisplayList,
        slot: usize,
        s: Stamp,
        previous: (i32, i32),
        outside: Option<Edge>,
    ) -> Option<()> {
        let [l, t, r, b] = s.bounds;
        let (x, y) = s.anchor;
        // A 64-pixel object can occupy multiple 32-pixel atlas cells. Keep
        // all parts on one rigid pivot, even when clipped by a window.
        for top in (t..b).step_by(32) {
            for left in (l..r).step_by(32) {
                let right = (left + 32).min(r);
                let bottom = (top + 32).min(b);
                let card = Card {
                    layer: s.layer,
                    anchor: s.anchor,
                    previous,
                    bounds: [left - x, top - y, right - x, bottom - y],
                    lift: 0,
                };
                let (u, v) = if outside.is_some() {
                    batch.extended_card(card)?
                } else {
                    batch.card(card)?
                };
                let atlas = batch.atlas_mut();
                for j in top..bottom {
                    for k in left..right {
                        let p = if let Some(source) = outside.filter(|s| s.costume) {
                            source.pixel(display, k, j)
                        } else if (0..256).contains(&k) && (0..192).contains(&j) {
                            let p = self.scene[(j * 256 + k) as usize];
                            if (p >> 24) as usize != slot + 128 {
                                continue;
                            }
                            p | OPAQUE
                        } else {
                            outside?.pixel(display, k, j)
                        };
                        atlas[(v + (j - top) as usize) * STRIDE + u + (k - left) as usize] = p;
                    }
                }
            }
        }
        Some(())
    }
}

#[derive(Clone, Copy)]
struct Edge {
    bounds: [i32; 4],
    offset: usize,
    costume: bool,
}

impl Edge {
    fn pixel(self, display: &DisplayList, x: i32, y: i32) -> u32 {
        let [l, t, r, b] = self.bounds;
        if x < l || y < t || x >= r || y >= b {
            return 0;
        }
        display.pixels[self.offset + (y - t) as usize * display.width + (x - l) as usize]
    }

    fn extend(self, display: &DisplayList, s: &mut Stamp) -> bool {
        let [l, t, r, b] = self.bounds;
        if (l >= 0 && t >= 0 && r <= 256 && b <= 192)
            || !(-(LEFT as i32)..(WIDTH - LEFT) as i32).contains(&s.anchor.0)
            || !(-(TOP as i32)..(HEIGHT - TOP) as i32).contains(&s.anchor.1)
        {
            return false;
        }
        for y in t..b {
            for x in l..r {
                if (!(0..256).contains(&x) || !(0..192).contains(&y))
                    && self.pixel(display, x, y) >> 24 != 0
                {
                    s.add(x, y);
                }
            }
        }
        s.visible()
    }
}
