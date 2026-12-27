//! An impact on the first running tick can change both controllers and
//! the number of queued objects before the previous footsteps leave OAM.
use super::super::super::{CAMERA, CELLS, GRAPHICS, Live, cell, heap};
use super::super::{
    Dungeon, ENTITIES, ENTITY_SIZE, Fragment, Group, Sequence, Subject, half, point, shifted, word,
};

pub(super) fn residual((x, y): (i32, i32)) -> bool {
    matches!(x, -2 | 0 | 2) && matches!(y, -2 | 0 | 2)
}

// The four reservations are a 16 by 16 impact centred on one point.
// They prove a change of list only. They never supply pixels.
fn queued_impact(rows: &[u8]) -> bool {
    let x = half(rows, 2) & 511;
    let y = half(rows, 0) & 255;
    (8..=248).contains(&x)
        && (8..=184).contains(&y)
        && (0u16..4).all(|n| {
            let at = usize::from(n) * 8;
            let px = x - 8 * (n & 1);
            let py = y - 8 * (n >> 1);
            half(rows, at) == 0x2000 | py
                && half(rows, at + 2) == ((3 - n) << 12) | px
                && half(rows, at + 4) == 0x0e00
        })
}

impl Dungeon<'_> {
    /// The last two pixels of a previous step are independent on each
    /// axis. Test them against this member's previous cell, never against
    /// a different actor's direction or the camera alone.
    pub(super) fn prior_anchor(&self, source: &Subject<'_>) -> Option<(i32, i32)> {
        let d = self.scene.data;
        let old = point(d, CAMERA + 4);
        let now = point(d, CAMERA + 8);
        let (x, y) = self.scene.focus;
        let step = (x - old.0, y - old.1);
        let c = source.actor.control;
        let i = usize::from(source.member?);
        if !self.pending_scroll()
            || !self.sprinting()
            || source.leader
            || !source.actor.discovered
            || source.size != 1
            || d[CAMERA + 0x20] != 3
            || d[CAMERA + 0x2f] != 1
            || d[CAMERA + 0x35] != 0
            || d[CAMERA + 0x24] != 1
            || d[CAMERA + 0x23] != 0
            || point(d, CAMERA + 12) != self.origin
            || now != (24 * x - 116, 24 * y - 92)
            || cell(old).is_none()
            || step.0.abs() + step.1.abs() != 1
            || (now.0 - self.origin.0, now.1 - self.origin.1) != (26 * step.0, 26 * step.1)
            || word(c, 0) != 0x0231_8000
            || half(c, 0x3a) != half(c, 0x3c)
            || !self.grounded(i)
            || !self.exclusive_units(&source.actor, 8)
        {
            return None;
        }
        let at = ENTITIES + i * ENTITY_SIZE;
        let previous = point(d, at + 8);
        let dest = point(d, at + 4);
        let known = |n| half(d, CELLS + 20 * n + 2) == 3;
        let delta = match source.animation {
            6 => (-2 * step.0, -2 * step.1),
            7 => (0, 0),
            _ => return None,
        };
        if !known(cell(previous)?)
            || !known(cell(dest)?)
            || (dest.0 - previous.0, dest.1 - previous.1) != step
            || word(d, at + 12) != ((24 * dest.0 + 12) << 8) as u32
            || word(d, at + 16) != ((24 * dest.1 + 16) << 8) as u32
            || word(d, at + 20) != word(d, at + 12)
            || word(d, at + 24) != word(d, at + 16)
            || point(c, 0x20) != delta
            || point(c, 0x24) != delta
            || Sequence::read(self.ram, source.header, source.animation, source.direction)?
                .clock(c)?
                != (0, 0)
        {
            return None;
        }
        // Footing can also be requested without motion history. The queue
        // witness must therefore still be present on that path.
        let control = heap(self.ram, word(self.ram, GRAPHICS), 0x68)?;
        if !(6..112).contains(&word(control, 0x40))
            || !queued_impact(heap(self.ram, word(control, 0x3c), 32)?)
        {
            return None;
        }
        let world = (24 * previous.0 + 12, 24 * previous.1 + 16);
        self.known(world.0, world.1 - 1)
            .then_some((world.0 - self.origin.0, world.1 - self.origin.1))
    }

    pub(in super::super::super) fn run_before_hit(
        &self,
        live: &Live<'_>,
        body: Fragment,
        ground: Fragment,
        byte: &impl Fn(usize) -> u8,
    ) -> Option<(Fragment, Fragment)> {
        if live.grouped.len() != (live.submitted.len() + 4) * 8
            || body.attributes[0] & 0xff00 != 0x2000
            || body.attributes[1] & 0xe000 != 0x8000
            || !live.queued(body)
            || !live.queued(ground)
        {
            return None;
        }
        let source = Subject::read(self, body)?;
        let (x, y) = self.prior_anchor(&source)?;
        let row = live.submitted.iter().find(|r| r[2] == body.attributes[2])?;
        if row[0] & 0xff00 != 0x2000 || row[1] & 0xe000 != 0x8000 {
            return None;
        }
        let body = Fragment {
            attributes: *row,
            x: i32::from(row[1] & 511),
            y: i32::from(row[0] & 255),
            ..body
        };
        let mut disks = live.submitted.iter().filter_map(|row| {
            let px = i32::from(row[1] & 511);
            let py = i32::from(row[0] & 255);
            let disk = shifted(ground, px - ground.x, py - ground.y);
            (disk.attributes == *row && residual((px + 8 - x, py + 4 - y))).then_some(disk)
        });
        let ground = disks.next()?;
        let pair = Group {
            body,
            ground,
            strip: None,
        };
        if disks.next().is_some() || !self.native_pair(&source, pair, (32, 32), live) {
            return None;
        }
        self.verified_footing(pair, &source, byte)?;
        Some((body, ground))
    }
}
