//! Sample the same world-space light field as the floor, at each visible
//! texel of a dungeon actor. Only the display copy receives the reflection.
use super::{Atmosphere, DisplayList, Pt, Style, bloom::SIDE};

impl DisplayList {
    pub(in super::super) fn shadow_level(&self, x: i32, y: i32) -> u32 {
        self.ambience
            .as_ref()
            .filter(|a| a.style.is_some())
            .map_or(255, |a| u32::from(a.grid.level(a.camera.at(x, y))))
    }
}

impl Atmosphere {
    pub(super) fn paint_bodies(&self, list: &mut DisplayList, style: Style) {
        let flashing = self.bounces.iter().any(|b| b.light.power != 0);
        list.tint_bodies(|x, y, edge, ink| {
            let p = self.camera.at(x, y);
            if !self.grid.visible(p) {
                return ink;
            }
            // The caller clips to the 2D viewport, fully inside the crop
            // even when a wider atlas is needed for perspective.
            let Pt(u, v) = p.delta(self.crop.origin);
            let [a, b] = self.field[v as usize * self.crop.stride + u as usize];
            if a | b == 0 && !flashing {
                return ink;
            }
            let mut flux = [0u32; 3];
            let mut add = |color: u32, power: u32| {
                for (sum, c) in flux.iter_mut().zip(color.to_le_bytes()) {
                    *sum += u32::from(c) * power;
                }
            };
            add(style.color[0], u32::from(a));
            add(style.color[1], u32::from(b));
            for (i, burst) in self.bounces.iter().enumerate() {
                if burst.light.power == 0 {
                    continue;
                }
                let half = SIDE as i32 / 2;
                let Pt(x, y) = p.delta(burst.pos).at(half, half);
                if (x as usize) < SIDE && (y as usize) < SIDE {
                    let power = self.bursts[i * SIDE + y as usize][x as usize];
                    add(burst.light.color, 2 * u32::from(power));
                }
            }
            // Keep the original value range and a stronger inner rim.
            // No additive pixels outside the silhouette or on the HUD.
            let strength = if edge { 64 } else { 22 };
            let mut rgb = ink.to_le_bytes();
            for (channel, light) in rgb.iter_mut().zip(flux) {
                let c = u32::from(*channel);
                let energy = (light >> 8).min(255) * strength;
                let reflected = energy * (128 + c / 2) * (255 - c);
                *channel += ((reflected + (1 << 23)) >> 24) as u8;
            }
            u32::from_le_bytes(rgb)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Crop, Frame, Motif, style};
    use super::*;
    use crate::video::presentation::{Piece, Surface};

    const INK: u32 = 0xff606060;

    fn setup() -> (DisplayList, Atmosphere, Style) {
        let mut list = DisplayList::new();
        list.view =
            Frame::place((400, 240), (1344, 768), Surface::new(1920, 1080).unwrap()).unwrap();
        list.width = 512;
        list.occupied.fill(3);
        list.current[0] = Piece::example(1 << 63, [40, 50, 5, 5], None);
        for row in list.pixels.chunks_mut(list.width).take(5) {
            row[..5].fill(INK);
        }
        let mut lights = Atmosphere::new(false);
        lights.camera = Pt(400, 240);
        lights.crop = Crop::fit(list.view, true);
        lights.grid.tiles.fill([16; super::super::COLS]);
        let palette = style(Motif::Tide, 0xffffff, 0xff0000, 0x00ff00, 70, 300);
        lights.style = Some(palette);
        (list, lights, palette)
    }

    #[test]
    fn rim_is_brighter_than_center_and_never_tints_opaque_ui_or_team_outline() {
        let (mut list, mut lights, style) = setup();
        let (x, y) = list.view.native_offset();
        list.occupied[(y + 50) * list.width + x + 41] = 0;
        list.pixels[2] = 0xa6ffc442;
        list.pixels[3] = 0;
        let Pt(u, v) = lights.camera.at(40, 50).delta(lights.crop.origin);
        for j in v..v + 3 {
            let at = j as usize * lights.crop.stride + u as usize;
            lights.field[at..at + 5].fill([128, 0]);
        }
        lights.paint_bodies(&mut list, style);
        assert_eq!(list.pixels[1], INK);
        assert_eq!(list.pixels[2], 0xa6ffc442);
        assert_eq!(list.pixels[3], 0);
        let middle = list.pixels[2 * list.width + 2];
        assert!(list.pixels[0] > middle && middle > INK);
        assert_eq!(middle & 0xff00ffff, INK & 0xff00ffff);
        assert_eq!(list.pixels[3 * list.width + 2], INK);
    }

    #[test]
    fn impact_reaches_only_the_exposed_part_and_ignores_non_actor_layers() {
        let (mut list, mut lights, style) = setup();
        let b = &mut lights.bounces[1];
        b.pos = lights.camera.at(40, 50);
        b.light.power = 50;
        b.light.color = 0x0000ff;
        lights.bursts[SIDE + SIDE / 2][SIDE / 2] = 128;
        for layer in [0, 1, 3, 2] {
            list.current[0] = Piece::example(layer << 62, [40, 50, 5, 5], None);
            lights.paint_bodies(&mut list, style);
            assert_eq!(list.pixels[0] > INK, layer == 2);
            assert_eq!(list.pixels[0] & 0xffffff00, INK & 0xffffff00);
            assert_eq!(list.pixels[1], INK);
            assert_eq!(list.pixels[4 * list.width], INK);
        }
    }
}
