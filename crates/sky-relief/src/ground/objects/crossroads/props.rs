//! Foreground props on the two paths. Flowers and the reflection in the
//! well keep sampling the current foreground plane.
use super::{Map, Model, Paint, Point, Uv, rect, surface};

pub(super) fn beds(id: u16) -> &'static [[i32; 4]] {
    if id == 225 {
        &[
            [0, 168, 24, 184],
            [72, 160, 96, 176],
            [256, 184, 280, 200],
            [176, 224, 200, 240],
            [24, 288, 48, 304],
        ]
    } else {
        &[
            [96, 136, 120, 152],
            [64, 224, 104, 240],
            [320, 216, 344, 240],
            [376, 216, 400, 240],
            [136, 264, 160, 280],
            [136, 280, 168, 296],
            [264, 280, 288, 304],
        ]
    }
}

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

fn well(m: &mut Model) {
    use super::{
        lift,
        timber::{beam, board},
    };
    let wood = [146, 147, 150, 152];
    // Four staggered planks bridge two rows of posts. The roof face follows
    // the painted grain, while the eaves and supports have real thickness.
    let seams = [
        ([274., 103.5], [295., 92.5], 32.),
        ([285., 106.8], [305., 92.5], 35.),
        ([296., 111.5], [315., 98.], 34.5),
        ([307., 116.], [326., 105.], 31.),
        ([319., 121.5], [337., 113.5], 30.),
    ];
    for (i, &[(a, b, z), (d, c, h)]) in seams.array_windows::<2>().enumerate() {
        let raised = if i % 2 == 0 { 0. } else { 1.2 };
        let uv = [a, b, c, d];
        let face = [lift(a, z), lift(b, z + 2.), lift(c, h + 2.), lift(d, h)]
            .map(|[x, y, z]| [x, y, z + raised]);
        board(m, uv, face, [0., 0., -3.5], wood);
    }
    for (foot, cap) in [
        ([273., 128., 0.], lift([277., 105.], 30.)),
        ([295., 118., 0.], lift([295., 95.], 32.)),
        ([314., 143., 0.], lift([317., 121.], 28.)),
        ([334., 129., 0.], lift([335., 113.], 30.)),
    ] {
        beam(m, foot, cap, 4.8, wood);
        beam(m, foot, [foot[0], foot[1], 3.], 5.8, [145, 146, 147, 148]);
    }
    // A recessed water surface follows the live ripples. The two stone
    // courses have separate outer faces and a bevel around the opening.
    let rim = |z: f32, rx: f32, ry: f32| -> [Point; 12] {
        core::array::from_fn(|i| {
            let (s, c) = (i as f32 * core::f32::consts::TAU / 12.).sin_cos();
            [301.0 + rx * c, 130.3 + ry * s, z]
        })
    };
    let base = rim(0., 14.4, 8.);
    let side = rim(5.5, 15.5, 9.);
    let top = rim(10.8, 15.8, 9.);
    let lip = rim(10.5, 10.8, 6.6);
    let water = rim(9., 10.8, 6.6);
    // The far right of the water painting is partially hidden by a plank.
    // Map the live reflection around that corner instead of reflecting wood.
    let uv = [
        [311.4, 122.4],
        [311., 125.5],
        [307., 126.8],
        [302., 127.8],
        [297., 126.8],
        [294., 124.],
        [293.1, 123.5],
        [293.5, 120.],
        [297., 117.1],
        [303., 117.1],
        [307.8, 119.],
        [307.9, 122.],
    ];
    for i in 0..12 {
        let j = (i + 1) % 12;
        m.quad(
            [base[i], base[j], side[j], side[i]],
            Paint::Ink([146, 148, 147][i % 3]),
        );
        m.quad([side[i], side[j], lip[j], lip[i]], Paint::Ink(145));
        let inset = |a: Point, b: Point| {
            [
                a[0] * 0.955 + b[0] * 0.045,
                a[1] * 0.955 + b[1] * 0.045,
                a[2] + [0., 0.6, 1.][i % 3],
            ]
        };
        let a = inset(top[i], top[j]);
        let b = inset(top[j], top[i]);
        m.quad([side[i], side[j], b, a], Paint::Ink([148, 149, 147][i % 3]));
        m.quad(
            [a, b, lip[j], lip[i]],
            Paint::Detail(if i % 3 == 1 { 155 } else { 154 }),
        );
        m.quad([lip[i], lip[j], water[j], water[i]], Paint::Ink(145));
    }
    for i in (0..12).step_by(2) {
        let j = (i + 2) % 12;
        m.quad(
            [[301., 130.3, 9.], water[i], water[i + 1], water[j]],
            Paint::Texture([[302.4, 122.3], uv[i], uv[i + 1], uv[j]]),
        );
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
    flowers(m, beds(map.id));
    if map.id == 225 {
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
    super::arrows(m, false);
    well(m);
    if !super::mill::build(m, map) {
        windmill(m);
    }
    super::timber::fence(m);
    if map.id == 226 {
        super::timber::shortcut(m);
        patch(m, [121, 221, 159, 249], 4, |x, y| {
            let d = ((x - 140.) / 17.).hypot((y - 235.) / 12.);
            (5. - (d - 0.8).abs() * 16.).max(0.)
        });
    }
}
