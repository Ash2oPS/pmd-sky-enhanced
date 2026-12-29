//! The guild gate. The sign, awnings, gate and lamps all sample the active
//! painting. Day, dusk and night use different pigments and even different banks.
use super::{Map, Model, Paint};
use core::f32::consts::{PI, TAU};

mod yard;

type Point = [f32; 3];

pub(super) fn build(m: &mut Model, map: &Map<'_>) {
    vault(m, map);
    for side in [-1., 1.] {
        awning(m, map, side);
        brazier(m, map, 240. + side * 72.);
    }
    grate(m, map);
    sign(m, map);
    yard::build(m, map);
}

pub(super) fn floor(map: &Map<'_>, x: i32, y: i32) -> Option<u8> {
    if let Some(k) = yard::floor(map, x, y) {
        return Some(k);
    }
    if !(72..=191).contains(&y) {
        return None;
    }
    let left = x.min(479 - x);
    let d = 240 - left;
    let lamp = (152..184).contains(&left) && (88..=154).contains(&y);
    let porch = match y {
        ..=112 => d <= 40,
        113..=134 => d <= 56,
        135..=157 => d <= 48 - (y - 135).min(14),
        158..=161 => d <= 24,
        _ => d <= 21 && d * d + (y - 175).pow(2) < 433,
    };
    if !porch && !lamp {
        return None;
    }
    let back = map.back(x, y);
    if y < 113 + (d - 18).max(0) / 8 {
        // Several sky tiles stop abruptly behind the painted crest.
        return Some(if back != 0 {
            back
        } else {
            map.back(143 + x % 38, y)
        });
    }
    if lamp {
        // Night lighting shares the foreground with the tripods.
        if map.id >= 199 && y >= 128 {
            if (159..177).contains(&left) || y >= 136 {
                return Some(glow(map, left, y));
            }
            return None;
        }
        if y < 144 {
            return Some(back);
        }
    }
    if y < 122 && d >= 40 && back != 0 {
        return Some(back);
    }
    // Borrow intact ground from the path. Do not copy the flat entrance,
    // portcullis or floor grille into the shadow receiver.
    Some(road(map, x, y))
}

fn road(map: &Map<'_>, x: i32, y: i32) -> u8 {
    map.back(220 + ((x + (y >> 2)) & 7), 209 + ((y + (x >> 2)) & 7))
}

// Keep the diffuse pool, without the dark painted shadow of the old tripod.
fn glow(map: &Map<'_>, x: i32, y: i32) -> u8 {
    let jitter = (x * 31 + y * 11 + x * y * 3) & 63;
    let r = (x - 168).pow(2) + (y - 149).pow(2) * 2 + jitter * 2;
    match r {
        ..=920 => map.ink(192 + (jitter & 3), 152 + ((jitter >> 2) & 7)),
        921..=1170 => map.ink(139, 160),
        1171..=1460 => map.ink(180, 172),
        1461..=1590 => map.ink(180, 174),
        _ => road(map, x, y),
    }
}

fn block(m: &mut Model, [x, y, z]: Point, [w, d, h]: Point, color: u8) {
    let bottom = [
        [x - w, y - d, z],
        [x + w, y - d, z],
        [x + w, y + d, z],
        [x - w, y + d, z],
    ];
    let top = bottom.map(|[x, y, z]| [x, y, z + h]);
    m.quad(top, Paint::Ink(color));
    for i in 0..4 {
        let j = (i + 1) % 4;
        m.quad([bottom[i], bottom[j], top[j], top[i]], Paint::Ink(color));
    }
}

// Open ends meet the post caps, stones or adjacent rail sections.
fn rail(m: &mut Model, a: Point, b: Point, r: f32, s: f32, sides: usize, k: u8) {
    let [x, y, z] = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let h = x.hypot(y);
    let len = h.hypot(z);
    let (u, v) = if h > 0.001 {
        (
            [-y / h, x / h, 0.],
            [-z * x / (h * len), -z * y / (h * len), h / len],
        )
    } else {
        ([1., 0., 0.], [0., 1., 0.])
    };
    let ends = |i| {
        let (sn, cs) = (TAU * i as f32 / sides as f32).sin_cos();
        let p = |center: Point, radius: f32| {
            std::array::from_fn(|j| center[j] + radius * (cs * u[j] + sn * v[j]))
        };
        [p(a, r), p(b, s)]
    };
    let mut last = ends(0);
    for i in 1..=sides {
        let pair = ends(i);
        m.quad([last[0], pair[0], pair[1], last[1]], Paint::Ink(k));
        last = pair;
    }
}

fn stone(m: &mut Model, [x, y, z]: Point, [w, d, h]: Point, color: u8) {
    let ring = |i| {
        let (s, c) = (i as f32 * TAU / 7. + x).sin_cos();
        [
            [x + w * c, y + d * s, z],
            [x + w * c * 0.68, y + d * s * 0.68, z + h * 0.73],
        ]
    };
    let ink = Paint::Ink(color);
    let points: [_; 7] = std::array::from_fn(ring);
    for i in 0..7 {
        let a = points[i];
        let b = points[(i + 1) % 7];
        m.quad([a[0], b[0], b[1], a[1]], ink);
    }
    // The AC diagonal joins the pole to the shared vertex. Two adjacent
    // cap triangles fit the same strip without changing the silhouette.
    for (layer, peak) in [(0, z - h), (1, z + h)] {
        for i in (0..7).step_by(2) {
            m.quad(
                [
                    [x, y, peak],
                    points[i][layer],
                    points[(i + 1) % 7][layer],
                    points[(i + 2).min(7) % 7][layer],
                ],
                ink,
            );
        }
    }
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Carry the two painted ears, forelock and cheeks around a closed shell.
// Coordinates follow the same camera basis as the projected ground.
fn profile(x: f32, y: f32) -> [Point; 2] {
    let gaussian = |u: f32, v: f32| (-u * u - v * v).exp();
    let a = (x - 240.).abs();
    let d = 1. - (a / 33.5).powi(2) - ((y - 102.) / 26.7).powi(2);
    let body = (d + (d * d + 0.032).sqrt()) * 0.496;
    let shell = 22.5 * ((0.073 + 0.927 * body).sqrt() - 0.27 * (1. - body).powi(2));
    let ears = smooth(96., 83., y) * smooth(18., 30., a);
    let wing = smooth(97., 103., y) * smooth(27., 34., a);
    let fold = gaussian((a + y - 112.) / 6., (y - 85.) / 14.);
    let base = 4.
        + 2.6 * ears
        + 3.8 * fold
        + 10. * wing
        + 4.8 * smooth(111., 121., y) * smooth(26., 12., a);
    let front = base
        + shell * (1. - 0.61 * wing)
        + 1.85 * gaussian((a - 14.8) / 7.6, (y - 103.8) / 7.1)
        + 7.5 * gaussian(a / 10.5, (y - 87.5) / 9.6)
        + 7.3 * gaussian(a / 6.1, (y - 80.2) / 5.8)
        + 1.6 * gaussian(a / 11., (y - 115.) / 5.);
    let back = -3. - 18.5 * body.sqrt() - 2.5 * fold;
    let v = (95. - y) * 1.02;
    let c = 5. / 6.;
    let s = 11_f32.sqrt() / 6.;
    [front, back].map(|depth| [x, 122. + s * depth - c * v, 43. + c * depth + s * v])
}

fn sign(m: &mut Model, map: &Map<'_>) {
    let paint = |x: i32, y: i32| {
        if !(200..280).contains(&x) || !(72..124).contains(&y) {
            return 0;
        }
        let a = (x as f32 + 0.5 - 240.).abs();
        // The chin and two paws share tiles with the awning and its fringe.
        let inside = match y {
            ..=110 => true,
            111..=119 => a <= (34. - (y - 111) as f32 * 1.25).min(if y == 111 { 34. } else { 32. }),
            120 => a < 20.,
            _ => (a - 18.).abs() < (124 - y) as f32,
        };
        if inside { map.front(x, y) } else { 0 }
    };
    let pink = map.ink(240, 82);
    let coral = map.ink(212, 111);
    // The shell and its side wall must meet on exactly the same line.
    // Quantise the coarse vertices to half the packet resolution so the
    // midpoint of a boundary edge is representable without rounding.
    let row = |y: i32| -> [[Point; 2]; 41] {
        std::array::from_fn(|i| {
            profile(200. + 2. * i as f32, y as f32).map(|p| p.map(|x| (x * 16.).round() / 16.))
        })
    };
    let mut top = row(72);
    for y in (72..124).step_by(2) {
        let bottom = row(y + 2);
        for i in 0..40 {
            let x = 200 + 2 * i as i32;
            let ink = [
                paint(x, y),
                paint(x + 1, y),
                paint(x + 1, y + 1),
                paint(x, y + 1),
            ];
            if ink == [0; 4] {
                continue;
            }
            let corners = [top[i], top[i + 1], bottom[i + 1], bottom[i]];
            let filled = !ink.contains(&0);
            if filled {
                // One pair of faces retains all four live texels. Never
                // include ink belonging to the neighbouring tent or bars.
                let [u, v] = [x as f32, y as f32];
                let uv = [[u, v], [u + 2., v], [u + 2., v + 2.], [u, v + 2.]];
                m.quad(corners.map(|p| p[0]), Paint::Cutout(uv));
                m.quad(corners.map(|p| p[1]), Paint::Ink(pink));
            }
            let mid = |a: usize, b: usize| -> [Point; 2] {
                std::array::from_fn(|k| {
                    std::array::from_fn(|j| (corners[a][k][j] + corners[b][k][j]) * 0.5)
                })
            };
            for (p, (dx, dy)) in [(0, 0), (1, 0), (1, 1), (0, 1)].into_iter().enumerate() {
                if ink[p] == 0 {
                    continue;
                }
                let mut cell = [mid(0, 2); 4];
                cell[p] = corners[p];
                for j in [(p + 1) % 4, (p + 3) % 4] {
                    cell[j] = mid(p, j);
                }
                if !filled {
                    m.quad(cell.map(|q| q[0]), Paint::Detail(ink[p]));
                    m.quad(cell.map(|q| q[1]), Paint::Ink(pink));
                }
                for (n, (du, dv)) in [(0, -1), (1, 0), (0, 1), (-1, 0)].into_iter().enumerate() {
                    if paint(x + dx + du, y + dy + dv) != 0 {
                        continue;
                    }
                    let [a, b] = cell[n];
                    let [c, d] = cell[(n + 1) % 4];
                    let edge =
                        |p: Point, q: Point| std::array::from_fn(|j| p[j] + (q[j] - p[j]) * 0.09);
                    let e = edge(a, b);
                    let f = edge(c, d);
                    m.quad([a, c, f, e], Paint::Ink(ink[p]));
                    m.quad([e, f, d, b], Paint::Ink(if dv == 1 { coral } else { pink }));
                }
            }
        }
        top = bottom;
    }
}

fn vault(m: &mut Model, map: &Map<'_>) {
    let gold = map.ink(188, 119);
    let lemon = map.ink(188, 120);
    let red = map.ink(203, 121);
    let bronze = map.ink(188, 125);
    let brown = map.ink(188, 118);
    let shade = map.back(240, 132);
    let circle = |i: usize, rx: f32, rz: f32, y: f32| {
        let (s, c) = (PI * (i as f32 / 16. - 0.5)).sin_cos();
        [240. + rx * s, y, 15. + rz * c]
    };
    for i in 0..16 {
        let span = |r, h, y| [circle(i, r, h, y), circle(i + 1, r, h, y)];
        let mut strip =
            |[a, b]: [Point; 2], [c, d]: [Point; 2], k| m.quad([a, b, d, c], Paint::Ink(k));
        strip(span(16., 16., 152.), span(16., 16., 113.), brown);
        strip(span(22.8, 22., 150.), span(22.8, 22., 114.), bronze);
        strip(
            span(16., 16., 152.),
            span(23., 22., 152.),
            if i % 2 == 0 { gold } else { red },
        );
        strip(span(23., 22., 152.), span(23., 22., 149.), bronze);
        strip(span(16., 16., 152.15), span(16.6, 16.75, 152.15), brown);
        strip(span(23., 22., 152.1), span(22.2, 21.2, 152.1), lemon);
        for (r, h, w, k) in [
            (16.9, 17.1, 0.68, brown),
            (22.6, 21.75, 1.03, gold),
            (23.25, 22.75, 0.39, bronze),
        ] {
            let [a, b] = span(r, h, 152.35);
            rail(m, a, b, w, w, 6, k);
        }
    }
    block(m, [240., 118., 0.], [22., 1., 31.], shade);
    block(m, [240., 134., 0.], [17., 17., 5.1], shade);
    for i in 0..5 {
        let y = 149. - i as f32 * 3.;
        block(
            m,
            [240., y, 5.05],
            [15.95, 1.4, 0.13],
            if i % 2 == 0 {
                shade
            } else {
                map.back(238, 143)
            },
        );
        for x in [225., 255.] {
            rail(m, [x, y, 4.8], [x, y, 13.8], 0.85, 0.85, 6, bronze);
        }
    }
    for side in [-1., 1.] {
        block(m, [240. + side * 19.4, 123., 0.], [3.4, 27., 15.], bronze);
        block(m, [240. + side * 16.1, 134., 3.], [0.2, 16., 12.], shade);
        block(m, [240. + side * 19.5, 151., 0.], [3.5, 1.1, 15.], gold);
        for (dx, k) in [(16.4, brown), (22.4, red)] {
            let x = 240. + side * dx;
            rail(m, [x, 152., 1.], [x, 152., 16.], 0.8, 0.8, 7, k);
        }
    }
    block(m, [240., 152.6, 32.2], [5.7, 0.96, 4.6], red);
    block(m, [240., 153.55, 32.8], [4.92, 0.34, 3.7], gold);
    rail(
        m,
        [235.4, 153.7, 36.4],
        [244.6, 153.7, 36.4],
        0.46,
        0.46,
        6,
        lemon,
    );
    for i in 0..3 {
        let t = i as f32;
        let y = 154. + t * 3.;
        let height = 4.9 - t * 1.47;
        block(m, [240., y, 0.], [18. + t * 1.35, 1.5, height], bronze);
        for j in 0..7 {
            let x = 240. + (j as f32 - 3.) * (5. + t * 0.38);
            let sand = map.ink(209, 121);
            let k = [sand, gold, sand, bronze][(j + i + 1) % 4];
            block(m, [x, y, height], [2.46 + t * 0.19, 1.45, 0.46], k);
        }
    }

    // Some rooms show the same gate with the bars lifted.
    let metal = map.front(228, 136);
    if metal != 0 {
        for d in [-12_f32, -6., 0., 6., 12.] {
            let x = 240. + d;
            let peak = 15. + (256. - d * d).sqrt();
            rail(m, [x, 149., 5.], [x, 149., peak], 0.84, 0.84, 7, metal);
        }
        for z in [10., 20.] {
            rail(m, [224., 149.7, z], [256., 149.7, z], 0.72, 0.72, 7, metal);
        }
    }
}

fn awning(m: &mut Model, map: &Map<'_>, side: f32) {
    let gold = map.ink(188, 119);
    let brown = map.ink(188, 118);
    let bronze = map.ink(188, 125);
    let yellow = map.ink(203, 134);
    let cloth = |u: f32, v: f32| {
        let wave = (PI * v).sin();
        [
            240. + side * (19. + 2.1 * v + 21. * u + 9. * u * v + 1.6 * wave),
            115. + v * (39. - 15. * u * u) - 3. * u,
            38. - 10. * u - 25. * v + 8. * u * v + 3. * u * u + 2.85 * wave,
        ]
    };
    let palette = [
        (203, 121),
        (206, 122),
        (191, 120),
        (198, 122),
        (187, 119),
        (190, 123),
        (188, 119),
        (198, 131),
        (203, 134),
        (208, 122),
        (188, 124),
        (209, 121),
        (188, 120),
    ]
    .map(|(x, y)| map.ink(x, y));
    let chart = |u: f32, v: f32| {
        let x = 224. - 31. * u;
        let y = (109. + 5. * u) * (1. - v) + (144. - 10. * smooth(0.46, 1., u)) * v;
        [if side < 0. { x } else { 480. - x }, y]
    };
    // Drape the native motifs over a few folds. Where the source crosses
    // the crest or fringe use a canvas pigment instead of duplicating it.
    for j in 0..12 {
        let v = j as f32 / 12.;
        let next = (j + 1) as f32 / 12.;
        for i in 0..12 {
            let u = i as f32 / 12.;
            let right = (i + 1) as f32 / 12.;
            let grid = [[u, v], [right, v], [right, next], [u, next]];
            let uv = grid.map(|[u, v]| chart(u, v));
            let range = |axis: usize| {
                let values = uv.map(|p| p[axis]);
                let lo = values.into_iter().fold(f32::MAX, f32::min).floor() as i32;
                let hi = values.into_iter().fold(f32::MIN, f32::max).ceil() as i32;
                lo..hi
            };
            let canvas = |x, y| palette.contains(&map.front(x, y));
            let paint = if range(1).all(|y| range(0).all(|x| canvas(x, y))) {
                Paint::Texture(uv)
            } else {
                let [x, y] = chart((u + right) * 0.5, (v + next) * 0.5).map(|p| p as i32);
                Paint::Ink(if canvas(x, y) {
                    map.front(x, y)
                } else {
                    yellow
                })
            };
            m.quad(grid.map(|[u, v]| cloth(u, v)), paint);
        }
    }
    for edge in 0..3 {
        let point = |i| {
            let t = i as f32 / 8.;
            match edge {
                0 => cloth(0., t),
                1 => cloth(1., t),
                _ => cloth(t, 1.),
            }
        };
        for i in 0..8 {
            let a = point(i);
            let b = point(i + 1);
            let lower = |[x, y, z]: Point| [x, y, z - 1.23];
            rail(m, lower(a), lower(b), 1.2, 1.2, 6, brown);
            rail(m, a, b, 1.1, 1.1, 6, gold);
        }
    }
    for u in [0., 1.] {
        let [x, y, z] = cloth(u, 1.);
        rail(m, [x, y, 0.], [x, y, z + 1.], 2.35, 1.78, 8, brown);
        rail(m, [x, y, 2.2], [x, y, z + 1.9], 1.9, 1.93, 8, gold);
        stone(m, [x, y, z + 2.], [2.5, 2.5, 3.25], map.ink(188, 120));
        for h in [1.1, 2.4, z - 2.2] {
            rail(m, [x, y, h], [x, y, h + 0.87], 2.42, 2.42, 8, bronze);
        }
    }
}

fn disc(m: &mut Model, [x, y, z]: Point, r: f32, sides: usize, k: u8) {
    let edge = |i| {
        let (s, c) = (TAU * i as f32 / sides as f32).sin_cos();
        [x + c * r, y + s * r, z]
    };
    for i in (0..sides).step_by(2) {
        m.quad(
            [[x, y, z], edge(i), edge(i + 1), edge((i + 2).min(sides))],
            Paint::Ink(k),
        );
    }
}

fn brazier(m: &mut Model, map: &Map<'_>, x: f32) {
    let coal = map.ink(161, 131);
    let rim = map.ink(161, 128);
    let foot = map.ink(167, 138);
    for (dx, dy) in [(-14., 3.), (14., 3.), (0., 13.)] {
        rail(
            m,
            [x + dx, 142. + dy, 0.],
            [x - 0.3 * dx, 142. - 0.3 * dy, 31.],
            1.39,
            1.17,
            7,
            foot,
        );
    }
    for (z, end, r, w, k) in [
        (23., 31., 3., 13., coal),
        (30., 31., 13.45, 13.45, rim),
        (31., 32., 12.6, 12.6, coal),
    ] {
        rail(m, [x, 142., z], [x, 142., end], r, w, 14, k);
    }
    disc(m, [x, 142., 32.], 12.6, 14, coal);
    for i in 0..12 {
        let (s, c) = (TAU * i as f32 / 12.).sin_cos();
        let k = if i % 3 == 0 { coal } else { foot };
        stone(
            m,
            [x + 8. * s, 142. + 8. * c, 32.8 + c],
            [3.6, 3.4, 3.6 + s],
            k,
        );
    }
    if map.front(x as i32, 108) != 0 {
        // The last rows of the flame share tiles with the painted rim.
        // Narrow the cutout there so the metal stays on the bowl.
        let mut band = |l, r, t, b| {
            let uv = [[x + l, t], [x + r, t], [x + r, b], [x + l, b]];
            let fire = uv.map(|[u, v]| [u, 143. + 0.35 * (v - 128.), 32. + 0.99 * (128. - v)]);
            m.quad(fire, Paint::Cutout(uv));
        };
        band(-16., 16., 88., 113.);
        let mut fire = [false; 256];
        for y in 88..124 {
            for u in -12..12 {
                fire[map.front(x as i32 + u, y) as usize] = true;
            }
        }
        fire[0] = false;
        for y in 113..128 {
            let mut row = (-16..16).filter(|u| fire[map.front(x as i32 + u, y) as usize]);
            if let Some(first) = row.next() {
                let last = row.next_back().unwrap_or(first);
                band(first as f32, (last + 1) as f32, y as f32, (y + 1) as f32);
            }
        }
    }
}

fn grate(m: &mut Model, map: &Map<'_>) {
    disc(m, [240., 177., 0.6], 14.8, 24, map.back(240, 132));
    for i in 0..16 {
        let (s, c) = (TAU * i as f32 / 16.).sin_cos();
        let k = map.ink(229 + i % 3, 165);
        stone(
            m,
            [240. + 16. * s, 177. + 16. * c, 1.55],
            [3.65, 3.6, 3.3 + 0.38 * s],
            k,
        );
    }
    let gold = map.ink(188, 119);
    for p in [-10_f32, -5., 0., 5., 10.] {
        let d = (196. - p * p).sqrt();
        rail(
            m,
            [240. + p, 177. - d, 2.],
            [240. + p, 177. + d, 2.],
            0.54,
            0.54,
            6,
            gold,
        );
        rail(
            m,
            [240. - d, 177. + p, 2.3],
            [240. + d, 177. + p, 2.3],
            0.54,
            0.54,
            6,
            gold,
        );
    }
}
