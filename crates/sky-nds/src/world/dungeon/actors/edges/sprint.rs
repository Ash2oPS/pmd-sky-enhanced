//! Resolve one presentation interval from the OAM and OBJ data latched
//! by the PPU. The live entity may have entered the next animation already.
use super::{Candidate, Fragment, Live, Pose, half, heap, point, texture, word};

pub(super) fn stride(delta: (i32, i32), scroll: (i32, i32)) -> bool {
    // An ally can be moving diagonally even when the camera travels
    // straight. Subtract the actual scroll on both axes before testing.
    if scroll.0.abs().max(scroll.1.abs()) == 2 {
        let step = |d: i32| matches!(d, -2 | 0 | 2);
        return step(delta.0 - scroll.0) && step(delta.1 - scroll.1);
    }
    sprint_axis(delta.0, scroll.0) && sprint_axis(delta.1, scroll.1)
}

fn sprint_axis(delta: i32, scroll: i32) -> bool {
    let d = delta.abs();
    if scroll.abs() == 26 {
        d <= 52 && d % 2 == 0 && (d % 24 <= 4 || d % 24 >= 20)
    } else {
        d <= 48 && d % 24 == 0
    }
}

pub(super) fn shifted(mut p: Fragment, dx: i32, dy: i32) -> Fragment {
    p.x += dx;
    p.y += dy;
    p.attributes[0] = (p.attributes[0] & !255) | (p.y as u16 & 255);
    p.attributes[1] = (p.attributes[1] & !511) | (p.x as u16 & 511);
    p
}

impl Live<'_> {
    // An idle or walking frame can offset the body relative to the
    // shadow. Confirm that relationship in the sprite's own animation.
    pub(super) fn offset(
        &self,
        c: &[u8],
        index: usize,
        delta: (i32, i32),
        ground: (i32, i32),
    ) -> Option<()> {
        let slot = usize::from(half(c, 0x70));
        let asset = heap(self.ram, word(self.sprites, 56 * slot + 0x30), 4)?;
        let data = heap(self.ram, word(asset, 0), 14)?;
        if half(data, 12) <= 7 {
            return None;
        }
        let groups = heap(self.ram, word(data, 8), 8 * 8)?;
        for group in [&groups[..8], &groups[7 * 8..]] {
            if half(group, 4) != 8 {
                continue;
            }
            let directions = heap(self.ram, word(group, 0), 32)?;
            for n in 0..8 {
                let from = word(directions, n * 4);
                for k in 0..16 {
                    let frame = heap(self.ram, from.checked_add(k * 12)?, 12)?;
                    if frame[0] == 0 {
                        break;
                    }
                    if usize::from(half(frame, 2)) == index
                        && point(frame, 4) == delta
                        && point(frame, 8) == ground
                    {
                        return Some(());
                    }
                }
            }
        }
        None
    }

    /// The caller checks the palette and the active WAN slot. Use the
    /// allocated tile to find exactly one object, then require both its
    /// pixels and shadow. Nothing here can introduce a non-submitted body.
    pub(super) fn sprint_pair(
        &self,
        actor: &Candidate<'_>,
        body: Fragment,
        shade: Fragment,
        scroll: (i32, i32),
        byte: &impl Fn(usize) -> u8,
    ) -> Option<(Fragment, Fragment)> {
        let c = actor.control;
        let mut rows = self
            .submitted
            .iter()
            .filter(|row| row[2] & 1023 == body.attributes[2] & 1023);
        let &[a, b, t] = rows.next()?;
        if rows.next().is_some() || t != body.attributes[2] || a & 0x1f00 != 0 || word(c, 0x24) != 0
        {
            return None;
        }
        let x = i32::from((b << 7) as i16 >> 7);
        let y = i32::from((a as u8).wrapping_add(64)) - 64;
        let bytes = word(c, 0x50).checked_sub(word(c, 0x54))?;
        if !(4..=512).contains(&bytes) || !bytes.is_multiple_of(4) {
            return None;
        }
        let mut pair = None;
        for index in 0..bytes as usize / 4 {
            let Some(pose) = actor.frame(self.ram, index) else {
                continue;
            };
            let p = pose.body;
            if p.attributes[0] & !255 != a & !255
                || p.attributes[1] & !511 != b & !511
                || x < 0
                || y < 0
                || x + pose.width > 256
                || y + pose.height > 192
            {
                continue;
            }
            let dx = x - p.x;
            let dy = y - p.y;
            if dx.abs() > 56 || dy.abs() > 56 || texture(self.ram, c, &pose, byte).is_none() {
                continue;
            }
            // Unwrap the actual shadow nearest its current anchor. No
            // position is extrapolated from the direction of motion.
            for &[sa, sb, st] in self.submitted {
                if sa & !255 != shade.attributes[0] & !255
                    || sb & !511 != 0
                    || st != shade.attributes[2]
                {
                    continue;
                }
                let sx = (i32::from(sb) - shade.x + 256).rem_euclid(512) - 256;
                let sy = (i32::from(sa) - shade.y + 128).rem_euclid(256) - 128;
                if !stride((sx, sy), scroll) {
                    continue;
                }
                let (ox, oy) = point(c, 0x20);
                let delta = (dx + ox - sx, dy + oy - sy);
                if delta != (0, 0) && self.offset(c, index, delta, (0, 0)).is_none() {
                    continue;
                }
                let shadow = shifted(shade, sx, sy);
                if self.submitted(shadow) != Some(true) {
                    return None;
                }
                let candidate = (shifted(p, dx, dy), shadow);
                if pair
                    .replace(candidate)
                    .is_some_and(|other| other != candidate)
                {
                    return None;
                }
            }
        }
        pair
    }

    // One tick before the new group reaches OAM, the last frame ID still
    // denotes the resident pixels. Require that the new group uses them
    // unchanged and that the actual old shadow agrees with the prior cell.
    pub(super) fn previous<'a>(
        &self,
        actor: &Candidate<'_>,
        ram: &'a [u8],
        shadow: Fragment,
        anchor: (i32, i32),
    ) -> Option<(Pose<'a>, Fragment)> {
        let c = actor.control;
        if word(c, 0) != 0x0231_8800
            || word(c, 0x20) != 0
            || word(c, 0x24) != 0
            || !self.queued(shadow)
        {
            return None;
        }
        let previous = half(c, 0x3c);
        if word(c, 0x4c).checked_sub(word(c, 0x48))? < 24 {
            return None;
        }
        let frame = heap(ram, word(c, 0x4c).checked_sub(24)?, 12)?;
        if frame[0] == 0 || half(frame, 2) != previous || word(frame, 4) != 0 || word(frame, 8) != 0
        {
            return None;
        }
        let mut pose = actor.frame(ram, usize::from(previous))?;
        if !self.queued(pose.body) || !pose.intersects() {
            return None;
        }
        let (sx, sy) = point(c, 0x1c);
        let (dx, dy) = (anchor.0 - sx, anchor.1 - sy);
        if dx.abs() > 48 || dy.abs() > 48 || dx % 24 != 0 || dy % 24 != 0 {
            return None;
        }
        pose.body = shifted(pose.body, dx, dy);
        let old = shifted(shadow, dx, dy);
        if pose.intersects() || self.submitted(old) != Some(true) {
            return None;
        }
        Some((pose, old))
    }
}
