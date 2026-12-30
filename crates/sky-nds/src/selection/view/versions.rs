//! The automatic point and the manual save are two versions of one slot.
//! The right panel follows the cursor, never a guess based on timestamps.
use super::{
    Action, Canvas, Entry, GOOD, Heading, ICE, MUTED, Row, SELECTED, SUN, State, View, WHITE,
    duration, latest, location, number,
};

// Preserve the floor even when a long place, a duplicate label or the scroll
// bar leaves too little room. The name alone can be shortened by the canvas.
fn destination(
    c: &mut Canvas<'_>,
    place: &str,
    floor: Option<i16>,
    [x, cy, width]: [i32; 3],
    color: u32,
    compact: bool,
) {
    let Some(floor) = floor else {
        c.left(place, x, cy, 5, color, width);
        return;
    };
    let suffix = if compact && floor < 0 {
        format!("E. {floor}")
    } else {
        format!("Étage {floor}")
    };
    let gap = if compact { "  " } else { "   /   " };
    let text = format!("{place}{gap}{suffix}");
    if c.units(&text) * 4 <= width {
        c.left(&text, x, cy, 5, color, width);
    } else {
        let suffix = if c.units(&suffix) * 4 + 56 > width {
            format!("E. {floor}")
        } else {
            suffix
        };
        let end = c.units(&suffix) * 4;
        c.left(place, x, cy, 4, color, width - end - 12);
        c.right(&suffix, x + width, cy, 4, color, end);
    }
}

pub(super) fn subtitle(
    c: &mut Canvas<'_>,
    entry: &Entry,
    place: &str,
    hint: u32,
    x: i32,
    cy: i32,
    width: i32,
) {
    if entry.automatic.is_none() || entry.state != State::Ready {
        c.left(place, x, cy, 5, hint, width);
        return;
    }
    let right = x + width;
    destination(
        c,
        place,
        latest(entry).and_then(|s| s.floor),
        [x, cy, width - 135],
        MUTED,
        true,
    );
    c.fill(right - 112, cy - 26, 112, 55, 0x467773);
    c.fill(right - 109, cy - 23, 106, 49, 0x142d31);
    c.center("Auto", right - 56, cy, 4, GOOD, 96);
}

impl View<'_> {
    pub(super) fn versions(&self, h: &mut Heading<'_>) {
        let Some(entry) = self.menu.selected() else {
            return;
        };
        let c = &mut h.canvas;
        c.panel(98, 121, 1724, 674);
        c.left("Reprendre", 182, 209, 7, SUN, 390);
        c.right(&entry.name, 1532, 209, 6, ICE, 832);
        c.right(&number(entry), 1736, 209, 6, ICE, 174);
        c.rule(170, 283, 1580);
        for (i, (caption, version)) in [
            ("Automatique", entry.automatic.as_ref()),
            ("Manuelle", entry.manual()),
        ]
        .into_iter()
        .enumerate()
        {
            let Some(v) = version else { continue };
            let summary = v.summary.as_ref();
            let cy = 415 + i as i32 * 234;
            let focus = i == self.menu.choice();
            let c = &mut h.canvas;
            if focus {
                c.fill(148, cy - 104, 1624, 208, SELECTED);
                c.cursor(172, cy);
            }
            let row = Row::new(self.machine, summary, entry.number, 232, cy, true);
            row.draw(
                crate::selection::portraits::Source {
                    machine: self.machine,
                    extra: self.menu.art.extra.as_deref(),
                },
                c,
                focus,
            );
            if focus {
                h.focused = Some(row)
            }
            c.left(
                caption,
                806,
                cy - 41,
                7,
                if focus { SUN } else { WHITE },
                482,
            );
            c.right(&self.date.format(v.saved_at), 1736, cy - 41, 5, ICE, 522);
            let place = summary
                .and_then(|s| location(self.machine, s))
                .unwrap_or_else(|| "Lieu inconnu".to_owned());
            destination(
                c,
                &place,
                summary.and_then(|s| s.floor),
                [806, cy + 47, 692],
                if focus { WHITE } else { MUTED },
                false,
            );
            if let Some(t) = duration(Some(v)) {
                c.right(&t, 1736, cy + 47, 5, MUTED, 246);
            }
            h.hit([148, cy - 108, 1624, 216], Action::Choose(i));
        }
        h.actions(&[
            ("A", "Reprendre", Some(Action::Open)),
            ("B", "Retour", Some(Action::Back)),
        ]);
    }
}
