//! The path at the top of the cliff. Both night scenes and dawn use the
//! original landmarks, with their own palette.
use super::{Paint, Scene, TAU, Tint, foliage::tree, project};

pub(super) fn floor(x: i32, y: i32) -> Option<Tint> {
    let leaf = matches!(
        (x, y),
        (224..=263, 104..=133)
            | (320..=399, 104..=151)
            | (348..=372, 152..=157)
            | (432..=503, 104..=151)
            | (408..=431, 135..=167)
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
    for (x, h) in [(440., 21.), (450., 24.), (461., 21.), (471., 22.)] {
        let tip = [x - 0.8, 236., h];
        s.pole([x, 236., 0.], tip, 2.25, 2., 6, bark);
        s.disk(tip, 2., 2., 6, pale);
    }
    for z in [6., 15.] {
        s.pole([433., 234., z], [478., 234., z + 1.], 1.65, 1.65, 6, grain);
        s.pole(
            [433., 235.1, z - 0.6],
            [478., 235.1, z + 0.4],
            0.7,
            0.7,
            4,
            bark,
        );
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
        s.pole(a, [x - 6.12, 232.15, z], 3.1, 0., 8, pale);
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
    for (x, y, w) in [
        (232., 136., 24.),
        (280., 112., 24.),
        (296., 128., 16.),
        (312., 152., 16.),
        (384., 152., 16.),
        (408., 112., 24.),
        (440., 152., 24.),
        (472., 152., 16.),
        (296., 216., 24.),
        (320., 224., 16.),
    ] {
        s.bloom(x, y, w);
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
    let count = if open { 12 } else { 10 };
    let lip = |i, z| {
        let (a, b) = (i as f32 * TAU / count as f32).sin_cos();
        [x + r * a * 0.79, y + r * b * 0.67, z]
    };
    for i in 0..count {
        let (a, b) = (i as f32 * TAU / count as f32).sin_cos();
        let size = r * (0.31 + 0.035 * (a + 9. * b).sin());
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
        let rung = |dx, t: f32| [x + 3.5 + dx + 2. * t, y + 6. - 4. * t, 0.15 + t * 14.];
        for dx in [-4.3, 4.3] {
            s.pole(rung(dx, 0.), rung(dx, 1.), 1.4, 1.5, 6, 134);
            s.disk(rung(dx, 1.), 1.5, 1.5, 6, 157);
        }
        for t in [0.19, 0.49, 0.79] {
            s.pole(rung(-4.3, t), rung(4.3, t), 1., 1., 6, 137);
        }
    } else {
        for (u, v, r) in [
            (-3., -1., 3.8),
            (2., -3., 2.8),
            (1., 2., 3.2),
            (5., 0., 2.5),
        ] {
            s.rock([x + u, y + v, 0.], [r, r * 0.84, 2.6], [129, 130, 131, 134]);
        }
    }
}

fn banner(s: &mut Scene<'_, '_>) {
    // The apex, cap and crossbar are solid. Only the cloth samples
    // animated fabric. The emblem stays readable on every fold.
    let top = project([244., 74.], 73.);
    // Keep the post behind the fabric even at the oblique crop edges.
    let post = project([244., 76.], 65.);
    s.disk([244., 128., 0.08], 4., 2., 8, 178);
    s.pole([244., 128., 0.], post, 2.1, 1.9, 8, 177);
    s.pole(post, top, 1.9, 1.8, 8, 180);
    s.pole(
        [244., 129.8, 0.],
        [post[0], post[1] + 1.6, post[2]],
        0.82,
        0.79,
        5,
        186,
    );
    let bar = |t: f32| project([226. + 35. * t, 75. + 10. * t], 72. - 12. * t);
    s.pole(bar(0.), bar(1.), 2., 1.9, 7, 180);
    let front = |[x, y, z]: [f32; 3]| [x, y + 1.6, z + 0.5];
    s.pole(front(bar(0.)), front(bar(1.)), 0.9, 0.9, 5, 186);
    for p in [bar(0.), bar(1.), top] {
        s.rock(
            [p[0], p[1], p[2] - 2.3],
            [3.1, 3.2, 5.7],
            [177, 180, 186, 191],
        );
    }
    for t in [0.11, 0.51, 0.87] {
        s.pole(bar(t - 0.032), bar(t + 0.032), 2.6, 2.6, 7, 179);
    }
    let knot = |i: i32, v: f32| {
        let u = i as f32 / 12.;
        // The moving hem shares a tile with the pole and the grass.
        // Map the common fabric of all phases onto the sawtooth edge.
        let canvas = 79.5 + (u * 17.).min(9.3);
        let hem = 112. + 6.8 * u + (1. - (u - 0.31).abs() * 5.).max(0.);
        let uv = [228. + 29. * u, canvas + (hem - canvas) * v];
        let [x, y, z] = bar(0.035 + 0.93 * u);
        let point = if i % 2 == 0 { 4. } else { 0. };
        let fold = (u * 10. + v).sin();
        (
            [
                x + 1.3 * v * fold,
                y + 0.65 + v * (4.2 + 1.6 * fold),
                z - 1. - v * (45. + point),
            ],
            uv,
        )
    };
    for i in 0..12 {
        for j in 0..4 {
            let a = j as f32 / 4.;
            let b = a + 0.25;
            let q = [knot(i, a), knot(i + 1, a), knot(i + 1, b), knot(i, b)];
            s.face(q.map(|q| q.0), Paint::Texture(q.map(|q| q.1)));
        }
    }
}

fn arrow(s: &mut Scene<'_, '_>) {
    for (x, h) in [(413., 39.), (427., 19.)] {
        let end = [x - 0.075 * h, 161., h];
        s.pole([x, 161., 0.], end, 1.95, 1.8, 6, 130);
        s.disk(end, 1.8, 1.8, 6, 137);
    }
    // Offset the lower board. The two painted inscriptions are independent
    // of the arrowhead, and the post is visible through the narrow gap.
    for uv in [
        [[409., 139.], [425., 139.], [425., 147.], [409., 147.]],
        [[414., 151.], [432., 151.], [432., 159.], [414., 159.]],
        [[408., 148.], [415., 148.], [415., 154.], [408., 154.]],
        [[424., 135.], [432., 143.], [424., 151.], [424., 151.]],
    ] {
        let face = uv.map(|p| project(p, (165. - p[1]) * 1.33));
        let back = face.map(|[x, y, z]| [x, y - 2.7, z]);
        s.face(face, Paint::Texture(uv));
        for i in 0..4 {
            let j = (i + 1) % 4;
            if face[i] != face[j] {
                s.quad(
                    [face[i], face[j], back[j], back[i]],
                    if i == 0 { 136 } else { 130 },
                );
            }
        }
    }
}
