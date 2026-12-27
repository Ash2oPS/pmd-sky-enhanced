//! Foreground masks on the two paths. Moving blades, flowers and the
//! reflection in the well keep sampling the current foreground plane.
use super::{Map, Model, Paint, Uv, rect, surface};

fn panel(m: &mut Model, uv: [Uv; 4], z: [f32; 4]) {
    // Keep even the lowest visible texel in front of the receiver.
    surface(m, uv, z.map(|h| h.max(0.125)), Paint::Cutout(uv));
}

fn patch(m: &mut Model, [l, t, r, b]: [i32; 4], step: usize, height: impl Fn(f32, f32) -> f32) {
    for y in (t..b).step_by(step) {
        for x in (l..r).step_by(step) {
            let u = (x + step as i32).min(r);
            let v = (y + step as i32).min(b);
            let uv = rect(x as f32, y as f32, u as f32, v as f32);
            panel(m, uv, uv.map(|[x, y]| height(x, y)));
        }
    }
}

fn stone(m: &mut Model, bounds: [i32; 4], rise: f32) {
    let [l, t, r, b] = bounds.map(|n| n as f32);
    patch(m, bounds, 5, |x, y| {
        let dx = (x - l) / (r - l) - 0.5;
        let dy = (y - t) / (b - t) - 0.39;
        rise * (1. - 2.7 * dx * dx - 2.6 * dy * dy).max(0.)
    });
}

fn flowers(m: &mut Model, beds: &[[i32; 4]]) {
    for &[l, t, r, b] in beds {
        let [l, t, r, b] = [l, t, r, b].map(|n| n as f32);
        let lip = b - 5.;
        let height = (b - t) * 0.85;
        panel(m, rect(l, t, r, lip), [height, height, 2., 2.]);
        panel(m, rect(l, lip, r, b), [2., 2., 0., 0.]);
    }
}

fn arrows(m: &mut Model) {
    // Separate boards on the post, with the upper arrow tilted.
    for (l, t, b, top, foot) in [
        (112., 96., 116., 68., 42.),
        (112., 116., 136., 42., 17.),
        (120., 136., 149., 17., 0.),
    ] {
        let tilt = if t < 116. { 3. } else { 0. };
        panel(m, rect(l, t, 158., b), [top - tilt, top + tilt, foot, foot]);
    }
}

fn well(m: &mut Model) {
    // The painted roof slopes away to the right. Follow the individual
    // planks out from the ridge then fold under the eaves. The posts and
    // recessed basin below have their own contact points.
    let joints: [(f32, f32, f32, f32, f32); 8] = [
        (270., 106., 40., 31., 129.),
        (282., 109., 52., 39., 129.),
        (292., 111., 62., 46., 137.),
        (303., 114., 65., 45., 138.),
        (311., 118., 58., 40., 145.),
        (322., 122., 49., 32., 145.),
        (329., 119., 46., 30., 135.),
        (339., 115., 42., 27., 131.),
    ];
    for ends in joints.windows(2) {
        let (l, v0, ridge0, eave0, base0) = ends[0];
        let (r, v1, ridge1, eave1, base1) = ends[1];
        panel(
            m,
            [[l, 92.], [r, 92.], [r, v1], [l, v0]],
            [ridge0, ridge1, eave1, eave0],
        );
        panel(
            m,
            [[l, v0], [r, v1], [r, v1 + 2.], [l, v0 + 2.]],
            [eave0, eave1, eave1 - 4., eave0 - 4.],
        );
        if (282. ..311.).contains(&l) {
            let mut u = v0 + 2.;
            let mut v = v1 + 2.;
            for (p, q) in [(124., 124.), (128., 128.), (base0, base1)] {
                let stone = |x: f32, y: f32| ((138. - y) * 0.86 + (x - 301.).abs() * 0.22).max(0.);
                panel(
                    m,
                    [[l, u], [r, v], [r, q], [l, p]],
                    [stone(l, u), stone(r, v), stone(r, q), stone(l, p)],
                );
                u = p;
                v = q;
            }
        } else {
            panel(
                m,
                [[l, v0 + 2.], [r, v1 + 2.], [r, base1], [l, base0]],
                [eave0 - 4., eave1 - 4., 0., 0.],
            );
        }
    }
}

fn windmill(m: &mut Model) {
    // Include the complete swept area. The first blade position does
    // not cover all the pixels which can become opaque in later frames.
    let depth = |x: f32, y: f32| {
        let axle = (1. - ((x - 275.).hypot(y - 246.) / 29.)).clamp(0., 1.);
        let toe = (286. - 0.52 * (x - 291.).abs() - y).max(0.);
        (1.1 * toe + 13. * axle).max(0.)
    };
    patch(m, [256, 216, 315, 280], 6, depth);
    patch(m, [288, 280, 296, 286], 6, depth);
}

pub(super) fn build(m: &mut Model, map: &Map<'_>) {
    if map.id == 225 {
        flowers(
            m,
            &[
                [0, 168, 24, 184],
                [72, 160, 96, 176],
                [256, 184, 280, 200],
                [176, 224, 200, 240],
                [24, 288, 48, 304],
            ],
        );
        for bounds in [
            [104, 144, 125, 159],
            [114, 128, 128, 143],
            [58, 160, 72, 176],
            [24, 168, 45, 184],
            [123, 256, 144, 271],
            [3, 280, 24, 295],
            [48, 288, 69, 304],
            [10, 312, 24, 327],
        ] {
            stone(m, bounds, 10.);
        }
        stone(m, [128, 128, 160, 159], 23.);
        return;
    }
    flowers(
        m,
        &[
            [96, 136, 120, 152],
            [64, 224, 104, 240],
            [320, 216, 344, 240],
            [376, 216, 400, 240],
            [136, 264, 160, 280],
            [136, 280, 168, 296],
            [264, 280, 288, 304],
        ],
    );
    arrows(m);
    well(m);
    windmill(m);
    panel(m, rect(16., 216., 64., 238.), [27., 27., 0., 0.]);
    if map.id == 226 {
        panel(m, rect(161., 208., 184., 230.), [26., 26., 0., 0.]);
        patch(m, [121, 221, 159, 249], 4, |x, y| {
            let d = ((x - 140.) / 17.).hypot((y - 235.) / 12.);
            (5. - (d - 0.8).abs() * 16.).max(0.)
        });
    }
}
