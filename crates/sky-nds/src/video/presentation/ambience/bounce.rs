//! A short exposure survives alternating object banks and follows moving
//! effects. Its coordinates are floor-relative, even during a sprint.
//! No sprite, damage numeral or game state is created by this pass.
use super::{
    Atmosphere, CELL, DisplayList, Pt, Source,
    spectrum::{Ink, Light},
};
use crate::world::dungeon::emission::Phase;

#[derive(Default, Debug, Clone, Copy)]
pub(super) struct Bounce {
    pub pos: Pt,
    pub light: Light,
    source: Option<Source>,
    age: u8,
}

impl Bounce {
    pub(super) fn decay(&mut self, elapsed: Option<u64>) {
        match elapsed {
            Some(0) => (),
            Some(1) => {
                self.age = self.age.saturating_add(1);
                self.light.power = self.light.power.saturating_sub(self.light.power / 6 + 5);
            }
            _ => *self = Self::default(),
        }
    }

    fn accepts(&self, pos: Pt, next: Option<Source>) -> bool {
        if self.light.power == 0 {
            return false;
        }
        if let (Some(a), Some(b)) = (self.source, next) {
            if a.uid == b.uid && a.effect == b.effect {
                return true;
            }
            if a.phase == Phase::Condition || b.phase == Phase::Condition {
                return false;
            }
            if a.ability.is_some() && b.ability.is_some() && a.ability != b.ability {
                return false;
            }
            if a.phase == b.phase {
                return false;
            }
        }
        self.pos.delta(pos).len2() < CELL * CELL
    }
}

impl Atmosphere {
    fn reflect(&mut self, ink: Ink) {
        if ink.power == 0 {
            return;
        }
        let anchor = self.camera.at(ink.center.0, ink.center.1);
        // High spark tips sometimes straddle the wall behind a target.
        // Look only directly below the tip, never through an entire cell.
        let Some(pos) = (0..=8)
            .map(|d| anchor.at(0, d))
            .find(|p| self.grid.open(*p))
        else {
            return;
        };
        if !self.crop.near(pos) {
            return;
        }
        let mut source = ink.source(&self.sources);
        let matching = self.bounces.iter().position(|b| b.accepts(pos, source));
        let i = matching.unwrap_or_else(|| {
            usize::from(self.bounces[0].light.power > self.bounces[1].light.power)
        });
        let b = &mut self.bounces[i];
        if matching.is_some()
            && b.age <= 2
            && let (Some(before), Some(after)) = (b.source, &mut source)
            && before.phase == Phase::Release
            && after.phase == Phase::Hit
            && after.effect == 10
            && after.ability.is_none()
            && after.element.is_none()
        {
            after.ability = before.ability;
            after.element = before.element;
        }
        let mut light = ink.profile(source);
        if matching.is_none() {
            if light.power <= b.light.power {
                return;
            }
        } else {
            // Alternating graphics in one attack often include a white
            // silhouette. Carry over the hue, never a different status.
            if source.is_none()
                || b.source.zip(source).is_some_and(|(a, c)| {
                    a.uid == c.uid && a.ability == c.ability && a.phase == c.phase
                })
            {
                light.color = b.light.color;
                light.shape = b.light.shape;
                source = source.or(b.source);
            }
            light.power = light.power.max(b.light.power);
        }
        *b = Bounce {
            pos,
            light,
            source,
            age: 0,
        };
    }

    pub(super) fn impacts(&mut self, list: &DisplayList, burst: Option<Ink>) {
        let Some(style) = self.style else {
            return;
        };
        if let Some(ink) = burst {
            self.reflect(ink);
        } else if self.flash.is_none() {
            self.extended_impacts(list);
        }
        for (i, b) in self.bounces.into_iter().enumerate() {
            if b.light.power == 0 {
                continue;
            }
            if !self.grid.open(b.pos) || !self.crop.near(b.pos) || style.power == 0 {
                self.bounces[i] = Bounce::default();
                continue;
            }
            let mut l = b.light;
            l.power = ((u32::from(l.power)
                * u32::from(self.exposure)
                * u32::from(self.grid.level(b.pos)))
                / (16 * 255)) as u8;
            self.radiate(i, b.pos, l);
        }
    }

    fn extended_impacts(&mut self, list: &DisplayList) {
        for piece in list.current.iter().copied().filter(|p| p.impact()) {
            let Some(ink) = piece.relief_ink(list) else {
                continue;
            };
            let Some((x, y)) = ink.pivot else {
                continue;
            };
            if (0..256).contains(&x) && (0..192).contains(&y) {
                continue;
            }
            let [l, t, r, b] = ink.bounds;
            let mut energy = 0;
            let mut sum = [0; 3];
            for j in t..b {
                for i in l..r {
                    let p = ink.pixel(list, i, j);
                    if p >> 24 == 255 {
                        let [blue, green, red, _] = p.to_le_bytes().map(u32::from);
                        let e = (red + green + blue).saturating_sub(430);
                        energy += e;
                        for (dst, sample) in sum.iter_mut().zip([red, green, blue]) {
                            *dst += e * sample;
                        }
                    }
                }
            }
            if energy >= 370 {
                let [red, green, blue] = sum.map(|s| s / energy);
                self.reflect(Ink {
                    strip: None,
                    center: Pt(x, y),
                    power: (energy / 32).min(94) as u8,
                    color: red << 16 | green << 8 | blue,
                    spread: ((r - l) as u8, (b - t) as u8),
                });
            }
        }
    }
}
