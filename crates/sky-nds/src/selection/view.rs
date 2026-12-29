//! The same row supplies both panels. Touch targets are recorded as the
//! active page is drawn; a dialog never inherits its parent's commands.
mod dates;
mod details;
mod dialogs;
#[cfg(test)]
mod tests;
use super::{
    Action, BOTTOM_WIDTH, HEIGHT, Menu, Page, ROWS, TOP_WIDTH, Target, interrupted,
    paint::{Canvas, DANGER, GOOD, ICE, MUTED, SELECTED, SUN, WHITE},
};
use crate::{
    machine::Machine,
    storage::catalog::{Entry, State, Version},
    summary::{self, Interruption, Summary},
};
use std::time::{SystemTime, UNIX_EPOCH};

fn info(entry: &Entry) -> Option<&Summary> {
    entry.head.as_ref()?.summary.as_ref()
}

fn location(machine: &Machine, s: &Summary) -> Option<String> {
    s.location_message
        .and_then(|id| summary::place(machine, id))
        .or_else(|| s.location.map(String::from))
}

fn duration(version: Option<&Version>) -> Option<String> {
    let minutes = version?.summary.as_ref()?.play_minutes?;
    Some(format!("{} h {:02}", minutes / 60, minutes % 60))
}

fn number(entry: &Entry) -> String {
    format!("N° {:02}", entry.number)
}

fn subtitle(machine: &Machine, entry: &Entry) -> (String, u32) {
    let label = match entry.state {
        State::Busy => ("Déjà ouverte", SUN),
        State::Damaged => ("Sauvegarde abîmée", DANGER),
        State::Unavailable => ("Lecture impossible", DANGER),
        State::Incompatible => ("Profil différent", DANGER),
        State::Ready if interrupted(entry) => ("Interrompue en donjon", SUN),
        State::Ready if info(entry).is_some_and(|s| s.interruption == Interruption::Consumed) => {
            ("Interruption utilisée", MUTED)
        }
        State::Ready if info(entry).is_some_and(|s| s.special_episode == Some(true)) => {
            ("Épisode spécial", MUTED)
        }
        State::Ready => {
            if let Some(text) = info(entry).and_then(|s| location(machine, s)) {
                return (text, MUTED);
            }
            ("Lieu inconnu", MUTED)
        }
    };
    (label.0.into(), label.1)
}

fn verb(entry: &Entry) -> &'static str {
    match entry.state {
        State::Ready if interrupted(entry) => "Reprendre",
        State::Ready => "Ouvrir",
        State::Damaged => "Vérifier",
        _ => "Détails",
    }
}

struct View<'a> {
    machine: &'a Machine,
    menu: &'a Menu,
    date: dates::Local,
}

struct Heading<'a> {
    canvas: Canvas<'a>,
    targets: &'a mut Vec<Target>,
}
type Command<'a> = (&'a str, &'a str, Option<Action>);

impl Menu {
    /// Hosts without a system text editor can paint the draft over the
    /// same field, keeping search/cursor state entirely out of save data.
    pub fn draw_name(&self, top: &mut [u32], value: &str, caret: usize, selected: bool) -> bool {
        let Some(font) = self.art.font.as_deref() else {
            return false;
        };
        if self.editing().is_none()
            || top.len() != TOP_WIDTH * HEIGHT
            || value.len() > 96
            || value.chars().count() > 24
            || !value.is_char_boundary(caret)
        {
            return false;
        }
        let mut c = Canvas::new(top, TOP_WIDTH, font);
        c.fill(288, 432, 1344, 140, 0x93d6ff);
        c.fill(292, 436, 1336, 132, 0x172338);
        let scale = (1256 / c.units(value).max(1)).clamp(4, 7);
        if selected {
            c.fill(324, 451, c.units(value) * scale + 12, 102, 0x354e81);
        } else {
            c.fill(328 + c.units(&value[..caret]) * scale, 451, 4, 102, SUN);
        }
        c.left(value, 330, 502, scale, WHITE, 1256);
        true
    }

    /// Opaque ARGB, no resampling. The host can freely letterbox the
    /// panels, provided it inverts the same transform for pointer events.
    pub fn draw(
        &mut self,
        machine: &Machine,
        single: bool,
        utc_offset_minutes: i32,
        top: &mut [u32],
        bottom: &mut [u32],
    ) -> bool {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .map(|t| t.as_secs());
        let date = dates::Local::new(now, utc_offset_minutes);
        self.render(machine, single, date, top, bottom)
    }

    fn render(
        &mut self,
        machine: &Machine,
        single: bool,
        date: dates::Local,
        top: &mut [u32],
        bottom: &mut [u32],
    ) -> bool {
        self.targets.clear();
        if self.fingerprint != machine.fingerprint()
            || top.len() != TOP_WIDTH * HEIGHT
            || (!single && bottom.len() != BOTTOM_WIDTH * HEIGHT)
        {
            return false;
        }
        // Once the second panel returns, the list owns navigation again.
        // Never replay the action that opened a single-screen detail.
        if !single && matches!(self.page(), Page::Details | Page::Profile) {
            self.pages.pop();
        }
        let detail = if self.page() == Page::Archives {
            self.archived.get(self.choice())
        } else {
            self.active.get(self.index)
        };
        self.art.select(machine, detail.and_then(info));
        self.single = single;
        let Some(font) = self.art.font.as_deref() else {
            return false;
        };
        let mut targets = std::mem::take(&mut self.targets);
        let mut heading = Heading {
            canvas: Canvas::new(top, TOP_WIDTH, font),
            targets: &mut targets,
        };
        let view = View {
            machine,
            menu: self,
            date,
        };
        view.primary(&mut heading);
        if !single {
            let mut canvas = Canvas::new(bottom, BOTTOM_WIDTH, font);
            view.details(&mut canvas, detail, self.page() == Page::Manage);
        }
        self.targets = targets;
        true
    }
}

impl Heading<'_> {
    fn hit(&mut self, rect: [i32; 4], action: Action) {
        self.targets.push(Target { rect, action })
    }

    fn actions(&mut self, commands: &[Command<'_>]) {
        let c = &mut self.canvas;
        c.panel(44, 896, 1832, 142);
        // Keep the action strip stable when the new-game caption is shorter.
        let width = |key: &str, t: &str| (if key == "Y" { 82 } else { c.units(t) }) * 6 + 161;
        let total: i32 = commands.iter().map(|(key, t, _)| width(key, t)).sum();
        let spare = 1762 - total;
        let count = commands.len() as i32;
        let mut start = 79 * count;
        for (i, &(key, t, action)) in commands.iter().enumerate() {
            let length = self.canvas.units(t);
            let block = ((if key == "Y" { 82 } else { length }) * 6 + 161) * count + spare;
            let x = (start + count / 2) / count;
            let end = (start + block + count / 2) / count;
            let icon = (2 * start + block - (length * 6 + 94) * count + count) / (2 * count);
            if i > 0 {
                self.canvas.fill(x, 926, 4, 82, 0x494c59);
            }
            self.canvas.key(key, icon + 36, 966, 5);
            self.canvas.left(
                t,
                icon + 94,
                966,
                6,
                if action.is_some() { WHITE } else { 0xa6abba },
                end - x - 94,
            );
            if let Some(act) = action {
                self.hit([x, 906, end - x, 120], act);
            }
            start += block;
        }
    }
}

impl View<'_> {
    fn primary(&self, h: &mut Heading<'_>) {
        let page = self.menu.page();
        if self.menu.unavailable.is_some() {
            h.canvas.tile();
            h.canvas.panel(223, 325, 1474, 408);
            h.canvas
                .center("Sauvegardes indisponibles", 960, 443, 7, SUN, 1296);
            h.canvas.center(
                "Impossible de lire la liste des parties.",
                960,
                599,
                6,
                WHITE,
                1340,
            );
            h.actions(&[
                ("A", "Réessayer", Some(Action::Open)),
                ("B", "Quitter", Some(Action::Back)),
            ]);
            return;
        }
        if matches!(page, Page::Details | Page::Profile) {
            let c = &mut h.canvas;
            c.fill(0, 0, 1920, 1080, 0x0e1221);
            self.details(
                &mut c.centered(BOTTOM_WIDTH),
                self.menu.selected(),
                page == Page::Profile,
            );
            let available = self.menu.selected().is_some_and(known);
            if available {
                c.key("R", 1748, 166, 6);
                c.center(
                    if page == Page::Profile {
                        "Détails"
                    } else {
                        "Profil"
                    },
                    1748,
                    260,
                    6,
                    WHITE,
                    285,
                );
            }
            c.key("B", 1748, 882, 6);
            c.center("Retour", 1748, 983, 6, WHITE, 285);
            if available {
                h.hit([1590, 60, 308, 275], Action::Details)
            }
            h.hit([1590, 780, 308, 265], Action::Back);
            return;
        }
        self.list(h);
        if page == Page::List {
            return;
        }
        h.targets.clear();
        h.canvas.darken();
        match page {
            Page::Manage | Page::Archives => self.management(h),
            Page::Dialog(kind) => self.dialog(h, kind),
            Page::Rename => self.rename(h),
            _ => {}
        }
    }

    fn list(&self, h: &mut Heading<'_>) {
        let menu = self.menu;
        let n = menu.active.len();
        let c = &mut h.canvas;
        c.fill(0, 0, 1920, 1080, 0x10103a);
        let map = if n == 0 {
            &menu.art.day
        } else {
            &menu.art.night
        };
        if let Some(bg) = map {
            c.backdrop(bg, 4, 578, -36, HEIGHT)
        } else {
            c.tile()
        }
        let Some(item) = menu.selected() else {
            c.panel(44, 268, 1112, 448);
            c.center("Sauvegardes", 600, 365, 8, SUN, 1000);
            c.rule(114, 445, 972);
            c.cursor(144, 540);
            c.left("Nouvelle partie", 224, 540, 7, WHITE, 850);
            c.center(
                if menu.archived.is_empty() {
                    "Ta première sauvegarde apparaîtra ici."
                } else {
                    "Tes parties sont dans les archives."
                },
                600,
                642,
                5,
                MUTED,
                1000,
            );
            h.hit([86, 462, 1028, 148], Action::Open);
            let (new, back) = (
                ("A", "Commencer", Some(Action::Open)),
                ("B", "Quitter", Some(Action::Back)),
            );
            if menu.archived.is_empty() {
                h.actions(&[new, back])
            } else {
                h.actions(&[new, ("X", "Archives", Some(Action::Manage)), back])
            }
            return;
        };
        let y = if n == 1 { 184 } else { 42 };
        c.panel(44, y, 1120, 196 + n.min(ROWS) as i32 * 208);
        c.left("Sauvegardes", 118, y + 88, 8, SUN, 680);
        c.right(
            &format!("{} / {}", menu.index + 1, n),
            1086,
            y + 88,
            6,
            ICE,
            308,
        );
        c.rule(102, y + 153, 1004);
        let scroll = n > ROWS;
        for (i, entry) in menu.active.iter().enumerate().skip(menu.first).take(ROWS) {
            self.row(h, entry, i, y + 272 + (i - menu.first) as i32 * 208, scroll)
        }
        if scroll {
            let start = menu.first;
            let thumb = ((466 * 3 + n / 2) / n).max(42);
            let offset = ((466 - thumb) * start + (n - ROWS) / 2) / (n - ROWS);
            h.canvas.fill(1104, y + 244, 12, 466, 0x505364);
            h.canvas
                .fill(1101, y + 244 + offset as i32, 18, thumb as i32, 0x407bbc);
            h.canvas
                .fill(1105, y + 244 + offset as i32, 10, thumb as i32, 0xa5eaff);
            if start > 0 {
                h.canvas.arrow(1110, y + 205, -1);
                h.hit([1068, y + 151, 89, 319], Action::Page(-3))
            }
            if start + ROWS < n {
                h.canvas.arrow(1110, y + 753, 1);
                h.hit([1068, y + 470, 89, 317], Action::Page(3))
            }
        }
        if menu.single {
            h.canvas.frame([1206, 693, 661, 144], false, 3);
            h.canvas.key("R", 1280, 765, 5);
            h.canvas.left("Voir la fiche", 1350, 765, 6, WHITE, 480);
            h.hit([1206, 693, 661, 144], Action::Details);
        }
        let open = ("A", verb(item), Some(Action::Open));
        let back = ("B", "Quitter", Some(Action::Back));
        if menu.trial {
            h.actions(&[open, back]);
            return;
        }
        let (manage, can) = if item.can_manage() {
            ("Gérer", true)
        } else if !menu.archived.is_empty() {
            ("Archives", true)
        } else {
            ("Gérer", false)
        };
        h.actions(&[
            open,
            ("X", manage, can.then_some(Action::Manage)),
            ("Y", "Nouvelle partie", Some(Action::New)),
            back,
        ]);
    }

    fn row(&self, h: &mut Heading<'_>, entry: &Entry, i: usize, cy: i32, scroll: bool) {
        let c = &mut h.canvas;
        let focus = i == self.menu.index;
        if focus {
            c.fill(82, cy - 99, if scroll { 1010 } else { 1044 }, 198, SELECTED);
            c.cursor(103, cy);
        } else if i != self.menu.first && i - 1 != self.menu.index {
            c.rule(110, cy - 107, 988)
        }
        // Keep the portraits and labels in the same order as the script's
        // two beds (partner left, hero right). Never reorder the roster.
        let members = info(entry)
            .or_else(|| entry.recovery.as_ref()?.summary.as_ref())
            .map(|s| summary::members(self.machine, s))
            .unwrap_or_default();
        let mut pixels = [0; 1600];
        for (j, m) in members.iter().rev().enumerate() {
            let loaded = m
                .as_ref()
                .is_some_and(|m| self.machine.portrait(m.kind, 0, &mut pixels));
            c.portrait(loaded.then_some(&pixels), 170 + 180 * j as i32, cy, focus);
        }
        let time = duration(entry.head.as_ref()).unwrap_or_default();
        let (about, hint) = subtitle(self.machine, entry);
        let right = if scroll { 1068 } else { 1096 };
        let max = right - 542;
        let room = if time.is_empty() {
            max
        } else {
            max - c.units(&time) * 5 - 30
        };
        let twin = self.menu.duplicates.contains(&entry.number);
        let badge = number(entry);
        let title = if focus { SUN } else { WHITE };
        if c.units(&entry.name) * 5 > room {
            c.left(&entry.name, 542, cy - 57, 5, title, max);
            c.left(&about, 542, cy + 4, 5, hint, max);
            c.left(&time, 542, cy + 61, 5, ICE, 240);
            if twin {
                c.right(&badge, right, cy + 61, 4, MUTED, 240)
            }
        } else {
            c.left(&entry.name, 542, cy - 40, 7, title, room);
            c.right(&time, right, cy - 39, 5, ICE, 244);
            let reserve = if twin { c.units(&badge) * 4 + 20 } else { 0 };
            c.left(&about, 542, cy + 44, 5, hint, max - reserve);
            if twin {
                c.right(&badge, right, cy + 44, 4, MUTED, 210)
            }
        }
        h.hit(
            [82, cy - 101, if scroll { 1020 } else { 1045 }, 202],
            Action::Select(i),
        );
    }
}

fn known(e: &Entry) -> bool {
    e.state == State::Ready && info(e).is_some_and(|s| s.interruption != Interruption::Unknown)
}
