//! One four-bladed rotor in the four positions of the active tile animation.
//! The vane, axle and trestle stay in the room. No guest clock is inferred.
use super::{
    Map, Model, Paint, Point, ROTOR_FACES, lift,
    timber::{GOLD, beam},
};
use crate::batch::{ATLAS_ROWS, HEIGHT, LEFT, STRIDE, TOP, WIDTH};
use std::sync::LazyLock;

// Orthonormal frame fitted to the horizontal and vertical blade spans
// in the native projection. All four poses turn around the same shaft.
const AXIS: Point = [-0.40846, 0.85560, 0.31796];
const RIGHT: Point = [0.86883, 0.25765, 0.42280];
const DOWN: Point = [0.27983, 0.44895, -0.84861];

fn hub() -> Point {
    lift([274., 245.5], 49.)
}

fn axle(depth: f32) -> Point {
    let c = hub();
    core::array::from_fn(|i| c[i] + depth * AXIS[i])
}

fn blade(m: &mut Model, angle: f32) {
    let (sin, cos) = angle.sin_cos();
    let point = |r: f32, t: f32, depth: f32| {
        let c = axle(depth);
        core::array::from_fn(|i| {
            c[i] + RIGHT[i] * (cos * r - sin * t) + DOWN[i] * (sin * r + cos * t)
        })
    };
    let sections = [
        (3., 1.4),
        (11., 3.8),
        (13.5, 4.6),
        (15., 4.9),
        (19.5, 4.9),
        (21., 3.5),
    ];
    for (i, &[(r, w), (s, v)]) in sections.array_windows::<2>().enumerate() {
        let a = point(r, -w, 0.8);
        let b = point(r, w, 0.8);
        let c = point(s, v, 0.8);
        let d = point(s, -v, 0.8);
        m.quad([a, b, c, d], Paint::Detail([173, 165, 171, 165, 166][i]));
        m.quad(
            [a, d, point(s, -v, -1.), point(r, -w, -1.)],
            Paint::Ink(163),
        );
        m.quad([b, c, point(s, v, -1.), point(r, w, -1.)], Paint::Ink(161));
    }
    m.quad(
        [
            point(21., -3.5, 0.8),
            point(21., 3.5, 0.8),
            point(21., 3.5, -1.),
            point(21., -3.5, -1.),
        ],
        Paint::Ink(164),
    );
    m.quad(
        [
            point(4., -1.6, 0.9),
            point(4., -0.9, 0.9),
            point(11., -2.6, 0.9),
            point(11., -3.8, 0.9),
        ],
        Paint::Detail(175),
    );
}

fn pose(index: usize) -> Box<[u32]> {
    let mut m = Model::default();
    m.faces.reserve_exact(ROTOR_FACES);
    let angle = (index as f32 - 1.) * core::f32::consts::FRAC_PI_8;
    for k in 0..4 {
        blade(&mut m, angle + k as f32 * core::f32::consts::FRAC_PI_2);
    }
    m.faces.into_iter().flat_map(|face| face.words).collect()
}

// Only packed geometry and palette roles, shared by both variants.
static POSES: LazyLock<[Box<[u32]>; 4]> = LazyLock::new(|| core::array::from_fn(pose));

pub(super) fn build(m: &mut Model, map: &Map<'_>) -> bool {
    if phase(|x, y| map.front(x, y) != 0).is_none() {
        return false;
    }
    LazyLock::force(&POSES);
    let [a, b, c, d] = [
        [263., 273., 0.],
        [291., 284., 0.],
        [312., 268., 0.],
        [280., 257., 0.],
    ];
    let near = axle(-14.);
    let far = axle(-32.);
    for (foot, cap) in [(a, near), (b, near), (c, far), (d, far)] {
        beam(m, foot, cap, 4.2, GOLD);
    }
    let tie = |p: Point, q: Point, t: f32| core::array::from_fn(|i| p[i] + (q[i] - p[i]) * t);
    let [a, b, c, d] = [
        tie(a, near, 0.14),
        tie(b, near, 0.14),
        tie(c, far, 0.14),
        tie(d, far, 0.14),
    ];
    for (p, q) in [
        (a, b),
        (b, c),
        (c, d),
        (d, a),
        (a, tie(b, near, 0.55)),
        (b, tie(c, far, 0.55)),
        (tie(b, near, 0.53), tie(c, far, 0.43)),
    ] {
        beam(m, p, q, 2.4, GOLD);
    }
    beam(m, axle(-35.), hub(), 4.3, GOLD);
    let tail = lift([300., 225.], 38.);
    beam(m, axle(-30.), tail, 3., GOLD);
    let vane = [
        axle(-30.),
        tail,
        lift([299., 216.], 45.),
        lift([295., 218.], 44.),
    ];
    m.quad(vane, Paint::Detail(171));
    beam(m, vane[0], vane[3], 1.6, GOLD);
    // The hub extends through the blades so their roots stay concealed
    // when the camera is at either side of the junction.
    let ring = |depth: f32, radius: f32| -> [Point; 8] {
        let c = axle(depth);
        core::array::from_fn(|k| {
            let (s, t) = (k as f32 * core::f32::consts::FRAC_PI_4).sin_cos();
            core::array::from_fn(|i| c[i] + radius * (s * RIGHT[i] + t * DOWN[i]))
        })
    };
    let collar = ring(-1.6, 4.6);
    let cap = ring(2.6, 3.8);
    for i in 0..8 {
        let j = (i + 1) % 8;
        m.quad(
            [collar[i], collar[j], cap[j], cap[i]],
            Paint::Ink(if i < 4 { 168 } else { 174 }),
        );
        m.tri(
            [cap[i], cap[j], axle(3.2)],
            Paint::Detail(if i < 3 { 172 } else { 174 }),
        );
    }
    true
}

// Two complementary pairs of interior blade samples distinguish the
// four phases even in a fade. Never match a solid or a cleared layer.
fn phase(ink: impl Fn(i32, i32) -> bool) -> Option<usize> {
    if !ink(296, 226) || ink(260, 218) {
        return None;
    }
    let a = ink(261, 237);
    let b = ink(274, 232);
    if a == ink(268, 230) || b == ink(263, 232) {
        return None;
    }
    Some([0, 1, 3, 2][usize::from(a) * 2 + usize::from(b)])
}

pub(in super::super) fn rotor(output: &mut Vec<u32>, (x, y): (i32, i32), start: usize) {
    if start != 16 + ATLAS_ROWS * STRIDE
        || output.len() < start
        || !(0..=176).contains(&x)
        || !(0..=264).contains(&y)
    {
        return;
    }
    let left = x - LEFT as i32;
    let top = y - TOP as i32;
    if left > 296 || left + WIDTH as i32 <= 255 || top > 270 || top + HEIGHT as i32 <= 221 {
        return;
    }
    let ink = |u: i32, v: i32| {
        let at = 16 + (HEIGHT + (v - top) as usize) * STRIDE + (u - left) as usize;
        output[at] >> 24 != 0
    };
    if let Some(i) = phase(ink)
        && let Some(poses) = LazyLock::get(&POSES)
    {
        output.extend_from_slice(&poses[i]);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::number;
    use super::*;

    #[test]
    fn four_palette_independent_poses_fit_the_reserved_packet_space() {
        let start = 16 + ATLAS_ROWS * STRIDE;
        let mut words = Vec::with_capacity(start + 12 + ROTOR_FACES * 12);
        words.resize(start + 12, 0);
        LazyLock::force(&POSES);
        for (x, y) in [(0, 0), (176, 264), (0, 264), (176, 0), (81, 97)] {
            let at = |u: usize, v: usize| 16 + (HEIGHT + v + TOP - y) * STRIDE + u + LEFT - x;
            let origin = (x as i32, y as i32);
            for (i, (a, b)) in [(false, false), (false, true), (true, true), (true, false)]
                .into_iter()
                .enumerate()
            {
                for colour in [0, 0x00ff_ffff] {
                    words.truncate(start + 12);
                    for (u, v, visible) in [
                        (296, 226, true),
                        (260, 218, false),
                        (261, 237, a),
                        (274, 232, b),
                        (268, 230, !a),
                        (263, 232, !b),
                    ] {
                        words[at(u, v)] = colour | if visible { 0xff00_0000 } else { 0 };
                    }
                    rotor(&mut words, origin, start);
                    assert_eq!(words.len(), start + 12 + ROTOR_FACES * 12);
                    assert_eq!(&words[start + 12..], &*POSES[i]);
                }
            }
        }
        for (i, pose) in POSES.iter().enumerate() {
            assert_ne!(pose, &POSES[(i + 1) % 4]);
            for face in pose.as_chunks::<12>().0 {
                for k in 0..4 {
                    let z = number(face[k + 4]);
                    let u = number(face[k]) + 0.098 * z;
                    let v = number(face[k] >> 16) - super::super::SHEAR * z;
                    assert!((253.0..=295.).contains(&u) && (221.0..=270.).contains(&v));
                    assert!((26.0..=72.).contains(&z));
                    assert!((161..=175).contains(&((face[k + 4] >> 16) & 255)));
                }
            }
        }
    }

    #[test]
    fn missing_or_incoherent_blade_samples_do_not_publish_a_pose() {
        let start = 16 + ATLAS_ROWS * STRIDE;
        let mut words = Vec::new();
        rotor(&mut words, (0, 0), 0);
        rotor(&mut words, (0, 0), start);
        assert!(words.is_empty());
        words.resize(start + 12, 0);
        for colour in [0, u32::MAX] {
            words.fill(colour);
            rotor(&mut words, (0, 0), start);
            assert_eq!(words.len(), start + 12);
        }
        assert_eq!(phase(|x, y| (x, y) == (296, 226)), None);
    }

    #[test]
    fn a_recognised_trestle_has_four_separate_feet_on_the_ground() {
        let mut pixels = vec![[0, 0]; 432 * 456];
        for (u, v) in [(296, 226), (261, 237), (274, 232)] {
            pixels[v * 432 + u][1] = 169;
        }
        let mut m = Model::default();
        let map = Map {
            id: 224,
            width: 432,
            height: 456,
            layers: &pixels,
        };
        assert!(build(&mut m, &map));
        assert!(LazyLock::get(&POSES).is_some());
        let feet: Vec<_> = m
            .faces
            .iter()
            .flat_map(|f| f.points())
            .filter(|p| p[2] == 0.)
            .collect();
        for (x, y) in [(263., 273.), (291., 284.), (312., 268.), (280., 257.)] {
            assert!(
                feet.iter()
                    .any(|p| (p[0] - x).abs() < 2.2 && (p[1] - y).abs() < 2.2)
            );
        }
        assert!(
            m.faces
                .iter()
                .all(|f| f.points().iter().all(|p| p[2] >= 0.))
        );
    }
}
