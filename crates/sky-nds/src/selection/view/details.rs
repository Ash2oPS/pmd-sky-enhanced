use super::super::paint::DIVIDER;
use super::{
    Canvas, DANGER, Entry, GOOD, HEIGHT, ICE, MUTED, SUN, State, View, WHITE, duration, info,
    interrupted, known, location, number, summary,
};

impl View<'_> {
    pub(super) fn details(&self, c: &mut Canvas<'_>, entry: Option<&Entry>, profile: bool) {
        let art = &self.menu.art;
        c.fill(0, 0, 1240, 1080, 0x10103a);
        let Some(entry) = entry else {
            if let Some(bg) = art.beach.as_ref() {
                c.backdrop(bg, 4, -970, -88, HEIGHT)
            }
            if self.menu.unavailable.is_none() {
                c.panel(52, 668, 1136, 340);
                c.center("Ta première partie", 620, 762, 7, SUN, 1040);
                c.center("Commence une partie, puis", 620, 865, 6, WHITE, 1000);
                c.center("sauvegarde dans le jeu.", 620, 946, 6, WHITE, 1000);
            }
            return;
        };
        let details = info(entry);
        if !known(entry) {
            c.tile()
        } else if let Some(rest) = &art.sleeping {
            c.backdrop(&rest.frames[0], rest.scale, 0, 0, 610);
        } else {
            c.tile()
        }
        title(c, entry);
        let Some(s) = details.filter(|_| known(entry)) else {
            self.unavailable(c, entry);
            return;
        };
        c.panel(44, 589, 1152, 453);
        if profile {
            let team = s.team.as_deref().unwrap_or("Inconnue");
            for (key, value, y) in [
                ("Équipe", team, 665),
                ("Version", "Europe / FR", 754),
                (
                    "Profil",
                    if self.menu.trial { "Essai" } else { "Enhanced" },
                    843,
                ),
                ("Mods", "Aucun", 932),
            ] {
                c.left(key, 112, y, 5, WHITE, 300);
                c.right(value, 1128, y, 5, ICE, 655);
            }
            return;
        }
        let active = interrupted(entry);
        let caption = if active {
            "Interruption en donjon".to_owned()
        } else if s.special_episode == Some(true) {
            "Épisode spécial".into()
        } else if s.postgame {
            "Après l'histoire".into()
        } else if let Some(n) = s.chapter {
            format!("Chapitre {n}")
        } else {
            location(self.machine, s).unwrap_or_else(|| "Partie sauvegardée".into())
        };
        c.left(&caption, 112, 666, 6, if active { SUN } else { WHITE }, 738);
        if let Some(time) = duration(entry.head.as_ref()) {
            c.right(&time, 1126, 666, 6, ICE, 265)
        }
        c.rule(110, 721, 1018);
        for (i, member) in summary::members(self.machine, s).iter().rev().enumerate() {
            let x = 118 + 550 * i as i32;
            if let Some(m) = member {
                let text = m
                    .name
                    .clone()
                    .or_else(|| summary::species(self.machine, m.kind))
                    .unwrap_or_else(|| "Inconnu".into());
                c.left(&text, x, 797, 5, WHITE, 308);
                c.right(&format!("N. {}", m.level), x + 454, 797, 5, ICE, 137)
            } else {
                c.left("Inconnu", x, 797, 5, MUTED, 415)
            }
        }
        c.fill(618, 754, 4, 85, DIVIDER);
        c.rule(110, 858, 1018);
        if active {
            c.center("Une seule reprise possible.", 620, 947, 6, SUN, 1000);
        } else {
            c.left("Sauvegarde", 112, 944, 5, MUTED, 330);
            let date = self
                .date
                .format(entry.head.as_ref().and_then(|v| v.saved_at));
            c.right(&date, 1126, 944, 5, WHITE, 670);
        }
    }

    fn unavailable(&self, c: &mut Canvas<'_>, entry: &Entry) {
        let broken = entry.state == State::Damaged;
        let (heading, first, next) = match entry.state {
            State::Damaged if entry.recovery.is_some() => (
                "Sauvegarde abîmée",
                "Le dernier enregistrement",
                "est illisible.",
            ),
            State::Damaged => (
                "Sauvegarde abîmée",
                "Aucune version précédente",
                "ne peut être vérifiée.",
            ),
            State::Busy => (
                "Déjà ouverte",
                "Termine la session en cours",
                "avant de rouvrir cette partie.",
            ),
            State::Incompatible => (
                "Profil différent",
                "Vérifie la version du jeu",
                "et les mods de cette partie.",
            ),
            State::Unavailable => (
                "Lecture impossible",
                "Vérifie le stockage",
                "puis réessaie.",
            ),
            State::Ready => (
                "Détails indisponibles",
                "La sauvegarde est valide.",
                "Le menu du jeu reste accessible.",
            ),
        };
        c.frame([44, 211, 1152, 432], broken, 4);
        c.center(
            heading,
            620,
            322,
            7,
            if broken { DANGER } else { SUN },
            1020,
        );
        c.center(first, 620, 454, 6, WHITE, 1020);
        c.center(next, 620, 546, 6, WHITE, 1020);
        c.panel(44, 675, 1152, 365);
        if let Some(previous) = &entry.recovery {
            let time = self.date.format(previous.saved_at);
            let place = previous
                .summary
                .as_ref()
                .and_then(|s| location(self.machine, s))
                .unwrap_or_else(|| "Lieu inconnu".into());
            let text = if let Some(period) = duration(Some(previous)) {
                format!("{place}   /   {period}")
            } else {
                place
            };
            c.center("Dernière copie valide", 620, 761, 6, GOOD, 1020);
            c.center(&time, 620, 858, 6, WHITE, 1020);
            c.center(&text, 620, 958, 6, ICE, 1020);
        } else if let Some(latest) = &entry.head {
            c.center("Dernière sauvegarde", 620, 799, 6, SUN, 1020);
            c.center(&self.date.format(latest.saved_at), 620, 918, 6, WHITE, 1000);
        } else {
            c.center("Original conservé", 620, 799, 6, SUN, 1020);
            c.center("Aucune donnée remplacée.", 620, 918, 6, WHITE, 1000);
        }
    }
}

fn title(c: &mut Canvas<'_>, entry: &Entry) {
    let name = &entry.name;
    let split = if c.units(name) * 4 > 838 {
        name.char_indices()
            .skip(1)
            .map(|(i, _)| name.split_at(i))
            .filter(|(l, r)| c.units(l) * 4 <= 838 && c.units(r) * 4 <= 838)
            .min_by_key(|(l, r)| {
                (c.units(l) - c.units(r)).abs()
                    + if l.ends_with(' ') || r.starts_with(' ') {
                        0
                    } else {
                        55
                    }
            })
    } else {
        None
    };
    if let Some((a, b)) = split {
        c.panel(44, 20, 1152, 176);
        c.left(a.trim(), 112, 76, 5, SUN, 838);
        c.left(b.trim(), 112, 139, 5, SUN, 838);
    } else {
        c.panel(44, 38, 1152, 140);
        c.left(name, 112, 108, 7, SUN, 838)
    }
    c.right(&number(entry), 1128, 108, 6, ICE, 192);
}
