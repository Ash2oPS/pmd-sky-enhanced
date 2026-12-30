use super::{Canvas, ICE, WHITE};

pub(super) fn footer(
    c: &mut Canvas<'_>,
    focus: u8,
    fresh: bool,
    busy: bool,
    note: Option<[&str; 2]>,
) {
    let (a, b, help) = match focus {
        1 | 2 if fresh => (
            "Terminer",
            "Retour",
            [
                "Les nouveaux visuels sont actifs.",
                "Tu peux reprendre ta partie.",
            ],
        ),
        1 => (
            "Appliquer",
            "Annuler",
            ["Choisis les portraits à utiliser.", "Valide avec A."],
        ),
        2 => (
            "Appliquer",
            "Annuler",
            ["Choisis les animations à utiliser.", "Valide avec A."],
        ),
        3 => (
            "Ouvrir",
            "Retour",
            ["Sur GitHub, choisis Code,", "puis Download ZIP."],
        ),
        4 if busy => (
            "Ouvrir",
            "Retour",
            ["Installation en cours.", "Tu peux reprendre ta partie."],
        ),
        4 => (
            "Installer",
            "Retour",
            ["Choisis le ZIP téléchargé.", "Inutile de le décompresser."],
        ),
        _ => (
            "Ouvrir",
            "Retour",
            ["Consulte la source du pack", "et les crédits des artistes."],
        ),
    };
    let [first, second] = note.unwrap_or(help);
    c.line(first, 119, 738, 5, WHITE);
    c.line(second, 119, 808, 5, WHITE);
    c.line("A", 121, 960, 5, ICE);
    c.line(a, 174, 960, 5, WHITE);
    c.line("X", 464, 960, 5, ICE);
    c.line("Autre pack", 517, 960, 5, WHITE);
    c.line("B", 868, 960, 5, ICE);
    c.line(b, 920, 960, 5, WHITE);
}
