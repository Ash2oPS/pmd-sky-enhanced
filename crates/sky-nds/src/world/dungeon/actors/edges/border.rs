//! Recover only groups still present in the two matching object lists.
//! A clipped command has wrapped hardware coordinates but no missing pixels
//! in its own texture. Never fill in a missing command by extrapolation.
use super::{
    CELLS, Candidate, Dungeon, Fragment, Live, Queue, SHADOW_TILE, colors, half, sprint::shifted,
};

fn exterior(p: Fragment, w: i32, h: i32) -> bool {
    p.x < 0 || p.y < 0 || p.x + w > 256 || p.y + h > 192
}

// The signed control disambiguates top from bottom and left from right.
// Three pixels bound the observed displacement in the current display
// interval. The sequence reader must then prove the *exact* displacement.
fn align(part: Fragment, row: [u16; 3]) -> Option<Fragment> {
    let dx = (i32::from(row[1] & 511) - part.x + 256).rem_euclid(512) - 256;
    let dy = (i32::from(row[0] & 255) - part.y + 128).rem_euclid(256) - 128;
    let actual = shifted(part, dx, dy);
    (dx.abs() <= 3
        && dy.abs() <= 3
        && (-64..=288).contains(&actual.x)
        && (-64..=224).contains(&actual.y)
        && actual.attributes == row)
        .then_some(actual)
}

impl Dungeon<'_> {
    pub(super) fn border_group(
        &self,
        live: &Live<'_>,
        actor: &Candidate<'_>,
        shade: Fragment,
        byte: &impl Fn(usize) -> u8,
        color: &impl Fn(bool, usize) -> u16,
    ) -> Option<(Fragment, Fragment, Option<Fragment>)> {
        if live.queue != Queue::Normal
            || self.sprinting()
            || self.scene.targeting()
            || !actor.discovered
        {
            return None;
        }
        // A visible native command is insufficient in a dark hallway. The
        // actor and the displayed foot must both be on a discovered, unshaded
        // cell. On a dark floor, require the camera's lit room as well.
        let lit = |x, y| {
            self.index(x, y).is_some_and(|n| {
                let tile = CELLS + 20 * n;
                half(self.scene.data, tile + 2) == 3
                    && self.known(x, y)
                    && (self.scene.lit
                        || (self.scene.room < 32 && self.scene.data[tile + 7] == self.scene.room))
                    && matches!(self.extension(x, y), Some((_, false)))
            })
        };
        if !lit(actor.actor.x, actor.actor.y - 1) {
            return None;
        }
        let c = actor.control;
        let index = usize::from(half(c, 0x3c));
        let p = actor.first_part(self.ram, index)?;
        let tile = half(c, 0x32);
        let wide = c[0x41] & 16 != 0;
        let landscape = (p.width, p.height) == (32, 16) && wide && !p.split();
        if !(matches!((p.width, p.height), (16 | 32, 32)) || landscape)
            || p.body.attributes[0] & 0x1f00 != 0
            || (p.split()
                && (!wide || tile & 1 != 0 || shade.attributes[2] & 1023 != SHADOW_TILE + 4))
        {
            return None;
        }
        let units = if p.split() {
            6
        } else {
            (p.width * p.height) as usize / if wide { 128 } else { 256 }
        };
        if !self.exclusive_units(actor, units) {
            return None;
        }
        let mut rows = live.submitted.iter().enumerate().filter(|(_, row)| {
            let at = usize::from(row[2] & 1023);
            (usize::from(tile)..usize::from(tile) + units).contains(&at)
        });
        let (first, &row) = rows.next()?;
        let body = align(p.body, row)?;
        let strip = if p.split() {
            let second = live.side(actor, index, &p)?;
            let side = shifted(second.body, body.x - p.body.x, body.y - p.body.y);
            if rows.next() != Some((first + 1, &side.attributes)) {
                return None;
            }
            Some(side)
        } else {
            None
        };
        if rows.next().is_some() {
            return None;
        }
        let disk = if shade.attributes[0] & 0x4000 == 0 {
            8
        } else {
            16
        };
        let start = first + 1 + usize::from(strip.is_some());
        let mut found = None;
        for &row in &live.submitted[start..] {
            let Some(ground) = align(shade, row) else {
                continue;
            };
            if !exterior(body, p.width, p.height)
                && !exterior(ground, disk, 8)
                && !strip.is_some_and(|s| exterior(s, 8, 32))
            {
                continue;
            }
            if let Some(step) = self.motion(body, ground, strip, byte)
                && wide == (step.member.is_some() && !matches!(step.animation, 1 | 4))
                && (!landscape || matches!(step.animation, 0 | 7))
                && lit(self.origin.0 + step.x, self.origin.1 + step.y - 1)
            {
                if live.submitted(ground) != Some(true) || found.is_some() {
                    return None;
                }
                found = Some((body, ground, strip));
            }
        }
        let group = found?;
        colors(self.ram, c, color)?;
        Some(group)
    }
}
