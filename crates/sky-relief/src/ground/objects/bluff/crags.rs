//! A level walking surface meets a folded front wall. The upper cliff
//! above the house is a different mesh, with an open underside and teeth.
use super::{Paint, Scene, project};

// The two edges meet at the western tip. Walkable cells are always on
// the horizontal part, including the little path into the house.
const CAPE: &[[i32; 3]] = &[
    [149, 136, 149],
    [155, 128, 154],
    [168, 120, 164],
    [178, 115, 168],
    [192, 111, 178],
    [206, 109, 189],
    [218, 106, 197],
    [224, 106, 218],
    [246, 105, 219],
    [273, 104, 220],
    [284, 105, 232],
    [294, 105, 242],
    [317, 105, 244],
    [343, 105, 247],
    [351, 105, 266],
    [368, 105, 276],
    [504, 105, 276],
];
const TERRACE: &[[i32; 3]] = &[
    [145, 197, 215],
    [154, 172, 226],
    [165, 163, 230],
    [180, 158, 236],
    [199, 147, 244],
    [216, 141, 248],
    [232, 136, 253],
    [248, 130, 258],
    [263, 119, 259],
    [296, 119, 261],
    [309, 132, 260],
    [335, 142, 252],
    [360, 148, 246],
    [384, 162, 240],
    [404, 167, 232],
    [430, 181, 225],
    [456, 193, 217],
    [478, 205, 209],
    [528, 206, 210],
];

pub(super) fn limits(room: bool, x: i32) -> (i32, i32) {
    let curve = if room { TERRACE } else { CAPE };
    let i = curve.partition_point(|p| p[0] < x);
    if i == 0 || i == curve.len() {
        let [_, a, b] = curve[i.min(curve.len() - 1)];
        return (a, b);
    }
    let [l, a, b] = curve[i - 1];
    let [r, c, d] = curve[i];
    (
        a + (x - l) * (c - a) / (r - l),
        b + (x - l) * (d - b) / (r - l),
    )
}

pub(super) fn water(room: bool, ink: u8) -> bool {
    let bank = ink >> 4;
    if room {
        matches!(bank, 2 | 3 | 9 | 10)
    } else {
        matches!(bank, 3..=5 | 10 | 13)
    }
}

pub(super) fn build(scene: &mut Scene<'_, '_>) {
    let room = scene.map.id >= 222;
    let (begin, end) = if room { (145, 528) } else { (149, 504) };
    let column = |s: &Scene<'_, '_>, u: i32| {
        let (near, far) = limits(room, u);
        let x = u.min(end - 1);
        let mut bottom = far;
        while bottom < 384 && !water(room, s.ink([x, bottom])) {
            bottom += 1
        }
        // Two separate lips frame an opening in the cape. Do not bend
        // the water visible through the slit along with the front wall.
        let mut upper = bottom;
        let mut lower = bottom;
        let split = !room && (230..=251).contains(&x);
        if split && (233..251).contains(&x) {
            while bottom < 384 && water(room, s.ink([x, bottom])) {
                bottom += 1
            }
            lower = bottom;
            while bottom < 384 && !water(room, s.ink([x, bottom])) {
                bottom += 1
            }
        } else if split && x == 251 {
            upper = 287;
            lower = upper;
        }
        let bottom = bottom.max(far + 1);
        let wall: [_; 11] = std::array::from_fn(|j| {
            let (start, end, t) = if !split {
                (far, bottom, j as f32 / 10.)
            } else if j < 7 {
                (far, upper, j as f32 / 6.)
            } else {
                (lower, bottom, (j - 7) as f32 / 3.)
            };
            let v = start as f32 + (end - start) as f32 * t;
            let fall = v - far as f32;
            let a = u as f32;
            let fold = (a * 0.19).sin() * 3.5 + (a * 0.39 + v * 0.032).cos() * 1.7;
            let width = ((v - start as f32) / 9.).min(1.) * (1. - t * t);
            let z = -(fall * 0.98).min(76.) + width * fold;
            let mut p = project([a, v], z);
            p[1] += width * (fold * 0.63 + 1.6 * (fall * 0.33).sin());
            p[0] += width * 1.6 * (v * 0.09 + a * 0.16).sin();
            (p, [a, v])
        });
        ([u as f32, near as f32, 0.], wall)
    };
    let (mut top, mut side) = column(scene, begin);
    // Resolve the western teeth and the narrow sea gap every three pixels.
    // The longer straight stretches need only half as many columns.
    let mut x = begin;
    let corner = if room { 217 } else { 251 };
    while x < end {
        let right = (x + if x < corner { 3 } else { 6 }).min(end);
        let (back, wall) = column(scene, right);
        scene.face([top, back, wall[0].0, side[0].0], Paint::Floor);
        for j in 0..10 {
            if !room && (j == 6 && (230..251).contains(&x) || x == 230 && j > 6) {
                continue;
            }
            let strip = [side[j], wall[j], wall[j + 1], side[j + 1]];
            scene.face(strip.map(|p| p.0), Paint::Texture(strip.map(|p| p.1)));
        }
        top = back;
        side = wall;
        x = right;
    }
    if room {
        overhang(scene);
    }
}

fn overhang(scene: &mut Scene<'_, '_>) {
    let column = |s: &Scene<'_, '_>, x: i32| {
        let a = x as f32;
        // The narrow opening on the sea side ends at the palms. From
        // there the same textured mass reaches the foot of the wall.
        let mut rim = 0;
        if x < 212 {
            while rim < 104 && !water(true, s.ink([x, rim])) {
                rim += 1
            }
        } else {
            rim = limits(true, x).0 + 7;
        }
        let edge = rim.max(1) as f32;
        let wall: [_; 13] = std::array::from_fn(|j| {
            let v = edge * j as f32 / 12.;
            let fold = 5. * (a * 0.1 + v * 0.013).sin() + 2.1 * (a * 0.39).cos();
            let depth = edge - v;
            let grip = (depth / 14.).min(1.);
            let mut z = (depth * 1.12).min(65.) + fold * grip;
            if x < 212 {
                z += 13. * (1. - grip);
            }
            let mut p = project([a, v], z);
            p[1] += (1.34 * (v * 0.13).cos() + 0.43 * fold) * grip;
            (p, [a, v])
        });
        wall
    };
    let mut prev = column(scene, 48);
    let mut x = 48;
    while x < 528 {
        x += if (210..=303).contains(&x) { 3 } else { 6 };
        let next = column(scene, x);
        for i in 0..12 {
            let q = [prev[i], next[i], next[i + 1], prev[i + 1]];
            let center = (q[0].1[1] + q[2].1[1]) * 0.5;
            let masked = match x {
                210..=242 => center > 91.,
                243..=306 => center > 99.,
                307..=342 => center > 115.,
                343..=372 => center > 126.,
                373..=402 => center > 138.,
                403..=445 => center > 158.,
                _ => false,
            };
            let paint = if !masked {
                Paint::Texture(q.map(|p| p.1))
            } else if x <= 213 || (258..=294).contains(&x) {
                Paint::Ink(scene.ink([264, 117]))
            } else {
                // Continue the exposed rock behind the free-standing
                // plants and joinery, using a local patch of the wall.
                let [a, b, w, h] = match x {
                    ..=257 => [233., 119., 9., 13.],
                    // The rear limit of the tallest camera crop is y=112.
                    // Stay inside that crop even while panning up the wall.
                    295..=330 => [305., 122., 7., 10.],
                    331..=342 => [337., 115., 8., 9.],
                    343..=372 => [354., 131., 8., 9.],
                    373..=396 => [354., 131., 8., 9.],
                    397..=420 => [404., 165., 8., 9.],
                    _ => [432., 154., 8., 9.],
                };
                let fold = |u: f32, w: f32| (u.rem_euclid(w * 2.) - w).abs();
                let samples = q.map(|(_, [u, v])| [a + fold(u - a, w), b + fold(v - 103., h)]);
                // A distant swatch on the right can leave the crop before
                // the near edge of a facet. Keep its palette role instead.
                if samples.iter().zip(&q).any(|(uv, p)| uv[0] - p.1[0] > 9.) {
                    Paint::Ink(scene.ink(samples[0].map(|v| v as i32)))
                } else {
                    Paint::Texture(samples)
                }
            };
            scene.face(q.map(|p| p.0), paint);
        }
        if x <= 213 {
            let down = |[x, y, z]: [f32; 3]| [x, y - 8., z - 11.];
            let a = prev[12].0;
            let b = next[12].0;
            scene.quad([a, b, down(b), down(a)], scene.ink([264, 117]));
        }
        prev = next;
    }
}
