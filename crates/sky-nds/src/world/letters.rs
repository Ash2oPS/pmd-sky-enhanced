//! Exact C2SP text-mask reader for regular window contents (EXP-0040).
//! Reads only the live font and the caller's visible palette indices. No
//! string cache, game text, image, or derived font is retained across frames.
#![forbid(unsafe_code)]

#[path = "letters/line.rs"]
mod line;

#[cfg(test)]
#[path = "letters/tests.rs"]
mod tests;

use line::Band;

const FONT: usize = 0x002a_839c;
const ENTRIES: usize = 0x002a_8394;
const LANGUAGE: usize = 0x000b_05a8;
const COUNT: usize = 231;
const RECORD: usize = 28;
const WIDTH: usize = 256;
const HEIGHT: usize = 192;
const EM: usize = 12;
const SHADOW: u8 = 19;
const EMPTY: u8 = u8::MAX;

/// One visible character. Coordinates are absolute DS pixels, before applying
/// the glyph's own side bearing. Blanks are preserved as gaps, never invented.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Glyph {
    pub(crate) code: u16,
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) advance: u8,
    pub(crate) color: u8,
    pub(crate) run: u16,
}

impl Glyph {
    /// Only single Unicode scalars with a known correspondence. The French
    /// code page differs from Windows-1252, including its ordinal suffixes.
    pub(crate) fn character(&self) -> Option<char> {
        Some(match self.code {
            0xbd => '♂',
            0xbe => '♀',
            0x20..=0x7e | 0xa1..=0xac | 0xae..=0xff => char::from_u32(self.code.into())?,
            0x8c => 'Œ',
            0x8d => 'ᵉ',
            0x91 => '‘',
            0x92 => '’',
            0x93 => '“',
            0x94 => '”',
            0x9c => 'œ',
            0x9f => 'Ÿ',
            0x8160 => '~',
            0x81a8 => '→',
            0x81a9 => '←',
            0x81aa => '↑',
            0x81ab => '↓',
            0x81f4 => '♪',
            _ => return None,
        })
    }
}

/// All counts refer to the current rectangle. Ink includes the exact shadow.
/// Decorations (icons, separators) remain the responsibility of the caller.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(crate) struct Report {
    pub(crate) count: usize,
    pub(crate) lines: usize,
    pub(crate) ink: usize,
    pub(crate) decorations: usize,
}

#[derive(Clone, Copy, Default)]
struct Shape {
    // One bit per source row. Columns beyond the advance are always zero.
    columns: [u16; EM],
    left: u8,
    next: u8,
}

pub(crate) struct Letters<'a> {
    records: &'a [[u8; RECORD]],
    shapes: [Shape; COUNT],
    buckets: [u8; 256],
}

fn half(data: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([data[at], data[at + 1]])
}

fn word(data: &[u8], at: usize) -> u32 {
    u32::from(half(data, at)) | (u32::from(half(data, at + 2)) << 16)
}

fn bucket(bits: u16) -> usize {
    usize::from((bits ^ (bits >> 5)) as u8)
}

fn foreground(c: u8) -> bool {
    matches!(c, 23..=25 | 27..=30 | 32..=35 | 38 | 41 | 45)
}

fn icon(c: u8) -> bool {
    matches!(c, 129..=135 | 140..=141 | 238..=245)
}

impl<'a> Letters<'a> {
    /// Validate both links to the resident proportional font before indexing
    /// it. The language byte is an empirical guard for this French profile.
    pub(crate) fn read(ram: &'a [u8]) -> Option<Self> {
        let ram = ram.get(..0x40_0000)?;
        let pointer = word(ram, FONT);
        if ram[LANGUAGE] != 1
            || !(0x0209_0000..0x022d_cb80).contains(&pointer)
            || pointer & 3 != 0
            || word(ram, ENTRIES) != pointer + 4
        {
            return None;
        }
        let start = (pointer - 0x0200_0000) as usize;
        let font = ram[..0x002d_cb80].get(start..start + 4 + RECORD * COUNT)?;
        Self::from_file(font)
    }

    pub(crate) fn from_file(font: &'a [u8]) -> Option<Self> {
        if font.len() != 4 + RECORD * COUNT {
            return None;
        }
        if word(font, 0) != COUNT as u32 {
            return None;
        }
        let records = font[4..].as_chunks::<RECORD>().0;
        let mut shapes = [Shape::default(); COUNT];
        let mut buckets = [EMPTY; 256];
        let mut previous = 0;
        for (i, glyph) in records.iter().enumerate() {
            let code = half(glyph, 0);
            let advance = glyph[2];
            if (i < 224 && usize::from(code) != i + 32)
                || (i >= 224 && (code >> 8 != 0x81 || code <= previous))
                || !(2..=EM as u8).contains(&advance)
                || glyph[3] != 2
            {
                return None;
            }
            previous = code;
            let shape = &mut shapes[i];
            let mut used = 0;
            for y in 0..EM {
                let mut row = half(glyph, 4 + 2 * y);
                if row >> advance != 0 {
                    return None;
                }
                used |= row;
                while row != 0 {
                    shape.columns[row.trailing_zeros() as usize] |= 1 << y;
                    row &= row - 1;
                }
            }
            if code == 32 && (used != 0 || advance != 4) {
                return None;
            }
            if used != 0 {
                shape.left = used.trailing_zeros() as u8;
                let slot = bucket(shape.columns[usize::from(shape.left)]);
                shape.next = buckets[slot];
                buckets[slot] = i as u8;
            }
        }
        Some(Self {
            records,
            shapes,
            buckets,
        })
    }

    /// One advance and twelve bit masks per resident single-byte glyph.
    /// No guest storage or pointer is exposed to the presentation.
    pub(crate) fn rows(&self, out: &mut [u16; 224 * 13]) {
        for (src, dst) in self.records.iter().zip(out.as_chunks_mut::<13>().0) {
            dst[0] = u16::from(src[2]);
            for (y, bits) in dst[1..].iter_mut().enumerate() {
                *bits = half(src, 4 + y * 2);
            }
        }
    }

    /// The caller must attest the window, its active plane and tile ownership.
    /// Input is [x, y, width, height], all in native pixels. Read each index at
    /// most once. Consume only out[..report.count] and only after success.
    pub(crate) fn decode(
        &self,
        content: [i32; 4],
        pixel: impl FnMut(i32, i32) -> u8,
        out: &mut [Glyph],
    ) -> Option<Report> {
        let mut report = Report::default();
        if self.scan(content, pixel, out, &mut report).is_none() {
            out[..report.count].fill(Glyph::default());
            return None;
        }
        (report.count > 0).then_some(report)
    }

    fn scan(
        &self,
        content: [i32; 4],
        mut pixel: impl FnMut(i32, i32) -> u8,
        out: &mut [Glyph],
        report: &mut Report,
    ) -> Option<()> {
        let [x, y, width, height] = content;
        if x < 0
            || y < 0
            || width <= 0
            || height <= 0
            || width > WIDTH as i32 - x
            || height > HEIGHT as i32 - y
        {
            return None;
        }
        let width = width as usize;
        let mut band = Band::default();
        let mut last = [false; WIDTH];
        let mut rows = [[0u8; WIDTH]; 2];
        let [mut current, mut previous] = rows.each_mut();
        let mut check_below = false;
        let mut separator = None;
        let mut expect_shadow = false;
        for j in 0..height {
            std::mem::swap(&mut current, &mut previous);
            let row = &mut current[..width];
            let mut occupied = 0u8;
            for (i, c) in row.iter_mut().enumerate() {
                *c = pixel(x + i as i32, y + j);
                occupied |= *c;
            }
            if check_below {
                if row
                    .iter()
                    .enumerate()
                    .any(|(i, &c)| previous[i] == 153 && !icon(c))
                {
                    return None;
                }
                check_below = false;
            }
            if occupied == 0 {
                if expect_shadow || separator.is_some() {
                    return None;
                }
                continue;
            }
            if let Some((from, end)) = separator.take() {
                if row
                    .iter()
                    .enumerate()
                    .any(|(i, &c)| c != if (from..end).contains(&i) { SHADOW } else { 0 })
                {
                    return None;
                }
                report.decorations += end - from;
                continue;
            }
            if let Some((from, end)) = separator_line(row) {
                if expect_shadow {
                    return None;
                }
                separator = Some((from, end));
                report.decorations += end - from;
                continue;
            }
            let mut left = false;
            let mut started = false;
            for (i, &color) in row.iter().enumerate() {
                let above = last[i];
                let lit = foreground(color);
                if lit {
                    if !started {
                        if band.ends_before(j) {
                            self.finish(&band, content, out, report)?;
                            band = Band::default();
                        }
                        band.extend(j)?;
                        started = true;
                    }
                    band.add(i, color)?;
                    report.ink += 1;
                } else if left || above {
                    if color != SHADOW {
                        return None;
                    }
                    report.ink += 1;
                } else if color != 0 {
                    // Unknown low indices could be part of a different text
                    // mode. Keep only the independent icon ranges observed.
                    if color == 153 {
                        // This detail was observed only inside an icon. Require
                        // all four orthogonal neighbors, including the next row.
                        if i == 0
                            || i + 1 == width
                            || !icon(row[i - 1])
                            || !icon(row[i + 1])
                            || !icon(previous[i])
                        {
                            return None;
                        }
                        check_below = true;
                    } else if !icon(color) {
                        return None;
                    }
                    report.decorations += 1;
                }
                last[i] = lit;
                left = lit;
            }
            if left {
                return None;
            }
            expect_shadow = started;
        }
        if separator.is_some() || expect_shadow || check_below {
            return None;
        }
        self.finish(&band, content, out, report)
    }
}

fn separator_line(row: &[u8]) -> Option<(usize, usize)> {
    if row.len() < 32 || row[row.len() / 2] != 23 {
        return None;
    }
    let from = row.iter().position(|&n| n != 0)?;
    let end = row.iter().rposition(|&n| n != 0)? + 1;
    ((end - from) * 4 >= row.len() * 3 && row[from..end].iter().all(|&n| n == 23))
        .then_some((from, end))
}
