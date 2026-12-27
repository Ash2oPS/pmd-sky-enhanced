//! The path at the top of the cliff. Both night scenes and dawn use the
//! original landmarks, with their own palette.
use super::{Paint, Point, Scene, TAU, Tint};

pub(super) fn floor(x: i32, y: i32) -> Option<Tint> {
    let leaf = matches!(
        (x, y),
        (224..=263, 104..=133)
            | (320..=503, 104..=163)
            | (254..=297, 135..=167)
            | (350..=409, 215..=239)
            | (365..=401, 240..=269)
            | (429..=483, 215..=241)
            | (404..=503, 243..=271)
    );
    if leaf {
        return Some(match (x * 13 + y * 7 + (x ^ y)) & 15 {
            0..=2 => [450, 248],
            3..=9 => [444, 244],
            _ => [414, 243],
        });
    }
    None
}

pub(super) fn build(s: &mut Scene<'_, '_>) {
    tree(s, 360., 149.);
    tree(s, 471., 141.);
    banner(s);
    arrow(s);
    shaft(s, 275., 154., 16.4, true);
    shaft(s, 382., 254., 10.8, false);
    let bark = s.ink([267, 145]);
    let grain = s.ink([281, 141]);
    let pale = s.ink([363, 224]);
    for i in 0..4 {
        let x = 440. + i as f32 * 10.;
        s.pole([x, 235., 0.], [x - 0.8, 235., 22.], 1.85, 1.56, 6, bark);
        s.disk([x - 0.8, 235., 22.], 1.58, 1.58, 6, pale);
    }
    for z in [6., 14.] {
        s.pole([433., 237., z], [478., 237., z], 1.3, 1.43, 6, grain);
    }
    for i in 0..6 {
        let (a, b) = (i as f32 * TAU / 6.).sin_cos();
        s.pole(
            [364. + 11. * a, 231. + 9. * b, 0.],
            [364., 231., 9.],
            1.85,
            3.8,
            5,
            bark,
        );
    }
    s.pole([364., 231., 0.], [364., 231., 13.], 8., 6.5, 9, bark);
    for (j, (r, k)) in [(6.6, pale), (4.7, grain), (3.8, pale), (1.6, grain)]
        .into_iter()
        .enumerate()
    {
        s.disk([364., 231., 13. + j as f32 * 0.12], r, r, 10, k);
    }
    for (x, z) in [(392., 3.), (399., 3.), (395., 8.)] {
        let a = [x - 6., 232., z];
        let b = [x + 5., 220., z];
        s.pole(a, b, 3.4, 3.6, 8, bark);
        s.pole(
            [x - 5., 231., z + 1.6],
            [x + 5., 220., z + 1.6],
            1.95,
            1.65,
            7,
            grain,
        );
        s.pole(a, [x - 6.12, 232.15, z], 3.24, 2.1, 8, pale);
    }
    let rock = [[271, 144], [267, 145], [281, 141], [277, 140]].map(|p| s.ink(p));
    for (x, y, r) in [
        (414., 257., 5.),
        (420., 255., 4.),
        (439., 266., 6.),
        (448., 261., 8.),
        (457., 264., 7.),
        (465., 261., 8.),
        (476., 264., 8.),
        (491., 265., 4.),
        (496., 264., 5.),
        (404., 268., 2.8),
    ] {
        s.rock([x, y, 0.], [r, r * 0.8, r * 1.41], rock);
    }
    for (x, y) in [
        (420., 121.),
        (452., 163.),
        (319., 163.),
        (392., 163.),
        (480., 163.),
    ] {
        let green = [[366, 120], [344, 103], [357, 109], [382, 118]].map(|p| s.ink(p));
        s.rock([x, y, 0.], [7., 5.4, 7.], green);
        if x == 420. || x == 452. {
            for dx in [-3., 2.] {
                s.rock([x + dx, y, 6.], [2.5, 2., 2.8], [s.ink([242, 144]); 4]);
            }
        }
    }
}

fn shaft(s: &mut Scene<'_, '_>, x: f32, y: f32, r: f32, open: bool) {
    let dark = s.ink([275, 153]);
    let clay = s.ink([271, 150]);
    let tones = [[271, 144], [267, 145], [281, 141], [277, 140]].map(|p| s.ink(p));
    s.disk(
        [x, y, 0.09],
        r,
        r * 0.85,
        18,
        if open { dark } else { clay },
    );
    let lip = |i, z| {
        let (a, b) = (i as f32 * TAU / 14.).sin_cos();
        [x + r * a * 0.79, y + r * b * 0.67, z]
    };
    for i in 0..14 {
        let (a, b) = (i as f32 * TAU / 14.).sin_cos();
        let size = r * (0.27 + 0.03 * (a + 9. * b).sin());
        let h = size * 0.71;
        s.quad(
            [lip(i, 0.), lip(i + 1, 0.), lip(i + 1, h), lip(i, h)],
            if i % 3 == 0 { dark } else { clay },
        );
        s.rock(
            [x + r * a, y + r * b * 0.84, 0.],
            [size, size * 0.92, size * (1.53 + 0.23 * b)],
            tones,
        );
    }
    if open {
        let rung = |dx, t: f32| [x + 5. + dx + 2. * t, y + 4.5 - 2. * t, 0.1 + t * 9.];
        for dx in [-3.6, 3.6] {
            s.pole(rung(dx, 0.), rung(dx, 1.), 1.3, 1.45, 6, tones[1]);
            s.disk(rung(dx, 1.), 1.45, 1.45, 6, tones[3]);
        }
        for t in [0.19, 0.5, 0.81] {
            s.pole(rung(-3.6, t), rung(3.6, t), 0.76, 0.76, 6, tones[2]);
        }
    }
}

fn banner(s: &mut Scene<'_, '_>) {
    let bronze = s.ink([242, 126]);
    let yellow = s.ink([250, 91]);
    s.pole([244., 128., 0.], [244., 128., 72.], 1.95, 1.42, 8, bronze);
    s.rock([244., 128., 71.], [2.8, 2.5, 4.], [yellow; 4]);
    let bar = |t: f32| [226. + 36. * t, 125. + 6. * t, 68. - t * 3.];
    s.pole(bar(0.), bar(1.), 1.8, 1.5, 7, bronze);
    for i in 0..16 {
        let vertex = |j: i32, v: f32| {
            let u = j as f32 / 16.;
            let [x, y, z] = bar(0.06 + 0.88 * u);
            let fringe = if j % 3 == 0 { 4. } else { 0. };
            let p = [
                x + v * v * 1.4,
                y + 1.2 + v * (4. + 2.8 * (u * 11. + v).sin()),
                z - v * (53. - fringe),
            ];
            let top = 79. + 11. * (u * 1.7).min(1.);
            let bottom = 109. + 12. * u - fringe;
            (p, [228. + 31. * u, top + (bottom - top) * v])
        };
        for j in 0..9 {
            let a = j as f32 / 9.;
            let b = (j + 1) as f32 / 9.;
            let q = [
                vertex(i, a),
                vertex(i + 1, a),
                vertex(i + 1, b),
                vertex(i, b),
            ];
            s.face(q.map(|q| q.0), Paint::Texture(q.map(|q| q.1)));
        }
    }
}

fn arrow(s: &mut Scene<'_, '_>) {
    let wood = s.ink([409, 142]);
    let amber = s.ink([417, 142]);
    for x in [414., 426.] {
        s.pole([x, 161., 0.], [x, 161., 32.], 1.4, 1.34, 6, wood);
        s.disk([x, 161., 32.], 1.34, 1.34, 6, amber);
    }
    for (z, y) in [(9., 151.), (23., 139.)] {
        s.slab([419., 162., z - 5.], [10., 1., 10.], wood);
        s.slab([419., 162., z + 4.8], [9.6, 1.1, 0.57], amber);
        s.face(
            [
                [409.5, 163.6, z + 4.5],
                [428.5, 163.6, z + 4.5],
                [428.5, 163.6, z - 4.5],
                [409.5, 163.6, z - 4.5],
            ],
            Paint::Texture([[410., y], [428., y], [428., y + 7.], [410., y + 7.]]),
        );
    }
    s.tri(
        [[425., 163.8, 34.], [434., 163.8, 23.], [425., 163.8, 12.]],
        wood,
    );
    s.tri(
        [[425., 164., 32.], [433., 164., 23.], [425., 164., 14.]],
        amber,
    );
}

fn tree(s: &mut Scene<'_, '_>, x: f32, y: f32) {
    let bark = s.ink([370, 115]);
    let limb = s.ink([357, 147]);
    s.pole([x, y, 0.], [x, y, 32.], 5., 4., 8, bark);
    for i in 0..7 {
        let (a, b) = (i as f32 * TAU / 7.).sin_cos();
        s.pole([x + 10. * a, y + 8. * b, 0.], [x, y, 10.], 1., 3.4, 6, limb);
        s.pole(
            [x, y, 18.],
            [x + 19. * a, y + 14. * b, 36.],
            3.,
            1.6,
            6,
            bark,
        );
    }
    for (n, r, z, w) in [
        (10, 24., 30., 12.),
        (9, 18., 43., 13.),
        (7, 11., 55., 12.),
        (3, 5., 64., 10.),
    ] {
        for i in 0..n {
            let (a, b) = (i as f32 * TAU / n as f32 + z * 0.147).sin_cos();
            let mid = [x + r * a, y + r * 0.76 * b, z + 3. * (i as f32 * 2.7).cos()];
            let patch = [x + 11. * a, y - 47. + 3. * b];
            tuft(s, mid, w, patch);
            if i % 2 == 0 {
                tuft(
                    s,
                    [mid[0] + w * a, mid[1] + w * b * 0.78, mid[2] + 2.],
                    w * 0.44,
                    patch,
                )
            }
        }
    }
}

fn tuft(s: &mut Scene<'_, '_>, [x, y, z]: Point, r: f32, uv: [f32; 2]) {
    let ring = |i| {
        let (a, b) = (TAU * i as f32 / 7. + x).sin_cos();
        let k = r * (1. + 0.08 * (b * 13. + y).cos());
        [
            [x + a * k, y + b * k * 0.86, z],
            [x + a * k * 0.72, y + b * k * 0.64, z + r * (0.53 + 0.1 * a)],
        ]
    };
    let mut surface = |q: [Point; 4]| {
        let p = q.map(|[x, y, z]| [x, y - 0.729325 * z]);
        let axis = |i: usize| {
            let lo = p.iter().map(|p| p[i]).fold(f32::MAX, f32::min);
            let hi = p.iter().map(|p| p[i]).fold(f32::MIN, f32::max);
            let c = (lo + hi) * 0.5;
            let center = if i == 0 {
                uv[0]
            } else {
                uv[1] + (c - uv[1] - 22.).max(0.)
            };
            (c, center, (10. / (hi - lo).max(0.1)).min(1.))
        };
        let (a, u, k) = axis(0);
        let (b, v, h) = axis(1);
        let ink = p.map(|[x, y]| [(u + (x - a) * k).min(503.), v + (y - b) * h]);
        s.face(q, Paint::Texture(ink));
    };
    let top = [x, y, z + r * 0.92];
    let bottom = [x, y, z - r * 0.85];
    let mut a = ring(0);
    for i in 1..=7 {
        let b = ring(i);
        surface([a[0], b[0], bottom, bottom]);
        surface([a[0], b[0], b[1], a[1]]);
        surface([a[1], b[1], top, top]);
        a = b;
    }
}
