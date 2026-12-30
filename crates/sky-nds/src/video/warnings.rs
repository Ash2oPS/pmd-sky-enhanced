//! A single scanout's attack cue. Resolve the visible body before drawing,
//! then use only actual, visible OBJ pixels. Capture and VRAM stay native.
use super::{HEIGHT, Video, WIDTH, half, memory::BG, presentation, word};
use crate::world::dungeon::{Dungeon, terrain::Sight};
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Warning {
    pub id: u16,
    pub intensity: u8,
}

#[derive(Default)]
pub(super) struct Warnings {
    next: Option<usize>,
    ready: bool,
    layer: Option<Box<Layer>>,
}

struct Layer {
    strength: [u8; 128],
    actors: [Warning; 20],
    shade: Option<(Sight, (i32, i32))>,
    oam: [u8; 1024],
    pixels: Box<[u32]>,
}

pub(super) struct Line<'a> {
    strength: &'a [u8; 128],
    pixels: &'a mut [u32],
}

impl Line<'_> {
    pub(super) fn mark(&mut self, x: usize, slot: u8, dimmed: bool) {
        let value = self.strength[usize::from(slot)];
        if value != 0 {
            self.pixels[x] = u32::from(value) | (u32::from(dimmed) << 8);
        }
    }
}

fn supported(io: &[u8]) -> bool {
    io.len() >= 0x306
        && half(io, 0x304) & 0x8003 == 3
        && word(io, 0) & 0x0033_1897 == 0x0021_1810
        && word(io, 0x64) >> 31 == 0
        && half(io, 0x6c) & 31 == 0
}

impl Video {
    pub(crate) fn set_warnings(&mut self, warnings: &[Warning], ram: &[u8], io: &[u8]) {
        self.warnings.next = None;
        self.warnings.ready = false;
        if !warnings.iter().any(|w| w.id != 0 && w.intensity != 0) || !supported(io) {
            return;
        }
        let Some(mut map) = Dungeon::probe(ram, io, |at| self.memory.half(BG[0], at)) else {
            return;
        };
        map.check_step_start(&self.memory.oam);
        let mut strength = [0; 128];
        let mut actors = [Warning::default(); 20];
        let sources = presentation::warning_sources(&map, &self.memory);
        for w in warnings {
            if w.id == 0 || w.intensity == 0 {
                continue;
            }
            if map.visible_enemy(w.id) {
                if let Some(record) = actors.iter_mut().find(|r| r.id == 0 || r.id == w.id)
                    && record.intensity < w.intensity
                {
                    *record = *w;
                }
                for (slot, &id) in sources.iter().enumerate() {
                    if id == w.id {
                        strength[slot] = strength[slot].max(w.intensity);
                    }
                }
            } else if let Some(i) = map.shaking_enemy(w.id, &self.memory.oam)
                && sources[i] == 0
            {
                strength[i] = strength[i].max(w.intensity);
            }
        }
        if actors[0].id == 0 && strength.iter().all(|&s| s == 0) {
            return;
        }
        let shade = map.sight().filter(|s| !s.full()).map(|s| (s, map.camera()));
        self.warnings.arm(strength, actors, &self.memory.oam, shade);
    }
}

impl Warnings {
    fn arm(
        &mut self,
        strength: [u8; 128],
        actors: [Warning; 20],
        oam: &[u8],
        shade: Option<(Sight, (i32, i32))>,
    ) {
        let layer = self.layer.get_or_insert_with(|| {
            Box::new(Layer {
                strength: [0; 128],
                actors: [Warning::default(); 20],
                shade: None,
                oam: [0; 1024],
                pixels: vec![0; WIDTH * HEIGHT].into_boxed_slice(),
            })
        });
        layer.strength = strength;
        layer.actors = actors;
        layer.shade = shade;
        layer.oam.copy_from_slice(&oam[..1024]);
        self.next = Some(0);
    }

    pub(super) fn line(&mut self, y: usize, io: &[u8], oam: &[u8]) -> Option<Line<'_>> {
        let next = self.next.take()?;
        let layer = self.layer.as_deref_mut()?;
        if next != y || !supported(io) || layer.oam != oam[..1024] {
            return None;
        }
        self.next = Some(y + 1);
        let pixels = &mut layer.pixels[y * WIDTH..(y + 1) * WIDTH];
        pixels.fill(0);
        Some(Line {
            strength: &layer.strength,
            pixels,
        })
    }

    pub(super) fn output(&self) -> Option<&[u32]> {
        if !self.ready {
            return None;
        }
        Some(&self.layer.as_ref()?.pixels)
    }

    pub(super) fn exterior(&self) -> Option<&[Warning]> {
        let layer = self.layer.as_ref()?;
        (self.ready && layer.actors[0].id != 0).then_some(&layer.actors)
    }

    pub(super) fn finish(&mut self, screen: &[u32]) {
        self.ready = false;
        if self.next.take() != Some(HEIGHT) {
            return;
        }
        let Some(layer) = self.layer.as_mut() else {
            return;
        };
        self.ready = true;
        for (i, (ink, &pixel)) in layer.pixels.iter_mut().zip(screen).enumerate() {
            // A status icon can also contain half-transparent black pixels.
            // Require a genuine dark location before tinting through GX.
            let dimmed = *ink > 255;
            if *ink != 0
                && (!dimmed
                    || layer.shade.is_some_and(|(s, (x, y))| {
                        s.level(x + (i % WIDTH) as i32, y + (i / WIDTH) as i32) == 0
                    }))
            {
                *ink = warm(pixel, *ink as u8, dimmed);
            } else {
                *ink = pixel;
            }
        }
    }
}

pub(super) fn warm(pixel: u32, strength: u8, dimmed: bool) -> u32 {
    // Keep contrast in dark outlines and the original shade variations.
    let a = u32::from(strength) * 3 / 5;
    let mix = |shift: usize, target: u32| {
        let c = (pixel >> shift) & 255;
        let target = if dimmed { target * 15 / 32 } else { target };
        ((c * (255 - a) + target * a + 127) / 255) << shift
    };
    (pixel & 0xff00_0000) | mix(16, 255) | mix(8, 118) | mix(0, 12)
}
