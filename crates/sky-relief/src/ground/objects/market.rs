//! Treasure Town. The two maps overlap by 72 pixels at the river. Build the
//! structures in their own map space so even the tent on that seam is the
//! same object from either bank. All heights and offsets are native pixels.

use super::{Map, Model, Paint};
use Paint::{Detail, Ink};
use std::f32::consts::TAU;

type Point = [f32; 3];

// The canvas and timber banks are shared between the two paintings.
// These are palette roles, including the game's changes of light.
const WOOD: Paint = Ink(70);
const OAK: Paint = Ink(67);
const LINING: Paint = Ink(82);
const RED: Paint = Ink(84);
const AMBER: Paint = Ink(89);
const ORANGE: Paint = Ink(91);
const GOLD: Paint = Ink(93);
const CREAM: Paint = Ink(95);
const INSIDE: Paint = Ink(81);

#[derive(Clone, Copy)]
struct Site {
    x: f32,
    y: f32,
    scale: f32,
    cos: f32,
    sin: f32,
}

impl Site {
    fn new(x: f32, y: f32) -> Self {
        Self::placed(x, y, 1., 0.)
    }

    fn placed(x: f32, y: f32, scale: f32, angle: f32) -> Self {
        let (sin, cos) = angle.sin_cos();
        Self {
            x,
            y,
            scale,
            cos,
            sin,
        }
    }

    fn at(self, x: f32, y: f32, z: f32) -> Point {
        [
            self.x + self.scale * (x * self.cos - y * self.sin),
            self.y + self.scale * (x * self.sin + y * self.cos),
            self.scale * z,
        ]
    }

    fn block(self, m: &mut Model, lo: Point, hi: Point, coat: [Paint; 3]) {
        let [x, y, z] = lo;
        let [r, b, h] = hi;
        let top = [
            self.at(x, y, h),
            self.at(r, y, h),
            self.at(r, b, h),
            self.at(x, b, h),
        ];
        let base = top.map(|[u, v, _]| [u, v, self.scale * z]);
        m.quad(top, coat[0]);
        for i in 0..4 {
            let j = (i + 1) % 4;
            m.quad(
                [top[j], top[i], base[i], base[j]],
                if i == 2 { coat[1] } else { coat[2] },
            );
        }
    }

    // Successive elliptical sections share their boundary vertices.
    fn loft<const N: usize>(
        self,
        m: &mut Model,
        center: [f32; 2],
        rings: &[Point],
        paint: impl Fn(usize, usize) -> Paint,
    ) {
        let rays: [_; N] = std::array::from_fn(|i| (TAU * (i as f32 + 0.125) / N as f32).sin_cos());
        let ring = |[rx, ry, z]: Point| {
            rays.map(|(sin, cos)| self.at(center[0] + rx * cos, center[1] + ry * sin, z))
        };
        let mut a = ring(rings[0]);
        for (k, &section) in rings.iter().enumerate().skip(1) {
            let b = ring(section);
            for i in 0..N {
                let j = (i + 1) % N;
                m.quad([a[i], a[j], b[j], b[i]], paint(i, k - 1));
            }
            a = b;
        }
        for i in 1..N - 1 {
            m.tri([a[0], a[i], a[i + 1]], paint(i, rings.len() - 1));
        }
    }
}

fn rect(x: f32, y: f32, r: f32, b: f32) -> Paint {
    Paint::Texture([[x, y], [r, y], [r, b], [x, b]])
}

pub(super) fn build(m: &mut Model, map: &Map<'_>) {
    match (map.id, map.width, map.height) {
        (3 | 325, 552, 504) => {
            for (x, y, s, a) in [(80., 140., 0.81, -0.10), (432., 139., 0.81, 0.11)] {
                pavilion(m, Site::placed(x, y, s, a), Canopy::Striped);
            }
            pavilion(m, Site::placed(120., 332., 0.55, -0.06), Canopy::Small);
            hall(m, map);
            stall(m, map, Site::new(336., 154.), Canopy::Green);
            stall(m, map, Site::new(240., 338.), Canopy::Wings);
            counter(m, 336., Canopy::Green);
            for s in [-1., 1.] {
                chest(m, 336., s, false);
            }
            sign(m, 108., -1.);
            sign(m, 411., 1.);
        }
        (2 | 324, 672, 504) => {
            for (x, y, s, a) in [
                (104., 124., 0.80, -0.12),
                (352., 100., 0.80, 0.10),
                (600., 124., 0.80, -0.09),
            ] {
                pavilion(m, Site::placed(x, y, s, a), Canopy::Striped);
            }
            pavilion(m, Site::placed(264., 163., 0.55, 0.08), Canopy::Small);
            stall(m, map, Site::new(180., 155.), Canopy::Yellow);
            counter(m, 180., Canopy::Yellow);
            vault(m, map);
            for s in [-1., 1.] {
                chest(m, 520., s, true);
            }
            sign(m, 116., -1.);
            sign(m, 596., 1.);
            arch(m, map);
            dojo(m, map);
        }
        _ => return,
    }
    let x = if map.width == 552 { 512. } else { 32. };
    pavilion(m, Site::placed(x, 412., 0.80, 0.05), Canopy::Striped);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Canopy {
    Green,
    Yellow,
    Wings,
    Striped,
    Small,
}

// Common octagonal frame. Coordinates start at the foot of the entrance.
const RIM: [[f32; 2]; 8] = [
    [-24., 0.],
    [24., 0.],
    [40., -14.],
    [40., -39.],
    [22., -53.],
    [-22., -53.],
    [-40., -39.],
    [-40., -14.],
];

fn pavilion(m: &mut Model, p: Site, style: Canopy) {
    // Scale, height, ink of each band and the corresponding centre strip in
    // the original window. The ridges use the same end points on both slopes.
    let seams = [
        (1.155, 20., LINING, 16., 10.),
        (1.14, 23., CREAM, 16., 11.),
        (1.075, 26., GOLD, 15., 13.),
        (1.04, 28., ORANGE, 15., 14.),
        (0.94, 31., RED, 14., 16.),
        (0.91, 32., Ink(87), 13., 18.),
        (0.75, 36., GOLD, 12., 22.),
        (0.66, 40., CREAM, 11., 26.),
        (0.53, 46., GOLD, 10., 31.),
        (0.48, 49., RED, 9., 35.),
        (0.42, 52., RED, 8., 39.),
        (0.33, 56., GOLD, 7., 44.),
        (0.25, 59., LINING, 6., 49.),
    ];
    let striped = style == Canopy::Striped;
    let bare = striped || style == Canopy::Small;
    let anchor = |i: usize, f: f32, z: f32| {
        let [x, y] = RIM[i % 8];
        p.at(x * f, (y + 26.) * f - 26., z)
    };
    for (i, [x, y]) in RIM.into_iter().enumerate() {
        let seam = |k: usize, n: usize| {
            let (f, z, _, width, v) = seams[k];
            // Raise the lower hem so the threshold is still visible from
            // the slightly higher in-game camera. Keep the peak fixed.
            let z = z + 5.5 * ((54_f32 - z) / 24.).clamp(0., 1.);
            let fold = if n == 0 || n == 4 { 1. } else { 0. };
            let t = n as f32 / 4.;
            let a = anchor(i, f * (1. + 0.026 * fold), z + 1.4 * fold);
            let b = anchor(i + 1, f * (1. + 0.026 * fold), z + 1.4 * fold);
            let pt = std::array::from_fn(|j| a[j] + (b[j] - a[j]) * t);
            let uv = [p.x + (2. * t - 1.) * width, p.y - v];
            (pt, uv)
        };
        for n in 0..4 {
            let (mut a, mut u) = seam(0, n);
            let (mut b, mut v) = seam(0, n + 1);
            let below = |[x, y, z]: Point| [x, y, z - 2.4 * p.scale];
            m.quad([a, b, below(b), below(a)], LINING);
            for (k, &(_, _, color, _, _)) in seams.iter().enumerate().skip(1) {
                let (c, w) = seam(k, n + 1);
                let (d, q) = seam(k, n);
                let ink = if striped && i == 0 {
                    Paint::Texture([u, v, w, q])
                } else if n == 0 && k % 3 == 0 {
                    AMBER
                } else {
                    color
                };
                m.quad([a, b, c, d], ink);
                (a, b, u, v) = (d, c, q, w);
            }
        }
        m.tri(
            [
                anchor(i, 0.2565, 60.4),
                anchor(i + 1, 0.2565, 60.4),
                p.at(0., -26., 63.),
            ],
            AMBER,
        );
        if i != 0 {
            let mut last = 0.;
            for (z, paint) in [
                (3., WOOD),
                (17., GOLD),
                (20., ORANGE),
                (24., RED),
                (30., LINING),
            ] {
                m.quad(
                    [
                        anchor(i, 0.94, last),
                        anchor(i + 1, 0.94, last),
                        anchor(i + 1, 0.94, z),
                        anchor(i, 0.94, z),
                    ],
                    paint,
                );
                last = z;
            }
        }
        let (x, y) = (x * 1.17, (y + 26.) * 1.17 - 26.);
        p.block(
            m,
            [x - 1.6, y - 1.6, 0.],
            [x + 1.6, y + 1.6, 30.],
            [AMBER, WOOD, LINING],
        );
        p.block(
            m,
            [x - 2.1, y - 2.1, 0.],
            [x + 2.1, y + 2.1, 2.7],
            [WOOD, OAK, OAK],
        );
        p.loft::<6>(
            m,
            [x, y],
            &[[2.1, 2.1, 28.], [2.5, 2.5, 31.], [1.3, 1.3, 34.]],
            |_, j| [ORANGE, CREAM, GOLD][j],
        );
    }
    portal(m, p, style);
    if bare {
        tuft(m, p);
    }
}

fn portal(m: &mut Model, p: Site, style: Canopy) {
    let edge = if style == Canopy::Green {
        Ink(186)
    } else {
        RED
    };
    p.block(m, [-23., -29., 0.], [23., 3., 1.], [INSIDE, LINING, OAK]);
    p.block(m, [-23., -29., 1.], [23., -28., 29.], [INSIDE; 3]);
    p.block(m, [-20., 2., 0.], [20., 3.5, 1.6], [AMBER, LINING, OAK]);
    for s in [-1., 1.] {
        let x = s * 19.;
        p.block(
            m,
            [x - 1., -28., 0.],
            [x + 1., -1., 29.],
            [WOOD, LINING, INSIDE],
        );
        let x = s * 23.;
        p.block(
            m,
            [x - 2., -2., 0.],
            [x + 2., 2., 30.],
            [CREAM, WOOD, LINING],
        );
        p.block(
            m,
            [x - 3., -3., 28.],
            [x + 3., 3., 31.],
            [CREAM, ORANGE, LINING],
        );
        let flap = |f: f32, outer: bool| {
            p.at(
                s * if outer { 26. } else { 11. + f * 10. },
                1.2 + f * 2.7,
                28. - 27. * f,
            )
        };
        let mut t = 0.;
        for (r, paint) in [
            (0.22, CREAM),
            (0.31, ORANGE),
            (0.43, RED),
            (0.83, GOLD),
            (1., LINING),
        ] {
            m.quad(
                [flap(t, false), flap(t, true), flap(r, true), flap(r, false)],
                paint,
            );
            t = r;
        }
        for x in [0., 8., 16.] {
            m.tri(
                [
                    p.at(s * x, 5.6, 24.5),
                    p.at(s * (x + 8.), 5.6, 24.5),
                    p.at(s * (x + 4.), 6.2, 19.9),
                ],
                edge,
            );
        }
    }
    p.block(m, [-26., 1., 23.5], [26., 5.6, 26.5], [CREAM, edge, LINING]);
}

fn tuft(m: &mut Model, p: Site) {
    for k in 0..7 {
        let (sin, cos) = (TAU * k as f32 / 7.).sin_cos();
        p.loft::<6>(
            m,
            [9. * cos, 9. * sin - 26.],
            &[[3., 3., 55.], [7., 7., 61.], [5., 5., 67.], [2., 2., 70.]],
            |i, j| Ink([197, 168, 8, 2, 4][(i + j + k) % 5]),
        );
    }
    p.loft::<7>(
        m,
        [0., -26.],
        &[[4., 4., 60.], [8., 8., 66.], [6., 6., 74.], [2., 2., 76.]],
        |i, j| [GOLD, ORANGE, CREAM, WOOD][(i + j) % 4],
    );
}

// Bend the artwork over a shallow dome. The transparent margins belong to
// the background. Give just the exposed outline a rim behind the original
// pixels, including gaps between the two wings.
fn badge(
    m: &mut Model,
    map: &Map<'_>,
    bounds: [i32; 4],
    back_bank: Option<u8>,
    place: impl Fn(f32, f32) -> Point,
) {
    let [x, y, r, b] = bounds;
    let sample = |u: i32, v: i32| {
        if !(x..r).contains(&u) || !(y..b).contains(&v) {
            return 0;
        }
        let k = map.front(u, v);
        if k == 0
            && let Some(bank) = back_bank
        {
            let ink = map.ink(u, v);
            if ink >> 4 == bank {
                return ink;
            }
        }
        k
    };
    for v in (y..b).step_by(4) {
        for u in (x..r).step_by(4) {
            let w = (u + 4).min(r);
            let h = (v + 4).min(b);
            let mut used = false;
            let mut opaque = true;
            for j in v..h {
                for i in u..w {
                    let k = sample(i, j);
                    if k == 0 {
                        opaque = false;
                        continue;
                    }
                    used = true;
                    let edge = |i: i32, j: i32| place(i as f32, j as f32);
                    for (dx, dy, ax, ay, bx, by) in [
                        (-1, 0, 0, 0, 0, 1),
                        (1, 0, 1, 1, 1, 0),
                        (0, -1, 1, 0, 0, 0),
                        (0, 1, 0, 1, 1, 1),
                    ] {
                        if sample(i + dx, j + dy) == 0 {
                            let a = edge(i + ax, j + ay);
                            let b = edge(i + bx, j + by);
                            let inset = |[x, y, z]: Point| [x, y - 3.2, z - 3.8];
                            m.quad([a, b, inset(b), inset(a)], Ink(k));
                        }
                    }
                }
            }
            if used {
                let (l, t, r, b) = (u as f32, v as f32, w as f32, h as f32);
                let uv = [[l, t], [r, t], [r, b], [l, b]];
                m.quad(
                    uv.map(|[x, y]| place(x, y)),
                    if back_bank.is_some() && opaque {
                        Paint::Texture(uv)
                    } else {
                        Paint::Cutout(uv)
                    },
                );
            }
        }
    }
}

fn stall(m: &mut Model, map: &Map<'_>, p: Site, style: Canopy) {
    pavilion(m, p, style);
    let (width, top, axis, bottom, color) = match style {
        Canopy::Green => (44, 79, 107., 135, Ink(186)),
        Canopy::Yellow => (33, 80, 106., 133, Ink(108)),
        _ => (48, 264, 289., 315, Ink(186)),
    };
    p.loft::<12>(
        m,
        [0., -27.],
        &[
            [20., 17., 37.],
            [20., 15., 45.],
            [16., 12., 51.],
            [6., 5., 55.],
        ],
        |_, k| if k >= 2 { color } else { AMBER },
    );
    let cx = p.x as i32;
    badge(
        m,
        map,
        [cx - width, top, cx + width, bottom],
        None,
        |u, v| {
            let x = u - p.x;
            let y = v - axis;
            let dome = (-((x / 20.).powi(2) + (y / 19.).powi(2))).exp();
            let scroll = (-(((x.abs() - 31.) / 8.).powi(2) + ((y - 6.) / 9.).powi(2))).exp();
            let d = 9.4 * dome + 4. * scroll;
            p.at(x, -8. + 0.64 * y + 0.73 * d, 58. - 0.766 * y + 0.66 * d)
        },
    );
}

fn counter(m: &mut Model, x: f32, style: Canopy) {
    let p = Site::new(x, 176.);
    let yellow = style == Canopy::Yellow;
    let r = if yellow { 25. } else { 40. };
    let (ledge, front, edging) = if yellow {
        (
            rect(x - 24., 168., x + 24., 175.),
            rect(x - 24., 175., x + 24., 183.),
            Ink(108),
        )
    } else {
        (
            rect(x - 39., 168., x + 39., 176.),
            rect(x - 38., 175., x + 38., 183.),
            AMBER,
        )
    };
    for u in [-r + 3., r - 3.] {
        p.block(
            m,
            [u - 2., -4., 0.],
            [u + 2., 5., 12.],
            [AMBER, OAK, LINING],
        );
    }
    p.block(m, [-r + 2., -5., 2.], [r - 2., 5., 10.], [WOOD, front, OAK]);
    p.block(
        m,
        [-r - 1., -7., 10.],
        [r + 1., 7., 12.],
        [ledge, edging, LINING],
    );
    if yellow {
        for v in [-22., 18.] {
            p.block(m, [v, -8., 11.], [v + 4., -4., 19.], [CREAM, AMBER, OAK]);
        }
    } else {
        for u in [-12., 12.] {
            p.block(
                m,
                [u - 8., -7., 12.],
                [u + 8., 7.3, 12.6],
                [rect(316., 168., 332., 176.), RED, RED],
            );
            p.block(
                m,
                [u - 8., 7., 4.],
                [u + 8., 7.3, 12.1],
                [RED, rect(316., 176., 332., 183.), RED],
            );
        }
    }
}

fn chest(m: &mut Model, x: f32, s: f32, safe: bool) {
    let p = Site::placed(
        x + s * if safe { 40. } else { 46. },
        if safe { 167. } else { 164. },
        1.,
        -s * 0.36,
    );
    // Each half of the source painting is foreshortened towards the shop.
    let panel = |uv: [[f32; 2]; 4]| Paint::Texture(uv.map(|[dx, y]| [x - s * dx, y]));
    let (front, lid) = if safe {
        (
            panel([[-50., 161.], [-39., 169.], [-39., 178.], [-50., 169.]]),
            panel([[-49., 144.], [-35., 138.], [-35., 149.], [-49., 155.]]),
        )
    } else {
        (
            panel([[-60., 155.], [-45., 162.], [-45., 174.], [-60., 167.]]),
            panel([[-52., 133.], [-36., 139.], [-37., 152.], [-52., 145.]]),
        )
    };
    p.block(m, [-10., -6., 0.], [10., 7., 12.], [INSIDE, front, WOOD]);
    p.block(m, [-10., -8., 12.], [10., -6., 28.], [OAK, lid, OAK]);
    for u in [-9., 9.] {
        p.block(m, [u - 1., -7., 0.], [u + 1., 8., 13.], [CREAM, AMBER, OAK]);
        p.block(
            m,
            [u - 1., -8., 12.],
            [u + 1., -6., 28.],
            [CREAM, AMBER, OAK],
        );
    }
    p.block(m, [-10., -8., 27.], [10., -6., 29.], [GOLD, AMBER, LINING]);
    p.block(m, [-10., 6., 10.], [10., 8., 12.], [AMBER, OAK, OAK]);
    if safe {
        p.loft::<8>(
            m,
            [0., 0.],
            &[[8., 6., 11.], [8., 6., 14.], [5., 4., 17.], [4., 3., 21.]],
            |i, k| Detail([187, 190, 189, 191][(i + k) % 4]),
        );
        p.block(m, [-2., 3., 14.], [2., 4., 18.], [Detail(182); 3]);
    } else {
        for n in 0..12 {
            let center = [(n % 4) as f32 * 4.3 - 6.45, (n / 4) as f32 * 3.2 - 3.2];
            p.loft::<5>(
                m,
                center,
                &[
                    [2., 2., 12.],
                    [2.25, 2.25, 14.],
                    [1., 1., 15. + (n % 3) as f32],
                ],
                |i, k| Detail([219, 93, 84, 186, 95][(n + k + usize::from(i == 2)) % 5]),
            );
        }
    }
}

fn sign(m: &mut Model, x: f32, d: f32) {
    let p = Site::placed(x, 181., 1., -0.15 * d);
    for a in [-8., 5.] {
        p.block(m, [a, -2., 0.], [a + 3., 1., 24.], [GOLD, WOOD, OAK]);
    }
    for (z, y) in [(5., 170.), (15., 158.)] {
        let board = rect(x - 8., y, x + 8., y + 5.);
        p.block(m, [-9., 0., z], [9., 3., z + 7.5], [AMBER, board, LINING]);
    }
    let at = |x, y, z| p.at(x * d, y, z);
    m.tri([at(9., 3., 24.), at(15., 3., 18.), at(9., 3., 13.)], ORANGE);
    for z in [13., 24.] {
        m.quad(
            [
                at(9., 0., z),
                at(15., 0., 18.),
                at(15., 3., 18.),
                at(9., 3., z),
            ],
            if z > 20. { GOLD } else { LINING },
        );
    }
}

// Recesses have their own floor, jambs, back wall and a continuous vault.
// The feet of the arch always meet the sill, even on the smallest house.
fn opening(m: &mut Model, p: Site, r: f32, h: f32, [trim, inner, shadow]: [Paint; 3]) {
    p.block(m, [-r - 2., -17., 0.], [r + 2., 2., 1.], [shadow; 3]);
    p.block(
        m,
        [-r - 1., -17., 0.],
        [r + 1., -16., h + r + 1.],
        [shadow; 3],
    );
    for s in [-1., 1.] {
        let x = s * (r + 2.);
        p.block(m, [x - 2., -17., 0.], [x + 2., 2., h], [trim, trim, inner]);
    }
    for i in 0..12 {
        let arc = |index: usize, d: f32, y: f32| {
            let (sin, cos) = (TAU * index as f32 / 24.).sin_cos();
            p.at(d * cos, y, h + d * sin)
        };
        let a = arc(i, r, 2.);
        let b = arc(i + 1, r, 2.);
        let c = arc(i + 1, r + 4., 2.);
        let d = arc(i, r + 4., 2.);
        m.quad([a, b, c, d], if i % 3 == 0 { inner } else { trim });
        m.quad([a, b, arc(i + 1, r, -16.), arc(i, r, -16.)], inner);
        m.quad([c, d, arc(i, r + 4., -16.), arc(i + 1, r + 4., -16.)], trim);
    }
}

fn hall(m: &mut Model, map: &Map<'_>) {
    let p = Site::new(180., 160.);
    p.loft::<14>(
        m,
        [0., -36.],
        &[
            [44., 18., 0.],
            [46., 18., 18.],
            [39., 18., 38.],
            [27., 15., 54.],
            [13., 8., 62.],
        ],
        |i, k| {
            Ink([
                [130, 131, 133],
                [132, 133, 135],
                [134, 136, 137],
                [139, 140, 138],
                [141, 142, 143],
            ][k][i % 3])
        },
    );
    opening(m, p, 16., 18., [Ink(141), Ink(136), Ink(129)]);
    for s in [-1., 1.] {
        // Three courses of the original masonry wrap each buttress.
        let x = s * 31.;
        for j in 0..3 {
            let z = j as f32 * 12.;
            let dx = 11. - j as f32;
            let y = 159. - j as f32 * 12.;
            let u = 180. + x;
            p.block(
                m,
                [x - dx, -28., z],
                [x + dx, -j as f32 * 1.6, z + 12.],
                [Ink(139), rect(u - dx, y - 12., u + dx, y), Ink(132)],
            );
            p.block(
                m,
                [x - dx - 1., -9., z + 10.],
                [x + dx + 1., 1. - j as f32 * 1.6, z + 12.2],
                [Ink(140), Ink(136), Ink(132)],
            );
        }
        let x = s * 40.;
        p.loft::<7>(
            m,
            [x, -14.],
            &[[8., 9., 0.], [6., 8., 19.], [3., 5., 31.]],
            |i, k| Ink([132, 136, 138, 139][(i + k) % 4]),
        );
    }
    p.block(
        m,
        [-21., 0., 0.],
        [21., 24., 6.],
        [
            rect(159., 154., 201., 177.),
            rect(162., 177., 198., 182.),
            Ink(139),
        ],
    );
    badge(m, map, [143, 79, 217, 133], None, |u, v| {
        let dx = u - p.x;
        let h = 133. - v;
        let d = 14. * (1. - (dx / 38.).powi(2)).max(0.);
        let z = 34. + h * 0.68 + d;
        p.at(dx, v - p.y + z * 0.663325, z)
    });
}

fn vault(m: &mut Model, map: &Map<'_>) {
    let p = Site::new(520., 159.);
    p.loft::<12>(
        m,
        [0., -35.],
        &[
            [41., 17., 0.],
            [42., 17., 21.],
            [31., 17., 39.],
            [14., 11., 56.],
        ],
        |i, j| Ink([113, 114, 115, 116][(i + j) % 4]),
    );
    opening(m, p, 11., 12., [Ink(115), Ink(114), Ink(113)]);
    for s in [-1., 1.] {
        let x = s * 24.;
        let u = 520. + x;
        p.block(
            m,
            [x - 10., -26., 0.],
            [x + 10., 0., 26.],
            [Ink(116), rect(u - 8., 130., u + 8., 155.), Ink(114)],
        );
        for z in [4., 11., 19.] {
            p.block(
                m,
                [x - 10.4, -17., z],
                [x + 10.4, 1., z + 2.],
                [Ink(118), Ink(117), Ink(115)],
            );
        }
    }
    // The eyes and chin of this storefront cross the plane boundary.
    badge(m, map, [484, 79, 556, 134], Some(7), |u, v| {
        let dx = u - p.x;
        let d = 14. * (1. - (dx / 36.).powi(2)).max(0.);
        let z = 34. + (134. - v) * 0.67 + d;
        p.at(dx, v - p.y + z * 0.663325, z)
    });
    let stand = Site::new(520., 176.);
    stand.block(
        m,
        [-23., -6., 0.],
        [23., 7., 11.],
        [Ink(117), rect(497., 175., 543., 183.), Ink(113)],
    );
    stand.block(
        m,
        [-24., -7., 11.],
        [24., 7., 13.],
        [rect(496., 168., 544., 175.), Ink(117), Ink(114)],
    );
}

fn arch(m: &mut Model, map: &Map<'_>) {
    let p = Site::new(272., 341.);
    p.loft::<12>(
        m,
        [0., -27.],
        &[[27., 9., 0.], [28., 9., 13.], [20., 8., 19.], [8., 6., 22.]],
        |i, k| Ink([154, 156, 157, 158][(i + k) % 4]),
    );
    opening(m, p, 11., 12., [Ink(158), Ink(151), Ink(145)]);
    for s in [-1., 1.] {
        p.loft::<8>(
            m,
            [s * 19., -8.],
            &[[4., 8., 0.], [6., 9., 8.], [8., 10., 17.], [8., 9., 25.]],
            |i, k| Ink([156, 157, 158, 159][(i + k) % 4]),
        );
    }
    badge(m, map, [241, 295, 303, 320], None, |u, v| {
        let dx = u - p.x;
        let z = 30. + (320. - v) * 0.54 + 5. * (1. - (dx / 31.).powi(2));
        p.at(dx, v - p.y + 0.663325 * z, z)
    });
}

fn dojo(m: &mut Model, map: &Map<'_>) {
    let p = Site::new(496., 340.);
    let stone = |i: usize, k: usize| Ink([17, 21, 22, 24, 25, 27][(k + i % 3).min(5)]);
    p.loft::<14>(
        m,
        [0., -36.],
        &[
            [52., 18., 0.],
            [49., 17., 16.],
            [42., 15., 25.],
            [24., 12., 39.],
            [18., 9., 44.],
        ],
        stone,
    );
    p.loft::<12>(
        m,
        [0., -33.],
        &[[18., 10., 39.], [19., 11., 43.], [16., 9., 45.]],
        |_, k| Ink([21, 27, 25][k]),
    );
    opening(m, p, 19., 11., [Ink(137), Ink(134), Ink(129)]);
    for s in [-1., 1.] {
        let u = s * 32.;
        p.block(
            m,
            [u - 10., -28., 0.],
            [u + 10., -2., 28.],
            [Ink(141), Ink(137), Ink(130)],
        );
        // Stagger the rock courses under each sloping wing.
        for (x, y, z, rx, ry, h) in [
            (54., -27., 0., 13., 10., 17.),
            (61., -18., 0., 9., 9., 12.),
            (46., -15., 0., 11., 10., 15.),
            (37., -5., 0., 9., 9., 12.),
            (29., -1., 0., 7., 6., 8.),
            (41., -4., 10., 9., 7., 11.),
            (56., -24., 13., 10., 7., 11.),
            (49., -14., 12., 11., 9., 13.),
            (32., -4., 9., 7., 5., 8.),
            (38., -9., 19., 8., 6., 9.),
        ] {
            p.loft::<6>(
                m,
                [s * x, y],
                &[
                    [rx * 0.9, ry * 0.9, z],
                    [rx, ry, z + 0.35 * h],
                    [rx * 0.74, ry * 0.73, z + 0.86 * h],
                    [rx * 0.41, ry * 0.41, z + h],
                ],
                stone,
            );
        }
        for (x, y, h) in [(21., -36., 56.), (43., -29., 55.), (54., -16., 38.)] {
            p.loft::<6>(
                m,
                [x * s, y],
                &[
                    [3., 3., 1.],
                    [3., 3., h - 8.],
                    [2., 2., h - 3.],
                    [0.8, 0.8, h],
                ],
                |i, k| Ink([130, 134, 137, 138, 140, 142][k + i % 3]),
            );
        }
        // Two courses of overlapping terracotta tiles, rising towards the
        // outward tips of the bones in the original foreground painting.
        let edge = |t: f32, v: f32| {
            let x = 25. + 31. * t + v * (4. + 4. * t);
            let z = 39. + 12. * t - 12. * v + 3. * t * t;
            let y = 296. - 13. * t + v * (20. - 3. * t);
            p.at(s * x, y - p.y + z * 0.663325, z)
        };
        for n in 0..8 {
            let l = n as f32 / 8.;
            let r = l + 0.125;
            for j in 0..2 {
                let top = 0.5 * j as f32;
                let bottom = top + 0.54;
                let [a, b, c, d] = [edge(l, top), edge(r, top), edge(r, bottom), edge(l, bottom)];
                let lower = |[x, y, z]: Point| [x, y, z - 2.5];
                m.quad([a, b, c, d], Ink([132, 133, 136][(n + j) % 3]));
                m.quad([d, c, lower(c), lower(d)], Ink(131));
                if n == 7 {
                    m.quad([b, c, lower(c), lower(b)], Ink(130));
                }
            }
        }
        let u = 496. + s * 16.;
        p.block(
            m,
            [s * 16. - 7., 2.5, 7.],
            [s * 16. + 7., 4.5, 31.],
            [GOLD, rect(u - 6., 315., u + 6., 334.), Ink(132)],
        );
    }
    badge(m, map, [426, 280, 566, 319], None, |u, v| {
        let dx = u - p.x;
        let z = 40. + (316. - v) * 0.71 + 8. * (1. - (dx / 69.).powi(2));
        p.at(dx, v - p.y + 0.663325 * z, z)
    });
}
