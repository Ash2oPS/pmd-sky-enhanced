//! Raised orchard, clipped hedges and flower beds in the market.
//! A branch samples foliage close to its own trunk, within the live atlas.
use super::{Map, Model, Paint, Point};
use std::f32::consts::TAU;

const WEST: [(i32, i32); 2] = [(144, 400), (432, 400)];
const EAST: [(i32, i32); 2] = [(424, 152), (560, 408)];
// Left, top and number of 24-pixel bushes in each horizontal run.
const ROWS: [(i32, i32, i32); 5] = [
    (120, 88, 5),
    (272, 88, 5),
    (200, 240, 3),
    (400, 240, 3),
    (288, 408, 4),
];

fn east(map: &Map<'_>) -> bool {
    matches!(map.id, 2 | 324)
}

fn hedge(x: i32, y: i32) -> bool {
    matches!((x, y),
        (120..=239 | 272..=391, 88..=111)
        | (200..=271 | 400..=471, 240..=263)
        | (288..=311 | 360..=383, 288..=359)
        | (288..=383, 408..=431)
    )
}

fn tree(east: bool, x: i32, y: i32) -> bool {
    if y < 56 {
        return if east { x >= 72 } else { x < 480 };
    }
    let trunks = if east { &EAST } else { &WEST };
    trunks
        .iter()
        .any(|&(u, v)| (u - 40..u + 40).contains(&x) && (v - 64..v + 8).contains(&y))
}

pub(super) fn floor(map: &Map<'_>, x: i32, y: i32) -> Option<u8> {
    let east = east(map);
    let k = map.back(x, y);
    // The small flowering bushes have their own bank.
    let clear = if k >> 4 == 12 || (!east && hedge(x, y)) {
        true
    } else if tree(east, x, y) {
        // Grass tufts share the yellow and olive entries with the crown.
        // Leave their original tiles intact, along with stones and flowers.
        let (u, v) = (x & !7, y & !7);
        let tuft = map.back(u, v) == 10 && matches!(map.back(u + 1, v), 9 | 12);
        matches!(map.front(x, y), 1..=15) || (!tuft && matches!(k, 1..=9 | 14 | 15 | 49..=58))
    } else {
        false
    };
    if !clear {
        return None;
    }
    // At the seam the bush covers a bend in the light riverbank. Continue
    // its actual tile pattern, visible on the neighbouring painting.
    let (u, v) = match (east, x, y) {
        (true, 56..=63, 152..=159) => (56, 144),
        (true, 56..=63, 160..=167) => (56, 96),
        (true, _, _) => (320, 32),
        (false, _, _) => (176, 24),
    };
    Some(map.back(u + (x & 7), v + (y & 7)))
}

// The hedges and orchard have contiguous patches of leaf ink. Wrap one
// chart over each crown so a highlight continues across a change of slope.
fn cluster(model: &mut Model, center: Point, radius: f32, patch: [f32; 3], phase: usize) {
    let [x, y, z] = center;
    let [u, v, span] = patch;
    let rib = |i: usize| {
        let (s, c) = (i as f32 * TAU / 6. + phase as f32 * 0.43).sin_cos();
        let size = radius * (0.97 + 0.07 * ((i + phase) % 3) as f32);
        let h = 0.07 * ((2 * i + phase) % 3) as f32;
        [(0.64, 0.), (1., 0.46 + h), (0.80, 1.12 + h)]
            .map(|(r, t)| [x + c * r * size, y + s * r * size * 0.92, z + t * radius])
    };
    let top = [x - 0.12 * radius, y, z + 1.62 * radius];
    let uv = |[px, py, h]: Point| {
        let dx = (px - x) * 0.44 / radius;
        let dy = (py - y - 0.7 * (h - z - radius)) * 0.34 / radius;
        [
            u + span * (0.5 + if phase.is_multiple_of(2) { dx } else { -dx }),
            v + span * (0.5 + dy),
        ]
    };
    let mut previous = rib(0);
    for i in 0..6 {
        let [a, b, c] = previous;
        previous = rib((i + 1) % 6);
        let [d, e, f] = previous;
        model.quad([a, d, e, b], Paint::Leaf([1, 2, 3][(i + phase) % 3]));
        for face in [[b, e, f, c], [c, f, top, top]] {
            model.quad(face, Paint::Texture(face.map(uv)));
        }
    }
}

pub(super) fn foliage(
    model: &mut Model,
    center: Point,
    radius: f32,
    patch: [f32; 3],
    phase: usize,
    under: [u8; 3],
) {
    let [x, y, z] = center;
    let [u, v, span] = patch;
    let rib = |i: usize| {
        let angle = i as f32 * TAU / 7. + phase as f32 * 0.31;
        let (s, c) = angle.sin_cos();
        let size = radius * (1. + 0.045 * ((i + phase) % 3) as f32);
        [(0.61, 0.), (1., 0.53), (0.85, 1.08), (0.48, 1.42)]
            .map(|(r, h)| [x + c * size * r, y + s * size * r * 0.91, z + radius * h])
    };
    let (sin, cos) = (phase as f32 * 1.29).sin_cos();
    let cap = |[a, b, _]: Point| {
        let dx = (a - x) * 0.52 * span / radius;
        let dy = (b - y) * 0.52 * span / radius;
        [
            u + span * 0.5 + dx * cos - dy * sin,
            v + span * 0.5 + dx * sin + dy * cos,
        ]
    };
    let mut previous = rib(0);
    for i in 0..7 {
        let [a, d, p, s] = previous;
        previous = rib((i + 1) % 7);
        let [b, c, q, r] = previous;
        model.quad([a, b, c, d], Paint::Leaf(under[(i + phase) % 3]));
        let mut side = [
            [u + 1., v + span - 1.],
            [u + span - 1., v + span - 2.],
            [u + span - 2., v + 1.],
            [u + 1., v + 2.],
        ];
        side.rotate_left((i + phase) % 4);
        model.quad([d, c, q, p], Paint::Texture(side));
        let top = [x, y, z + 1.57 * radius];
        for face in [[p, q, r, s], [s, r, top, top]] {
            model.quad(face, Paint::Texture(face.map(cap)));
        }
    }
}

fn orchard(model: &mut Model, x: i32, foot: i32) {
    // At the northern edge only the bottom of the painted crowns is
    // present. The two higher trunks sit behind a gap in the foliage.
    let patch = |right: bool| {
        match foot {
            16 if right => [x + 18, 0, 12],
            16 => [x - 29, 0, 12],
            32 => [x - 8, 0, 16],
            48 => [(x - 8).max(0), 16, 16],
            _ if right => [x - 4, foot - 35, 22],
            _ => [x - 25, foot - 57, 20],
        }
        .map(|v| v as f32)
    };
    let seed = (x as usize / 8) % 7;
    let (x, y) = (x as f32, foot as f32 - 4.);
    let trunk = |i: usize| {
        let (s, c) = ((i % 7) as f32 * TAU / 7.).sin_cos();
        [(9., 0.), (5., 9.), (5.5, 20.), (7., 40.)].map(|(r, z)| [x + c * r, y + s * r * 0.81, z])
    };
    let mut previous = trunk(0);
    let l = (x - 4.).max(0.);
    let r = x + 3.;
    let bark = Paint::Texture([[l, y + 1.], [r, y + 1.], [r, y - 7.], [l, y - 7.]]);
    for i in 0..7 {
        let [a, b, c, d] = previous;
        previous = trunk(i + 1);
        let [e, f, g, h] = previous;
        model.quad([a, e, f, b], bark);
        model.quad([b, f, g, c], bark);
        model.quad([c, g, h, d], Paint::Ink([50, 52, 57][i % 3]));
    }
    let scale = if foot > 56 {
        1.06
    } else {
        0.91 + 0.02 * seed as f32
    };
    for i in 0..6 {
        let (s, c) = (i as f32 * TAU / 6. + 0.067 * seed as f32).sin_cos();
        let h = 28. + ((seed + i * 3) % 5) as f32;
        cluster(
            model,
            [x + c * 20. * scale, y - 10. + s * 16. * scale, h],
            (15.8 + ((seed + i) % 3) as f32) * scale,
            patch(c > 0.),
            i + seed,
        );
    }
    for i in 0..2 {
        let dx = if i == 0 { -9. } else { 9. };
        let h = 44. + ((i + seed) % 3) as f32 * 2.;
        cluster(
            model,
            [x + dx * scale, y - 13., h],
            19. * scale,
            patch(dx > 0.),
            i + seed + 6,
        );
    }
}

fn boxwood(model: &mut Model, x: i32, y: i32) {
    // At the shops, a crest occludes the middle of the hedge. Read the
    // nearest exposed bush instead of projecting the crest on the leaves.
    let (u, radius) = match (x, y) {
        (120..=180, 100) => (132, 9),
        (181..=239, 100) => (228, 9),
        (272..=332, 100) => (284, 9),
        // The shop covers the lower-left corner of the last bush.
        // Sample its clear end, which stays resident on a rightward pan.
        (333..=391, 100) => (384, 6),
        _ => (x, 9),
    };
    cluster(
        model,
        [x as f32, y as f32 + 2., 0.],
        12.2,
        [
            (u - radius) as f32,
            (y - radius) as f32,
            (2 * radius) as f32,
        ],
        ((x + y) / 8 % 7) as usize,
    );
}

// The footprint has a dark skirt. A single UV chart covers its rounded
// shoulders and crown, so each flower keeps its petals and pale centre.
fn shrub(model: &mut Model, x: i32, y: i32, flowers: bool, seam: bool) {
    let half = if flowers { 12. } else { 8. };
    let cx = x as f32 + if seam && x == 544 { 0. } else { half };
    let cy = y as f32 + 10.;
    let rx = half - 0.6;
    let rim = |i: usize, r: f32, h: f32| {
        let (s, c) = ((i % 8) as f32 * TAU / 8.).sin_cos();
        [cx + c * rx * r, cy + s * 7. * r + 0.62 * h - 1.7, h]
    };
    let texel = |[px, py, h]: Point| {
        // The west painting ends halfway through the little river shrub.
        // The matching leaf tile in the east is two cells further right.
        let dx = (px - cx) * (half - 1.3) / rx;
        let u = if seam {
            let source = if x == 544 { 544. } else { 80. };
            source + 7.5 - dx.abs()
        } else if (x, y) == (256, 168) && dx > 0. {
            // The green shop's chest covers the right edge of this bed.
            cx + dx * 0.64
        } else {
            cx + dx
        };
        [u, y as f32 + 6.6 + (py - cy - 0.62 * h + 1.7) * 0.87]
    };
    for i in 0..8 {
        let j = i + 1;
        let a = rim(i, 1., 3.8);
        let b = rim(j, 1., 3.8);
        let c = rim(j, 0.65, 8.4);
        let d = rim(i, 0.65, 8.4);
        let top = [cx, cy + 4.75, 10.4];
        model.quad(
            [rim(i, 0.73, 0.), rim(j, 0.73, 0.), b, a],
            Paint::Leaf([193, 195, 193, 195][i % 4]),
        );
        for face in [[a, b, c, d], [d, c, top, top]] {
            model.quad(face, Paint::Texture(face.map(texel)));
        }
    }
}

// Only the north-west tile of each small shrub or flower bed has one of
// these three inks at its (7,4) sample.
fn shrubs(model: &mut Model, map: &Map<'_>) {
    for y in (80..448).step_by(8) {
        for x in (0..map.width).step_by(8) {
            let code = map.back(x + 7, y + 4);
            if matches!(code, 193 | 200 | 201) && !(east(map) && (x, y) == (264, 296)) {
                let shared = y == 152 && matches!(x, 56 | 544);
                shrub(model, x, y, code == 201, shared);
            }
        }
    }
}

pub(super) fn build(model: &mut Model, map: &Map<'_>) {
    let east = east(map);
    let (start, count, gap) = if east { (112, 12, 352) } else { (0, 10, 192) };
    for i in 0..count {
        let x = start + 48 * i;
        let foot = if x == gap {
            16
        } else if (i % 2 == 0) == east {
            32
        } else {
            48
        };
        orchard(model, x, foot);
    }
    for (x, y) in if east { EAST } else { WEST } {
        orchard(model, x, y);
    }
    if !east {
        for (x, y, n) in ROWS {
            for i in 0..n {
                boxwood(model, x + 12 + 24 * i, y + 12);
            }
        }
        for x in [300, 372] {
            for y in [300, 324, 348] {
                boxwood(model, x, y);
            }
        }
    }
    shrubs(model, map);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orchard_facets_share_their_leaf_patch_even_at_the_edge_of_a_crest() {
        use super::super::number;
        for phase in 0..18 {
            let mut model = Model::default();
            cluster(&mut model, [132., 102., 0.], 12.2, [123., 91., 18.], phase);
            assert_eq!(model.faces.len(), 18);
            for f in model.faces.iter().filter(|f| f.words[4] >> 24 == 3) {
                for &uv in &f.words[8..] {
                    assert!((123.0..141.).contains(&number(uv)));
                    assert!((91.0..109.).contains(&number(uv >> 16)));
                }
            }
        }
    }

    #[test]
    fn hedge_runs_leave_the_paths_open() {
        for (x, y, n) in ROWS {
            assert!(hedge(x, y));
            assert!(hedge(x + 24 * n - 1, y + 23));
            assert!(!hedge(x - 1, y));
            assert!(!hedge(x + 24 * n, y));
        }
        assert!(hedge(300, 348) && hedge(372, 348));
        assert!(!hedge(336, 348) && !hedge(336, 240));
    }

    #[test]
    fn reveal_the_riverbank_and_leave_the_tuft_beside_the_trunk() {
        let mut layers = vec![[11, 0]; 672 * 504];
        layers[152 * 672 + 56] = [193, 0];
        layers[160 * 672 + 56] = [197, 0];
        layers[144 * 672 + 56] = [12, 0];
        layers[96 * 672 + 56] = [214, 0];
        layers[32 * 672 + 112] = [52, 0];
        layers[32 * 672 + 88] = [10, 0];
        layers[32 * 672 + 89] = [12, 0];
        layers[32 * 672 + 90] = [7, 0];
        for id in [2, 324] {
            let map = Map {
                id,
                width: 672,
                height: 504,
                layers: &layers,
            };
            assert_eq!(floor(&map, 56, 152), Some(12));
            assert_eq!(floor(&map, 56, 160), Some(214));
            assert_eq!(floor(&map, 112, 32), Some(11));
            assert_eq!(floor(&map, 90, 32), None);
        }
    }
}
