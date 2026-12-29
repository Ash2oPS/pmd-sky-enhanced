//! Resolve each animated 16-pixel wheel from the live backing. The two
//! wheels on the tall post never share an angle. A palette fade can make
//! two poses indistinguishable, so keep a chart of the moving ink as well.
use super::super::PALETTE;
use super::{AMBER, CREAM, GOLD, Ink, Map, Model, OAK, RED, Site, TAU, rect};
use crate::batch::{ATLAS_ROWS, HEIGHT, LEFT, STRIDE, TOP, WIDTH};
use std::sync::LazyLock;

pub(in super::super) const ROTOR_FACES: usize = 4 * 4 * 7;
const FALLBACK: usize = 4;

#[derive(Clone, Copy)]
struct Wheel {
    u: i32,
    v: i32,
    foot: i32,
}

const fn wheel(u: i32, v: i32, foot: i32) -> Wheel {
    Wheel { u, v, foot }
}
const WHEELS: [Wheel; 7] = [
    wheel(152, 264, 280),
    wheel(168, 256, 288),
    wheel(168, 272, 288),
    wheel(184, 264, 280),
    wheel(248, 264, 280),
    wheel(264, 272, 288),
    wheel(280, 264, 280),
];

fn group(width: u16) -> std::ops::Range<usize> {
    if width == 552 { 0..4 } else { 4..7 }
}

impl Wheel {
    fn high(self) -> bool {
        self.foot - self.v == 32
    }
    fn site(self) -> Site {
        Site::new(self.u as f32 - 1.6, self.foot as f32)
    }
    fn height(self) -> f32 {
        if self.high() { 47. } else { 25. }
    }

    fn present(self, matches: impl Fn(i32, i32, usize) -> bool) -> bool {
        // The tall wheel has a second set of blades just below it. Use
        // the nearest bare part of the shaft, above it in that case.
        let (offset, key) = if self.high() { (-10, 172) } else { (9, 166) };
        matches(self.u, self.v, 90) && matches(self.u, self.v + offset, key)
    }

    fn build(self, m: &mut Model) {
        let p = self.site();
        if !self.high() {
            let h = if self.u == 168 { 62. } else { 41. };
            p.loft::<6>(
                m,
                [0., 0.],
                &[[3.1, 3.1, 0.], [2.6, 2.6, h - 2.], [2.1, 2.1, h]],
                |i, k| {
                    if k == 2 {
                        GOLD
                    } else {
                        Ink([166, 172, 169, 164, 162, 164][i])
                    }
                },
            );
        }
        let z = self.height();
        p.block(
            m,
            [-1.6, 1.9, z - 1.8],
            [1.6, 6.1, z + 1.8],
            [GOLD, AMBER, OAK],
        );
    }

    fn pose(self, phase: usize) -> Box<[u32]> {
        let p = self.site();
        let z = self.height();
        let mut m = Model::default();
        m.faces.reserve_exact(4 * 7);
        let point = |u: f32, h: f32, d: f32| p.at(u - 0.116 * h, 4.8 + d - 0.13 * h, z + 1.19 * h);
        if phase == FALLBACK {
            let x = self.u as f32;
            let y = self.v as f32;
            m.quad(
                [
                    point(-8., 8., 0.),
                    point(8., 8., 0.),
                    point(8., -8., 0.),
                    point(-8., -8., 0.),
                ],
                rect(x - 8., y - 8., x + 8., y + 8.),
            );
        } else {
            for i in 0..4 {
                let (s, c) = (i as f32 * TAU / 4. - phase as f32 * TAU / 16.).sin_cos();
                let at = |u: f32, v: f32, d| point(u * c - v * s, u * s + v * c, d);
                for (a, b, r, t, ink) in [(1.1, 5.6, 1.1, 2.2, CREAM), (5.6, 7.7, 2.2, 1.1, RED)] {
                    let u = at(a, -r, 0.);
                    let v = at(b, -t, 0.);
                    let q = at(b, t, 0.);
                    let d = at(a, r, 0.);
                    m.quad([u, v, q, d], ink);
                    m.quad([u, v, at(b, -t, -1.6), at(a, -r, -1.6)], OAK);
                    m.quad([q, d, at(a, r, -1.6), at(b, t, -1.6)], AMBER);
                }
                m.quad(
                    [
                        at(7.7, -1.1, 0.),
                        at(7.7, 1.1, 0.),
                        at(7.7, 1.1, -1.6),
                        at(7.7, -1.1, -1.6),
                    ],
                    OAK,
                );
            }
        }
        m.faces.into_iter().flat_map(|f| f.words).collect()
    }
}

// One-time work at room entry. The draw path only selects packed words.
type Poses = [Box<[u32]>; 5];
static POSES: LazyLock<[Poses; 7]> =
    LazyLock::new(|| WHEELS.map(|w| core::array::from_fn(|i| w.pose(i))));

fn present(map: &Map<'_>, wheel: Wheel) -> bool {
    wheel.present(|x, y, k| map.ink(x, y) as usize == k)
}

pub(super) fn build(m: &mut Model, map: &Map<'_>) {
    LazyLock::force(&POSES);
    for &w in &WHEELS[group(map.width as u16)] {
        if present(map, w) {
            w.build(m);
        }
    }
}

pub(in super::super) fn covers(map: &Map<'_>, x: i32, y: i32) -> bool {
    WHEELS[group(map.width as u16)].iter().any(|&w| {
        (w.u - 8..w.u + 8).contains(&x) && (w.v - 16..w.foot + 2).contains(&y) && present(map, w)
    })
}

fn phase(matches: impl Fn(i32, i32, usize) -> bool) -> usize {
    let mut found = FALLBACK;
    for (i, [a, b, c]) in [[87, 90, 87], [83, 95, 84], [90, 85, 85], [84, 83, 83]]
        .into_iter()
        .enumerate()
    {
        if matches(-1, -6, a) && matches(0, -5, b) && matches(-1, 5, c) {
            if found != FALLBACK {
                return FALLBACK;
            }
            found = i;
        }
    }
    found
}

pub(in super::super) fn rotors(
    output: &mut Vec<u32>,
    (x, y): (i32, i32),
    start: usize,
    size: (u16, u16),
) {
    if start != 16 + ATLAS_ROWS * STRIDE
        || output.len() < start
        || !matches!(size, (552 | 672, 504))
        || !(0..=i32::from(size.0) - 256).contains(&x)
        || !(0..=312).contains(&y)
        || output[16 + PALETTE + 90] >> 24 == 0
    {
        return;
    }
    let left = x - LEFT as i32;
    let top = y - TOP as i32;
    for i in group(size.0) {
        let w = WHEELS[i];
        // The entire chart and the shaft sample are in the crop whenever
        // the blades reach the screen, including an interpolated camera.
        if w.u - 8 < left
            || w.u + 8 > left + WIDTH as i32
            || w.v - 10 < top
            || w.v + 9 >= top + HEIGHT as i32
        {
            continue;
        }
        let ink = |u: i32, v: i32, k: usize| {
            let at = 16 + (HEIGHT + (v - top) as usize) * STRIDE + (u - left) as usize;
            (output[at] ^ output[16 + PALETTE + k]) & 0xffffff == 0
        };
        if w.present(ink) {
            let phase = phase(|dx, dy, k| ink(w.u + dx, w.v + dy, k));
            output.extend_from_slice(&POSES[i][phase]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fade_or_unknown_angle_keeps_the_live_chart_instead_of_guessing() {
        assert_eq!(phase(|_, _, _| true), FALLBACK);
        assert_eq!(phase(|_, _, _| false), FALLBACK);
        for poses in POSES.iter() {
            for pose in &poses[..4] {
                assert_eq!(pose.len(), ROTOR_FACES * 12 / 4);
            }
            assert_ne!(poses[0], poses[2]);
            assert_eq!(poses[FALLBACK].len(), 12);
            assert_eq!(poses[FALLBACK][4] >> 24, 3);
        }
    }

    #[test]
    fn the_tall_post_keeps_two_independent_rotors_and_rejects_stale_crops() {
        let start = 16 + ATLAS_ROWS * STRIDE;
        let mut output = vec![0; start + 12];
        output.reserve(ROTOR_FACES * 12);
        let capacity = output.capacity();
        let at = |x: usize, y: usize| 16 + (HEIGHT + y - 80) * STRIDE + LEFT + x;
        let paint = |k: u32| 0xff00_0000 | k;
        for k in 0..256 {
            output[16 + PALETTE + k] = paint(k as u32);
        }
        for (y, offset, stem, a, b, c) in [(256, 246, 172, 90, 85, 85), (272, 281, 166, 87, 90, 87)]
        {
            output[at(168, y)] = 90;
            output[at(168, offset)] = stem;
            output[at(167, y - 6)] = a;
            output[at(168, y - 5)] = b;
            output[at(167, y + 5)] = c;
        }
        let size = (552, 504);
        rotors(&mut output, (0, 160), start, size);
        let split = start + 12 + POSES[1][2].len();
        assert_eq!(&output[start + 12..split], &*POSES[1][2]);
        assert_eq!(&output[split..], &*POSES[2][0]);
        assert_eq!(output.capacity(), capacity);
        output.truncate(start + 12);
        for origin in [(0, 0), (296, 312), (-1, 0), (297, 160)] {
            rotors(&mut output, origin, start, size);
            assert_eq!(output.len(), start + 12);
        }
        let mut empty = Vec::new();
        rotors(&mut empty, (0, 160), start, size);
        rotors(&mut empty, (0, 160), 0, size);
        assert!(empty.is_empty());
    }
}
