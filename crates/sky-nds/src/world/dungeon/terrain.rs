//! Background-only extension for the observed C2SP light and shadow modes.
//! The discovery map and native actor eligibility are intentionally independent.
use super::{
    CAMERA, CELLS, Dungeon, HEIGHT, HIDDEN, ORDINARY, PATTERN_MASK, Scene, TERRAIN_ONLY, WIDTH,
    descriptor, half, point, word,
};

const ROOMS: usize = 0xeee8;
const DMA: usize = 0x12162;

#[derive(Clone, Copy)]
enum Light {
    Full,
    Corridor,
    Room {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    },
}

#[derive(Clone, Copy)]
pub(crate) struct Sight {
    light: Light,
    origin: (i32, i32),
}

pub(super) struct Terrain {
    light: Light,
    exterior: Option<u16>,
}

// Distinguish the transparent and the targeting planes from scene transitions.
fn qualified_overlay(io: &[u8], grid: u8, bg: &mut impl FnMut(usize) -> u16) -> bool {
    let display = word(io, 0) as usize;
    let control = usize::from(half(io, 0x0c));
    if display & 0xef0f != 0x0f08
        || control & 0xc0c3 != 0x4002
        || half(io, 0x50) != 0x3e41
        || half(io, 0x52) != 0x0808
    {
        return false;
    }
    let map = ((display >> 27) & 7) * 65536 + ((control >> 8) & 31) * 2048;
    let chars = ((display >> 24) & 7) * 65536 + ((control >> 2) & 15) * 16384;
    let sx = usize::from(half(io, 0x18) & 511);
    let sy = usize::from(half(io, 0x1a) & 255);
    if grid == 0 {
        return sx == 0
            && sy == 0
            && chars + 32 <= 0x80000
            && (0..16).all(|n| bg(chars + 2 * n) == 0)
            && (0..32 * 24).all(|n| bg(map + 2 * n) == 0);
    }
    // A targeting overlay scrolls with the terrain. Its blank tile is not
    // character zero. The active 3x3 patterns stay on their native plane.
    if grid != 1
        || sx != usize::from(half(io, 0x1c) & 511)
        || sy != usize::from(half(io, 0x1e) & 255)
        || chars + 0x303 * 32 > 0x80000
        || map + 4096 > 0x80000
        || !(0..16).all(|n| bg(chars + 0x2f0 * 32 + 2 * n) == 0)
    {
        return false;
    }
    let mut selected = false;
    for y in sy / 8..=(sy + 191) / 8 {
        for x in sx / 8..=(sx + 255) / 8 {
            let at = map + ((x & 32) << 6) + (y & 31) * 64 + (x & 31) * 2;
            match bg(at) {
                0xf2f0 => (),
                0xf2f1..=0xf302 => selected = true,
                _ => return false,
            }
        }
    }
    selected
}

fn exterior(data: &[u8]) -> Option<u16> {
    // All eight wall neighbors, variant zero. Cross-check the separate
    // extra-tile entry and an actual wall before accepting the exterior fill.
    let index = data[DMA + 3 * 255];
    if index == 0 || index != data[DMA + 3 * 768 + 1] {
        return None;
    }
    let id = u16::from(index);
    (0..WIDTH)
        .any(|n| {
            let tile = CELLS + 20 * n;
            half(data, tile) & 3 == 0 && half(data, tile + 4) == id
        })
        .then_some(id)
}

impl Terrain {
    pub(super) fn read(
        scene: &Scene<'_>,
        io: &[u8],
        bg: &mut impl FnMut(usize) -> u16,
    ) -> Option<Self> {
        let data = scene.data;
        if !qualified_overlay(io.get(..0x54)?, data[CAMERA + 0x35], bg) {
            return None;
        }
        let light = match (scene.lit, data[CAMERA + 0x21], scene.room) {
            // A confirmed natural or luminous override also removes
            // the veil on the two ordinary reduced-visibility ranges.
            (true, 0..=2, _) => Light::Full,
            // Radius one and two share the same measured graphic veil.
            // Actor eligibility still uses the original logical radius.
            (false, 1 | 2, 0xff) => Light::Corridor,
            (false, 1 | 2, room) if room < data[0xeee4] && data[0xeee4] <= 32 => {
                let at = ROOMS + 28 * usize::from(room);
                let (x0, y0) = point(data, at + 2);
                let (x1, y1) = point(data, at + 6);
                if x0 < 0
                    || y0 < 0
                    || x1 > WIDTH as i32
                    || y1 > HEIGHT as i32
                    || !(x0..x1).contains(&scene.focus.0)
                    || !(y0..y1).contains(&scene.focus.1)
                {
                    return None;
                }
                Light::Room {
                    left: (x0 - 1) * 24,
                    top: (y0 - 1) * 24,
                    right: (x1 + 1) * 24,
                    bottom: (y1 + 1) * 24,
                }
            }
            _ => return None,
        };
        Some(Self {
            light,
            exterior: exterior(data),
        })
    }

    #[inline]
    fn shade(&self, x: i32, y: i32, camera: (i32, i32)) -> bool {
        match self.light {
            Light::Full => false,
            Light::Corridor => {
                // Use quarter-pixel units and the conservative measured radius.
                // The entire lateral extension is dark.
                let dx = 4 * (x - camera.0) - 510;
                let dy = 4 * (y - camera.1) - 382;
                dx * dx + dy * dy > 187 * 187
            }
            Light::Room {
                left,
                top,
                right,
                bottom,
            } => {
                let u = (x - left).min(right - 1 - x);
                let v = (y - top).min(bottom - 1 - y);
                if u < 0 || v < 0 {
                    return true;
                }
                if u >= 32 || v >= 32 {
                    return false;
                }
                // Quarter-pixel units. Fit a circle to the observed 32-pixel
                // corner and keep the ambiguous edge on the dark side.
                let dx = 127 - 4 * u;
                let dy = 127 - 4 * v;
                dx * dx + dy * dy > 126 * 126
            }
        }
    }
}

impl Sight {
    #[cfg(test)]
    pub(crate) fn corridor(origin: (i32, i32)) -> Self {
        Self {
            light: Light::Corridor,
            origin,
        }
    }

    pub(crate) fn same_region(self, other: Self) -> bool {
        std::mem::discriminant(&self.light) == std::mem::discriminant(&other.light)
    }

    // Soften the inside only. Use the same quarter-pixel limits as shade(),
    // including the straight edges of rooms and their rounded corners.
    pub(crate) fn level(self, x: i32, y: i32) -> u8 {
        let circle = |dx: i32, dy: i32, radius: i32| {
            let d = radius * radius - dx * dx - dy * dy;
            if d < 0 {
                return 0;
            }
            (255 * d / (radius * radius - (radius - 40).pow(2))).clamp(1, 255) as u8
        };
        match self.light {
            Light::Full => 255,
            Light::Corridor => circle(
                4 * (x - self.origin.0) - 510,
                4 * (y - self.origin.1) - 382,
                187,
            ),
            Light::Room {
                left,
                top,
                right,
                bottom,
            } => {
                let u = (x - left).min(right - 1 - x);
                let v = (y - top).min(bottom - 1 - y);
                if u < 0 || v < 0 {
                    return 0;
                }
                if u >= 32 || v >= 32 {
                    return ((u.min(v) * 2 + 1) * 255 / 20).min(255) as u8;
                }
                circle(127 - 4 * u, 127 - 4 * v, 126)
            }
        }
    }
}

impl Dungeon<'_> {
    pub(crate) fn sight(&self) -> Option<Sight> {
        Some(Sight {
            light: self.terrain.as_ref()?.light,
            origin: self.origin,
        })
    }

    /// Only discovered terrain owns a source. The moving veil clips its
    /// output per pixel without changing the source's world coordinates.
    pub(crate) fn light_tile(&self, x: i32, y: i32) -> Option<bool> {
        self.terrain.as_ref()?;
        let n = self.index(x, y)?;
        let at = CELLS + 20 * n;
        if self.slots[n] & HIDDEN != 0 || half(self.scene.data, at + 2) != 3 {
            return None;
        }
        match half(self.scene.data, at) & 3 {
            1 => Some(false),
            2 if matches!(
                self.ram.get(
                    super::relief::SECONDARY
                        + usize::from(half(self.scene.data, super::GEN + 0x10))
                ),
                Some(0 | 1)
            ) =>
            {
                Some(true)
            }
            _ => None,
        }
    }

    pub(crate) fn full_skylight(&self) -> bool {
        self.terrain
            .as_ref()
            .is_some_and(|t| matches!(t.light, Light::Full))
    }

    /// World pixels. With a true flag multiply each RGB5 channel by 15/32
    /// channel before master brightness. Never use this for minimap or actors.
    #[inline]
    pub(crate) fn extension(&self, x: i32, y: i32) -> Option<(u16, bool)> {
        let terrain = self.terrain.as_ref()?;
        let data = self.scene.data;
        let Some(n) = self.index(x, y) else {
            // Validate one native panel beyond each world boundary. Avoid any
            // accidental modulo wrap from an invalid guest coordinate.
            let (w, h) = self.bounds();
            if !(-256..w + 256).contains(&x) || !(-192..h + 192).contains(&y) {
                return None;
            }
            let tile = descriptor(
                data,
                terrain.exterior?,
                x.rem_euclid(24) as usize / 8,
                y.rem_euclid(24) as usize / 8,
            );
            return Some((tile, !matches!(terrain.light, Light::Full)));
        };
        let dark = terrain.shade(x, y, self.origin);
        let at = CELLS + 20 * n;
        let texture = half(data, at + 4);
        let slot = self.slots[n];
        // An unknown or distant special cell contributes only its base terrain.
        // The extra visual range never grants visibility to an object.
        let show_special = usize::from(slot & PATTERN_MASK) >= ORDINARY
            && slot & (HIDDEN | TERRAIN_ONLY) == 0
            && !dark
            && half(data, at + 2) == 3
            && (x / 24 - self.scene.focus.0).abs() <= 6
            && (y / 24 - self.scene.focus.1).abs() <= 5;
        let index = if show_special { slot } else { texture };
        Some((
            descriptor(data, index, x as usize / 8, y as usize / 8),
            dark,
        ))
    }
}
