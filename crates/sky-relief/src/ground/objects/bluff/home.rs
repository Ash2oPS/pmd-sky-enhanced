//! Cut-stone shelter and spring. The stairs sit on the path axis. The
//! low front parapet follows the edge without lifting the walking surface.
use super::{PI, Paint, Point, Scene, TAU, Tint, project};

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
    leaves(s, [328., 147., 1.], 27., 14.);
    vine(s);
    s.bloom(176., 176., 24.);
    s.bloom(360., 216., 24.);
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
    // The jambs are bent timbers with continuous rings. Their crowns pass
    // behind the lintel instead of stopping just short of its ends.
    for d in [-1., 1.] {
        let beam = |i| {
            let t = i as f32 / 6.;
            project(
                [
                    277. + d * (15.8 + 3.8 * (t * PI).sin() + 4. * t),
                    143. - 39. * t,
                ],
                1. + 52. * t,
            )
        };
        let section = |i| {
            let [x, y, z] = beam(i);
            std::array::from_fn::<_, 8, _>(|j| {
                let (sn, cs) = (j as f32 * TAU / 8.).sin_cos();
                [x + 3.25 * cs, y + 3.6 * sn, z]
            })
        };
        let mut lower = section(0);
        for i in 1..=6 {
            let upper = section(i);
            let behind = |[x, _, z]: Point| [x, 119., z];
            s.quad(
                [beam(i - 1), beam(i), behind(beam(i)), behind(beam(i - 1))],
                114,
            );
            for (j, shade) in [121, 125, 123, 118, 115, 114, 114, 117]
                .into_iter()
                .enumerate()
            {
                let k = (j + 1) % 8;
                s.quad([lower[j], lower[k], upper[k], upper[j]], shade);
            }
            lower = upper;
        }
        s.disk(beam(6), 3.25, 3.6, 8, 127);
    }
    // Preserve the five original treads with a solid riser at each edge.
    for i in 0..5 {
        let t = i as f32;
        let z = 0.22 + t * 1.6;
        let [x, y, _] = project([277., 142. - 4.8 * t], z);
        let w = 15.3 - t * 0.58;
        s.slab([x, y, 0.], [w, 1.86, z + 0.55], 83);
        let q = [
            [x - w, y + 1.86, z + 0.58],
            [x + w, y + 1.86, z + 0.58],
            [x + w, y - 1.86, z + 0.58],
            [x - w, y - 1.86, z + 0.58],
        ];
        let uv = q.map(|[u, v, z]| [u + 0.098 * z, v - 0.729325 * z]);
        s.face(q, Paint::Texture(uv));
    }
    // The same edge appears in both the front and upper faces. Sample
    // the decoration only on the bowed front of the wooden lintel.
    let section = |i| {
        let u = i as f32 / 6. - 1.;
        let x = 277. + 30. * u;
        let t = 107. + 8.4 * u * u;
        let point = |dy| project([x, t + dy], (151. - t - dy) * 1.32);
        let [a, b] = [point(0.), point(7.)];
        (
            [a, b, [b[0], b[1] - 7., b[2]], [a[0], a[1] - 7., a[2]]],
            [[x, t], [x, t + 7.]],
        )
    };
    let (mut a, mut u) = section(0);
    s.quad(a, 117);
    for i in 1..=12 {
        let (b, v) = section(i);
        s.face(
            [a[0], b[0], b[1], a[1]],
            Paint::Texture([u[0], v[0], v[1], u[1]]),
        );
        s.quad([a[0], b[0], b[3], a[3]], 118);
        s.quad([a[1], b[1], b[2], a[2]], 115);
        s.pole(a[0], b[0], 0.62, 0.62, 4, 127);
        a = b;
        u = v;
    }
    s.quad(a, 118);
    for x in [257., 297.] {
        let p = project([x, 114.5], 48.6);
        let front = [p[0], p[1] + 1.6, p[2]];
        s.pole(p, front, 2.1, 1.9, 7, 118);
        s.pole(front, [front[0], front[1] + 0.3, p[2]], 1.9, 0., 7, 127);
    }
}

fn barrel(s: &mut Scene<'_, '_>, x: f32, y: f32) {
    // Keep both fourteen-point bases on the original terrace, without
    // stacking near-coplanar cylinders for each highlight on the hoops.
    let ring = |z, r: f32| {
        std::array::from_fn::<_, 14, _>(|i| {
            let (a, b) = (i as f32 * TAU / 14.).sin_cos();
            [x + a * r, y + b * r, z]
        })
    };
    let mut lower = ring(-0.75, 7.4);
    for (z, r, shade) in [
        (1.8, 8.35, 83),
        (3., 8.5, 94),
        (8.2, 9.2, 0),
        (15.3, 8.6, 0),
        (16.5, 8.7, 95),
        (18., 8.2, 83),
        (18.75, 7., 94),
    ] {
        let upper = ring(z, r);
        for j in 0..14 {
            let k = (j + 1) % 14;
            let ink = if shade == 0 {
                [86, 90, 92][j % 3]
            } else {
                shade
            };
            s.quad([lower[j], lower[k], upper[k], upper[j]], ink);
        }
        lower = upper;
    }
    for i in 0..6 {
        let q = [lower[i], lower[i + 1], lower[12 - i], lower[13 - i]];
        let uv = q.map(|[a, b, _]| [x + (a - x) * 0.92, y - 10. + (b - y) * 0.61]);
        s.face(q, Paint::Texture(uv));
    }
}

fn leaves(s: &mut Scene<'_, '_>, [x, y, z]: Point, h: f32, r: f32) {
    // Fold each leaf into two facets along the midrib. Palm fronds
    // droop over their trunks. The small plant spreads along the wall.
    let hanging = z > 10.;
    let n = if hanging { 14 } else { 10 };
    for i in 0..n {
        let a = TAU * i as f32 / n as f32 + x;
        let (sn, cs) = a.sin_cos();
        let size = 0.86 + 0.15 * (a * 5.).sin();
        let point = |t: f32, w: f32| {
            let spread = t * r * (1. + 0.16 * cs) * size;
            let curve = if hanging {
                (t * PI * 0.83).sin() - 0.23 * t
            } else {
                t * (1.9 - t)
            };
            let width = (t * PI).sin() * r * 0.30 * w;
            [
                x + sn * spread + cs * width,
                y + cs * spread - sn * width,
                z + h * size * curve - width.abs() * 0.43,
            ]
        };
        for j in 0..3 {
            let u = j as f32 / 3.;
            let v = (j + 1) as f32 / 3.;
            for side in [-1., 1.] {
                let shades = if side > 0. {
                    [117, 123, 125]
                } else {
                    [113, 118, 121]
                };
                s.quad(
                    [point(u, 0.), point(v, 0.), point(v, side), point(u, side)],
                    shades[(i + j) % 3],
                );
            }
        }
    }
}

fn palm(s: &mut Scene<'_, '_>) {
    for x in [219., 225.] {
        let dx = if x > 220. { 5. } else { -10. };
        let trunk = |j| {
            let t = j as f32 / 5.;
            [x + dx * t * t, 141. - t * 2., t * 52.]
        };
        for j in 0..5 {
            s.pole(
                trunk(j),
                trunk(j + 1),
                3.7,
                3.45,
                7,
                if j % 2 == 0 { 121 } else { 125 },
            );
        }
        leaves(s, trunk(5), 25., 17.);
    }
}

fn vine(s: &mut Scene<'_, '_>) {
    let at = |x, y| project([x, y], (182. - y) * 1.15 + 1.);
    for [x, y, length] in [[364., 124., 34.], [381., 143., 34.], [396., 141., 32.]] {
        let cord = |i| {
            let t = i as f32 / 6.;
            at(x + 2.6 * (t * 7. + x).sin(), y + length * t)
        };
        for i in 0..6 {
            s.pole(cord(i), cord(i + 1), 1.3, 1.1, 5, 117);
        }
        for i in [1, 3, 5] {
            let [u, v, z] = cord(i);
            let side = if i == 3 { -1. } else { 1. };
            let root = [u, v, z];
            let tip = [u + 7. * side, v + 1., z - 8.];
            let mid = [u + 3.4 * side, v + 4., z - 2.8];
            s.quad([root, [u + 6. * side, v + 2., z], tip, mid], 122);
            s.quad([root, mid, tip, [u, v + 2.5, z - 5.]], 119);
        }
    }
}

fn spring(s: &mut Scene<'_, '_>) {
    let rock = [177, 179, 182, 186];
    // The stone lip and water must overlap even under the steepest lean.
    // Preserve the dark stone lining around the animated centre.
    s.disk([420., 199., 7.8], 20., 12.5, 16, 177);
    for i in 0..13 {
        let (a, b) = (TAU * i as f32 / 13.).sin_cos();
        let h = if b < -0.5 { 19. } else { 10. + 2. * a };
        s.rock([421. + a * 20., 199. + b * 12., 0.], [6.7, 5.7, h], rock);
    }
    s.rock([421., 184., 0.], [10., 8., 27.], rock);
    s.pole([421., 183., 22.], [421., 190., 33.], 7.7, 8., 9, 182);
    s.disk([421., 190., 33.], 8., 6.5, 10, 186);
    // The water is live on the upper lip, falling ribbon and pool. The
    // spray and the ripples use all four frames of the active tile bank.
    for profile in [
        &[
            [420., 429., 165., 34.],
            [417., 430., 168., 34.],
            [418., 427., 171., 34.],
            [421., 425., 173., 32.],
            [420., 424., 179., 24.],
            [419., 423., 182., 19.],
            [419., 423., 188., 12.5],
        ][..],
        &[
            [409., 430., 184., 9.],
            [407., 435., 187., 9.],
            [402., 438., 192., 9.],
            [404., 437., 195., 9.],
            [408., 432., 199., 9.],
            [410., 430., 201., 9.],
        ][..],
    ] {
        let row = |[l, r, y, z]: [f32; 4]| {
            [l, (l + r) * 0.5, r].map(|x| {
                let uv = [x, y];
                (project(uv, z), uv)
            })
        };
        let mut a = row(profile[0]);
        for &line in &profile[1..] {
            let b = row(line);
            for i in 0..2 {
                let q = [a[i], a[i + 1], b[i + 1], b[i]];
                s.face(q.map(|p| p.0), Paint::Cutout(q.map(|p| p.1)));
            }
            a = b;
        }
    }
}
