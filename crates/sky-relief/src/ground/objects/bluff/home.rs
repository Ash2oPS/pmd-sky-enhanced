//! Cut-stone shelter and spring. The stairs sit on the path axis. The
//! low front parapet follows the edge without lifting the walking surface.
use super::{PI, Paint, Point, Scene, TAU, Tint};

pub(super) fn floor(x: i32, y: i32) -> Option<Tint> {
    if (245..309).contains(&x) && y < 144 {
        return Some([264, 117]);
    }
    // At the western edge a diagonal ridge remains visible between the
    // grass and the ocean, behind the pair of casks.
    if (198 - (y - 147) / 2..245).contains(&x) && y < 166
        || (309..366).contains(&x) && y < 155
        || (366..456).contains(&x) && y < 216
    {
        return Some(match (x * 13 + y * 7 + (x ^ y)) & 7 {
            0..=2 => [353, 209],
            3..=4 => [351, 234],
            _ => [366, 184],
        });
    }
    None
}

pub(super) fn build(s: &mut Scene<'_, '_>) {
    let cliff = [[264, 117], [311, 134], [352, 149], [251, 145]].map(|p| s.ink(p));
    for (x, y, r) in [
        (231., 147., 9.),
        (247., 146., 7.),
        (306., 147., 8.),
        (318., 150., 8.),
        (328., 151., 7.),
        (337., 151., 7.),
        (349., 152., 6.),
        (357., 159., 8.),
        (369., 163., 7.),
        (379., 170., 7.),
        (389., 176., 8.),
        (399., 185., 7.),
        (453., 210., 9.),
        (465., 210., 8.),
    ] {
        s.rock([x, y, 0.], [r, r * 0.7, r * 1.63], cliff);
    }
    // Peak, width and height follow the individual painted teeth. Some
    // are shallow saddles between the taller, split rock spires.
    for (x, y, w, h) in [
        (161., 154., 10., 23.),
        (155., 176., 8., 16.),
        (152., 188., 8., 19.),
        (159., 205., 11., 22.),
        (166., 221., 6., 11.),
        (178., 221., 13., 20.),
        (197., 234., 11., 16.),
        (210., 243., 9., 14.),
        (228., 243., 12., 23.),
        (250., 243., 15., 25.),
        (266., 252., 7., 11.),
        (283., 243., 15., 22.),
        (298., 253., 7., 12.),
        (311., 244., 12., 26.),
        (326., 244., 10., 16.),
        (348., 235., 12., 24.),
        (371., 233., 14., 16.),
        (397., 224., 15., 20.),
        (420., 220., 14., 17.),
        (439., 214., 10., 16.),
        (453., 213., 12., 12.),
        (472., 206., 10., 13.),
    ] {
        tooth(s, x, y, w, h);
    }
    doorway(s);
    for (x, y) in [(212., 161.), (228., 153.)] {
        barrel(s, x, y);
    }
    palm(s);
    for (x, y, h, r) in [
        (328., 147., 22., 13.),
        (391., 179., 38., 13.),
        (380., 181., 25., 8.),
    ] {
        leaves(s, [x, y, 1.], h, r);
    }
    spring(s);
}

fn tooth(s: &mut Scene<'_, '_>, x: f32, y: f32, r: f32, h: f32) {
    let edge = |i| {
        let angle = TAU * (i % 7) as f32 / 7. + x;
        let (a, b) = angle.sin_cos();
        let k = r * (1. + 0.16 * (angle * 3.).sin());
        let at = |width: f32, t: f32| {
            let taper = 1. - t;
            let u = x + a * k * width + h * 0.08 * taper * x.cos();
            let v = y + h * 0.73 + b * k * width * 0.72;
            let z = h * t;
            let p = [u - 0.098 * z, v, z];
            // Keep the triangular source patch within the original stone
            // silhouette. The back facets sample the same mineral veins.
            let uv = [
                x + a * width * r * 0.61,
                y + 1.5 + h * taper * 0.87 + b * k * width * 0.30,
            ];
            (p, uv)
        };
        [
            at(0.94, -0.27),
            at(1., 0.19),
            at(0.63 + 0.12 * b, 0.53 + 0.08 * a),
            at(0., 1.),
        ]
    };
    let mut a = edge(0);
    for i in 1..=7 {
        let b = edge(i);
        for j in 0..3 {
            let q = [a[j], b[j], b[j + 1], a[j + 1]];
            s.face(q.map(|q| q.0), Paint::Texture(q.map(|q| q.1)));
        }
        a = b;
    }
}

fn doorway(s: &mut Scene<'_, '_>) {
    let dark = s.ink([264, 117]);
    let moss = s.ink([264, 107]);
    let trim = s.ink([258, 104]);
    let green = s.ink([269, 109]);
    let step = s.ink([276, 134]);
    let wood = s.ink([270, 136]);
    // Run the paired jambs around the sides of the open barrel vault.
    for d in [-1., 1.] {
        let jamb = |i| {
            let t = i as f32 / 8.;
            [
                277. + d * (15.8 + 4.4 * (t * PI).sin() + 2. * t),
                143.,
                1. + 37. * t,
            ]
        };
        for i in 0..8 {
            let a = jamb(i);
            let b = jamb(i + 1);
            let rear = |[x, _, z]: Point| [x, 119., z];
            s.quad([a, b, rear(b), rear(a)], dark);
            s.pole(a, b, 3.8, 3.6, 7, moss);
            s.pole([a[0], 146., a[2]], [b[0], 146., b[2]], 1.65, 1.6, 6, green);
        }
    }
    for i in 0..5 {
        let t = i as f32;
        let z = 0.22 + t * 1.6;
        let y = 142. - 4.8 * t + z * 0.729325;
        let w = 15.3 - t * 0.58;
        let x = 277. - 0.098 * z;
        s.slab([x, y, 0.], [w, 1.86, z], wood);
        s.slab([x, y, z], [w + 0.24, 1.91, 0.55], step);
        let q = [
            [x - w, y + 1.9, z + 0.58],
            [x + w, y + 1.9, z + 0.58],
            [x + w, y - 1.9, z + 0.58],
            [x - w, y - 1.9, z + 0.58],
        ];
        let uv = q.map(|[u, v, z]| [u + 0.098 * z, v - 0.729325 * z]);
        s.face(q, Paint::Texture(uv));
    }
    // Preserve the pigments on the bent lintel, on its own curved face.
    let arch = |i| {
        let t = i as f32 / 24.;
        let u = t * 2. - 1.;
        let z = 44.5 - 7. * u * u;
        [277. + 29. * u - 0.098 * z, 145.7 - u * u * 0.9, z]
    };
    for i in 0..24 {
        let a = arch(i);
        let b = arch(i + 1);
        let up = |[x, y, z]: Point| [x, y, z + 8.1];
        let back = |[x, _, z]: Point| [x, 136., z - 9.];
        s.quad([a, b, back(b), back(a)], dark);
        s.quad([up(a), up(b), back(up(b)), back(up(a))], moss);
        let q = [a, b, up(b), up(a)];
        let uv = q.map(|[x, _, z]| [x + 0.098 * z, 146. - z * 0.73]);
        s.face(q, Paint::Texture(uv));
        s.pole(a, b, 1.25, 1.25, 6, green);
        s.pole(up(a), up(b), 0.73, 0.73, 5, trim);
    }
    for x in [251., 292.] {
        s.pole([x, 140., 37.], [x, 140., 47.], 4.4, 3.8, 8, moss);
        s.disk([x, 140., 47.], 3.8, 3.8, 8, green);
        s.pole([x, 145., 45.], [x, 147., 45.], 2.4, 2.1, 8, green);
        s.pole([x, 147., 45.], [x, 147.1, 45.], 1.2, 0., 8, trim);
    }
}

fn barrel(s: &mut Scene<'_, '_>, x: f32, y: f32) {
    let edge = s.ink([212, 146]);
    let rim = s.ink([217, 146]);
    let slats = [[212, 149], [216, 155], [213, 150]].map(|p| s.ink(p));
    let point = |i, z, r| {
        let (a, b) = (i as f32 * TAU / 14.).sin_cos();
        [x + a * r, y + b * r, z]
    };
    for i in 0..14 {
        let k = slats[i % 3];
        for (z, r, w, t) in [(-0.75, 7.4, 8., 9.2), (8., 9.2, 18., 7.8)] {
            s.quad(
                [
                    point(i, z, r),
                    point(i + 1, z, r),
                    point(i + 1, w, t),
                    point(i, w, t),
                ],
                k,
            );
        }
    }
    s.pole([x, y, -0.55], [x, y, 1.8], 7.9, 8.35, 14, edge);
    for (z, r) in [(2., 8.3), (14.6, 8.8), (17.2, 8.3)] {
        s.pole([x, y, z], [x, y, z + 1.6], r, r, 14, edge);
        s.pole([x, y, z + 0.7], [x, y, z + 1.5], r + 0.1, r + 0.1, 14, rim);
    }
    s.disk([x, y, 18.75], 8.3, 8.3, 14, rim);
    s.disk([x, y, 18.87], 6.9, 6.9, 14, edge);
    s.disk([x, y, 18.99], 5.7, 5.7, 14, slats[1]);
}

fn leaves(s: &mut Scene<'_, '_>, [x, y, z]: Point, h: f32, r: f32) {
    let colors = [[216, 88], [217, 104], [232, 106], [221, 120], [258, 104]].map(|p| s.ink(p));
    for i in 0..15 {
        let a = TAU * i as f32 / 15. + x;
        let (sn, cs) = a.sin_cos();
        let bend = 0.76 + 0.19 * (a * 6.).sin();
        let point = |t: f32, w: f32| {
            let spread = t * r * (1. + 0.3 * cs);
            let width = (t * PI).sin() * r * 0.24 * w;
            [
                x + sn * spread + cs * width,
                y + cs * spread - sn * width,
                z + h * t * (1.9 - t) * bend - 1.4 * w.abs(),
            ]
        };
        for j in 0..4 {
            let u = j as f32 / 4.;
            let v = u + 0.25;
            for side in [-1., 1.] {
                let k = colors[(i + j / 2 + usize::from(side > 0.)) % 4];
                s.quad(
                    [point(u, 0.), point(v, 0.), point(v, side), point(u, side)],
                    k,
                );
            }
        }
    }
}

fn palm(s: &mut Scene<'_, '_>) {
    let bark = s.ink([220, 130]);
    let green = s.ink([221, 120]);
    for x in [219., 225.] {
        let tip = if x > 220. { 8. } else { -7. };
        let trunk = |j| {
            let t = j as f32 / 10.;
            [x + tip * t * t, 141. - t * 2., t * 47.]
        };
        for j in 0..10 {
            s.pole(
                trunk(j),
                trunk(j + 1),
                3.7,
                3.28,
                7,
                if j % 3 == 0 { bark } else { green },
            );
        }
        leaves(s, trunk(10), 22., 16.);
    }
}

fn spring(s: &mut Scene<'_, '_>) {
    let rock = [[264, 117], [428, 183], [417, 185], [417, 170]].map(|p| s.ink(p));
    let water = s.ink([420, 195]);
    for i in 0..13 {
        let (a, b) = (TAU * i as f32 / 13.).sin_cos();
        let h = if b < -0.5 { 20. } else { 10. + 2. * a };
        s.rock([421. + a * 20., 199. + b * 12., 0.], [6.7, 5.7, h], rock);
    }
    s.disk([421., 199., 8.], 19., 11., 22, water);
    for (r, z, k) in [
        (9., 8.2, [420, 198]),
        (6., 8.4, [413, 193]),
        (4., 8.65, [422, 170]),
    ] {
        s.disk([421., 198., z], r, r * 0.72, 14, s.ink(k));
    }
    s.rock([421., 183., 0.], [11., 8., 27.], rock);
    s.pole([421., 183., 25.], [421., 190., 28.], 6.1, 5.4, 9, rock[2]);
    for (dx, r, k) in [
        (-1.6, 1.7, [421, 188]),
        (0.7, 1.3, [420, 185]),
        (1.7, 0.9, [422, 170]),
    ] {
        let path = |i| {
            let t = i as f32 / 6.;
            [
                421. + dx * (0.6 + t),
                190. + 8. * t,
                28. + t * 6. - t * t * 25.,
            ]
        };
        for i in 0..6 {
            s.pole(path(i), path(i + 1), r, r, 6, s.ink(k));
        }
    }
}
