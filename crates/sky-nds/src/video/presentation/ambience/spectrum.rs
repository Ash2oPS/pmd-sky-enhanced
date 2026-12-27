//! Emission profiles use the observed ink, then the live move if its
//! animation can be corroborated. No turn, ability or type is inferred from
//! text, team composition, HP or a stale last-damage field.
use super::Pt;
use crate::world::dungeon::emission::{Phase, Source};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Shape {
    #[default]
    Spark,
    Spray,
    Wave,
    Plume,
    Arc,
    Crystal,
    Leaf,
    Haze,
    Dust,
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Light {
    pub color: u32,
    pub shape: Shape,
    pub radius: i32,
    pub power: u8,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Ink {
    pub center: Pt,
    pub strip: Option<(i32, i32)>,
    pub color: u32,
    pub power: u8,
    pub spread: (u8, u8),
}

impl Ink {
    pub fn observed(w: super::flash::Witness, g: super::flash::Glow) -> Self {
        Self {
            center: Pt(g.x, g.y),
            strip: w.strip,
            color: g.color,
            power: g.power,
            spread: g.spread,
        }
    }
}

fn mix(ink: u32, hue: u32, weight: u32) -> u32 {
    let c =
        |s: u32| ((((ink >> s) & 255) * (16 - weight) + ((hue >> s) & 255) * weight + 8) >> 4) << s;
    c(16) | c(8) | c(0)
}

impl Ink {
    // All coordinates are screen-space anchors for this scanout. Two
    // equally plausible effects keep their measured colour instead.
    pub fn source(self, sources: &[Option<Source>; 4]) -> Option<Source> {
        if self.strip.is_some() {
            // A strip spans several rows. Match its verified first piece
            // exactly, never the nearest unrelated actor or splash.
            let mut matching = sources
                .iter()
                .flatten()
                .filter(|s| s.strip == self.strip && s.phase == Phase::Release && s.effect == 181);
            let one = *matching.next()?;
            return matching.next().is_none().then_some(one);
        }
        let mut closest = None;
        let mut best = 27 * 27;
        for &s in sources.iter().flatten().filter(|s| s.strip.is_none()) {
            let d = self.center.delta(Pt(s.x, s.y)).len2();
            if d < best {
                best = d;
                closest = Some(s);
            } else if d == best {
                closest = None;
            }
        }
        closest
    }

    pub fn profile(self, source: Option<Source>) -> Light {
        use Shape::*;
        let raw = self.color;
        let color = if raw == 0 { 0xffeece } else { raw };
        let radius = 24 + i32::from(self.spread.0.max(self.spread.1)).min(24) / 2;
        let mut light = Light {
            color,
            shape: Spark,
            radius,
            power: self.power.min(94),
        };
        let Some(s) = source else {
            return light;
        };
        if s.phase == Phase::Condition {
            light.color = mix(color, 0xd66dfb, 13);
            light.shape = Haze;
            light.radius = 23;
            light.power = light.power.min(58);
            return light;
        }
        // Start with a material family, then size and shape to the move.
        let (hue, shape, extent) = match s.element {
            Some(2) => (0xff7831, Plume, 6),
            Some(3) => (0x55caff, Wave, 5),
            Some(4) => (0xa0f264, Leaf, 1),
            Some(5) => (0xffde41, Arc, 5),
            Some(6) => (0x92efff, Crystal, 2),
            Some(7) => (0xff895d, Spark, 0),
            Some(8) => (0xd374ff, Haze, 1),
            Some(9) => (0xe4aa67, Dust, 1),
            Some(10) => (0xa2e9ee, Leaf, 4),
            Some(11) => (0xff88c2, Haze, 6),
            Some(12) => (0xd5ed50, Leaf, 0),
            Some(13) => (0xd8b586, Dust, 2),
            Some(14) => (0xaa7cff, Haze, 5),
            Some(15) => (0x9289ff, Plume, 6),
            Some(16) => (0xb48ba8, Haze, 0),
            Some(17) => (0xc2dcff, Crystal, 0),
            _ => return light,
        };
        let (tint, shape, size) = match (s.element, s.ability) {
            (Some(9), Some(302)) => (0xeeb370, Dust, -5), // Mud Sport
            (Some(3), Some(16)) => (0x43d6ff, Spray, 3),  // Bubble
            (Some(3), Some(255)) => (0x579bff, Spray, 9), // Bubble Beam
            (Some(3), Some(310)) => (0x609cff, Wave, 11), // Water Pulse
            (Some(2), Some(262)) => (0xff9832, Plume, -2),
            (Some(2), Some(157)) => (0xff5422, Plume, 11),
            (Some(5), Some(64 | 129)) => (0xffec6c, Arc, 11),
            (Some(6), Some(270)) => (0xb8edff, Haze, 10),
            (Some(4), Some(251)) => (0xa2ff68, Leaf, 6),
            (Some(14), Some(127)) => (0x9963ff, Haze, 9),
            _ => (hue, shape, extent),
        };
        let (strength, scale) = match s.phase {
            Phase::Charge => (70, 78),
            Phase::Travel => (86, 82),
            Phase::Release => (119, 111),
            Phase::Hit => (110, 103),
            _ => (90, 93),
        };
        light.color = mix(color, tint, 12);
        light.shape = shape;
        light.radius = ((radius + size) * scale / 100).clamp(16, 47);
        light.power = (u16::from(light.power) * strength / 100).min(108) as u8;
        light
    }
}
