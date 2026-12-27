//! A site is anchored to the floor, never to the viewport or a party member.
//! A five-tile lattice bounds overlapping lights. Tiny particles need no
//! extra sprite slots, draw calls, per-particle allocation or random stream.
use super::{Atmosphere, CELL, COLS, LINES, Motif, Pt, SITE, Style};
use Motif::*;

fn scatter(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^ (x >> 16)
}

// Cyclic phase, one turn = 1024 units. Smooth the triangular oscillator at
// both ends. Its integer samples are independent of host refresh rate.
fn turn(step: u64, period: u16, offset: u32) -> i32 {
    ((1024 * (step % u64::from(period)) as u32 / u32::from(period)).wrapping_add(offset) & 1023)
        as i32
}
fn wave(phase: i32) -> i32 {
    let n = 256 - ((phase & 1023) - 512).abs();
    n * (3 * 256 * 256 - n * n) / (2 * 256 * 256)
}

impl Motif {
    fn drift(self, phase: i32, q: i32) -> Pt {
        let a = wave(phase);
        let b = wave(q);
        let c = wave(phase + 256);
        match self {
            Bloom => Pt((6 * a + 2 * b) / 256, (4 * c + b) / 256),
            Shade => Pt(5 * a / 256, (6 * b - 2 * c) / 256),
            Prism | Arc => Pt(0, 0),
            Mist | Steam => Pt(5 * b / 256, 3 * a / 256),
            Ember => Pt(b / 192, a / 128),
            Surf | Wind => Pt(7 * a / 256, b / 128),
            Snow => Pt(4 * c / 256, 6 * b / 256),
            Time => Pt(3 * c / 256, 3 * a / 256),
            Tide => Pt((5 * c + 3 * b) / 256, 4 * a / 256),
            Dust | Pollen => Pt(7 * b / 256, 3 * c / 256),
            Star => Pt(b / 128, 3 * c / 256),
            Mire => Pt(3 * a / 256, 5 * c / 256),
        }
    }

    fn envelope(self, phase: i32, q: i32) -> i32 {
        let peak = (wave(phase) + 256) / 2;
        let slow = (wave(q) + 256) / 2;
        let glint = peak * peak / 256;
        match self {
            Time => 148 + glint * 98 / 256,
            Arc => 105 + glint * glint / 680 + slow / 5,
            Prism | Star => 155 + glint / 3 + slow / 16,
            Ember => 173 + peak / 6 + slow / 11 + (wave(5 * phase) + 256) / 30,
            Shade | Bloom | Mire => 110 + peak * 7 / 16 + slow / 8,
            Mist | Dust | Steam => 133 + (peak + slow) / 6,
            _ => 158 + peak / 4 + slow / 8,
        }
    }
}

impl Atmosphere {
    pub(super) fn populate(&mut self, style: Style, seed: u32, step: u64) {
        use super::occlusion::U;
        let stride = self.crop.stride as i32;
        let height = self.crop.height as i32;
        let lo = self.crop.origin.at(-U, -U).cell();
        let hi = self.crop.origin.at(stride + U, height + U).cell();
        let seed = scatter(seed);
        let side = SITE as i32;
        for by in (lo.1 / side).max(0)..=(hi.1 / side).min((LINES as i32 - 1) / side) {
            for bx in (lo.0 / side).max(0)..=(hi.0 / side).min((COLS as i32 - 1) / side) {
                let anchor = self.anchors[by as usize][bx as usize];
                let mut next = 0;
                let key = scatter(seed ^ (by * 16 + bx) as u32);
                let mut best = None;
                let mut score = 0;
                for i in 0..side * side {
                    let x = i % side;
                    let y = i / side;
                    let cell = Pt(bx * side + x, by * side + y);
                    let tile = self.grid.at(cell);
                    if tile == 0 {
                        continue;
                    }
                    let hash = scatter(key.wrapping_add(i as u32));
                    let center = Pt(cell.0 * CELL + 12, cell.1 * CELL + 12);
                    let age = i32::from(tile & 31);
                    if self.particles
                        && (hash & 3 == 0 || (style.motif == Snow && hash & 1 == 0))
                        && self.crop.near(center)
                    {
                        self.particle(style, center, step, hash, age);
                    }
                    // Select a stable point in the inner nine cells first.
                    // An outer cell can still light a single-tile passage.
                    let inner = (1..=3).contains(&x) && (1..=3).contains(&y);
                    let liquid = matches!(style.motif, Ember | Surf | Tide | Steam);
                    let affinity = (tile > 127) == liquid;
                    // Keep the first visible site while exploring. A newly
                    // discovered cell must not move an existing light.
                    let slot = (i + 1) as u8;
                    let rank = if anchor == slot {
                        u32::MAX
                    } else {
                        (hash >> 24) + u32::from(inner) * 176 + u32::from(affinity) * 120 + 1
                    };
                    if rank > score {
                        score = rank;
                        next = slot;
                        best = Some((center, age, hash));
                    }
                }
                self.anchors[by as usize][bx as usize] = next;
                if let Some((center, age, hash)) = best {
                    let phase = turn(step, style.cycle, if style.motif == Time { 0 } else { key });
                    let q = turn(step, style.cycle + 83 + (key & 63) as u16, hash >> 11);
                    let drift = style.motif.drift(phase, q);
                    let src = center.at(
                        drift.0 + (hash as i32 & 3) - 1,
                        drift.1 + ((hash >> 4) as i32 & 3) - 1,
                    );
                    if !self.crop.near(src) {
                        continue;
                    }
                    let channel = ((bx + by + (seed & 1) as i32) & 1) as usize;
                    let power =
                        style.motif.envelope(phase, q) * i32::from(style.power) * age / (16 * 124);
                    let gain = power * (224 + ((key >> 12) & 31) as i32) / 255;
                    self.light(src, gain as u8, channel);
                    if self.particles && gain > 0 {
                        self.heart(style.motif, src, gain, channel, phase, q);
                    }
                }
            }
        }
    }

    fn heart(&mut self, m: Motif, p: Pt, gain: i32, ch: usize, phase: i32, q: i32) {
        let k = wave(q);
        match m {
            // Light through a canopy or through mist has no hard nucleus.
            Mist | Wind | Dust | Steam => {}
            Tide | Surf => {
                self.glint(p.at(0, -2), ch, gain * 4 / 5, 2);
                self.glint(p.at(k / 67, 1), ch, gain / 2, 1);
            }
            Prism | Star | Time | Arc => {
                self.glint(p, ch, gain * 5 / 2, 4);
                let length = if m == Arc {
                    1 + (wave(3 * phase) + 256) / 193
                } else {
                    1 + (k + 256) / 169
                };
                for n in 1..=length {
                    let r = gain * (length + 1 - n) / length;
                    for sign in [-1, 1] {
                        self.glint(p.at(0, n * sign), ch, r, 0);
                        if n < length {
                            self.glint(p.at(n * sign, 0), ch, r, 0);
                        }
                    }
                }
            }
            Bloom | Shade | Mire | Ember => {
                self.glint(p, ch, gain * 3, 5);
                for i in 0..3 {
                    let t = (q * 2 + 341 * i) & 1023;
                    let life = (wave(t) + 256) / 2;
                    let dx = wave(phase + 280 * i + t) * 4 / 256;
                    let dy = 2 - t / 100;
                    self.glint(p.at(dx, dy), ch, gain * life / 300, 1);
                }
            }
            Pollen | Snow => self.glint(p, ch, gain, 2),
        }
    }

    fn particle(&mut self, style: Style, origin: Pt, step: u64, hash: u32, age: i32) {
        let m = style.motif;
        let half = match m {
            Snow | Ember | Steam | Arc | Wind => 74,
            Prism | Shade | Mist => 150,
            _ => 106,
        };
        let t = turn(step, half + ((hash >> 7) & 63) as u16, hash >> 16);
        let x = wave(turn(step, 169, hash >> 8)) / 64;
        let y = wave(t + 256) / 85;
        let base = ((hash >> 2) & 7) as i32 - 4;
        let z = t / 64 - 8;
        let p = match m {
            Ember | Steam | Tide | Mire => origin.at(base + x, -z),
            Snow => origin.at(base + x / 2 + z / 3, z),
            Dust | Wind | Mist | Pollen => origin.at(z, y + base),
            Surf => origin.at(z / 2, base - z / 2),
            Prism | Star | Time => origin.at(base, y / 3),
            Arc => origin.at(base + z / 3, z / 2),
            _ => origin.at(x + base, y),
        };
        let ch = ((hash >> 12) & 1) as usize;
        let gain = (wave(t) + 256) * age * i32::from(style.power) / (42 * 100);
        // Snow needs a small white core even over pale ice. Keep a
        // narrow stem and let only the closest flakes catch side glints.
        if m == Snow {
            self.glint(p, ch, gain * 5 / 2, 1);
            if hash & 32 != 0 && gain > 58 {
                for (i, j) in [(0, -1), (-1, 0), (1, 0)] {
                    self.glint(p.at(i, j), ch, gain, 0);
                }
            }
        } else {
            self.glint(p, ch, gain, 1);
        }
        match m {
            Tide if gain > 45 => {
                self.glint(p.at(1, 1), ch, gain * 2 / 3, 0);
                self.glint(p.at(0, 2), ch, gain / 2, 0);
            }
            Wind | Surf | Dust => self.glint(p.at(-1, 0), ch, gain / 2, 0),
            Snow | Ember | Steam => self.glint(p.at(0, 1), ch, gain / 2, 0),
            _ => {}
        }
    }
}
