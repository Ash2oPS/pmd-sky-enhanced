//! A single timber with alternating crosspieces. The long climb and the
//! descent into the shaft have separate feet, even in the same recess.
use super::{Map, Model, Paint, Point};
use Paint::{Detail, Ink};

// From dark outline to end grain. The upper rungs disappear into the roof
// in the painting. Keep that falloff and let the live palette set the hour.
#[derive(Clone, Copy)]
struct Wood {
    edge: u8,
    bark: u8,
    gold: u8,
    sun: u8,
    cut: u8,
}

impl From<[u8; 5]> for Wood {
    fn from([edge, bark, gold, sun, cut]: [u8; 5]) -> Self {
        Self {
            edge,
            bark,
            gold,
            sun,
            cut,
        }
    }
}

fn timber(id: u16, y: f32) -> Wood {
    match id {
        201 => [161, 163, 169, 172, 174],
        202 if y < 59. => [177, 178, 179, 182, 181],
        202 if y < 82. => [177, 179, 182, 185, 188],
        202 => [178, 180, 185, 189, 190],
        _ if y < 51. => [161, 162, 164, 167, 166],
        _ if y < 75. => [161, 164, 168, 171, 172],
        _ => [161, 166, 170, 174, 175],
    }
    .into()
}

struct Ladder {
    x: i32,
    top: i32,
    foot: i32,
    descent: bool,
}

impl Ladder {
    fn rungs(&self) -> impl Iterator<Item = i32> {
        (0..if self.descent { 4 } else { 11 }).map(|i| {
            if self.descent {
                self.foot - 3 - i * 12
            } else {
                self.foot - 12 - i * 12
            }
        })
    }

    // Reject a replaced, hidden or incomplete foreground. Check the holes
    // as well as the ink to distinguish a ladder from a full sheet.
    fn matches(&self, map: &Map<'_>) -> bool {
        let bank = if map.id == 202 { 11 } else { 10 };
        let wood = |dx, y| map.front(self.x + dx, y) >> 4 == bank;
        wood(0, self.top + 2)
            && self.rungs().all(|y| {
                wood(-6, y) && wood(6, y) && wood(0, y - 6) && map.front(self.x + 8, y - 6) == 0
            })
    }

    fn center(&self, y: f32) -> Point {
        let z = (self.foot as f32 - y) * 1.24;
        [self.x as f32 - 0.079 * z, self.foot as f32 - 0.081 * z, z]
    }

    fn build(&self, m: &mut Model, id: u16) {
        let section = |y, radius: f32| {
            let [x, v, z] = self.center(y);
            [
                [-3.6, -1.6],
                [-3.6, 1.6],
                [-1.6, 3.6],
                [1.6, 3.6],
                [3.6, 1.6],
                [3.6, -1.6],
                [1.6, -3.6],
                [-1.6, -3.6],
            ]
            .map(|[u, d]| [x + u * radius, v + d * radius, z])
        };
        let end = self.top as f32;
        let mut a = section(self.foot as f32, 1.);
        for y in [82., 59., end + 1.4, end] {
            if y < end {
                continue;
            }
            let b = section(y, if y == end { 0.79 } else { 1. });
            let wood = timber(id, y + 1.);
            let colors = [
                wood.edge, wood.sun, wood.gold, wood.bark, wood.edge, wood.bark, wood.gold,
                wood.bark,
            ];
            for i in 0..8 {
                let j = (i + 1) % 8;
                m.quad(
                    [a[i], a[j], b[j], b[i]],
                    Ink(if y == end { wood.bark } else { colors[i] }),
                );
            }
            a = b;
        }
        let wood = timber(id, end);
        for i in (1..7).step_by(2) {
            m.quad([a[0], a[i], a[i + 1], a[i + 2]], Detail(wood.cut));
        }
        for (i, y) in self.rungs().enumerate() {
            let yaw = if i % 2 == 0 { 1. } else { -1. };
            let wood = if self.descent && i == 0 {
                Wood::from(if id == 201 {
                    [161, 161, 162, 163, 164]
                } else {
                    [177, 177, 178, 179, 181]
                })
            } else {
                timber(id, y as f32)
            };
            let mut center = self.center(y as f32);
            if self.descent && i == 0 {
                center[1] -= 2.;
            }
            rung(m, center, yaw, wood);
        }
    }
}

fn rung(m: &mut Model, [x, y, z]: Point, yaw: f32, wood: Wood) {
    // A six-sided log bedded against the pole. The alternating depth and
    // small cant show the saw cuts on opposite ends of successive rungs.
    let at = |u: f32, d: f32, h: f32| {
        [
            x + u,
            y + 3.4 + d + yaw * u * 0.135,
            z + 4. + h - yaw * u * 0.015,
        ]
    };
    let end = |u: f32, scale: f32| {
        [
            [-2.4, 1.],
            [-1., 2.4],
            [1., 2.4],
            [2.4, 1.],
            [2.4, -1.],
            [1., -2.4],
            [-1., -2.4],
            [-2.4, -1.],
        ]
        .map(|[d, h]| at(u - u.signum() * (0.23 * h + 0.15 * d), scale * d, scale * h))
    };
    let a = end(-10.5, 1.);
    let b = end(10.5, 1.);
    for (i, k) in [
        wood.edge, wood.gold, wood.sun, wood.gold, wood.bark, wood.edge, wood.edge, wood.bark,
    ]
    .into_iter()
    .enumerate()
    {
        let j = (i + 1) % 8;
        m.quad([a[i], a[j], b[j], b[i]], Ink(k));
    }
    for (p, side) in [(a, -1.), (b, 1.)] {
        let q = end(11.6 * side, 0.75);
        for i in 0..5 {
            m.quad([p[i], p[i + 1], q[i + 1], q[i]], Ink(wood.bark));
        }
        for i in (1..7).step_by(2) {
            m.quad(
                [q[0], q[i], q[i + 1], q[i + 2]],
                Detail(if i == 5 { wood.gold } else { wood.cut }),
            );
        }
    }
    // Two bands wrap over the front facet and disappear behind the joint.
    for sign in [-1., 1.] {
        let band = |u: f32, dz| {
            let h = sign * u;
            at(
                u,
                3.05 + sign * 0.26 - (u.abs() - 1.35).max(0.) * 0.18,
                h + dz,
            )
        };
        for [l, r] in [[-4., -1.35], [-1.35, 1.35], [1.35, 4.]] {
            m.quad(
                [band(l, -1.25), band(l, 1.25), band(r, 1.25), band(r, -1.25)],
                Detail(if sign < 0. { wood.edge } else { wood.bark }),
            );
        }
    }
}

pub(super) fn build(m: &mut Model, map: &Map<'_>) -> &'static [[i32; 4]] {
    let (main, areas): (_, &[[i32; 4]]) = match map.id {
        201 => (
            Ladder {
                x: 204,
                top: 119,
                foot: 172,
                descent: true,
            },
            &[[192, 116, 216, 172]],
        ),
        202 => (
            Ladder {
                x: 331,
                top: 32,
                foot: 175,
                descent: false,
            },
            &[[316, 32, 344, 176], [352, 128, 380, 184]],
        ),
        203..=206 => (
            Ladder {
                x: 324,
                top: 24,
                foot: 167,
                descent: false,
            },
            &[[312, 24, 336, 168]],
        ),
        _ => return &[],
    };
    let lower = Ladder {
        x: 365,
        top: 129,
        foot: 182,
        descent: true,
    };
    if !main.matches(map) || (map.id == 202 && !lower.matches(map)) {
        return &[];
    }
    main.build(m, map.id);
    if map.id == 202 {
        lower.build(m, map.id);
    }
    areas
}
