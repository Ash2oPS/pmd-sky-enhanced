//! Two trees on the open plain and the palm-lined landing.
//! Keep the distant horizon and the walkable stepping stones in their
//! original plane. All colour indices belong to the current painting.
use super::{Map, Model, Paint, Point, market_green::foliage};
use std::f32::consts::TAU;

pub(super) fn supports(id: u16, size: (u16, u16)) -> bool {
    matches!((id, size), (249, (456, 288)) | (270 | 271, (456, 456)))
}

pub(super) fn build(m: &mut Model, map: &Map<'_>) {
    if map.id == 249 {
        for x in [96., 360.] {
            oak(m, x);
        }
    } else {
        for (x, y, lean) in [
            (134., 76., 1.),
            (322., 76., -1.),
            (78., 268., -1.),
            (378., 268., 1.),
        ] {
            palm(m, x, y, lean);
        }
        jetty(m);
        super::crossroads::arrows(m, true);
    }
    details(m, map);
}

pub(super) fn floor(map: &Map<'_>, x: i32, y: i32) -> Option<u8> {
    let f = map.front(x, y);
    if map.id == 249 {
        return (y >= 96 && f != 0).then(|| map.back(x, y));
    }
    if (200..258).contains(&x) && (304..364).contains(&y) && f >> 4 == 3 {
        // The pier hides both the water and the shoreline in the rear
        // painting. Continue the corresponding strip immediately west.
        return Some(map.ink(x - 72, y));
    }
    let b = map.back(x, y);
    if b >> 4 == 5 {
        // Each palm is part of the rear hedge. Keep the leafy clump at
        // its foot, and remove only the trunk where it enters the clump.
        if y % 192 < 64 || matches!(b, 82 | 85 | 87 | 90) {
            let donor = if x < 228 { 0 } else { 416 };
            return Some(map.back(donor + x % 40, y));
        }
    }
    if marker_ink(x, y, f) {
        if y >= 292 && matches!(f, 17 | 20 | 22 | 26) {
            return None;
        }
        return Some(b);
    }
    let moving = f == 0 && animated_bed(x, y);
    (moving || detail(map.id, x, y, f)).then_some(b)
}

// Tapered cross-sections support both the thick fork of an oak and the
// distinctly bowed trunk of a palm. The third axis is always height.
fn stem(m: &mut Model, sections: &[(Point, f32)], bark: [u8; 4]) {
    for &[a, b] in sections.array_windows::<2>() {
        let rib = |i: usize, (p, r): (Point, f32)| {
            let (s, c) = ((i % 8) as f32 * TAU / 8.).sin_cos();
            [p[0] + c * r, p[1] + s * r * 0.84, p[2]]
        };
        for i in 0..8 {
            m.quad(
                [rib(i, a), rib(i + 1, a), rib(i + 1, b), rib(i, b)],
                Paint::Ink(bark[(i + usize::from(a.0[2] == 0.)) % 4]),
            );
        }
    }
}

fn oak(m: &mut Model, x: f32) {
    // The feet end at row 278 on both sides of the plain. A short set of
    // flared roots stays within the elliptical shadow in the rear layer.
    let bark = [50, 51, 52, 53];
    stem(
        m,
        &[
            ([x, 273., 0.], 8.),
            ([x - 1., 273., 9.], 5.5),
            ([x + 1., 270., 24.], 6.),
            ([x, 266., 47.], 9.),
        ],
        bark,
    );
    for dx in [-10., 0., 9.] {
        stem(
            m,
            &[
                ([x + dx, 276. - dx.abs() * 0.32, 0.], 2.7),
                ([x + dx * 0.63, 273., 6.], 3.1),
                ([x, 272., 12.], 3.5),
            ],
            bark,
        );
    }
    // Read uninterrupted windows from this tree only. The lower foliage
    // is darker than its sunlit crown and includes the original outline.
    let under = [55, 56, 57];
    for i in 0..8 {
        let (s, c) = (i as f32 * TAU / 8. + 0.17).sin_cos();
        // Even a low branch can enter the view before the bottom of the
        // tree enters the atlas. Both side swatches end above row 240.
        let uv = if s < -0.35 {
            if c < 0. {
                [x - 23., 206., 20.]
            } else {
                [x + 8., 208., 20.]
            }
        } else if c < 0. {
            [x - 39., 220., 19.]
        } else {
            [x + 20., 220., 17.]
        };
        foliage(
            m,
            [x + 28. * c, 256. + s * 18., 31. + (i % 3) as f32 * 2.],
            17. + (i % 2) as f32,
            uv,
            i,
            under,
        );
    }
    for i in 0..5 {
        let (s, c) = (i as f32 * TAU / 5.).sin_cos();
        let uv = if c > 0. {
            [x + 17., 220., 20.]
        } else {
            [x - 8., 212., 20.]
        };
        foliage(m, [x + 17. * c, 255. + s * 11., 47.], 17., uv, 9 + i, under);
    }
    foliage(m, [x, 256., 61.], 20., [x - 9., 202., 24.], 16, under);
}

fn marker_ink(x: i32, y: i32, k: u8) -> bool {
    k >> 4 == 1 && (280..328).contains(&x) && (248..304).contains(&y)
}

// Both landings share the same beds. Their native tile footprints include
// the transparent corners reached by the other three animation phases.
// Neither the marker nor the stepping stones are part of these runs.
fn animated_bed(x: i32, y: i32) -> bool {
    matches!((x/8,y/8),
        (24..=27,0..=2)
        | (6..=8|48..=51,3..=5)
        | (21..=23|33..=36,6..=8)
        | (3..=6|51..=54,9..=11|30..=32)
        | (35..=38|45..=48,12..=14)
        | (13..=17,13..=17)
        | (39..=43,15..=19)
        | (6..=9|48..=51,18..=20)
        | (9..=11|45..=47,21..=23)
        | (0..=2|18..=21|54..=56,24..=26)
        | (36..=39,27..=29)
        | (42..=44,33..=35))
}

fn detail(id: u16, x: i32, y: i32, k: u8) -> bool {
    if id == 249 {
        return (1..=15).contains(&k);
    }
    // The amber flowers and the wooden arrows share the same palette.
    let flowers = (1..=47).contains(&k) && !marker_ink(x, y, k);
    let stone = k >> 4 == 3 && (y < 120 || !(192..264).contains(&x));
    y < 304 && (flowers || stone)
}

// Small rounded flower beds and stones retain their native alpha edges.
// A shared vertex height gives neighbouring pieces an unbroken silhouette.
fn details(m: &mut Model, map: &Map<'_>) {
    let occupied = |x, y| detail(map.id, x, y, map.front(x, y));
    let vertex = |[u, v]: [f32; 2]| {
        let mut h = 0.5;
        for dy in [-4, 0, 4] {
            for dx in [-4, 0, 4] {
                let (x, y) = (u as i32 + dx, v as i32 + dy);
                let k = map.front(x, y);
                if detail(map.id, x, y, k) {
                    let petal = map.id != 249
                        && matches!(
                            k,
                            2 | 4
                                | 7
                                | 8
                                | 11
                                | 12
                                | 14
                                | 15
                                | 19
                                | 21
                                | 23
                                | 25
                                | 27
                                | 28
                                | 30
                                | 31
                                | 35
                                | 39
                                | 40
                                | 44
                                | 46
                                | 47
                        );
                    h += if petal { 1.65 } else { 1. };
                }
            }
        }
        [u, v + 0.41 * h, h]
    };
    let (begin, end, step) = if map.id == 249 {
        (104, 212, 4)
    } else {
        (0, 304, 8)
    };
    for y in (begin..end).step_by(step as usize) {
        for x in (0..map.width).step_by(step as usize) {
            // Reserve whole animated tiles, including a transparent corner
            // reached by the next frame. One patch replaces four small ones.
            let moving = map.id != 249 && animated_bed(x, y);
            if !moving && !(y..y + step).any(|v| (x..x + step).any(|u| occupied(u, v))) {
                continue;
            }
            let (x, y, s) = (x as f32, y as f32, step as f32);
            let uv = [[x, y], [x + s, y], [x + s, y + s], [x, y + s]];
            m.quad(uv.map(vertex), Paint::Cutout(uv));
        }
    }
}

// Each frond bends first upwards, then down around its own midrib. The
// paired leaflets fall independently so the gaps stay open in profile.
fn frond(m: &mut Model, [x, y, z]: Point, angle: f32, length: f32, drop: f32) {
    let (s, c) = angle.sin_cos();
    let point = |t: f32, w: f32, h: f32| {
        let d = length * t;
        [
            x + c * d - s * w,
            y + s * d * 0.81 + c * w,
            z + 41. * t * (1. - t) - drop * t * t + h,
        ]
    };
    for i in 0..6 {
        let t = i as f32 / 6.;
        let u = t + 1. / 6.;
        let width = (1. - t) * 0.82 + 0.38;
        m.quad(
            [
                point(t, -width, 0.),
                point(t, width, 0.),
                point(u, width * 0.8, 0.),
                point(u, -width * 0.8, 0.),
            ],
            Paint::Leaf(92),
        );
        for side in [-1., 1.] {
            let span = side * (4. + 4.7 * (std::f32::consts::PI * t).sin());
            let a = point(t, 0., 0.);
            let b = point(u, 0., 0.);
            let p = point(t + 0.10, span * 0.72, -2.);
            let q = point(t + 0.20, span * 0.53, -2.8);
            let tip = point(t + 0.24, span, -7. - 6. * t);
            let top = if side * c < 0. { 93 } else { 89 };
            m.quad([a, b, q, p], Paint::Leaf(top));
            m.tri([p, q, tip], Paint::Leaf(if i % 2 == 0 { 86 } else { 88 }));
        }
    }
}

fn palm(m: &mut Model, x: f32, y: f32, lean: f32) {
    let base = |t: f32| {
        [
            x + lean * (7. * (t * std::f32::consts::PI).sin() - 3. * t),
            y - 6. * t,
            61. * t,
        ]
    };
    let radius = |t: f32| 4.3 - 1.6 * t;
    for i in 0..9 {
        let t = i as f32 / 9.;
        let next = (i + 1) as f32 / 9.;
        let joint = (base(next - 0.018), radius(next) - 0.25);
        let bark = if i % 3 == 0 {
            [82, 87, 85, 90]
        } else {
            [85, 87, 90, 87]
        };
        stem(m, &[(base(t), radius(t)), joint], bark);
        stem(m, &[joint, (base(next), radius(next))], [82, 85, 87, 85]);
    }
    let crown = base(1.);
    for i in 0..8 {
        // The painting leaves a gap between the two trailing fronds,
        // revealing the pair of coconuts where the stem meets the crown.
        if i == 2 {
            continue;
        }
        let a = i as f32 * TAU / 8. + 0.07 * lean;
        let len = if i % 2 == 0 { 31. } else { 36. };
        frond(m, crown, a, len, 10. + (i % 3) as f32 * 3.);
    }
    for dx in [-5., 5.] {
        let u = crown[0] + dx;
        let v = crown[1] + 6.;
        stem(
            m,
            &[
                ([u, v, 43.], 0.),
                ([u, v, 46.], 4.5),
                ([u, v, 52.], 5.2),
                ([u, v, 56.], 3.8),
                ([crown[0] + dx * 0.65, v - 3., 60.], 1.),
            ],
            [85, 87, 90, 87],
        );
    }
}

fn jetty(m: &mut Model) {
    // Keep the six unequal widths painted into the landing. Stop the
    // boards before the two posts and use end grain on the exposed ends.
    let level = |v: f32| 1. + (v - 306.) * 0.125;
    for (i, &[l, r]) in [202., 211., 220., 229., 237., 246., 255.]
        .array_windows::<2>()
        .enumerate()
    {
        let a = l + 0.12;
        let b = r - 0.12;
        let t = if i % 3 == 1 { 309. } else { 306. };
        let d = if i % 3 == 2 { 358. } else { 357. };
        let top = [
            [a, t, level(t)],
            [b, t, level(t)],
            [b, d, level(d)],
            [a, d, level(d)],
        ];
        let crop = if i == 0 || i == 5 { 340. } else { 352. };
        m.quad(
            top,
            Paint::Texture([[a, 310.], [b, 310.], [b, crop], [a, crop]]),
        );
        for j in 0..4 {
            let p = top[j];
            let q = top[(j + 1) % 4];
            m.quad(
                [p, q, [q[0], q[1], 0.], [p[0], p[1], 0.]],
                Paint::Ink(if j == 2 { 53 } else { 49 }),
            );
        }
    }
    for x in [206., 251.] {
        stem(
            m,
            &[
                ([x, 360., 0.], 5.),
                ([x, 358., 17.], 4.4),
                ([x, 358., 19.], 3.7),
            ],
            [49, 53, 55, 50],
        );
        for i in 0..8 {
            let edge = |j: usize| {
                let (s, c) = (j as f32 * TAU / 8.).sin_cos();
                [x + c * 3.7, 358. + s * 3.1, 19.]
            };
            m.tri(
                [edge(i), edge(i + 1), [x, 358., 19.5]],
                Paint::Detail(if i % 2 == 0 { 60 } else { 61 }),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_native_plain_and_both_landings() {
        assert!(supports(249, (456, 288)));
        assert!(!supports(249, (456, 456)));
        for id in [270, 271] {
            assert!(supports(id, (456, 456)));
            assert!(!supports(id, (456, 288)));
        }
        assert!(!supports(272, (456, 456)));
    }

    #[test]
    fn both_crowns_stay_in_the_topmost_texture_window() {
        let mut m = Model::default();
        for x in [96., 360.] {
            oak(&mut m, x);
        }
        let limit = (crate::batch::HEIGHT - crate::batch::TOP) as f32;
        let textured = m.faces.iter().filter(|f| f.words[4] >> 24 & 15 == 3);
        assert!(textured.clone().next().is_some());
        for face in textured {
            for &uv in &face.words[8..] {
                assert!((192.0..limit).contains(&super::super::number(uv >> 16)));
            }
        }
    }

    #[test]
    fn the_path_and_the_sign_are_not_flower_beds() {
        assert!(detail(270, 57, 28, 19));
        assert!(!detail(270, 300, 261, 19));
        assert!(detail(271, 245, 97, 59));
        assert!(!detail(271, 216, 126, 59));
        assert!(!detail(249, 96, 226, 57));
        assert!(detail(249, 277, 113, 6));
    }

    #[test]
    fn a_later_petal_is_removed_from_the_floor_and_has_a_face() {
        let mut layers = vec![[78, 0]; 456 * 456];
        layers[18 * 456 + 213] = [78, 7];
        layers[256 * 456 + 320] = [78, 25];
        for id in [270, 271] {
            let map = Map {
                id,
                width: 456,
                height: 456,
                layers: &layers,
            };
            assert_eq!(floor(&map, 216, 14), Some(78));
            assert_eq!(floor(&map, 323, 259), None);
            let mut m = Model::default();
            details(&mut m, &map);
            assert!(
                m.faces
                    .iter()
                    .any(|f| f.words[8] == super::super::pair([216., 8.]))
            );
        }
    }

    #[test]
    fn the_end_post_clears_the_water_but_keeps_the_foam() {
        let mut layers = vec![[78, 0]; 456 * 456];
        layers[350 * 456 + 257] = [0, 53];
        layers[350 * 456 + 185] = [118, 0];
        layers[364 * 456 + 251] = [120, 0];
        for id in [270, 271] {
            let map = Map {
                id,
                width: 456,
                height: 456,
                layers: &layers,
            };
            assert_eq!(floor(&map, 257, 350), Some(118));
            assert_eq!(floor(&map, 251, 364), None);
        }
    }
}
