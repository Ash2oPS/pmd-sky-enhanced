//! Pause sheet for the native-screen player. Layout, palette and font match
//! the other host's 1240 × 1080 sheet. Only supported choices have arrows.
use super::{
    BOTTOM_WIDTH, HEIGHT,
    art::{Font, font},
    paint::{Canvas, ICE, SELECTED, SUN, WHITE},
};
use crate::machine::Machine;

pub struct Panel {
    font: Box<Font>,
    pixels: Vec<u32>,
}

impl Panel {
    pub fn new(machine: &Machine) -> Option<Self> {
        Some(Self {
            font: font(machine)?,
            pixels: Vec::new(),
        })
    }

    pub fn pixels(&self) -> &[u32] {
        &self.pixels
    }

    /// First paint is deferred until the first pause. Reuse the backing
    /// surface between changes and across both directions of the fade.
    pub fn draw(&mut self, realtime: bool, write_failed: bool) {
        self.pixels.resize(BOTTOM_WIDTH * HEIGHT, 0);
        let mut c = Canvas::new(&mut self.pixels, BOTTOM_WIDTH, &self.font);
        c.tile();
        for (y, h) in [(16, 112), (154, 518), (696, 206), (928, 124)] {
            c.panel(60, y, 1120, h);
        }
        c.line("Options Enhanced", 113, 38, 6, SUN);
        centered(&mut c, "En pause", 992, 45);
        for (i, (name, value)) in [
            ("Profil audio", "Enhanced"),
            ("Affichage", "DS"),
            ("Fluidité", "60 Hz"),
            ("Relief 3D", "Non"),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 204 + 90 * i as i32;
            c.line(name, 192, y, 5, WHITE);
            centered(&mut c, value, 914, y);
        }
        c.fill(96, 552, 1048, 82, SELECTED);
        for (x, direction) in [(161, -1), (699, 1), (1125, -1)] {
            for i in 0..6 {
                let left = x + direction * 5 * i;
                let top = 592 - i * 5;
                c.fill(left, top, 5, 10 * i + 5, 0x080808);
                c.fill(left, top - 4, 5, 10 * i + 5, SUN);
            }
        }
        c.line("Rythme en donjon", 192, 564, 5, SUN);
        let value = if realtime {
            "Temps réel"
        } else {
            "Tour par tour"
        };
        centered(&mut c, value, 914, 564);
        let help = if write_failed {
            [
                "Impossible de garder ce réglage.",
                "A pour cette session seulement.",
            ]
        } else {
            [
                "Tes alliés et tes ennemis agissent",
                if realtime {
                    "même si tu restes sur place."
                } else {
                    "après chacune de tes actions."
                },
            ]
        };
        c.line(help[0], 119, 738, 5, WHITE);
        c.line(help[1], 119, 808, 5, WHITE);
        c.line("A", 164, 960, 5, ICE);
        c.line("Appliquer", 221, 960, 5, WHITE);
        c.line("B", 740, 960, 5, ICE);
        c.line("Annuler", 797, 960, 5, WHITE);
    }
}

fn centered(c: &mut Canvas<'_>, s: &str, x: i32, y: i32) {
    c.line(s, x - c.units(s) * 5 / 2, y, 5, ICE);
}
