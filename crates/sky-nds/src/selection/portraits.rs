//! A single delayed expression, shared by both players. Prepare only the
//! highlighted strip, so changing a face requires neither a guest step nor
//! another pass over the catalogue, cartridge or full panels.
use super::{
    HEIGHT, Machine, TOP_WIDTH,
    art::Font,
    paint::{Canvas, SELECTED},
};
use crate::summary::{self, Summary};

#[derive(Clone, Copy)]
pub(super) struct Source<'a> {
    pub machine: &'a Machine,
    pub extra: Option<&'a dyn super::PartyArt>,
}

impl Source<'_> {
    fn load(self, kind: u16, smile: bool, out: &mut [u32]) -> (bool, bool) {
        if self.machine.uses_portrait_standin(kind)
            && let Some(art) = self.extra
        {
            if smile && art.portrait(kind, 1, out) {
                return (true, true);
            }
            if art.portrait(kind, 0, out) {
                return (true, false);
            }
        }
        let smiling = smile && self.machine.portrait(kind, 1, out);
        (smiling || self.machine.portrait(kind, 0, out), smiling)
    }
}

/// The partner selector waits 33 guest frames before showing Happy (1).
pub const SMILE_DELAY_MS: u32 = ((33 * crate::FRAME_CYCLES as u64 * 1000
    + crate::pacing::BUS_HZ / 2)
    / crate::pacing::BUS_HZ) as u32;
/// Four 120-pixel faces separated by 18 pixels, plus six pixels of rim.
/// A pair of larger faces occupies fewer pixels.
pub const SMILE_WORDS: usize = (4 * 120 + 3 * 18 + 12) * (120 + 12);

/// Opaque ARGB at native primary-panel scale, ready to blit exactly once.
pub struct Smile<'a> {
    pub revision: u64,
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
    pub pixels: &'a [u32],
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Row {
    slot: u64,
    kinds: [u16; 4],
    count: i32,
    scale: i32,
    step: i32,
    left: i32,
    top: i32,
}

impl Row {
    pub fn new(
        machine: &Machine,
        summary: Option<&Summary>,
        slot: u64,
        x: i32,
        cy: i32,
        wide: bool,
    ) -> Self {
        let mut kinds = [0; 4];
        let mut n = 0;
        if let Some(summary) = summary {
            for member in summary::party(machine, summary).into_iter().flatten() {
                kinds[n] = member.kind;
                n += 1;
            }
        }
        let count = n.max(1) as i32;
        let (scale, space, gap) = if wide || count > 2 {
            (3, 536, 18)
        } else {
            (4, 340, 20)
        };
        let step = scale * 40 + gap;
        let left = x + (space - count * step + gap) / 2;
        Self {
            slot,
            kinds,
            count,
            scale,
            step,
            left,
            top: cy - 20 * scale,
        }
    }

    pub fn draw(&self, source: Source<'_>, c: &mut Canvas<'_>, focus: bool) {
        self.paint(source, c, self.left, self.top, focus, false);
    }

    fn paint(
        &self,
        source: Source<'_>,
        c: &mut Canvas<'_>,
        left: i32,
        top: i32,
        focus: bool,
        smile: bool,
    ) -> bool {
        let mut pixels = [0; 1600];
        let mut changed = false;
        for i in 0..self.count {
            let kind = self.kinds[i as usize];
            let (loaded, smiling) = source.load(kind, smile, &mut pixels);
            changed |= smiling;
            c.portrait(
                loaded.then_some(&pixels),
                left + i * self.step,
                top + 20 * self.scale,
                self.scale,
                focus,
            );
        }
        changed
    }

    fn size(&self) -> (usize, usize) {
        let width = (self.count - 1) * self.step + 40 * self.scale + 12;
        (width as usize, (40 * self.scale + 12) as usize)
    }
}

#[derive(Default)]
pub(super) struct Cache {
    revision: u64,
    row: Option<Row>,
    pixels: Vec<u32>,
}

impl Cache {
    pub fn reset(&mut self) {
        self.row = None;
        self.pixels.clear();
    }

    pub fn prepare(&mut self, source: Source<'_>, font: &Font, row: Option<Row>) {
        if self.row == row {
            return;
        }
        self.reset();
        let Some(row) = row else { return };
        let (w, h) = row.size();
        if row.left < 6
            || row.top < 6
            || row.left as usize - 6 + w > TOP_WIDTH
            || row.top as usize - 6 + h > HEIGHT
            || w * h > SMILE_WORDS
        {
            return;
        }
        self.row = Some(row);
        self.revision = self.revision.wrapping_add(1).max(1);
        self.pixels.resize(w * h, 0xff000000 | SELECTED);
        let mut c = Canvas::new(&mut self.pixels, w, font);
        if !row.paint(source, &mut c, 6, 6, true, true) {
            self.pixels.clear();
        }
    }

    pub fn smile(&self) -> Option<Smile<'_>> {
        let row = self.row?;
        if self.pixels.is_empty() {
            return None;
        }
        let (width, height) = row.size();
        Some(Smile {
            revision: self.revision,
            x: row.left as usize - 6,
            y: row.top as usize - 6,
            width,
            height,
            pixels: &self.pixels,
        })
    }
}
