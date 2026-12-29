//! Each bit is one world pixel. Opaque tiles need no ray work beyond
//! their rectangle. Only painted edges have mixed rows.
use super::{CELL, COLS, Crop, Grid, LINES, Pt, U};
use crate::video::{memory::Memory, presentation::relief::terrain::Contours};
use crate::world::dungeon::Dungeon;
use crate::world::dungeon::terrain::Sight;

impl Grid {
    // On a room change, progressively admit newly exposed pixels. A
    // closing veil, cut or warp must never retain the previous light.
    pub(super) fn update_sight(&mut self, next: Option<Sight>, elapsed: Option<u64>) {
        self.opening = match (self.sight, next, elapsed) {
            (Some(old), Some(new), Some(1)) if !old.same_region(new) => Some((old, 7)),
            (_, Some(_), Some(1)) => self
                .opening
                .and_then(|(old, n)| (n > 1).then_some((old, n - 1))),
            (_, Some(_), Some(0)) => self.opening,
            _ => None,
        };
        self.sight = next;
    }

    // Even a fully lit room inherits the opening edge for seven steps.
    pub(super) fn has_veil(&self) -> bool {
        self.opening.is_some() || self.sight.is_some_and(|s| !s.full())
    }

    pub(super) fn level(&self, p: Pt) -> u8 {
        let current = self.sight.map_or(255, |s| s.level(p.0, p.1));
        if let Some((old, n)) = self.opening {
            let rise = current.saturating_sub(old.level(p.0, p.1));
            current - ((u16::from(rise) * u16::from(n)) / 8) as u8
        } else {
            current
        }
    }
    pub(super) fn visible(&self, p: Pt) -> bool {
        self.level(p) != 0
    }
    pub(super) fn open(&self, p: Pt) -> bool {
        self.visible(p) && self.transmits(p)
    }
    fn transmits(&self, p: Pt) -> bool {
        let c = p.cell();
        self.free(c)
            || self.edge(c).is_some_and(|rows| {
                rows[p.1.rem_euclid(CELL) as usize] & (1 << p.0.rem_euclid(CELL)) != 0
            })
    }
    pub(super) fn edge(&self, Pt(x, y): Pt) -> Option<&[u32; 24]> {
        if x as usize >= COLS || y as usize >= LINES {
            return None;
        }
        Some(&self.edges[y as usize * COLS + x as usize])
    }

    // Same eight straight connections and reach as sky_relief's surface
    // classification. Never connect two isolated flecks of floor pigment.
    fn connected(&self, p: Pt) -> bool {
        for (dx, dy) in [
            (0, 1),
            (0, -1),
            (-1, 0),
            (1, 0),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            let mut q = p;
            for _ in 0..sky_relief::REACH {
                q = q.at(dx, dy);
                let c = q.cell();
                if self.free(c) {
                    return true;
                }
                if c.0 as usize >= COLS || c.1 as usize >= LINES {
                    break;
                }
                let rows = &self.candidates[c.1 as usize * COLS + c.0 as usize];
                if rows[q.1 as usize % 24] & (1 << (q.0 % CELL)) == 0 {
                    break;
                }
            }
        }
        false
    }

    pub(super) fn contours(&mut self, map: &Dungeon<'_>, memory: &Memory, io: &[u8], crop: Crop) {
        self.edges.fill([0; 24]);
        let Some(inks) = Contours::new(map, memory, io) else {
            return;
        };
        self.candidates.fill([0; 24]);
        // Include sources just outside the image and their immediate neighbours.
        let pad = U + CELL;
        let lo = crop.origin.at(-pad, -pad).cell();
        let hi = crop
            .origin
            .at(crop.stride as i32 + pad, crop.height as i32 + pad)
            .cell();
        let xs = lo.0.max(0)..=hi.0.min(COLS as i32 - 1);
        let ys = lo.1.max(0)..=hi.1.min(LINES as i32 - 1);
        for y in ys.clone() {
            for x in xs.clone() {
                let c = Pt(x, y);
                if !self.free(c)
                    && (-1..=1).any(|j| (-1..=1).any(|i| self.free(c.at(i, j))))
                    && let Some(rows) = inks.edge(map, x * CELL, y * CELL)
                {
                    self.candidates[y as usize * COLS + x as usize] = rows;
                }
            }
        }
        for y in ys {
            for x in xs.clone() {
                let index = y as usize * COLS + x as usize;
                for (j, mut bits) in self.candidates[index].into_iter().enumerate() {
                    while bits != 0 {
                        let i = bits.trailing_zeros();
                        if self.connected(Pt(x * CELL + i as i32, y * CELL + j as i32)) {
                            self.edges[index][j] |= 1 << i;
                        }
                        bits &= bits - 1;
                    }
                }
            }
        }
    }
}
