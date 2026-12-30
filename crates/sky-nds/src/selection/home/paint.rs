use super::{Home, RHYTHM, Sheet, UPDATE, Update, UpdateCommand, UpdateState, VISUALS};
use crate::selection::{
    Action, BOTTOM_WIDTH, TOP_WIDTH, Target,
    options::{Value, centered, draw_row, footer, frame},
    paint::{Canvas, DANGER, DIVIDER, GOOD, ICE, SELECTED, SUN, WHITE},
};

const LEFT: i32 = ((TOP_WIDTH - BOTTOM_WIDTH) / 2) as i32;
const LAUNCHER: [i32; 4] = [1430, 42, 445, 138];

fn badge(c: &mut Canvas<'_>, x: i32, y: i32) {
    for (radius, color) in [(6, 0x080808), (5, SUN), (4, 0xde3929)] {
        for i in -radius..=radius {
            for j in -radius..=radius {
                if i * i + j * j <= radius * radius + 2 {
                    c.fill(x + i * 5, y + j * 5, 5, 5, color);
                }
            }
        }
    }
    c.fill(x - 2, y - 14, 9, 18, WHITE);
    c.fill(x - 2, y + 9, 9, 7, WHITE);
}

impl Home {
    pub(in crate::selection) fn launcher(&self, c: &mut Canvas<'_>, targets: &mut Vec<Target>) {
        c.frame(LAUNCHER, false, 4);
        c.line("START", 1476, 88, 4, ICE);
        c.line("Options", 1610, 82, 5, WHITE);
        if self.update.badge() {
            badge(c, 1812, 108);
        }
        targets.push(Target {
            rect: LAUNCHER,
            action: Action::Options,
        });
    }

    pub(in crate::selection) fn draw(&self, top: &mut Canvas<'_>, targets: &mut Vec<Target>) {
        top.fill(0, 0, TOP_WIDTH as i32, 1080, 0x0e1221);
        let c = &mut top.centered(BOTTOM_WIDTH);
        frame(c);
        centered(c, "Accueil", 992, 45, ICE);
        let action = match self.sheet {
            Sheet::Closed => return,
            Sheet::Options(focus) => {
                self.options(c, targets, focus);
                Some(Action::Open)
            }
            Sheet::Update => {
                self.update.draw(c);
                self.update.command().map(Action::Update)
            }
        };
        if let Some(action) = action {
            targets.push(Target {
                rect: [LEFT + 60, 928, 560, 124],
                action,
            });
        }
        targets.push(Target {
            rect: [LEFT + 620, 928, 560, 124],
            action: Action::Back,
        });
    }

    fn options(&self, c: &mut Canvas<'_>, targets: &mut Vec<Target>, focus: usize) {
        c.line("Options Enhanced", 113, 38, 6, SUN);
        let names = [
            "Profil audio",
            "Affichage",
            "Fluidité",
            "Relief 3D",
            "Rythme en donjon",
            "Visuels Pokémon",
            "Mise à jour",
        ];
        let labels = self
            .settings
            .as_ref()
            .map(|s| s.each_ref().map(String::as_str))
            .unwrap_or([
                "Enhanced",
                "DS",
                "60 Hz",
                "Non",
                if self.realtime {
                    "Temps réel"
                } else {
                    "Tour par tour"
                },
            ]);
        for (i, name) in names.into_iter().enumerate() {
            let y = 188 + i as i32 * 66;
            let value = match i {
                UPDATE => Value::Link(self.update.label()),
                VISUALS => Value::Fixed("En jeu", ICE),
                _ if i < self.first() => Value::Fixed(labels[i], ICE),
                _ => Value::Toggle(labels[i]),
            };
            draw_row(c, y, 64, focus == i, name, value);
            if i < self.first() {
                continue;
            }
            let mut hit = |x, w, step| {
                targets.push(Target {
                    rect: [LEFT + x, y - 3, w, 66],
                    action: Action::Setting(i, step),
                })
            };
            if i >= VISUALS {
                hit(96, 1048, 0);
            } else {
                hit(96, 554, 0);
                hit(650, 190, -1);
                hit(840, 304, 1);
            }
        }
        if self.update.badge() {
            badge(c, 555, 611);
        }
        let help = match focus {
            UPDATE if self.update.state == UpdateState::Available => [
                "Une nouvelle version est disponible.",
                "Découvre les nouveautés.",
            ],
            UPDATE if self.update.badge() => {
                ["Consulte la progression", "de la mise à jour du jeu."]
            }
            UPDATE => [
                "Consulte ta version et recherche",
                "une mise à jour du jeu.",
            ],
            VISUALS => ["En jeu, ouvre les options avec", "L3 + R3 ou F1 sur PC."],
            RHYTHM => [
                "Tes alliés et tes ennemis agissent",
                if labels[4] == "Temps réel" {
                    "même si tu restes sur place."
                } else {
                    "après chacune de tes actions."
                },
            ],
            0 => [
                "Choisis le son des instruments",
                "pour les musiques du jeu.",
            ],
            1 => [
                "Choisis la taille des décors",
                "et des menus sur les deux écrans.",
            ],
            2 => ["Choisis la fréquence d'affichage", "des mouvements."],
            _ => ["Le relief des décors nécessite", "l'affichage adaptatif."],
        };
        match focus {
            UPDATE => footer(c, help, "Ouvrir", "Retour"),
            VISUALS => footer(c, help, "Fermer", "Retour"),
            _ => footer(c, help, "Appliquer", "Annuler"),
        }
    }
}

impl Update {
    fn label(&self) -> &str {
        if self.badge() {
            return &self.version;
        }
        match self.state {
            UpdateState::Checking => "Recherche",
            UpdateState::Current => "À jour",
            UpdateState::Offline => "Hors ligne",
            _ => "Réessayer",
        }
    }

    fn draw(&self, c: &mut Canvas<'_>) {
        use UpdateState::*;
        c.line("Mise à jour", 113, 38, 6, SUN);
        draw_row(
            c,
            204,
            82,
            false,
            "Version installée",
            Value::Fixed(&self.current, ICE),
        );
        let (title, tint) = if self.badge() {
            ("Nouvelle version", GOOD)
        } else {
            ("État", ICE)
        };
        draw_row(c, 294, 82, false, title, Value::Fixed(self.label(), tint));
        c.fill(115, 375, 1010, 3, DIVIDER);
        if self.badge() {
            c.line("Nouveautés", 139, 395, 5, SUN);
            for (note, y) in self.notes.iter().zip([475, 550]) {
                if c.units(note) * 5 <= 974 {
                    c.line(note, 139, y, 5, WHITE);
                } else {
                    c.left(note, 139, y + 25, 4, WHITE, 974);
                }
            }
        } else {
            c.line("Tu peux continuer à jouer", 139, 440, 5, WHITE);
            c.line("sans connexion.", 139, 515, 5, WHITE);
        }
        let prompt = match self.state {
            Checking => "Recherche en cours...",
            Current => "Ton jeu est à jour.",
            Offline => "Connexion indisponible.",
            Available => "Télécharger la mise à jour ?",
            Downloading | Paused | Interrupted => {
                let (title, color) = match self.state {
                    Interrupted => ("Connexion perdue", DANGER),
                    Paused => ("En pause", WHITE),
                    _ => ("Téléchargement", WHITE),
                };
                c.line(title, 134, 730, 5, color);
                let pct = self.percent.min(100);
                c.line(&format!("{pct} %"), 976, 730, 5, ICE);
                c.fill(135, 814, 970, 32, SELECTED);
                c.fill(135, 814, 970 * i32::from(pct) / 100, 32, GOOD);
                ""
            }
            Verifying => "Vérification en cours...",
            Ready => "Installer la mise à jour ?",
            Failed => "Échec de la mise à jour.",
        };
        if !prompt.is_empty() {
            c.line(prompt, 620 - c.units(prompt) * 3, 765, 6, SUN);
        }
        let button = match self.command() {
            Some(UpdateCommand::Check) if self.state == Current => "Vérifier",
            Some(UpdateCommand::Download) if self.state == Available => "Télécharger",
            Some(UpdateCommand::Download) if matches!(self.state, Paused | Interrupted) => {
                "Reprendre"
            }
            Some(UpdateCommand::Check | UpdateCommand::Download) => "Réessayer",
            Some(UpdateCommand::Pause) => "Suspendre",
            Some(UpdateCommand::Install) => "Installer",
            None => {
                c.line("B", 740, 960, 5, ICE);
                c.line("Retour", 797, 960, 5, WHITE);
                return;
            }
        };
        footer(
            c,
            ["", ""],
            button,
            if matches!(self.state, Available | Ready) {
                "Plus tard"
            } else {
                "Retour"
            },
        );
    }
}
