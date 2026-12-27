//! Current-frame evidence for a body clipped independently of its shadow.
//! Keep the separate stationary crossing strictly dependent on a prior pair.
use super::{
    ACTOR_BYTES, Actor, Fragment, Ground, Pulse, Tables, active_frame, clock_matches, colors_match,
    half, heap, heap_halfwords, opaque_actor, pixels_match, word,
};

fn outside(p: Fragment) -> bool {
    !(-64..256).contains(&p.x) || !(-64..192).contains(&p.y)
}

impl Pulse {
    pub(crate) fn same_still(self, previous: Self) -> bool {
        self.ticks == 0
            && Self {
                boundary: previous.boundary,
                ..self
            } == previous
    }
}

// The two modes have different clock semantics. A still pose is admissible
// only at the first phase with its whole duration left and a live OAM shadow.
fn mode_matches(record: &[u8], c: &[u8], duration: u16) -> bool {
    if !opaque_actor(record) {
        return false;
    }
    let movement = word(record, 0x17c);
    let output = word(record, 0x180);
    let marker = word(record, 0x188);
    match (word(c, 0), movement, output, marker) {
        (0x0231_8000, 0, 0xffff_0300, 0) => {
            half(c, 12) == 0
                && half(c, 6) == duration
                && word(c, 0x4c).checked_sub(word(c, 0x48)) == Some(12)
        }
        (0x0231_9000, 0, 0xffff_0807, 0 | 3) | (0x0231_9000, 3, 0xffff_0800, 3) => half(c, 12) > 0,
        _ => false,
    }
}

impl Ground<'_> {
    /// Only a live, unique game submission can witness a clipped actor.
    /// The caller checks actual OAM ownership and panel boundaries separately.
    pub(crate) fn witnessed_edges(
        &self,
        attrs: &[[u16; 3]; 128],
        pixel: impl Fn(usize) -> u8,
        color: impl Fn(usize) -> u16,
        mut emit: impl FnMut(Fragment, Fragment, Option<Pulse>),
    ) {
        let Some(tables) = self.edge_groups(attrs) else {
            return;
        };
        // Two emitted shadows do not order their two absent bodies. Resolve
        // that ambiguity before the renderer can commit either of them.
        let mut pairs = [None; super::super::ACTORS];
        for actor in self.actors().filter(|a| a.id >= 2) {
            let x = actor.x - self.camera.0;
            let y = actor.y - self.camera.1;
            if (0..256).contains(&x) && (0..192).contains(&y) {
                continue;
            }
            if let Some(shadow) = self.shadow(&tables, actor)
                && let Some((body, still)) =
                    self.witnessed_pair(&tables, actor, shadow, &pixel, &color)
            {
                pairs[usize::from(actor.id)] = Some((body, shadow, still));
            }
        }
        // The only admitted frames below are 16x32 and 32x32.
        let width = |p: Fragment| if p.attributes[0] >> 14 == 2 { 16 } else { 32 };
        for &(body, shadow, still) in pairs.iter().flatten() {
            if outside(body)
                && pairs.iter().flatten().any(|&(other, _, _)| {
                    other.identity != body.identity
                        && outside(other)
                        && other.x < body.x + width(body)
                        && body.x < other.x + width(other)
                        && other.y < body.y + 32
                        && body.y < other.y + 32
                })
            {
                continue;
            }
            emit(body, shadow, still);
        }
    }

    /// Re-read the still pose latched at x=319, only after two submissions
    /// with the same world location. The caller also checks consecutive
    /// frames, the same camera track, exact ink and remaining visible pixels.
    pub(crate) fn right_continuation(
        &self,
        pulse: Pulse,
        attrs: &[[u16; 3]; 128],
        pixel: impl Fn(usize) -> u8,
        color: impl Fn(usize) -> u16,
    ) -> Option<(Fragment, Fragment)> {
        let id = (pulse.key >> 43 & 31) as u16;
        if id < 2 || !pulse.at_boundary() || pulse.ticks != 0 {
            return None;
        }
        let actor = self.actors().find(|a| a.id == id)?;
        let x = actor.x - self.camera.0;
        // A wide physical view can retain ink more than 64 pixels past
        // the cutoff. The caller must stop at the last on-surface texel.
        // Never allow either origin to wrap its nine-bit OBJ field.
        if !(320..512).contains(&x) {
            return None;
        }
        let delta = x - 319;
        let anchor = Actor {
            x: self.camera.0 + 319,
            ..actor
        };
        let tables = self.edge_scene(attrs)?;
        let shadow = self.shadow_layout(&tables, anchor)?;
        let (body, still) = self.witnessed_pair(&tables, anchor, shadow, pixel, color)?;
        if still != Some(pulse) || attrs.contains(&shadow.attributes) {
            return None;
        }
        let shift = |mut p: Fragment| {
            p.x += delta;
            p.attributes[1] = (p.attributes[1] & !511) | (p.x as u16 & 511);
            p
        };
        Some((shift(body), shift(shadow)))
    }

    fn witnessed_pair(
        &self,
        tables: &Tables<'_>,
        actor: Actor,
        shadow: Fragment,
        pixel: impl Fn(usize) -> u8,
        color: impl Fn(usize) -> u16,
    ) -> Option<(Fragment, Option<Pulse>)> {
        let [Some(body), None] = self.candidates(actor, false)? else {
            return None;
        };
        if !outside(body) && !outside(shadow) {
            return None;
        }
        let start = usize::from(actor.id) * ACTOR_BYTES;
        let record = &self.actors[start..start + ACTOR_BYTES];
        let c = &record[0x198..];
        let sequence = word(c, 0x4c).checked_sub(12)?;
        let duration = u16::from(heap_halfwords(self.ram, sequence, 12)?[0]);
        let frame = half(c, 0x3a);
        if !mode_matches(record, c, duration)
            || half(c, 4) != 1
            || half(c, 0x3c) != frame
            || !(1..=duration).contains(&half(c, 6))
            || word(c, 0x28) != 0
            || word(c, 0x2c) != 0
            || word(c, 0x6c) != 0
            || !clock_matches(self.ram, c, duration, frame, 12, 12)?
        {
            return None;
        }
        // Coordinate adjustments are part of the active animation command
        // checked above, not a displacement recovered from a wrapped OBJ.
        let piece = active_frame(self.ram, c, frame)?;
        let width = match (half(piece, 4) & 0xff00, half(piece, 6) & 0xfe00) {
            (0x0100, 0x8800 | 0x9800) => 32,
            (0x8100, 0x8800) => 16,
            _ => return None,
        };
        let x = actor.x - self.camera.0;
        let y = actor.y - self.camera.1;
        if !(body.x..body.x + width).contains(&x)
            || !(body.y..body.y + 32).contains(&y)
            || half(piece, 8) != 0x0c00
        {
            return None;
        }
        // The centre must lie inside its own small or medium footprint.
        // Empty OBJ data cannot witness a body, even if the expanded view
        // cuts off the foot itself. Keep the old left-only admission rules.
        let (size, address) = tables.resource(self.ram, record)?;
        let span = if size == 0 { 8 } else { 16 };
        let base = usize::from(shadow.attributes[2] & 1023) * 128;
        if !(shadow.x..shadow.x + span).contains(&x)
            || !(shadow.y..shadow.y + 8).contains(&y)
            || !(0..span as usize * 8).any(|i| pixel(base + i) != 0)
            || (body.x < -64 && body.y >= 0 && body.y + 32 <= 192)
        {
            return None;
        }
        let asset = heap(self.ram, address, 10)?;
        let image = heap(self.ram, word(asset, 4), 16)?;
        if half(asset, 8) != 1
            || half(image, 10) != 0
            || word(image, 0) != word(c, 0x58)
            || word(image, 4) != word(c, 0x5c)
        {
            return None;
        }
        let tile = half(c, 0x32);
        let tiles = tile..tile + width as u16 / 8;
        if tiles.end > 960 {
            return None;
        }
        for other in self.actors().filter(|a| a.id != actor.id) {
            if self.aliases(other, &tiles)? {
                return None;
            }
        }
        pixels_match(
            self.ram,
            image,
            half(piece, 0),
            tile,
            width as usize * 16,
            pixel,
        )?;
        colors_match(self.ram, image, c[0x41], color)?;
        let still = (width == 16
            && size == 0
            && (318..=319).contains(&x)
            && (0..192).contains(&body.y)
            && body.y + 32 <= 192
            && half(c, 12) == 0)
            .then(|| Pulse {
                key: body.identity,
                collision: std::array::from_fn(|i| word(record, 0x15c + 4 * i)),
                boundary: x == 319,
                direction: actor.direction,
                species: half(record, 0x0a),
                ticks: 0,
                remaining: half(c, 6),
                frame,
            });
        Some((body, still))
    }
}
