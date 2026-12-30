use super::{Menu, PER_PAGE, Panel, Phase, Sheet, Transfer};
use sky_nds::selection::options::{ArtMenu, Page};

impl Menu {
    pub(super) fn note(&self) -> Option<[&'static str; 2]> {
        if self.pending || self.setting_error && self.focus <= 2 {
            return Some(if self.pending {
                ["Enregistrement des réglages.", "Patiente un instant."]
            } else {
                [
                    "Impossible de garder ce réglage.",
                    "Réessaie ou annule avec B.",
                ]
            });
        }
        if self.sheet == Sheet::Visuals {
            if self.fresh && self.state.phase == Phase::ImportedPartial {
                return Some([
                    "Visuels compatibles activés.",
                    "Certains dessins restent d'origine.",
                ]);
            }
            return match self.focus {
                3 if self.browser_error => Some([
                    "Impossible d'ouvrir le navigateur.",
                    "Vérifie le navigateur par défaut.",
                ]),
                4 if self.file_error => Some([
                    "Impossible de lire ce fichier.",
                    "Choisis une archive ZIP locale.",
                ]),
                4 => match self.state.phase {
                    Phase::InvalidZip => Some([
                        "Ce ZIP est incomplet ou illisible.",
                        "Choisis une autre archive.",
                    ]),
                    Phase::Storage => Some([
                        "Vérifie l'espace disponible.",
                        "Puis réessaie l'installation.",
                    ]),
                    Phase::Loading => Some(["Lecture du pack installé.", "Patiente un instant."]),
                    Phase::Downloading | Phase::Interrupted | Phase::Paused | Phase::Verifying => {
                        Some(["Consulte la progression", "du téléchargement du pack."])
                    }
                    _ => None,
                },
                _ => None,
            };
        }
        if self.focus != 3 {
            return None;
        }
        let choose = "X ou F4  Choisir .skypack ou .skysource";
        if self.file_error {
            return Some(["Impossible de lire ce fichier.", choose]);
        }
        Some(match self.state.phase {
            Phase::Invalid => ["Pack invalide ou incomplet.", choose],
            Phase::Storage => ["Vérifie l'espace disponible.", choose],
            Phase::Current => ["Ce pack est déjà à jour.", "X ou F4  Changer de source"],
            Phase::Loading => ["Lecture du pack installé.", "Patiente un instant."],
            _ => return None,
        })
    }

    pub(super) fn draw(
        &self,
        panel: &mut Panel,
        realtime: bool,
        write_failed: bool,
        credit: impl Fn(usize) -> Option<String>,
    ) {
        let transfer = self.transfer();
        let transferring = transfer.is_some();
        let installed = self.state.installed();
        let percent;
        let lines;
        let page = match self.sheet {
            Sheet::Main => Page::Main {
                realtime,
                write_failed,
                transferring,
            },
            Sheet::Visuals | Sheet::Packs => {
                let status = match transfer {
                    Some(Transfer::Paused) => "En pause",
                    Some(Transfer::Interrupted) => "Hors ligne",
                    Some(_) => {
                        percent = format!("{} %", self.state.percent);
                        &percent
                    }
                    None if installed => "Installé",
                    None => "Non installé",
                };
                Page::Visuals {
                    menu: if self.sheet == Sheet::Packs {
                        ArtMenu::Packs
                    } else if self.fresh {
                        ArtMenu::Imported
                    } else {
                        ArtMenu::Zip
                    },
                    status,
                    installed,
                    portraits: self.state.has_faces.then_some(self.faces),
                    sprites: self.state.has_motions.then_some(self.sprites),
                    transfer,
                    note: self.note(),
                }
            }
            Sheet::Transfer => {
                Page::Transfer(transfer.unwrap_or(Transfer::Verifying), self.state.percent)
            }
            Sheet::Credits => {
                let first = self.page * PER_PAGE;
                lines = (first..self.state.credit_lines)
                    .take(PER_PAGE)
                    .filter_map(credit)
                    .collect::<Vec<_>>();
                Page::Credits {
                    page: self.page,
                    pages: self.pages(),
                    lines: &lines,
                }
            }
        };
        sky_desktop::painter::draw_options(panel, self.focus, page);
    }
}
