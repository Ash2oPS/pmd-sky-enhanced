//! An observed two-object pose has a 16 × 32 core and an 8 × 32 side.
//! Only group complete, adjacent native commands. Never extend this format.
use super::{
    Candidate, Fragment, Live, Pose, half, heap, point,
    sprint::{shifted, stride},
    texture, word,
};

impl<'a> Live<'a> {
    pub(super) fn side(
        &self,
        actor: &Candidate<'_>,
        index: usize,
        first: &Pose<'_>,
    ) -> Option<Pose<'a>> {
        let c = actor.control;
        let table = heap(self.ram, word(c, 0x54), 4 * (index + 1))?;
        let data = heap(self.ram, word(table, 4 * index), 20)?;
        let frame = &data[10..];
        let flip = half(data, 6) & 0x1000;
        let dx = if flip == 0 { 16 } else { -8 };
        if !first.split()
            || half(data, 4) & 0xff00 != 0x8100
            || half(data, 6) & !511 != 0x8000 | flip
            || half(data, 8) != 0x0c00
            || half(frame, 0) != half(data, 0).checked_add(1)?
            || half(frame, 4) != half(data, 4)
            || half(frame, 6) & !511 != 0x4800 | flip
            || i32::from(half(frame, 6) & 511) - i32::from(half(data, 6) & 511) != dx
            || half(frame, 8) != 0x0c02
        {
            return None;
        }
        let mut body = shifted(first.body, dx, 0);
        // Wide allocations start on an even tile, leaving bit 5 free.
        body.identity |= 1 << 5;
        body.attributes[1] = (body.attributes[1] & !0xc000) | 0x4000;
        body.attributes[2] += 4;
        Some(Pose {
            body,
            frame,
            width: 8,
            height: 32,
        })
    }

    pub(super) fn split(
        &self,
        actor: &Candidate<'_>,
        shade: Fragment,
        scroll: (i32, i32),
        byte: &impl Fn(usize) -> u8,
    ) -> Option<(Fragment, Fragment, Fragment)> {
        let c = actor.control;
        let tile = half(c, 0x32);
        if tile > 1018 || tile & 1 != 0 || c[0x41] & 16 == 0 || !actor.discovered {
            return None;
        }
        let mut rows = self
            .submitted
            .iter()
            .enumerate()
            .filter(|(_, r)| matches!(r[2] & 1023, n if n==tile || n==tile+4));
        let (i, &[a, b, t]) = rows.next()?;
        let (j, &side) = rows.next()?;
        if j != i + 1
            || rows.next().is_some()
            || a & !255 != 0xa000
            || t & 1023 != tile
            || side[2] != t + 4
        {
            return None;
        }
        let x = i32::from(b & 511);
        let y = i32::from(a & 255);
        if x + 16 > 256 || y + 32 > 192 {
            return None;
        }
        let bytes = word(c, 0x50).checked_sub(word(c, 0x54))?;
        if !(4..=512).contains(&bytes) || !bytes.is_multiple_of(4) {
            return None;
        }
        let mut resolved = None;
        for index in 0..bytes as usize / 4 {
            let Some(first) = actor.first_part(self.ram, index) else {
                continue;
            };
            if !first.split() {
                continue;
            }
            let dx = x - first.body.x;
            let dy = y - first.body.y;
            let body = shifted(first.body, dx, dy);
            if body.attributes != [a, b, t] || dx.abs() > 56 || dy.abs() > 56 {
                continue;
            }
            let Some(extra) = self.side(actor, index, &first) else {
                continue;
            };
            let strip = shifted(extra.body, dx, dy);
            if strip.attributes != side
                || strip.x < 0
                || strip.x + 8 > 256
                || self.graphics(actor, &extra, 0).is_none()
                || texture(self.ram, c, &first, byte).is_none()
                || texture(self.ram, c, &extra, byte).is_none()
            {
                continue;
            }
            let (ox, oy) = point(c, 0x20);
            let (gx, gy) = point(c, 0x24);
            for &[sa, sb, st] in &self.submitted[j + 1..] {
                if sa & !255 != 0x2000 || sb > 248 || sa & 255 > 184 || st != shade.attributes[2] {
                    continue;
                }
                let sx = i32::from(sb) - shade.x;
                let sy = i32::from(sa & 255) - shade.y;
                let (mx, my) = if scroll == (0, 0) {
                    if [dx, dy, sx, sy].iter().any(|d| d.abs() > 3) {
                        continue;
                    }
                    (0, 0)
                } else {
                    if !stride(sx, scroll.0) || !stride(sy, scroll.1) {
                        continue;
                    }
                    (sx, sy)
                };
                if self
                    .offset(
                        c,
                        index,
                        (ox + dx - mx, oy + dy - my),
                        (gx + sx - mx, gy + sy - my),
                    )
                    .is_none()
                {
                    continue;
                }
                let shadow = shifted(shade, sx, sy);
                if self.submitted(shadow) != Some(true) {
                    return None;
                }
                let triple = (body, shadow, strip);
                if resolved.replace(triple).is_some_and(|old| old != triple) {
                    return None;
                }
            }
        }
        resolved
    }
}
