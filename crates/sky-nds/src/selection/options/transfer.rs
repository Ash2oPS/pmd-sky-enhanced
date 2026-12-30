use super::super::paint::{DANGER, ICE, MUTED, WHITE};
use super::{Canvas, Sheet, Transfer, Value, centered, draw_row, footer};

pub(super) fn draw(c: &mut Canvas<'_>, focus: u8, state: Transfer, percent: u8) {
    let mut row = |index: u8, name: &str, value: Value<'_>| {
        let y = Sheet::Transfer.lines()[usize::from(index)] as i32;
        draw_row(c, y, 82, index == focus, name, value);
    };
    let resume = matches!(state, Transfer::Interrupted | Transfer::Paused);
    let verify = state == Transfer::Verifying;
    if state == Transfer::Importing {
        row(3, "Annuler l'installation", Value::Link(""));
    } else if !verify {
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
        Transfer::Importing => (
            "Installation",
            ["Tu peux reprendre ta partie.", "L'installation continue."],
        ),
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
    centered(c, &format!("{pct} %"), 1005, 215, ICE);
    c.fill(141, 308, 958, 54, 0x080808);
    c.fill(146, 313, 948, 44, 0x444a68);
    c.fill(151, 318, 938, 34, 0x222c49);
    let w = (930 * i32::from(pct) + 50) / 100;
    c.fill(155, 322, w, 26, ICE);
    c.fill(155, 322, w, 6, 0xa8ffff);
    c.fill(155, 342, w, 6, 0x188fa6);
    let stage = if state == Transfer::Importing {
        match pct {
            0..=19 => "Vérification du ZIP",
            20..=42 => "Préparation des portraits",
            43..=90 => "Préparation des animations",
            _ => "Installation des visuels",
        }
    } else {
        "Pack SpriteCollab"
    };
    c.line(stage, 145, 389, 5, MUTED);
    let a = if verify {
        "Retour"
    } else if focus == 3 {
        "Annuler"
    } else if resume {
        "Reprendre"
    } else {
        "Pause"
    };
    footer(c, help, a, "Retour");
}
