//! Row vectors and signed 20.12 coefficients. Position precedes projection.

pub(super) const ONE: i32 = 4096;

#[derive(Clone, Copy)]
pub(super) struct Matrix(pub [i32; 16]);

impl Default for Matrix {
    fn default() -> Self {
        Self([ONE, 0, 0, 0, 0, ONE, 0, 0, 0, 0, ONE, 0, 0, 0, 0, ONE])
    }
}

impl Matrix {
    fn decode(op: u8, data: &[u32]) -> Self {
        let mut matrix = Self::default();
        match op {
            0x16 | 0x18 => {
                for (value, &word) in matrix.0.iter_mut().zip(data) {
                    *value = word as i32;
                }
            }
            0x17 | 0x19 | 0x1a => {
                for (i, &word) in data.iter().enumerate() {
                    matrix.0[i + i / 3] = word as i32;
                }
            }
            0x1b => {
                for (i, &word) in data.iter().enumerate() {
                    matrix.0[5 * i] = word as i32;
                }
            }
            0x1c => {
                for (i, &word) in data.iter().enumerate() {
                    matrix.0[12 + i] = word as i32;
                }
            }
            _ => {}
        }
        matrix
    }

    #[inline]
    pub(super) fn apply(&self, v: [i32; 4]) -> [i32; 4] {
        std::array::from_fn(|i| {
            let term = |row: usize| i64::from(v[row]) * i64::from(self.0[4 * row + i]);
            let sum = term(0)
                .wrapping_add(term(1))
                .wrapping_add(term(2))
                .wrapping_add(term(3));
            (sum >> 12) as i32
        })
    }

    fn times(self, right: &Self) -> Self {
        let mut product = self;
        for row in product.0.as_chunks_mut::<4>().0 {
            *row = right.apply(*row);
        }
        product
    }
}

#[derive(Default)]
pub(super) struct Matrices {
    mode: u8,
    projection: Matrix,
    position: Matrix,
    pub vector: Matrix,
    pub texture: Matrix,
    pub clip: Matrix,
    objects: [[Matrix; 2]; 32],
    level: u8,
    projection_slot: Matrix,
    projection_pushed: bool,
    texture_slot: Matrix,
    texture_pushed: bool,
    error: bool,
}

impl Matrices {
    pub fn status(&self) -> u32 {
        (u32::from(self.level & 31) << 8)
            | (u32::from(self.projection_pushed) << 13)
            | (u32::from(self.error) << 15)
    }

    pub fn acknowledge(&mut self) {
        self.error = false;
        self.projection_pushed = false;
        self.texture_pushed = false;
    }

    pub fn command(&mut self, op: u8, data: &[u32]) {
        if op == 0x10 {
            self.mode = (data[0] & 3) as u8;
            return;
        }
        if (0x11..=0x14).contains(&op) {
            self.stack(op, data.first().copied().unwrap_or(0) as u8);
            if op == 0x11 || op == 0x13 {
                return;
            }
        } else {
            let operand = Matrix::decode(op, data);
            let assign = |matrix: &mut Matrix| {
                *matrix = if op <= 0x17 {
                    operand
                } else {
                    operand.times(matrix)
                };
            };
            match self.mode {
                0 => assign(&mut self.projection),
                3 => assign(&mut self.texture),
                _ => {
                    assign(&mut self.position);
                    // Scaling leaves normal lengths unchanged in simultaneous mode.
                    if self.mode == 2 && op != 0x1b {
                        assign(&mut self.vector);
                    }
                }
            }
        }
        if self.mode != 3 {
            self.clip = self.position.times(&self.projection);
        }
    }

    fn stack(&mut self, op: u8, parameter: u8) {
        if matches!(self.mode, 0 | 3) {
            let (current, slot, pushed) = if self.mode == 0 {
                (
                    &mut self.projection,
                    &mut self.projection_slot,
                    &mut self.projection_pushed,
                )
            } else {
                (
                    &mut self.texture,
                    &mut self.texture_slot,
                    &mut self.texture_pushed,
                )
            };
            if op == 0x11 || op == 0x12 {
                self.error |= *pushed == (op == 0x11);
                *pushed = op == 0x11;
            }
            if op == 0x11 || op == 0x13 {
                *slot = *current;
            } else {
                *current = *slot;
            }
            return;
        }

        // Both object matrices share a six-bit pointer in either position mode.
        let index = match op {
            0x11 => {
                let previous = self.level;
                self.level = (self.level + 1) & 63;
                previous
            }
            0x12 => {
                self.level = self.level.wrapping_sub(parameter) & 63;
                self.level
            }
            _ => parameter & 31,
        };
        self.error |= index >= 31;
        let slot = &mut self.objects[usize::from(index & 31)];
        if op == 0x11 || op == 0x13 {
            *slot = [self.position, self.vector];
        } else {
            [self.position, self.vector] = *slot;
        }
    }
}
