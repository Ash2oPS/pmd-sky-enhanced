//! Separate boulders, palm trunks and fans for both shore paintings. The
//! cave is hollow: its barrel, lintel and jambs do not share a height field.
use super::{Map, Model, Paint};
use std::f32::consts::{PI, TAU};

fn mirror(i: i32, n: i32) -> i32 {
    n - (i.rem_euclid(2 * n) - n).abs()
}

pub(super) fn floor(map: &Map<'_>, x: i32, y: i32) -> Option<u8> {
    if y < 168 {
        if (240..=554).contains(&x) && map.front(x, y) == 0 {
            return None;
        }
        return Some(map.back(240 + mirror(x - 240, 155), y));
    }
    let sand = map.back(x, y);
    if match map.id {
        11 => matches!(sand, 156..=158),
        _ => matches!(sand, 154 | 155 | 157),
    } {
        return (map.front(x, y) != 0).then_some(sand);
    }
    Some(map.back(332 + mirror(x - 332, 102), 190 + mirror(y - 190, 76)))
}

struct Pattern(u32);
impl Pattern {
    fn between(&mut self, a: f32, b: f32) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        a + (b - a) * ((self.0 >> 8) as f32 / 16777216.)
    }
}

fn stone(m: &mut Model, [x, y, rx, ry, h, base]: [f32; 6]) {
    // Anchor each seed to its own footprint, never to the crop or draw order.
    let mut random = Pattern((x * 593. + y * 7907. + h * 31.) as u32);
    let mut r = |a, b| random.between(a, b);
    let n = if rx < 6. {
        6
    } else if rx < 16. {
        7
    } else {
        9
    };
    let phase = r(-0.3, 0.3);
    let turn = r(-0.25, 0.25);
    let tilt = r(-0.25, 0.27);
    let lean = r(-0.22, 0.11);
    let bevel = r(0.43, 0.68);
    let slope = r(-0.14, 0.16);
    let fall = r(-0.12, 0.08);
    let mut outline = [[0.; 3]; 9];
    for (i, p) in outline.iter_mut().take(n).enumerate() {
        *p = [
            phase + (i as f32 + r(-0.16, 0.16)) * TAU / n as f32,
            r(0.85, 1.15),
            r(0.86, 1.13),
        ];
    }
    let large = [
        [0., 0.92],
        [0.2, 1.05],
        [0.54, 0.94],
        [0.78, 0.83],
        [0.96, bevel],
        [1., bevel * 0.52],
    ];
    let small = [[0., 0.86], [0.42, 1.], [0.84, 0.74], [1., 0.38]];
    let levels = if rx > 20. { &large[..] } else { &small[..] };
    let key = r(1., 255.) as u8;
    let mut ring = [[0.; 3]; 9];
    for (j, &[t, radius]) in levels.iter().enumerate() {
        let last = ring;
        for (pt, &[theta, sx, sy]) in ring.iter_mut().zip(&outline).take(n) {
            let (sin, cos) = (theta + turn * t).sin_cos();
            let u = cos * sx * radius * r(0.9, 1.10);
            let v = sin * sy * radius * r(0.9, 1.10);
            let z = if j == 0 {
                0.
            } else if t == 1. {
                1.
            } else {
                t + r(-0.045, 0.045)
            };
            *pt = [
                x + rx * (u + t * tilt),
                y + ry * (v + t * lean),
                base + h * (z + t * (u * slope + v * fall)),
            ];
        }
        if j == 0 {
            continue;
        }
        for i in 0..n {
            let k = (i + 1) % n;
            let mut corners = [last[i], last[k], ring[k], ring[i]];
            if r(0., 1.) > 0.5 {
                corners.rotate_left(1);
            }
            m.crag(corners, base, h, key);
        }
    }
    let peak = [x + tilt * rx, y + lean * ry, base + 1.015 * h];
    // Two cap triangles share the peak and the middle spoke.
    for i in (0..n).step_by(2) {
        m.crag(
            [peak, ring[i], ring[(i + 1) % n], ring[(i + 2).min(n) % n]],
            base,
            h,
            key,
        );
    }
}

// Short, folded blades around the four palm roots and on the two small
// clumps in the sand. The bases meet well below the tips at every angle.
fn tuft(m: &mut Model, x: f32, y: f32, scale: f32, day: bool) {
    let colors = if day {
        [100, 102, 104, 106, 108]
    } else {
        [83, 85, 87, 89, 92]
    };
    for i in 0..13 {
        let (s, c) = (x + 2.399963 * i as f32).sin_cos();
        let r = scale * (10.3 - 0.44 * i as f32);
        let h = scale * (3.4 + 0.78 * i as f32);
        let at = |d: f32, w: f32, z| {
            [
                x + r * c * d - w * s * scale,
                y + r * s * d + w * c * scale,
                z,
            ]
        };
        let center = at(0.55, 0., h);
        let toe = at(0.1, 0., 0.);
        let tip = at(1., 0., h * 0.84);
        for side in [-1., 1.] {
            let shoulder = at(0.61, side * 3.25, h * 0.53);
            let k = (i / 4 + usize::from(side < 0.)).min(4);
            m.quad([center, toe, shoulder, tip], Paint::Leaf(colors[k]));
            if i < 5 {
                m.tri(
                    [toe, shoulder, at(0.81, side * 2., 0.)],
                    Paint::Leaf(colors[0]),
                );
            }
        }
    }
}

fn palm(m: &mut Model, x: f32, y: f32, h: f32, bend: f32, shift: f32, day: bool) {
    for [dx, dy, size] in [[-8., 1., 0.88], [6., 5., 1.], [2., -3., 0.72]] {
        tuft(m, x + dx, y + dy, size, day);
    }
    let trunk = |u: f32, a: f32| {
        let r = 3.1 - 1.6 * u;
        [
            x + bend * u * u + r * a.cos(),
            y + shift * u + r * a.sin(),
            u * h - 1.,
        ]
    };
    for j in 0..13 {
        let bottom = j as f32 / 13.;
        let top = (j + 1) as f32 / 13.;
        for i in 0..7 {
            let a = i as f32 * TAU / 7.;
            let b = (i + 1) as f32 * TAU / 7.;
            let k = if day {
                [101, 72, 88][j % 3]
            } else {
                [84, 91, 105][j % 3]
            };
            m.quad(
                [
                    trunk(bottom, a),
                    trunk(bottom, b),
                    trunk(top, b),
                    trunk(top, a),
                ],
                Paint::Ink(k),
            );
        }
    }
    let mut pattern = Pattern(x as u32);
    let mut r = |a, b| pattern.between(a, b);
    for j in 0..14 {
        let a = j as f32 * 2.399963;
        let (sin, cos) = a.sin_cos();
        let rank = j as f32 / 14.;
        let length = r(34., 46.) * (1. - rank * 0.46);
        let lift = r(9., 19.) + rank * 8.;
        let drop = (1. - rank) * r(16., 32.);
        let width = r(4.7, 7.2);
        let kink = r(-12., 10.);
        let leaf = |t: f32, v: f32| {
            let u = length * t;
            let z = (t * PI).sin().max(0.).sqrt();
            let d = kink * t * t + v * width * z;
            [
                x + bend + cos * u - sin * d,
                y + shift + sin * u + cos * d,
                h - 1. + lift * (PI * 0.88 * t).sin() - drop * t * t - v.abs() * width * 0.51 * z,
            ]
        };
        let light = if day {
            [102, 103, 104, 106, 108]
        } else {
            [85, 86, 87, 89, 92]
        };
        for k in 0..7 {
            let s = k as f32 / 7.;
            let t = (k + 1) as f32 / 7.;
            for side in [-1., 1.] {
                let b = leaf(t, side);
                let c = leaf(s, side * if k % 3 == 0 { 0.72 } else { 1. });
                let level = usize::from(side < 0.) + (j / 5) + usize::from(k < 2);
                let ink = Paint::Leaf(light[level]);
                m.quad([leaf(s, 0.), leaf(t, 0.), b, c], ink);
                if matches!(k, 1 | 3 | 5) {
                    let mut tip = leaf((t + 0.062).min(1.), side * r(1.24, 1.46));
                    tip[2] -= r(1., 2.4);
                    m.tri([c, b, tip], ink);
                }
            }
        }
    }
}

pub(super) fn build(m: &mut Model, map: &Map<'_>) {
    let day = map.id == 11;
    // Ledge faces pick up the natural colour variations of the cliff on
    // this map. The material tile contains indices, never fixed RGB values.
    for y in 0..32 {
        for x in 0..32 {
            m.stone.push(map.ink(124 + x, 92 + y));
        }
    }
    let dark = Paint::Ink(if day { 97 } else { 138 });
    for i in 0..12 {
        let edge = |j: i32, v: f32| {
            let (s, c) = (j as f32 * PI / 12.).sin_cos();
            [75. + 33. * c, v, 49. * s - 2.]
        };
        m.quad(
            [
                edge(i, 161.),
                edge(i, 191.),
                edge(i + 1, 191.),
                edge(i + 1, 161.),
            ],
            dark,
        );
        m.tri([[75., 161., -2.], edge(i, 161.), edge(i + 1, 161.)], dark);
    }
    for [x, y, a, b, h] in [
        [1., 125., 51., 45., 111.],
        [32., 122., 33., 36., 119.],
        [70., 118., 36., 36., 91.],
        [109., 118., 33., 39., 96.],
        [144., 120., 36., 40., 110.],
        [186., 137., 32., 33., 83.],
        [214., 139., 20., 25., 42.],
        [135., 151., 35., 31., 70.],
        [169., 162., 29., 22., 55.],
        [112., 170., 21., 21., 44.],
        [36., 162., 23., 30., 70.],
        [14., 198., 35., 49., 76.],
        [46., 208., 20., 23., 25.],
        [621., 138., 38., 41., 54.],
        [660., 132., 35., 40., 98.],
        [711., 122., 45., 42., 112.],
        [754., 139., 40., 55., 80.],
        [783., 127., 56., 41., 102.],
        [600., 150., 21., 15., 32.],
        [689., 168., 41., 20., 43.],
        [198., 319., 39., 36., 75.],
        [230., 323., 33., 33., 55.],
        [270., 326., 30., 22., 41.],
        [305., 323., 25., 19., 26.],
        [158., 342., 32., 47., 37.],
        [77., 331., 44., 30., 37.],
        [475., 335., 24., 34., 42.],
        [519., 325., 36., 41., 74.],
        [565., 335., 32., 32., 57.],
        [680., 332., 56., 41., 79.],
        [738., 306., 46., 50., 84.],
        [778., 265., 44., 49., 106.],
        [122., 386., 46., 35., 61.],
        [416., 386., 45., 39., 68.],
        [35., 292., 51., 46., 103.],
    ] {
        stone(m, [x, y, a, b, h, -3.]);
    }
    stone(m, [75., 167., 40., 25., 38., 40.]);
    for [x, y, r, h] in [
        [152., 169., 21., 21.],
        [174., 171., 15., 20.],
        [183., 154., 16., 22.],
        [107., 190., 10., 15.],
        [211., 151., 16., 14.],
        [137., 178., 9., 12.],
        [55., 208., 13., 10.],
        [596., 162., 16., 13.],
        [682., 172., 21., 9.],
        [734., 189., 19., 12.],
        [676., 167., 19., 16.],
        [618., 166., 10., 10.],
        [770., 173., 25., 28.],
        [449., 232., 6., 13.],
        [204., 181., 10., 21.],
        [297., 177., 5., 8.],
        [317., 180., 10., 12.],
        [638., 180., 11., 13.],
        [235., 132., 6., 10.],
        [262., 105., 5., 6.],
        [254., 111., 13., 18.],
        [580., 152., 8., 12.],
        [102., 176., 13., 37.],
        [98., 183., 8., 19.],
        [53., 178., 10., 32.],
        [52., 191., 10., 13.],
        [41., 194., 13., 38.],
        [140., 184., 16., 17.],
        [194., 164., 14., 14.],
        [155., 187., 7., 8.],
        [197., 153., 16., 34.],
        [38., 214., 14., 24.],
        [126., 171., 18., 33.],
        [243., 108., 5., 7.],
        [271., 119., 4., 5.],
    ] {
        stone(m, [x, y, r, r * 0.83, h, -1.]);
    }
    let mut rubble = Pattern(8735);
    for [x, y, r] in [
        [166., 176., 28.],
        [216., 154., 15.],
        [110., 190., 16.],
        [77., 197., 26.],
        [625., 176., 29.],
        [198., 309., 40.],
        [288., 319., 40.],
        [502., 313., 34.],
    ] {
        for _ in 0..10 {
            let a = rubble.between(1.4, 4.6);
            stone(
                m,
                [
                    x + rubble.between(-r, r),
                    y + rubble.between(-5., 10.),
                    a,
                    a * 0.83,
                    a * 1.14,
                    -0.5,
                ],
            );
        }
    }
    for [x, y, h, u, v] in [
        [366., 318., 73., -14., -3.],
        [399., 326., 59., 7., -8.],
        [104., 320., 67., 8., -2.],
        [73., 317., 55., -10., -6.],
    ] {
        palm(m, x, y, h, u, v, day);
    }
    for (x, y) in [(564, 181), (589, 279)] {
        if map.front(x, y) != 0 {
            tuft(m, x as f32, y as f32 + 6., 1.06, day);
        }
    }
}
