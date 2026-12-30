use super::super::{Dialog, Error, Page};
use super::{
    Action, DANGER, Heading, ICE, MUTED, SELECTED, SUN, State, View, WHITE, duration, info,
    location, number,
};

impl View<'_> {
    pub(super) fn management(&self, h: &mut Heading<'_>) {
        let menu = self.menu;
        let archive = menu.page() == Page::Archives;
        let length = if archive { menu.archived.len() } else { 5 };
        let count = length.min(5);
        let selected = menu.choice();
        let first = selected.saturating_sub(4);
        let height = 244 + count as i32 * 115;
        let y = 43 + (821 - height) / 2;
        h.canvas.panel(294, y, 1332, height);
        if archive {
            h.canvas.left("Archives", 383, y + 81, 7, SUN, 665);
            h.canvas.right(
                &format!("{} / {}", selected + 1, length),
                1534,
                y + 81,
                6,
                ICE,
                754,
            );
        } else if let Some(item) = menu.selected() {
            h.canvas.left("Gérer", 383, y + 81, 7, SUN, 340);
            h.canvas.right(&item.name, 1322, y + 81, 6, ICE, 674);
            h.canvas.right(&number(item), 1534, y + 81, 6, ICE, 172);
        }
        h.canvas.rule(368, y + 147, 1184);
        let labels = [
            "Renommer",
            "Dupliquer",
            "Historique",
            "Archiver",
            "Archives",
        ];
        let allowed = |k: usize| {
            if archive {
                menu.archived.get(k).is_some_and(|e| e.can_manage())
            } else {
                menu.enabled(k)
            }
        };
        for j in 0..count {
            let k = j + first;
            let cy = y + 214 + j as i32 * 115;
            let text = if archive {
                menu.archived[k].name.as_str()
            } else {
                labels[k]
            };
            let active = selected == k;
            if active {
                h.canvas.fill(348, cy - 53, 1224, 108, SELECTED);
                h.canvas.cursor(393, cy);
            }
            let color = if !allowed(k) {
                0xa1a7b9
            } else if active {
                SUN
            } else {
                WHITE
            };
            h.canvas.left(text, 480, cy, 6, color, 746);
            if archive {
                h.canvas
                    .right(&number(&menu.archived[k]), 1490, cy, 5, ICE, 220)
            } else if k == 4 {
                h.canvas.right(
                    &menu.archived.len().to_string(),
                    1490,
                    cy,
                    5,
                    if allowed(k) { ICE } else { MUTED },
                    220,
                );
            }
            if allowed(k) {
                h.hit([348, cy - 54, 1224, 108], Action::Choose(k))
            }
        }
        let help = match (archive, selected, allowed(selected)) {
            (true, _, true) => "Remets la partie dans la liste.",
            (true, _, false) => "Cette partie est indisponible.",
            (_, 0, _) => "Seul le nom de la fiche change.",
            (_, 1, true) => "Copie la sauvegarde manuelle.",
            (_, 1, false) => "Sauvegarde normale requise.",
            (_, 2, true) => "Consulte une version précédente.",
            (_, 2, false) => "Aucune version normale vérifiée.",
            (_, 3, _) => "Masque la partie sans la perdre.",
            (_, 4, true) => "Retrouve les parties rangées.",
            _ => "Aucune partie archivée.",
        };
        h.canvas.center(help, 960, y + height - 54, 5, MUTED, 1176);
        h.actions(&[
            (
                "A",
                if archive { "Désarchiver" } else { "Choisir" },
                allowed(selected).then_some(Action::Open),
            ),
            ("B", "Retour", Some(Action::Back)),
        ]);
    }

    pub(super) fn rename(&self, h: &mut Heading<'_>) {
        let c = &mut h.canvas;
        c.panel(172, 202, 1576, 638);
        c.center("Renommer cette partie", 960, 300, 8, SUN, 1376);
        c.center(
            "Le nom de l'équipe ne changera pas.",
            960,
            653,
            6,
            WHITE,
            1376,
        );
        if self.menu.invalid_name {
            c.center(
                "Nom invalide. Essaie un autre nom.",
                960,
                748,
                5,
                DANGER,
                1340,
            )
        } else {
            c.center("24 caractères au maximum", 960, 748, 5, MUTED, 1340)
        }
        h.actions(&[
            ("A", "Valider", Some(Action::Rename)),
            ("B", "Annuler", Some(Action::Back)),
        ]);
    }

    pub(super) fn dialog(&self, h: &mut Heading<'_>, kind: Dialog) {
        let selected = self.menu.choice();
        let prompt = self.prompt(kind);
        let height = 388 + prompt.lines.len() as i32 * 94;
        let y = (1080 - height) / 2;
        h.canvas.frame([182, y, 1556, height], prompt.warn, 4);
        h.canvas.center(
            &prompt.title,
            960,
            y + 92,
            8,
            if prompt.warn { SUN } else { WHITE },
            1420,
        );
        h.canvas.rule(260, y + 170, 1400);
        for (i, t) in prompt.lines.iter().enumerate() {
            let color = if i == 1 && prompt.lines.len() == 4 {
                ICE
            } else {
                WHITE
            };
            h.canvas
                .center(t, 960, y + 244 + i as i32 * 94, 6, color, 1410)
        }
        let options = if let Some(action) = prompt.action {
            &["Annuler", action][..]
        } else {
            &["Retour"][..]
        };
        let width = 1420 / options.len() as i32;
        for (j, &text) in options.iter().enumerate() {
            let x = 250 + j as i32 * width;
            let cy = y + height - 96;
            let active = j == selected;
            if active {
                h.canvas.fill(x + 6, cy - 59, width - 12, 118, SELECTED);
                h.canvas
                    .cursor(x + width / 2 - h.canvas.units(text) * 3 - 70, cy);
            }
            h.canvas.center(
                text,
                x + width / 2,
                cy,
                6,
                if active { SUN } else { WHITE },
                width - 110,
            );
            h.hit([x, cy - 64, width, 128], Action::Choose(j));
        }
    }

    fn prompt(&self, kind: Dialog) -> Prompt {
        if let Dialog::Error(e) = kind {
            return error(e);
        }
        let Some(entry) = self.menu.selected() else {
            return error(Error::Stale);
        };
        let name = format!("{}   {}", entry.name, number(entry));
        let current = duration(if kind == Dialog::Archive {
            entry.latest()
        } else {
            entry.head.as_ref()
        })
        .unwrap_or_default();
        match kind {
            Dialog::Resume => {
                let place = info(entry).and_then(|s| location(self.machine, s));
                Prompt {
                    title: "Reprendre en donjon ?".into(),
                    lines: vec![
                        if let Some(place) = place {
                            format!("{name}   /   {place}")
                        } else {
                            name
                        },
                        "L'interruption ne sert qu'une fois.".into(),
                        "Elle disparaîtra à la reprise.".into(),
                    ],
                    warn: false,
                    action: Some("Reprendre"),
                }
            }
            Dialog::Archive => Prompt {
                title: "Archiver cette partie ?".into(),
                lines: vec![
                    if current.is_empty() {
                        name
                    } else {
                        format!("{name}   /   {current}")
                    },
                    "Son historique sera conservé.".into(),
                    "Retrouve-la dans les archives.".into(),
                ],
                warn: true,
                action: Some("Archiver"),
            },
            Dialog::Restore => {
                let Some(v) = entry.recovery.as_ref() else {
                    return error(Error::Stale);
                };
                let old = duration(Some(v)).unwrap_or_default();
                let date = self.date.format(v.saved_at);
                let place = v
                    .summary
                    .as_ref()
                    .and_then(|s| location(self.machine, s))
                    .unwrap_or_else(|| "Lieu inconnu".into());
                let (title, lines, warn) = if entry.state == State::Damaged {
                    (
                        format!("Récupérer {} {} ?", entry.name, number(entry)),
                        vec![
                            "Dernière sauvegarde illisible.".into(),
                            if date.starts_with("Hier")
                                || date.starts_with("Aujourd")
                                || date == "Date inconnue"
                            {
                                format!("Copie vérifiée   /   {date}")
                            } else {
                                format!("Copie vérifiée du {date}")
                            },
                            if old.is_empty() {
                                place
                            } else {
                                format!("{place}   /   {old}")
                            },
                            "L'original sera conservé.".into(),
                        ],
                        true,
                    )
                } else {
                    let current_place = info(entry)
                        .and_then(|s| location(self.machine, s))
                        .unwrap_or_else(|| "Lieu inconnu".into());
                    (
                        "Sauvegarde précédente".to_owned(),
                        vec![
                            format!("Actuelle   {current}   /   {current_place}"),
                            format!("Précédente   {old}   /   {place}"),
                            date,
                            "La partie actuelle sera conservée.".into(),
                        ],
                        false,
                    )
                };
                Prompt {
                    title,
                    lines,
                    warn,
                    action: Some("Créer une copie"),
                }
            }
            Dialog::Error(e) => error(e),
        }
    }
}

struct Prompt {
    title: String,
    lines: Vec<String>,
    action: Option<&'static str>,
    warn: bool,
}

fn error(e: Error) -> Prompt {
    let (title, a, b) = match e {
        Error::Busy => (
            "Partie déjà ouverte",
            "Termine la session en cours",
            "avant de rouvrir cette partie.",
        ),
        Error::Damaged => (
            "Aucune copie valide",
            "Impossible de reprendre cette partie.",
            "L'original est conservé.",
        ),
        Error::Incompatible => (
            "Profil différent",
            "Vérifie la version du jeu",
            "et les mods de cette partie.",
        ),
        Error::Full => (
            "Espace insuffisant",
            "Libère de la place avant de réessayer.",
            "La partie d'origine est conservée.",
        ),
        Error::Stale => (
            "Partie modifiée",
            "La liste a été actualisée.",
            "Relis la fiche avant de choisir.",
        ),
        Error::Unconfirmed => (
            "Écriture à vérifier",
            "L'enregistrement n'a pas été confirmé.",
            "Vérifie la liste avant de réessayer.",
        ),
        Error::InvalidName => (
            "Nom invalide",
            "Choisis un nom de 1 à 24 caractères.",
            "Le nom de l'équipe restera le même.",
        ),
        Error::Restricted => (
            "Action indisponible",
            "Cette partie ne permet pas cette action.",
            "Tes autres parties restent accessibles.",
        ),
        Error::Unavailable => (
            "Lecture impossible",
            "Vérifie le stockage puis réessaie.",
            "Aucune partie n'a été remplacée.",
        ),
    };
    Prompt {
        title: title.into(),
        lines: vec![a.into(), b.into()],
        action: None,
        warn: false,
    }
}
