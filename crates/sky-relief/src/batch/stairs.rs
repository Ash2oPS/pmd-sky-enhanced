//! The original stair painting is a side view. Each tread is four native
//! pixels wide. Fold it along the five painted nosings, keeping the opening,
//! stone and glints in the active palette. Coordinates are map pixels.
use super::{Batch, CARDS, HEADER, HEIGHT, LEFT, LIMIT, QUAD, START, STRIDE, TINT, TOP, WIDTH};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Down,
    Up,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stairs {
    pub origin: (i32, i32),
    pub direction: Direction,
}

// The stair origin occupies the slot next to the foliage and sky swatches.
const FOOT: usize = HEADER + TINT * STRIDE + 445;
const RESERVE: usize = 24;

impl Batch {
    /// Append to this frame's completed terrain, before the first sprite.
    /// The cached portion deliberately stops at the last ordinary surface.
    pub fn staircase(&mut self, stairs: Stairs) -> bool {
        if self.data[0] != 0
            || self.data[1] == 0
            || self.data[2] != 0
            || self.data[12] != 0
            || self.count + RESERVE > LIMIT - CARDS
            || self.data.len() != START + self.count * QUAD
        {
            return false;
        }
        let x = i64::from(stairs.origin.0) - i64::from(self.data[3] as i32) + LEFT as i64;
        let y = i64::from(stairs.origin.1) - i64::from(self.data[4] as i32) + TOP as i64;
        if !(0..=(WIDTH - 24) as i64).contains(&x) || !(0..=(HEIGHT - 24) as i64).contains(&y) {
            return false;
        }
        let x = x as usize;
        let y = y as usize;
        let at = HEADER + y * STRIDE + x;
        for row in 0..24 {
            let start = at + (HEIGHT + row) * STRIDE;
            if self.data[start..start + 24]
                .iter()
                .any(|m| m & 0xffff00 != 0x100)
            {
                // A targeting grid or partial veil keeps its original pixels.
                return false;
            }
        }
        let up = stairs.direction == Direction::Up;
        self.data[FOOT] = u32::from_le_bytes([
            x as u8,
            y as u8,
            ((x >> 8) | ((y >> 8) << 1)) as u8,
            if up { 1 } else { 2 },
        ]);
        let mut mesh = Flight {
            data: &mut self.data,
            x: x as f32,
            y: y as f32,
        };
        if up {
            mesh.ascend();
        } else {
            mesh.descend();
        }
        for j in 1..23 {
            let start = at + j * STRIDE;
            for (i, p) in self.data[start + 1..start + 23].iter_mut().enumerate() {
                // The height samples used for contact shadowing must follow
                // the same five tread rectangles as Flight::ascend.
                let z = if up {
                    if !(9..21).contains(&j) || !(1..21).contains(&i) {
                        continue;
                    }
                    32 + (13 * (1 + (i - 1) / 4) + 2) / 4
                } else {
                    0
                };
                *p = (*p & 0xffffff) | ((z as u32) << 24);
            }
        }
        self.data[1] = ((self.data.len() - START) / QUAD) as u32;
        true
    }
}

struct Flight<'a> {
    data: &'a mut Vec<u32>,
    x: f32,
    y: f32,
}
impl Flight<'_> {
    // All four UV corners lie inside the live 24x24 tile. Treads, side
    // faces and backs share a draw, including in the descending well.
    fn face(&mut self, rect: [i32; 4], near: f32, far: f32, source: [i32; 4], kind: i32) {
        // The hole is cut at texel centres, the rim at polygon edges.
        // Continue just under the floor to cover subpixel rounding of
        // the two projections. The UVs stay on the original drawing.
        let [l, t, r, b] = rect.map(|v| match (kind, v) {
            (4.., 1) => 1.0 - 1.0 / 16.0,
            (4.., 23) => 23.0 + 1.0 / 16.0,
            _ => v as f32,
        });
        let [u, v, w, h] = source;
        debug_assert!(u >= 0 && v >= 0 && w > 0 && h > 0 && u + w <= 24 && v + h <= 24);
        let span = w + 32 * h + 1024 * kind;
        let [b1, b3] = if l == r { [far, near] } else { [near, far] };
        let quad = [
            self.x + l,
            self.y + t,
            self.x + r,
            self.y + b,
            near,
            b1,
            far,
            b3,
            -8.,
            self.x + u as f32,
            self.y + v as f32,
            span as f32,
        ];
        self.data.extend_from_slice(&quad.map(f32::to_bits));
    }

    fn ascend(&mut self) {
        for i in 0..5 {
            let x = 2 + 4 * i;
            let y = 8 - 2 * i;
            let z = 3.25 * (i + 1) as f32;
            self.face([x, 9, x + 4, 21], z, z, [x, y, 4, 12], 0);
            self.face([x, 9, x, 21], z - 3.25, z, [x, y, 1, 12], 1);
            self.face([x, 21, x + 4, 21], z, 0., [x, y + 12, 4, 2 + 2 * i], 2);
            self.face([x, 9, x + 4, 9], z, 0., [x, 1, 4, 1], 3);
        }
        self.face([22, 9, 22, 21], 16.25, 0., [22, 1, 1, 12], 3);
    }

    fn descend(&mut self) {
        for i in 0..5 {
            let x = if i == 0 { 1 } else { 3 + 4 * i };
            let right = 7 + 4 * i;
            let y = 9 - 2 * i;
            let w = right - x;
            let z = -1.5 - 3.25 * (4 - i) as f32;
            self.face([x, 1, right, 23], z, z, [x, y, w, 23 - y], 4);
            self.face([x, 1, right, 1], 0., z, [x, 1, w, y.max(2) - 1], 5);
            let above = if i == 4 { 0. } else { z + 3.25 };
            self.face(
                [right, 1, right, 23],
                above,
                z,
                [right - 1, y, 1, 23 - y],
                6,
            );
            self.face([x, 23, right, 23], z, 0., [x, 22, w, 1], 5);
        }
        self.face([1, 1, 1, 23], 0., -14.5, [1, 1, 1, 22], 5);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{NORTH, SIDE, SOUTH, Surface, batch::Camera};

    #[test]
    fn only_the_ascending_treads_raise_the_contact_samples() {
        let floor = vec![Surface::Floor.into(); (WIDTH + 2 * SIDE) * (HEIGHT + NORTH + SOUTH)];
        let mut batch = Batch::default();
        batch.begin();
        batch.terrain(&floor, Camera::default()).unwrap();
        assert!(batch.staircase(Stairs {
            origin: (0, 0),
            direction: Direction::Up,
        }));
        let atlas = batch.atlas_mut();
        for y in 0..24 {
            for x in 0..24 {
                let expected = if (9..21).contains(&y) && (2..22).contains(&x) {
                    [3, 7, 10, 13, 16][(x - 2) / 4]
                } else {
                    0
                };
                assert_eq!(atlas[(TOP + y) * STRIDE + LEFT + x] >> 24, 32 + expected);
            }
        }
    }
}
