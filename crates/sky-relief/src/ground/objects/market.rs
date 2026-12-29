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
            sign(m, 412., 1.);
        }
        (2 | 324, 672, 504) => {
            for (x, y, s, a) in [
                (104., 124., 0.80, -0.12),
                (352., 100., 0.80, -0.10),
                (600., 124., 0.80, 0.09),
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
    yard::build(m, map);
    pinwheels::build(m, map);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Canopy {
    Green,
    Yellow,
    Wings,
    Striped,
    Small,
}

mod pinwheels;
mod tents;
mod yard;
pub(super) use pinwheels::{ROTOR_FACES, covers, rotors};
use tents::{pavilion, stall};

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
    // Keep an exact outline, but only spend a vertex on a change of
    // curvature or ink. Straight runs share one side instead of one per dot.
    const STEP: i32 = 6;
    for v in (y..b).step_by(STEP as usize) {
        for u in (x..r).step_by(STEP as usize) {
            let w = (u + STEP).min(r);
            let h = (v + STEP).min(b);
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
                    for (dx, dy) in [(-1_i32, 0_i32), (1, 0), (0, -1), (0, 1)] {
                        // A shared chart edge needs just one wall. Leave it
                        // to the panel on its left or above.
                        if ((i == x && dx < 0) || (j == y && dy < 0))
                            && map.front(i + dx, j + dy) >> 4 == k >> 4
                        {
                            continue;
                        }
                        let (sx, sy) = (dy.abs(), dx.abs());
                        let exposed = |n: i32| {
                            let (tx, ty) = (i + n * sx, j + n * sy);
                            (u..w).contains(&tx)
                                && (v..h).contains(&ty)
                                && sample(tx, ty) == k
                                && sample(tx + dx, ty + dy) == 0
                        };
                        if sample(i + dx, j + dy) != 0 || exposed(-1) {
                            continue;
                        }
                        let mut len = 1;
                        while exposed(len) {
                            len += 1;
                        }
                        let (tx, ty) = (i + dx.max(0), j + dy.max(0));
                        let a = place(tx as f32, ty as f32);
                        let b = place((tx + sx * len) as f32, (ty + sy * len) as f32);
                        let inset = |[x, y, z]: Point| [x, y - 3.2, z - 3.8];
                        m.quad([a, b, inset(b), inset(a)], Ink(k));
                    }
                }
            }
            if used {
                let (l, t, r, b) = (u as f32, v as f32, w as f32, h as f32);
                let uv = [[l, t], [r, t], [r, b], [l, b]];
                m.quad(
                    uv.map(|[x, y]| place(x, y)),
                    if opaque {
                        Paint::Texture(uv)
                    } else {
                        Paint::Cutout(uv)
                    },
                );
            }
        }
    }
}

fn counter(m: &mut Model, x: f32, style: Canopy) {
    let p = Site::new(x, 176.);
    let yellow = style == Canopy::Yellow;
    let r = if yellow { 25. } else { 40. };
    let (ledge, front, edging) = if yellow {
        (
            rect(x - 23., 163., x + 23., 168.),
            rect(x - 24., 168., x + 24., 183.),
            Ink(108),
        )
    } else {
        (
            rect(x - 3., 168., x + 3., 176.),
            rect(x - 3., 175., x + 3., 183.),
            AMBER,
        )
    };
    for u in [-r + 3., r - 3.] {
        p.block(
            m,
            [u - 2., -4., 0.],
            [u + 2., 4.5, 10.],
            [AMBER, OAK, LINING],
        );
    }
    p.block(m, [-r + 2., -5., 2.], [r - 2., 5., 10.], [WOOD, front, OAK]);
    p.block(
        m,
        [-r - 1., -7., 10.],
        [r + 1., 7., 12.25],
        [ledge, edging, LINING],
    );
    if yellow {
        for v in [-22., 18.] {
            p.block(
                m,
                [v - 1., -8., 11.],
                [v + 5., -4., 18.],
                [Ink(111), Ink(104), Ink(101)],
            );
        }
        for u in [-8., 8.] {
            p.block(
                m,
                [u - 3.6, 4., 1.],
                [u + 3.6, 7.6, 10.],
                [Ink(108), Ink(110), Ink(104)],
            );
        }
    } else {
        for u in [-12., 12.] {
            // The cloth turns around the edge in one continuous fold.
            let cloth = [
                (-7., 12.45, 168.),
                (6.6, 12.45, 175.),
                (7.7, 11.3, 176.),
                (8.1, 3.8, 183.),
            ];
            for &[(a, h, y), (b, k, v)] in cloth.array_windows::<2>() {
                m.quad(
                    [
                        p.at(u - 8., a, h),
                        p.at(u + 8., a, h),
                        p.at(u + 8., b, k),
                        p.at(u - 8., b, k),
                    ],
                    rect(x + u - 8., y, x + u + 8., v),
                );
            }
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
    p.block(m, [-8., -6., 0.], [8., 6., 12.], [INSIDE, front, WOOD]);
    p.block(m, [-8., -8., 12.], [8., -6., 27.], [OAK, lid, OAK]);
    for u in [-9., 9.] {
        p.block(m, [u - 1., -7., 0.], [u + 1., 8., 12.], [CREAM, AMBER, OAK]);
        p.block(
            m,
            [u - 1., -8., 12.],
            [u + 1., -6., 27.],
            [CREAM, AMBER, OAK],
        );
    }
    p.block(m, [-10., -8., 27.], [10., -6., 29.], [GOLD, AMBER, LINING]);
    p.block(m, [-8., 6., 10.], [8., 8., 12.], [AMBER, OAK, OAK]);
    if safe {
        p.loft::<8>(
            m,
            [0., 0.],
            &[[8., 6., 11.], [8., 6., 14.], [5., 4., 17.], [4., 3., 21.]],
            |i, k| Ink([187, 188, 190, 189, 191][k + (i % 3 == 0) as usize]),
        );
        let label = rect(x + s * 40., 150., x + s * 33., 156.);
        m.quad(
            [
                p.at(-3.7, 1., 21.6),
                p.at(3.7, 1., 21.6),
                p.at(3.7, 5.6, 16.),
                p.at(-3.7, 5.6, 16.),
            ],
            label,
        );
    } else {
        // A jewel keeps its own colour, with one highlight on the upper
        // facet. Each colour comes from the chest itself, never the river.
        for (n, key) in [119, 115, 124, 125, 124, 119, 115, 119, 115, 125]
            .into_iter()
            .enumerate()
        {
            let row = n / 4;
            let center = [
                (n % 4) as f32 * 4.2 - 6.3 + if row == 2 { 4.2 } else { 0. },
                row as f32 * 4. - 3.8,
            ];
            p.loft::<4>(
                m,
                center,
                &[
                    [2.3, 2.3, 12.],
                    [2.5, 2.5, 14.],
                    [1.1, 1.1, 15.8 + (n % 3) as f32],
                ],
                |i, k| {
                    if k == 2 {
                        Detail(126)
                    } else if i == 0 {
                        Detail(key)
                    } else {
                        Ink(key)
                    }
                },
            );
        }
    }
}

fn sign(m: &mut Model, x: f32, d: f32) {
    let p = Site::placed(x, 181., 1., -0.15 * d);
    for a in [-8., 5.] {
        p.block(m, [a, -2., 0.], [a + 3., 1., 27.], [GOLD, WOOD, OAK]);
    }
    // Sample the marks on each board within the wood, excluding the gap
    // between them. The face is tilted back on its pair of uprights.
    let panel = |l: f32, r: f32, y: f32| {
        Paint::Texture([[l, y], [r, y], [r, y + 6.], [l, y + 6.]].map(|[dx, v]| [x - d * dx, v]))
    };
    let at = |x, y, z| p.at(x * d, y, z);
    for (l, r, z, paint) in [
        (-5., 11., 4., panel(3., -10., 169.5)),
        (-10., 5., 15., panel(9., -4., 158.5)),
    ] {
        let a = at(l, 1., z + 9.);
        let b = at(r, 1., z + 9.);
        let c = at(r, 4., z);
        let e = at(l, 4., z);
        let inset = |[x, y, z]: Point| [x, y - 2.2, z - 0.8];
        m.quad([a, b, c, e], paint);
        m.quad([a, b, inset(b), inset(a)], Ink(79));
        m.quad([a, e, inset(e), inset(a)], OAK);
        m.quad([b, c, inset(c), inset(b)], OAK);
        m.quad([e, c, inset(c), inset(e)], OAK);
    }
    let point = at(13., 2.5, 19.5);
    let a = at(5., -0.2, 27.);
    let b = at(5., 5.2, 12.);
    m.tri([a, point, b], Ink(74));
    for (edge, paint) in [(a, Ink(79)), (b, OAK)] {
        let rear = |[x, y, z]: Point| [x, y - 2.2, z - 0.8];
        m.quad([edge, point, rear(point), rear(edge)], paint);
    }
}

// Recesses have their own floor, jambs, back wall and a continuous vault.
// The feet of the arch always meet the sill, even on the smallest house.
fn opening(m: &mut Model, p: Site, r: f32, h: f32, [trim, inner, shadow]: [Paint; 3]) {
    p.block(m, [-r, -17., 0.], [r, 2., 1.], [shadow; 3]);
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
    let roof = |u: f32, v: f32| {
        let dx = u - p.x;
        let h = 133. - v;
        let d = 14. * (1. - (dx / 38.).powi(2)).max(0.);
        let radius = ((dx / 16.).powi(2) + ((v - 102.) / 13.).powi(2)).sqrt();
        let z = 34. + h * 0.68 + d - 9. * (1. - radius).max(0.);
        p.at(dx - 0.085 * z, v - p.y + z * 0.684, z)
    };
    badge(m, map, [143, 79, 217, 133], None, roof);
    // Raise the two carved tips from the stone ring around the recess.
    for s in [-1., 1.] {
        let tip = |u: f32, v: f32, h: f32| {
            let [x, y, z] = roof(180. + u * s, v);
            [x - 0.08 * h, y + 0.70 * h, z + h]
        };
        let a = tip(16., 98., 2.);
        let b = tip(18., 107., 5.);
        let c = tip(23., 101., 8.);
        let d = tip(32., 92., 10.);
        m.tri([a, c, d], Ink(143));
        m.tri([b, c, d], Ink(139));
        m.tri([a, b, c], Ink(141));
        m.tri([b, d, tip(29., 95., 0.)], Ink(134));
    }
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
        // Lean the buttresses into the arch, with a separate bevel along
        // each course. Preserve the bright chain links on their own faces.
        let riser = |u: f32, v: f32, z: f32| p.at(s * u - z * 0.075, v, z);
        for &[(l, r, y, z, t), (a, b, v, h, q)] in [
            (12., 31., 1., 0., 156.),
            (12., 34., 0., 10., 149.),
            (13., 35., -1., 20., 141.),
            (12., 33., -4., 29., 133.),
            (10., 27., -10., 35., 125.),
        ]
        .array_windows::<2>()
        {
            let lower = riser(l, y, z);
            let outer = riser(r, y - 8., z);
            let upper = riser(a, v, h);
            let corner = riser(b, v - 8., h);
            m.quad(
                [upper, corner, outer, lower],
                rect(p.x + s * 13., q, p.x + s * 24., t),
            );
            m.quad(
                [outer, corner, riser(b, -26., h), riser(r, -26., z)],
                Ink(114),
            );
            m.quad(
                [
                    lower,
                    upper,
                    riser(a - 2., v + 0.3, h),
                    riser(l - 2., y + 0.3, z),
                ],
                Ink(118),
            );
        }
    }
    // The eyes and chin of this storefront cross the plane boundary.
    badge(m, map, [484, 79, 556, 134], Some(7), |u, v| {
        let dx = u - p.x;
        let d = 14. * (1. - (dx / 36.).powi(2)).max(0.);
        let z = 39. + (134. - v) * 0.67 + d;
        p.at(dx - 0.078 * z, v - p.y + z * 0.69, z)
    });
    let stand = Site::new(520., 176.);
    stand.block(
        m,
        [-23., -6., 0.],
        [23., 7., 11.],
        [Ink(117), rect(497., 168., 543., 183.), Ink(113)],
    );
    stand.block(
        m,
        [-24., -7., 11.],
        [24., 7., 13.],
        [rect(496., 162., 544., 168.), Ink(127), Ink(114)],
    );
    for x in [-8., 8.] {
        stand.block(
            m,
            [x - 3., 6., 4.],
            [x + 3., 8., 11.],
            [Ink(121), Ink(122), Ink(120)],
        );
    }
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
        let u = 272 + (28. * s) as i32;
        if super::market_floor::bulb(map, u) {
            let lamp = Site::new(u as f32 - 0.8, 355.);
            lamp.loft::<7>(
                m,
                [0., 0.],
                &[[4., 4., 0.], [8., 7., 2.], [5., 5., 4.]],
                |i, k| Ink([1, 3, 6, 8][k + i % 2]),
            );
            lamp.loft::<7>(
                m,
                [0., 0.],
                &[
                    [3.4, 3.4, 3.],
                    [5.3, 5.3, 7.],
                    [4.4, 4.4, 11.],
                    [2.5, 2.5, 13.],
                ],
                |i, k| Ink([101, 106, 108, 111, 110][k + i % 2]),
            );
        }
    }
    let shell = |u: f32, v: f32| {
        let dx = u - p.x;
        let z = 30. + (320. - v) * 0.54 + 5. * (1. - (dx / 31.).powi(2));
        p.at(dx - 0.082 * z, v - p.y + 0.706 * z, z)
    };
    badge(m, map, [241, 295, 303, 320], None, shell);
    for (l, r) in [(243, 260), (284, 301)] {
        badge(m, map, [l, 320, r, 326], None, shell);
    }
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
        for (x, y, h) in [(21., -36., 56.), (43., -29., 55.), (27., -22., 50.)] {
            p.loft::<6>(
                m,
                [x * s - 0.08 * h, y],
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
            p.at(s * x - 0.08 * z, y - p.y + z * 0.70, z)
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
            [Ink(141), rect(u - 6., 317., u + 6., 334.), Ink(132)],
        );
    }
    // The stone crest extends between the fabric banners. The roof ends
    // earlier and recedes toward the tips instead of following the crest.
    let crest = |u: f32, v: f32| {
        let dx = u - p.x;
        let z = 44. + (316. - v) * 0.71 + 10. * (1. - (dx / 24.).powi(2)).max(0.);
        p.at(dx - 0.08 * z, v - p.y + 0.70 * z, z)
    };
    for bounds in [
        [472, 289, 520, 316],
        [488, 316, 504, 320],
        [491, 320, 501, 326],
    ] {
        badge(m, map, bounds, None, crest);
    }
    // Narrow the upper rows to the tiles and horns. The four pole tips
    // in the same foreground have already been built behind the roof.
    for bounds in [
        [426, 282, 449, 288],
        [426, 288, 465, 296],
        [426, 296, 472, 319],
        [542, 282, 566, 288],
        [526, 288, 566, 296],
        [520, 296, 566, 319],
    ] {
        badge(m, map, bounds, None, |u, v| {
            let dx = u - p.x;
            let z = 44. + (316. - v) * 0.71 - 0.12 * (dx.abs() - 24.);
            p.at(dx - 0.08 * z, v - p.y + 0.70 * z, z)
        });
    }
    if map.front(525, 330) >> 4 == 8 {
        p.block(
            m,
            [24., 1., 0.],
            [31., 4., 22.],
            [Ink(141), rect(521., 324., 527., 340.), Ink(130)],
        );
    }
}
