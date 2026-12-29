//! Free-standing scenery on the upper plateau, including both rows of
//! stakes and the flags. All texture coordinates stay in the local crop.
use super::{Map, Model, Paint, Point, TAU, rail, stone};

pub(super) fn build(m: &mut Model, map: &Map<'_>) {
    approach(m, map);
    for side in [-1., 1.] {
        let local = |d: f32| 240. + side * d;
        tree(m, map, local(128.));
        flag(m, map, side);
        for (x, y) in [(52., 238.), (60., 270.), (52., 302.)] {
            stakes(m, map, local(x), y);
        }
        for (d, y, r) in [
            (90., 168., 7.),
            (82., 163., 8.2),
            (73., 169., 9.3),
            (57., 159., 6.7),
            (53., 158., 4.1),
            (26., 177., 4.4),
            (121., 288., 7.6),
            (128., 274., 4.5),
        ] {
            boulder(m, map, local(d), y, r);
        }
        bush(m, map, local(60.), 188., 1.);
        bush(m, map, local(49.), 206., 0.55);
    }
    for (x, y, r) in [
        (121., 169., 5.6),
        (351., 169., 5.6),
        (328., 294., 4.4),
        (199., 322., 4.3),
        (175., 321., 6.5),
        (295., 321., 6.5),
    ] {
        boulder(m, map, x, y, r);
    }
    bush(m, map, 304., 176., 0.55);
    for (x, y) in [(155., 311.), (315., 327.)] {
        let uv = [
            [x - 13., y - 23.],
            [x + 13., y - 23.],
            [x + 13., y + 1.],
            [x - 13., y + 1.],
        ];
        m.quad(
            uv.map(|[u, v]| [u, y + (v - y) * 0.25, (y + 1. - v) * 1.1]),
            Paint::Cutout(uv),
        );
    }
}

// Each riser shares both edges with the treads. Ease the crest back into
// the plateau and the sides of the bluff. The small total drop keeps the
// approach aligned with the native foot positions at either camera edge.
fn approach(m: &mut Model, map: &Map<'_>) {
    let mut row = |a: f32, b: f32, z: f32, next: f32| {
        let edge = |x: f32, y: f32, h: f32| {
            let q = h + 0.125;
            [x - 0.098 * q, y + 0.729325 * q, q]
        };
        let uv = [[210., a], [270., a], [270., b], [210., b]];
        let face = [
            edge(210., a, z),
            edge(270., a, z),
            edge(270., b, next),
            edge(210., b, next),
        ];
        m.quad(face, Paint::Texture(uv));
        for (x, u, i, j) in [(174., 210., 0, 3), (306., 270., 1, 2)] {
            let side = [[x, a], [u, a], [u, b], [x, b]];
            m.quad(
                [edge(x, a, 0.), face[i], face[j], edge(x, b, 0.)],
                Paint::Texture(side),
            );
        }
    };
    const DROP: f32 = 1.85;
    row(323., 328., 0., DROP * 10.);
    for i in 0..10 {
        let y = 328. + 8. * i as f32;
        let h = (10 - i) as f32 * DROP;
        let nose = y + 8. - DROP * 0.729325;
        row(y, nose, h, h);
        row(nose, y + 8., h, h - DROP);
    }
    let wood = map.back(192, 364);
    // Both portholes in the cliff have an upright mullion and a crossbar.
    for x in [192., 288.] {
        let support = 8.;
        let at = |u: f32, v: f32, h: f32| [x + u - 0.098 * h, 364. + v + 0.729325 * h, h];
        rail(
            m,
            at(0., -11., support),
            at(0., 11., support),
            1.6,
            1.75,
            6,
            wood,
        );
        rail(
            m,
            at(-13., 0., support),
            at(13., 0., support),
            1.25,
            1.25,
            6,
            wood,
        );
    }
}

fn boulder(m: &mut Model, map: &Map<'_>, x: f32, y: f32, r: f32) {
    let inks = if y >= 240. {
        [(113, 288), (116, 291), (116, 286), (117, 285)]
    } else if y > 173. {
        [(230, 180), (229, 165), (230, 165), (231, 165)]
    } else {
        [(167, 159), (154, 150), (153, 154), (152, 154)]
    }
    .map(|(x, y)| Paint::Ink(map.ink(x, y)));
    let phase = x * 0.78 + y * 0.39;
    let h = r * (0.78 + 0.29 * phase.sin());
    let edge = |i| {
        let a = TAU * (i % 7) as f32 / 7. + phase;
        let (s, c) = a.sin_cos();
        let radius = r * (1. + 0.14 * (a * 3.).sin());
        let (dx, dy) = (radius * c * 1.12, radius * s * 0.76);
        let cap = h * (0.76 + 0.14 * (a * 2.).cos());
        [
            [x + dx, y + dy, -1.],
            [x + dx * 1.03, y + dy * 1.03, cap * 0.44],
            [x + dx * 0.61 + r * 0.1, y + dy * 0.66, cap],
        ]
    };
    let mut a = edge(0);
    for i in 1..=7 {
        let b = edge(i);
        m.quad([a[0], b[0], b[1], a[1]], inks[i % 2]);
        m.quad([a[1], b[1], b[2], a[2]], inks[1 + (i % 3 != 0) as usize]);
        m.tri(
            [a[2], b[2], [x + 0.18 * r, y - 0.09 * r, h]],
            inks[if a[2][1] + b[2][1] < y * 2. - r * 0.42 {
                3
            } else {
                2
            }],
        );
        a = b;
    }
}

// Fill the original footprints with a small intact patch of the plateau.
// Keep the two illuminated pools under the braziers in the night drawing.
pub(super) fn floor(map: &Map<'_>, x: i32, y: i32) -> Option<u8> {
    if !(144..328).contains(&y) {
        return None;
    }
    let left = x.min(479 - x);
    let stones = match y {
        145..=151 => (288..304).contains(&x),
        152..=159 => (136..192).contains(&left),
        160..=167 => (112..192).contains(&left),
        168..=175 => (112..176).contains(&left) || (208..224).contains(&left),
        176..=183 => (136..152).contains(&left) || (208..224).contains(&left),
        264..=279 => (104..119).contains(&left),
        280..=295 => (106..126).contains(&left) || (144..159).contains(&left) && x > 240,
        296..=303 => (144..159).contains(&left) && x > 240,
        312..=327 => (165..198).contains(&left) || (198..208).contains(&left) && x < 240,
        _ => false,
    };
    if stones && map.id >= 199 && y <= 175 && (136..192).contains(&left) {
        return Some(super::glow(map, left, y));
    }
    let tree = match y {
        176..=183 => (88..136).contains(&left),
        184..=191 => (80..144).contains(&left),
        192..=231 => (72..152).contains(&left),
        232..=239 => (80..144).contains(&left),
        240..=247 => (96..128).contains(&left),
        _ => false,
    };
    let flag = (120..160).contains(&left) && (224..288).contains(&y);
    let fence = (160..208).contains(&left)
        && (208..312).contains(&y)
        && map.back(x, y) >> 4 == map.back(195, 213) >> 4;
    if stones || tree || fence || flag && y >= 272 {
        return Some(super::road(map, x, y));
    }
    if flag
        || (160..208).contains(&left)
            && (162..208).contains(&y)
            && map.front(x, y) >> 4 == map.front(172, 178) >> 4
        || (142..168).contains(&x) && (288..312).contains(&y)
        || (302..328).contains(&x) && (304..328).contains(&y)
    {
        return Some(map.back(x, y));
    }
    None
}

fn flag(m: &mut Model, map: &Map<'_>, side: f32) {
    let gold = map.ink(188, 119);
    let brown = map.ink(188, 118);
    let light = map.ink(188, 120);
    let x = 240. + 100. * side;
    rail(m, [x, 279., 0.], [x, 279., 64.], 1.68, 1.47, 8, brown);
    stone(m, [x, 279., 64.], [2.25, 2.25, 2.65], light);
    let bar = |u| {
        [
            x - side * (u - 140.),
            280. - side * (u - 140.) * 0.245,
            59. + (140. - u) * 0.13,
        ]
    };
    rail(m, bar(122.), bar(159.), 1.23, 1.44, 8, gold);
    for u in [122., 159.] {
        stone(m, bar(u), [1.74; 3], gold);
    }
    let vertex = |u: f32, t: f32| {
        let [a, b, c] = bar(u);
        [
            a + 1.36 * t * t,
            b + 1.32
                + t * (2.45 + 2.9 * ((u - 124.) * 0.195 + 0.8 * t).sin())
                + (1. - t) * 0.96 * (u * 0.23).sin(),
            c - 52. * t,
        ]
    };
    // Exclude the painted section of pole visible between the two tails.
    for i in 0..12 {
        let l = 122. + i as f32 * 3.;
        let r = l + 3.;
        let edge = |u: f32, t: f32| {
            let y = 231. + 0.48 * (u - 122.).min(20.);
            let bottom = if (138. ..=144.).contains(&u) {
                270.
            } else {
                276.
            };
            [if side < 0. { u } else { 480. - u }, y + t * (bottom - y)]
        };
        for j in 0..8 {
            let v = j as f32 / 8.;
            let w = v + 1. / 8.;
            let grid = [[l, v], [r, v], [r, w], [l, w]];
            m.quad(
                grid.map(|[u, t]| vertex(u, t)),
                Paint::Cutout(grid.map(|[u, t]| edge(u, t))),
            );
        }
    }
}

fn stakes(m: &mut Model, map: &Map<'_>, x: f32, y: f32) {
    let wood = map.ink(178, 215);
    let dark = map.ink(195, 213);
    let tip = map.ink(205, 209);
    let iron = map.ink(161, 128);
    let cord = map.ink(161, 131);
    for side in [-1., 1.] {
        let y = y + side * 2.7;
        let a = [x - 13. * side, y, -0.5];
        let b = [x + 10. * side, y, 28.5];
        let c = [x + 17. * side, y, 39.];
        rail(m, a, b, 3.4, 4.2, 8, if side > 0. { wood } else { dark });
        rail(m, b, c, 4.2, 0., 8, tip);
        let along = |t: f32| std::array::from_fn(|i| a[i] + t * (b[i] - a[i]));
        rail(m, along(0.48), along(0.65), 4.09, 4.22, 7, cord);
        rail(m, along(0.55), along(0.595), 4.28, 4.36, 7, iron);
        // A pale split at the base of each sharpened point.
        let [u, v, h] = along(0.92);
        m.tri(
            [
                [u, v + 4.18, h],
                [u + 2. * side, v + 4.18, h + 1.5],
                [u - 3.1 * side, v + 4.1, h - 6.1],
            ],
            Paint::Detail(wood),
        );
    }
    for i in 0..2 {
        let z = i as f32 * 1.75 + 3.6;
        let k = if i == 1 { iron } else { cord };
        rail(
            m,
            [x - 5., y + 7.1, 8. + z],
            [x + 5., y + 7.1, 14. + z],
            0.8,
            0.8,
            6,
            k,
        );
        rail(
            m,
            [x - 5., y + 7.9, 14. + z],
            [x + 5., y + 7.9, 8. + z],
            0.8,
            0.8,
            6,
            k,
        );
    }
}

fn tree(m: &mut Model, map: &Map<'_>, x: f32) {
    let bark = map.ink(123, 200);
    let wood = map.ink(195, 213);
    rail(m, [x, 232., 0.], [x, 232., 28.], 5.3, 3.6, 9, bark);
    for i in 0..6 {
        let (s, c) = (TAU * i as f32 / 6.).sin_cos();
        rail(
            m,
            [x + 11. * s, 232. + 9. * c, 0.],
            [x, 232., 10.],
            0.8,
            3.8,
            6,
            wood,
        );
        rail(
            m,
            [x, 232., 14.],
            [x + 17. * s, 232. + 15. * c, 32.],
            3.7,
            1.3,
            6,
            bark,
        );
    }
    for (count, r, z, w) in [
        (10, 23., 29., 11.),
        (9, 18., 37., 13.),
        (7, 11., 46., 13.),
        (3, 5., 53., 10.),
    ] {
        for i in 0..count {
            let (s, c) = (TAU * i as f32 / count as f32 + 0.12 * z).sin_cos();
            let a = x + r * c;
            let b = 232. + r * 0.86 * s;
            let h = z + 2. * (a + b).sin();
            // The patch is entirely foliage in all eight paintings. Follow
            // the local half of the tree to avoid fetching outside the crop.
            let uv = if b - 0.66 * h > 209. {
                [x + c.signum() * 21., 205.]
            } else {
                [x + 6. * c, 188. + s]
            };
            crown(m, [a, b, h], [w * 1.14, w * 0.98, w * 0.84], uv);
            if i % 2 == 0 || count == 9 {
                crown(
                    m,
                    [a + 0.97 * w * c, b + 0.8 * w * s, h + 3.],
                    [w * 0.42, w * 0.37, w * 0.34],
                    uv,
                );
            }
        }
    }
}

fn crown(m: &mut Model, at: Point, size: Point, uv: [f32; 2]) {
    let segments = if size[0] < 7. { 5 } else { 7 };
    let ring = |i| {
        let (s, c) = (TAU * i as f32 / segments as f32 + at[0]).sin_cos();
        let w = 1. + 0.10 * (s * 12. + at[1]).sin();
        [
            [c * w, s * w, -0.1],
            [c * 0.74, s * 0.74, 0.6 + 0.12 * (c * 8.).cos()],
        ]
    };
    let mut surface = |points: [Point; 4]| {
        let xyz = points.map(|p| std::array::from_fn(|j| at[j] + p[j] * size[j]));
        // Project the patch onto each visible facet in native pixels.
        // Sampling by latitude would stretch the leaves into stripes.
        let painted = xyz.map(|[x, y, z]| [x, y - z * 0.663325]);
        let axis = |i: usize| {
            let lo = painted.iter().map(|p| p[i]).fold(f32::MAX, f32::min);
            let hi = painted.iter().map(|p| p[i]).fold(f32::MIN, f32::max);
            ((lo + hi) * 0.5, (11.5 / (hi - lo).max(0.1)).min(1.0))
        };
        let (cx, kx) = axis(0);
        let (cy, ky) = axis(1);
        let sx = if (uv[0] - cx).abs() > 23. || (cx * 3. + cy).sin() > 0. {
            kx
        } else {
            -kx
        };
        let sy = if (uv[1] - cy).abs() > 23. || (cy * 3. + cx).cos() > 0. {
            ky
        } else {
            -ky
        };
        let col = painted.map(|[x, y]| [uv[0] + (x - cx) * sx, uv[1] + (y - cy) * sy]);
        m.quad(xyz, Paint::Texture(col));
    };
    let mut a = ring(0);
    for i in 1..=segments {
        let b = ring(i % segments);
        surface([a[0], b[0], [0., 0., -1.], [0., 0., -1.]]);
        surface([a[0], b[0], b[1], a[1]]);
        surface([a[1], b[1], [0., 0., 1.], [0., 0., 1.]]);
        a = b;
    }
}

fn bush(m: &mut Model, map: &Map<'_>, x: f32, y: f32, scale: f32) {
    let leaf = map.ink(107, 178);
    let sun = map.ink(118, 177);
    for i in 0..7 {
        let (s, c) = (TAU * i as f32 / 7.).sin_cos();
        let p = [x + 6.6 * scale * c, y + 4.4 * scale * s, 3.6 * scale];
        stone(
            m,
            p,
            [5.2 * scale, 4.7 * scale, 4.6 * scale],
            if i % 3 == 0 { leaf } else { sun },
        );
    }
    let p = [x, y, 7.3 * scale];
    stone(m, p, [6. * scale, 6. * scale, 5. * scale], leaf);
    if scale < 1. {
        return;
    }
    let offset = if x > 240. {
        128
    } else if map.id >= 199 {
        -8
    } else {
        0
    };
    for (dx, dy, z, u, v) in [
        (-5., -2., 11., 170, 177),
        (4., -3., 11., 179, 177),
        (2., 4., 8.5, 172, 178),
    ] {
        let petal = Paint::Detail(map.ink(u + offset, v));
        let pollen = Paint::Detail(map.ink(173 + offset, 178));
        for j in 0..5 {
            let (s, c) = (j as f32 * TAU / 5.).sin_cos();
            let at = |r: f32, w: f32, h: f32| {
                let t = r * c - w * s;
                [
                    x + dx + r * s + w * c,
                    y + dy - 0.64 * t + h,
                    z + 0.76 * t + h,
                ]
            };
            m.quad(
                [
                    at(0.5, 0., 0.),
                    at(2.4, -1.4, 0.2),
                    at(3.85, 0., 0.7),
                    at(2.4, 1.4, 0.2),
                ],
                petal,
            );
            m.tri(
                [at(0., 0., 1.4), at(1.16, -0.86, 0.65), at(1.16, 0.86, 0.65)],
                pollen,
            );
        }
    }
}
