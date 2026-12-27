//! A bounded exact parse. Paths with distinct advances, codes or baselines
//! are counted up to two, even when they become indistinguishable later.
use super::{EM, EMPTY, Glyph, Letters, Report, WIDTH, bucket, half};

pub(super) struct Band {
    first: i32,
    last: i32,
    bits: [u16; WIDTH],
    colors: [u8; WIDTH],
}

impl Default for Band {
    fn default() -> Self {
        Self {
            first: -1,
            last: -1,
            bits: [0; WIDTH],
            colors: [0; WIDTH],
        }
    }
}

impl Band {
    pub(super) fn ends_before(&self, y: i32) -> bool {
        // A dot or accent can leave blank rows within the 12-pixel cell.
        self.last >= 0 && (y - self.last > 3 || (y - self.last > 1 && y - self.first >= EM as i32))
    }

    pub(super) fn extend(&mut self, y: i32) -> Option<()> {
        if self.first < 0 {
            self.first = y;
        }
        self.last = y;
        (y - self.first < EM as i32).then_some(())
    }

    pub(super) fn add(&mut self, x: usize, color: u8) -> Option<()> {
        if self.bits[x] != 0 && self.colors[x] != color {
            return None;
        }
        self.bits[x] |= 1 << (self.last - self.first);
        self.colors[x] = color;
        Some(())
    }

    fn next(&self, mut pen: usize, width: usize) -> usize {
        while pen < width && self.bits[pen] == 0 {
            pen += 1;
        }
        pen
    }

    fn separated(&self, first: usize) -> bool {
        first >= 6 && self.bits[first - 6..first].iter().all(|&bits| bits == 0)
    }
}

#[derive(Clone, Copy, Default)]
struct Path {
    previous: u16,
    id: u8,
    ways: u8,
}

impl Letters<'_> {
    pub(super) fn finish(
        &self,
        band: &Band,
        [left, top, width, _]: [i32; 4],
        out: &mut [Glyph],
        report: &mut Report,
    ) -> Option<()> {
        if band.first < 0 {
            return Some(());
        }
        let width = width as usize;
        let mut found = false;
        let shift_max = (EM as i32 - 1 - (band.last - band.first)).min(band.first);
        for shift in 0..=shift_max {
            let mut paths = [Path::default(); WIDTH + 1];
            paths[0].ways = 1;
            let mut end = None;
            for pen in 0..=width {
                let ways = paths[pen].ways;
                if ways == 0 {
                    continue;
                }
                let first = band.next(pen, width);
                if first == width {
                    if ways != 1 || end.is_some() || found {
                        return None;
                    }
                    end = Some(pen);
                    continue;
                }
                let separate = pen == 0 || band.separated(first);
                let initial = band.bits[first] << shift;
                let mut id = self.buckets[bucket(initial)];
                while id != EMPTY {
                    let i = usize::from(id);
                    let shape = &self.shapes[i];
                    let left_pad = usize::from(shape.left);
                    id = shape.next;
                    if left_pad > first - pen || shape.columns[left_pad] != initial {
                        continue;
                    }
                    let origin = first - left_pad;
                    // Large gaps may be independent, positioned columns.
                    // Ordinary spaces have a four-pixel advance in this font.
                    if !separate && !(origin - pen).is_multiple_of(4) {
                        continue;
                    }
                    let advance = usize::from(self.records[i][2]);
                    let next = origin + advance;
                    if next > width {
                        continue;
                    }
                    let color = band.colors[first];
                    let matched = (left_pad..advance).all(|dx| {
                        let x = origin + dx;
                        let bits = band.bits[x];
                        (bits == 0 || band.colors[x] == color) && bits << shift == shape.columns[dx]
                    });
                    if matched {
                        let to = &mut paths[next];
                        to.previous = pen as u16;
                        to.id = i as u8;
                        to.ways = (to.ways + ways).min(2);
                    }
                }
            }

            let Some(mut pos) = end else {
                continue;
            };
            // Walk the sole successful path backwards. Reject a second
            // successful vertical alignment instead of picking one.
            found = true;
            let begin = report.count;
            let mut run = if begin == 0 {
                0
            } else {
                out[begin - 1].run + 1
            };
            while pos > 0 {
                let path = paths[pos];
                let i = usize::from(path.id);
                let record = &self.records[i];
                let advance = record[2];
                let origin = pos - usize::from(advance);
                let first = origin + usize::from(self.shapes[i].left);
                let glyph = Glyph {
                    code: half(record, 0),
                    x: left + origin as i32,
                    y: top + band.first - shift,
                    advance,
                    color: band.colors[first],
                    run: u16::from(band.separated(first)),
                };
                glyph.character()?;
                *out.get_mut(report.count)? = glyph;
                report.count += 1;
                pos = usize::from(path.previous);
            }
            let row = &mut out[begin..report.count];
            row.reverse();
            for (i, glyph) in row.iter_mut().enumerate() {
                if i != 0 {
                    run += glyph.run;
                }
                glyph.run = run;
            }
        }
        report.lines += 1;
        found.then_some(())
    }
}
