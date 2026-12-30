//! Pause sheet for the native-screen player. Layout, palette and font match
//! the other host's 1240 × 1080 sheet. Only supported choices have arrows.
use super::{
    BOTTOM_WIDTH, HEIGHT,
    art::{Font, font},
    paint::{Canvas, DANGER, GOOD, ICE, MUTED, SELECTED, SUN, WHITE},
};
use crate::machine::Machine;

/// Sampling anchors for a short desktop viewport. Text and hit testing
/// follow the same grid when there are six rows instead of five.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sheet {
    Main,
    Visuals,
    Transfer,
    Credits,
}

impl Sheet {
    pub fn lines(self) -> &'static [usize] {
        match self {
            Self::Main => &[194, 270, 346, 422, 498, 574, 738, 808, 960],
            Self::Visuals | Self::Credits => &[204, 294, 384, 474, 564, 738, 808, 960],
            Self::Transfer => &[215, 389, 474, 564, 738, 808, 960],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Transfer {
    Downloading,
    Paused,
    Interrupted,
    Verifying,
}

pub enum Page<'a> {
    Main {
        realtime: bool,
        write_failed: bool,
        transferring: bool,
    },
    Visuals {
        status: &'a str,
        installed: bool,
        portraits: Option<u8>,
        sprites: Option<bool>,
        transferring: bool,
        note: Option<[&'a str; 2]>,
    },
    Transfer(Transfer, u8),
    Credits {
        page: usize,
        pages: usize,
        lines: &'a [String],
    },
}

pub(super) enum Value<'a> {
    Fixed(&'a str, u32),
    Toggle(&'a str),
    Locked,
    Link(&'a str),
}

pub struct Panel {
    font: Box<Font>,
    pixels: Vec<u32>,
    sheet: Sheet,
}

impl Panel {
    /// Only the optional host text fallback for names outside the EU
    /// alphabet may replace a row, and only while credits are visible.
    pub fn credit_strip(&mut self, row: usize, pixels: &[u32]) -> bool {
        const W: usize = 1008;
        const H: usize = 72;
        if self.sheet != Sheet::Credits || row >= 5 || pixels.len() != W * H {
            return false;
        }
        let y = Sheet::Credits.lines()[row] + 25 - H / 2;
        for (i, scan) in pixels.as_chunks::<W>().0.iter().enumerate() {
            let start = (y + i) * BOTTOM_WIDTH + 116;
            self.pixels[start..start + W].copy_from_slice(scan);
        }
        true
    }

    pub fn new(machine: &Machine) -> Option<Self> {
        Some(Self {
            font: font(machine)?,
            pixels: Vec::new(),
            sheet: Sheet::Main,
        })
    }

    pub fn pixels(&self) -> &[u32] {
        &self.pixels
    }

    pub fn sheet(&self) -> Sheet {
        self.sheet
    }

    /// First paint is deferred until the first pause. Reuse the backing
    /// surface between changes and across both directions of the fade.
    pub fn draw(&mut self, focus: u8, page: Page<'_>) {
        self.sheet = match page {
            Page::Main { .. } => Sheet::Main,
            Page::Visuals { .. } => Sheet::Visuals,
            Page::Transfer(..) => Sheet::Transfer,
            Page::Credits { .. } => Sheet::Credits,
        };
        self.pixels.resize(BOTTOM_WIDTH * HEIGHT, 0);
        let mut c = Canvas::new(&mut self.pixels, BOTTOM_WIDTH, &self.font);
        frame(&mut c);
        let title = match self.sheet {
            Sheet::Main => "Options Enhanced",
            Sheet::Visuals | Sheet::Transfer => "Visuels Pokémon",
            Sheet::Credits => "Crédits",
        };
        c.line(title, 113, 38, 6, SUN);
        centered(&mut c, "En pause", 992, 45, ICE);
        let mut row = |index: u8, name: &str, value: Value<'_>| {
            let y = self.sheet.lines()[usize::from(index)] as i32;
            let h = if self.sheet == Sheet::Main { 70 } else { 82 };
            draw_row(&mut c, y, h, index == focus, name, value);
        };
        match page {
            Page::Main {
                realtime,
                write_failed,
                transferring,
            } => {
                row(0, "Profil audio", Value::Fixed("Enhanced", ICE));
                row(1, "Affichage", Value::Fixed("DS", ICE));
                row(2, "Fluidité", Value::Fixed("60 Hz", ICE));
                row(3, "Relief 3D", Value::Fixed("Non", ICE));
                row(
                    4,
                    "Rythme en donjon",
                    Value::Toggle(if realtime {
                        "Temps réel"
                    } else {
                        "Tour par tour"
                    }),
                );
                row(
                    5,
                    "Visuels Pokémon",
                    Value::Link(if transferring { "En cours" } else { "Ouvrir" }),
                );
                let help = if focus == 5 {
                    [
                        "Télécharge et choisis les portraits",
                        "et les sprites des Pokémon.",
                    ]
                } else if write_failed {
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
                footer(
                    &mut c,
                    help,
                    if focus == 5 { "Ouvrir" } else { "Appliquer" },
                    "Annuler",
                );
            }
            Page::Visuals {
                status,
                installed,
                portraits,
                sprites,
                transferring,
                note,
            } => {
                row(
                    0,
                    "SpriteCollab",
                    Value::Fixed(
                        status,
                        if installed && !transferring {
                            GOOD
                        } else {
                            ICE
                        },
                    ),
                );
                row(
                    1,
                    "Portraits",
                    match portraits {
                        Some(1) => Value::Toggle("Compléter"),
                        Some(2) => Value::Toggle("Pack"),
                        Some(_) => Value::Toggle("Origine"),
                        None => Value::Locked,
                    },
                );
                row(
                    2,
                    "Sprites",
                    match sprites {
                        Some(true) => Value::Toggle("Pack"),
                        Some(false) => Value::Toggle("Origine"),
                        None => Value::Locked,
                    },
                );
                row(
                    3,
                    if transferring {
                        "Voir le téléchargement"
                    } else if installed {
                        "Rechercher une mise à jour"
                    } else {
                        "Télécharger et installer"
                    },
                    Value::Link(""),
                );
                row(4, "Crédits des artistes", Value::Link(""));
                let help = note.unwrap_or(match focus {
                    1 if portraits == Some(1) => [
                        "Garde les portraits d'origine.",
                        "Ajoute les expressions manquantes.",
                    ],
                    1 if portraits == Some(2) => [
                        "Alternatif, AltColor, classique.",
                        "Sinon, le portrait d'origine.",
                    ],
                    1 => ["Tous les portraits du jeu restent", "inchangés."],
                    2 if sprites == Some(true) => [
                        "Alternatif, AltColor, classique.",
                        "Sinon, l'animation d'origine.",
                    ],
                    2 => ["Garde les sprites du jeu, même", "si le pack est installé."],
                    4 => ["Consulte la source du pack", "et les crédits des artistes."],
                    _ if transferring => {
                        ["Consulte la progression", "ou suspends le téléchargement."]
                    }
                    _ if installed => [
                        "Le pack actuel reste disponible.",
                        "X ou F4  Changer de source",
                    ],
                    _ => [
                        "Les dessins d'origine restent",
                        "disponibles à tout moment.",
                    ],
                });
                if focus <= 2 {
                    footer(&mut c, help, "Appliquer", "Annuler");
                } else {
                    let install = focus == 3 && !installed && !transferring;
                    footer(
                        &mut c,
                        help,
                        if install { "Installer" } else { "Ouvrir" },
                        "Retour",
                    );
                }
            }
            Page::Transfer(state, percent) => {
                let resume = matches!(state, Transfer::Interrupted | Transfer::Paused);
                let verify = state == Transfer::Verifying;
                if !verify {
                    row(
                        2,
                        if resume {
                            "Reprendre"
                        } else {
                            "Mettre en pause"
                        },
                        Value::Link(""),
                    );
                    row(3, "Annuler le téléchargement", Value::Link(""));
                }
                let (title, help) = match state {
                    Transfer::Downloading => (
                        "Téléchargement",
                        [
                            "Tu peux reprendre ta partie.",
                            "Le téléchargement continue.",
                        ],
                    ),
                    Transfer::Paused => (
                        "En pause",
                        ["Tu peux fermer ce menu et", "reprendre plus tard."],
                    ),
                    Transfer::Interrupted => (
                        "Connexion perdue",
                        [
                            "Les fichiers reçus sont conservés.",
                            "Reprends dès que tu es en ligne.",
                        ],
                    ),
                    Transfer::Verifying => (
                        "Vérification",
                        [
                            "Tu peux reprendre ta partie.",
                            "Vérification du pack en cours.",
                        ],
                    ),
                };
                c.line(
                    title,
                    145,
                    215,
                    5,
                    if state == Transfer::Interrupted {
                        DANGER
                    } else {
                        WHITE
                    },
                );
                let pct = percent.min(100);
                centered(&mut c, &format!("{pct} %"), 1005, 215, ICE);
                c.fill(141, 308, 958, 54, 0x080808);
                c.fill(146, 313, 948, 44, 0x444a68);
                c.fill(151, 318, 938, 34, 0x222c49);
                let w = (930 * i32::from(pct) + 50) / 100;
                c.fill(155, 322, w, 26, ICE);
                c.fill(155, 322, w, 6, 0xa8ffff);
                c.fill(155, 342, w, 6, 0x188fa6);
                c.line("Pack SpriteCollab", 145, 389, 5, MUTED);
                let a = if verify {
                    "Retour"
                } else if focus == 3 {
                    "Annuler"
                } else if resume {
                    "Reprendre"
                } else {
                    "Pause"
                };
                footer(&mut c, help, a, "Retour");
            }
            Page::Credits { page, pages, lines } => {
                if lines.is_empty() {
                    c.line("PMDCollab", 147, 214, 6, SUN);
                    c.line("SpriteCollab", 147, 313, 5, ICE);
                    c.line("Contributions des artistes", 147, 406, 5, WHITE);
                    c.line("CC BY-NC 4.0", 147, 490, 5, WHITE);
                    footer(
                        &mut c,
                        [
                            "La liste des artistes dépend",
                            "des fichiers du pack installé.",
                        ],
                        "Retour",
                        "Retour",
                    );
                } else {
                    for (&y, line) in Sheet::Credits.lines()[..5].iter().zip(lines) {
                        let scale = (1002 / c.units(line).max(1)).clamp(2, 5);
                        c.left(line, 119, y as i32 + 25, scale, WHITE, 1002);
                    }
                    let count = format!("Page {} / {}", page + 1, pages);
                    if page > 0 {
                        arrow(&mut c, 150, 797, 1, SUN);
                    }
                    if page + 1 < pages {
                        arrow(&mut c, 1090, 797, -1, SUN);
                    }
                    centered(&mut c, &count, 620, 773, ICE);
                    let a = if page + 1 < pages { "Suite" } else { "Retour" };
                    footer(&mut c, ["", ""], a, "Retour");
                }
            }
        }
    }
}

fn arrow(c: &mut Canvas<'_>, x: i32, y: i32, direction: i32, tint: u32) {
    for i in 0..6 {
        let left = x + direction * 5 * i;
        let top = y - i * 5;
        c.fill(left, top, 5, 10 * i + 5, 0x080808);
        c.fill(left, top - 4, 5, 10 * i + 5, tint);
    }
}

pub(super) fn footer(c: &mut Canvas<'_>, help: [&str; 2], a: &str, b: &str) {
    c.line(help[0], 119, 738, 5, WHITE);
    c.line(help[1], 119, 808, 5, WHITE);
    c.line("A", 164, 960, 5, ICE);
    c.line(a, 221, 960, 5, WHITE);
    c.line("B", 740, 960, 5, ICE);
    c.line(b, 797, 960, 5, WHITE);
}

pub(super) fn centered(c: &mut Canvas<'_>, s: &str, x: i32, y: i32, color: u32) {
    c.line(s, x - c.units(s) * 5 / 2, y, 5, color);
}

pub(super) fn frame(c: &mut Canvas<'_>) {
    c.tile();
    for (y, h) in [(16, 112), (154, 518), (696, 206), (928, 124)] {
        c.panel(60, y, 1120, h);
    }
}

pub(super) fn draw_row(c: &mut Canvas<'_>, y: i32, h: i32, on: bool, name: &str, value: Value<'_>) {
    let tint = if on { SUN } else { 0x878dac };
    if on {
        c.fill(96, y + 29 - h / 2, 1048, h, SELECTED);
        arrow(c, 161, y + 28, -1, SUN);
    }
    let color = match value {
        Value::Locked => 0xa9a9ae,
        _ if on => SUN,
        _ => WHITE,
    };
    c.line(name, 192, y, 5, color);
    let (s, color) = match value {
        Value::Toggle(s) => {
            arrow(c, 699, y + 28, 1, tint);
            arrow(c, 1125, y + 28, -1, tint);
            (s, ICE)
        }
        Value::Link(s) => {
            arrow(c, 1125, y + 28, -1, tint);
            (s, ICE)
        }
        Value::Locked => ("Origine", color),
        Value::Fixed(s, color) => (s, color),
    };
    if c.units(s) * 5 > 344 {
        c.center(s, 914, y + 25, 4, color, 344);
    } else {
        centered(c, s, 914, y, color);
    }
}
