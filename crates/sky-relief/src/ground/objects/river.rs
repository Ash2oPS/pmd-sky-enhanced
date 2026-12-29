//! The market stream crosses the seam of the east and west paintings.
//! Local coordinates in this module start at the west end of the bridge.
//! The walking path and the animated river remain in their native layer.

use super::{Map, Model, Paint};
use Paint::Ink;
use std::f32::consts::TAU;

type Point = [f32; 3];

const TIMBER: Paint = Ink(70);
const GRAIN: Paint = Ink(68);
const BARK: Paint = Ink(67);
const HONEY: Paint = Ink(71);
const CORE: Paint = Ink(76);
const END: Paint = Ink(79);

fn start(map: &Map<'_>) -> Option<i32> {
    match (map.id, map.width, map.height) {
        (3 | 325, 552, 504) => Some(480),
        (2 | 324, 672, 504) => Some(0),
        _ => None,
    }
}

pub(super) fn floor(map: &Map<'_>, x: i32, y: i32) -> Option<u8> {
    let edge = start(map)?;
    let u = x - edge;
    // The full 64x48 bridge is a single layer. Continue the same banks
    // and water from the preceding row of tiles, underneath the raised span.
    if (0..64).contains(&u) && (184..232).contains(&y) {
        return Some(map.back(x, 176 + (y & 7)));
    }
    let east = edge == 0;
    let fence = matches!(
        (east,x,y),
        (false,8..=55 | 432..=479,152..=175)
            | (true,80..=127,128..=151)
            | (true,616..=663,144..=167)
            | (true,344..=391 | 456..=503,392..=415)
            | (true,400..=447,400..=423)
    );
    let rocks = matches!(
        (u, y),
        (64..=79, 136..=151)
            | (128..=135, 144..=151 | 160..=183)
            | (136..=143, 160..=175)
            | (-56..=-49, 232..=239)
    );
    if (fence || rocks) && map.front(x, y) == 0 {
        let bank = map.back(x, y) >> 4;
        if fence && bank == 4 || rocks && bank == 1 {
            // Both rows of light grass under the outcrop match the
            // unoccupied corner of the west painting, including the tufts.
            if east && (64..80).contains(&u) {
                return Some(map.back(64 + (x & 7), y - 136));
            }
            let (a, b) = if east { (320, 32) } else { (176, 24) };
            return Some(map.back(a + (x & 7), b + (y & 7)));
        }
    }
    None
}

pub(super) fn build(model: &mut Model, map: &Map<'_>) {
    let Some(edge) = start(map) else {
        return;
    };
    bridge(model, edge as f32);
    // The outcrop straddles the east map's first nine tiles. Its left
    // silhouette can be seen from both sides of the river.
    rock(model, edge as f32 + 68., 145., 4.6, 7.);
    rock(model, edge as f32 + 74., 147., 5.8, 9.);
    if edge == 0 {
        for (x, y) in [
            (80., 149.),
            (616., 165.),
            (344., 413.),
            (400., 421.),
            (456., 413.),
        ] {
            fence(model, x, y);
        }
        rock(model, 132., 149., 4.1, 5.);
        rock(model, 134., 169., 6., 8.5);
        rock(model, 139., 172., 5., 8.);
        rock(model, 132., 180., 4., 5.5);
        sockets(model, 116., -1.);
        sockets(model, 596., 1.);
    } else {
        fence(model, 8., 173.);
        fence(model, 432., 173.);
        rock(model, 428., 237., 4., 5.);
        // The winged pavilion is closed by a removable row of stones.
        // A later layout with an open rug must keep it open.
        if rubble(map) {
            for (x, y, r, h) in [
                (216., 363., 6., 11.),
                (229., 364., 7., 13.),
                (240., 363., 6., 14.),
                (252., 364., 7., 13.),
                (264., 363., 6., 11.),
                (214., 370., 6., 10.),
                (224., 369., 6., 12.),
                (235., 370., 6., 10.),
                (245., 369., 6., 12.),
                (256., 370., 6., 10.),
                (266., 370., 6., 10.),
            ] {
                rock(model, x, y, r, h);
            }
        }
        sockets(model, 108., -1.);
        sockets(model, 412., 1.);
    }
}

pub(super) fn rubble(map: &Map<'_>) -> bool {
    [216, 240, 264]
        .into_iter()
        .all(|x| map.front(x, 358) >> 4 == 1)
}

// Use the painted spacing of the fasteners and dark seams. Every join
// has a bevel and a separate end grain, never a folded strip of the top.
fn level(u: f32) -> f32 {
    9. * (1. - ((u - 32.) / 32.).powi(2))
}

fn bridge(m: &mut Model, edge: f32) {
    let point = |u: f32, y: f32, h: f32| [edge + u, y, level(u) + h];
    let top = |a: f32, b: f32, c: f32, d: f32| {
        Paint::Texture([[edge + a, c], [edge + b, c], [edge + b, d], [edge + a, d]])
    };
    // Double row of pegs through five individually chamfered planks.
    // The ends stay flush with the banks. The support at the crown is
    // unchanged and follows the exact same parabola as the actor shader.
    for (l, r, pin, dy) in [
        (0., 12., 5.5, 11.5),
        (12., 24., 19.5, 9.5),
        (24., 36., 29.5, 11.5),
        (36., 51., 43.5, 9.5),
        (51., 64., 58.5, 11.5),
    ] {
        let left = if l == 0. { 0. } else { l + 0.6 };
        let right = if r == 64. { 64. } else { r - 0.6 };
        let rim = |x: f32| {
            if x == left && l != 0. {
                l + 0.12
            } else if x == right && r != 64. {
                r - 0.12
            } else {
                x
            }
        };
        // One small middle section follows the curvature at the crown.
        let mid = if l == 24. { 32. } else { (l + r) * 0.5 };
        for (from, a, b, to) in [(l, left, mid, mid), (mid, mid, right, r)] {
            let u = point(a, 184.5, 0.);
            let v = point(b, 184.5, 0.);
            let w = point(b, 231.5, 0.);
            let t = point(a, 231.5, 0.);
            // Row 184 includes blue flecks from the stream. Restrict
            // the top to the actual wood on the next 47 pixel rows.
            m.quad([u, v, w, t], top(from, to, 185., 232.));
            for (p, q, y, face) in [(u, v, 184., GRAIN), (t, w, 232., TIMBER)] {
                let a0 = point(rim(a), y, -0.6);
                let b0 = point(rim(b), y, -0.6);
                let a1 = point(rim(a), y, -3.3);
                let b1 = point(rim(b), y, -3.3);
                m.quad([p, q, b0, a0], HONEY);
                m.quad([a0, b0, b1, a1], face);
            }
        }
        for u in [left, right] {
            let rim = rim(u);
            if rim == u {
                continue;
            }
            let a = point(rim, 184., -0.6);
            let b = point(rim, 232., -0.6);
            m.quad(
                [point(u, 184.5, 0.), point(u, 231.5, 0.), b, a],
                if rim < u { HONEY } else { GRAIN },
            );
            m.quad([a, b, point(rim, 232., -3.3), point(rim, 184., -3.3)], BARK);
        }
        for y in [208. - dy, 208. + dy] {
            let ring = |r: f32, h| {
                [[-r, -r], [r, -r], [r, r], [-r, r]].map(|[dx, dy]| point(pin + dx, y + dy, h))
            };
            let a = ring(1.65, -0.28);
            let b = ring(1.05, 0.42);
            for i in 0..4 {
                let j = (i + 1) % 4;
                m.quad([a[i], a[j], b[j], b[i]], if i == 3 { HONEY } else { BARK });
            }
            m.quad(b, GRAIN);
        }
    }

    // The two curved stringers meet the four piles under the deck.
    for y in [186., 230.] {
        for u in (4..60).step_by(8) {
            let x = u as f32;
            let a = point(x, y - 1.6, -2.8);
            let b = point(x + 8., y - 1.6, -2.8);
            let c = point(x + 8., y + 1.6, -2.8);
            let d = point(x, y + 1.6, -2.8);
            let lower = |[x, y, z]: Point| [x, y, z - 3.2];
            m.quad([a, b, c, d], HONEY);
            m.quad([a, b, lower(b), lower(a)], BARK);
            m.quad([c, d, lower(d), lower(c)], GRAIN);
        }
    }
    for x in [edge + 4., edge + 60.] {
        for y in [187., 229.] {
            column::<8>(
                m,
                [x, y],
                &[
                    [3., 3., -0.5],
                    [3.1, 3.1, 7.5],
                    [3.7, 3.7, 8.7],
                    [3.1, 3.1, 9.8],
                    [2.0, 2.0, 10.1],
                ],
                |i, k| {
                    [
                        if i % 3 == 0 { BARK } else { TIMBER },
                        GRAIN,
                        HONEY,
                        CORE,
                        END,
                    ][k]
                },
            );
        }
    }
}

// A short flared post, foot or rock with an individually shaded cap.
fn column<const N: usize>(
    m: &mut Model,
    [x, y]: [f32; 2],
    sections: &[Point],
    ink: impl Fn(usize, usize) -> Paint,
) {
    let dirs: [_; N] = std::array::from_fn(|i| (TAU * (i as f32 + 0.2) / N as f32).sin_cos());
    let ring = |[rx, ry, z]: Point| dirs.map(|(sin, cos)| [x + rx * cos, y + ry * sin, z]);
    let mut a = ring(sections[0]);
    for (k, &section) in sections.iter().skip(1).enumerate() {
        let b = ring(section);
        for i in 0..N {
            let j = (i + 1) % N;
            m.quad([a[i], a[j], b[j], b[i]], ink(i, k));
        }
        a = b;
    }
    for i in 1..N - 1 {
        m.tri([a[0], a[i], a[i + 1]], ink(i, sections.len() - 1));
    }
}

fn rock(m: &mut Model, x: f32, y: f32, r: f32, h: f32) {
    let shades = [[17, 21, 19], [21, 22, 25], [24, 25, 26], [27, 29, 31]];
    column::<7>(
        m,
        [x, y],
        &[
            [0.83 * r, 0.75 * r, 0.],
            [r, 0.91 * r, h * 0.36],
            [0.8 * r, 0.74 * r, 0.78 * h],
            [0.44 * r, 0.42 * r, h],
        ],
        |i, k| Ink(shades[k][(i + x as usize) % 3]),
    );
}

fn beam(m: &mut Model, [l, t, z]: Point, [r, b, h]: Point, [top, front, side]: [Paint; 3]) {
    let corners = [[l, t, h], [r, t, h], [r, b, h], [l, b, h]];
    m.quad(corners, top);
    for i in 0..4 {
        let a = corners[i];
        let b = corners[(i + 1) % 4];
        m.quad(
            [a, b, [b[0], b[1], z], [a[0], a[1], z]],
            if i == 2 { front } else { side },
        );
    }
}

fn fence(m: &mut Model, x: f32, y: f32) {
    // Four pickets with independent silhouettes, two crossbars and pegs.
    for z in [6., 14.] {
        beam(
            m,
            [x, y - 2.2, z - 1.5],
            [x + 48., y + 0.6, z + 1.5],
            [CORE, TIMBER, GRAIN],
        );
        beam(
            m,
            [x, y - 2.2, z - 1.8],
            [x + 48., y + 0.8, z - 1.5],
            [GRAIN, BARK, BARK],
        );
    }
    for (dx, h) in [(7., 20.), (19., 22.), (30., 19.), (40., 20.)] {
        let u = x + dx;
        m.quad(
            [
                [u - 2.5, y - 1.6, 0.2],
                [u + 2.5, y - 1.6, 0.2],
                [u + 3.4, y + 3.3, 0.2],
                [u - 2.0, y + 3.3, 0.2],
            ],
            Ink(69),
        );
        beam(
            m,
            [u - 2., y - 1., 0.],
            [u + 2., y + 2., h],
            [HONEY, TIMBER, BARK],
        );
        beam(
            m,
            [u - 2.2, y - 1.5, h - 2.],
            [u + 2.2, y + 2.4, h + 0.25],
            [END, HONEY, GRAIN],
        );
        for z in [6., 14.] {
            beam(
                m,
                [u - 0.65, y + 1.8, z - 0.8],
                [u + 0.65, y + 2.6, z + 0.8],
                [HONEY, BARK, GRAIN],
            );
        }
    }
}

// Direction signs have two supports. A low wooden collar and a narrow
// contact patch hold them to the path independently of the cast shadow.
fn sockets(m: &mut Model, x: f32, d: f32) {
    column::<8>(
        m,
        [x + 0.9, 181.9],
        &[[10.9, 3.6, 0.05], [10.5, 3.2, 0.15]],
        |_, _| Ink(69),
    );
    let (sin, cos) = (-0.15 * d).sin_cos();
    for u in [-6.5, 6.5] {
        let a = x + u * cos + 0.5 * sin;
        let y = 180.5 + u * sin;
        column::<6>(
            m,
            [a, y],
            &[[4.3, 3.8, 0.2], [3.4, 2.9, 0.65], [2.75, 2.4, 3.4]],
            |_, k| [Ink(66), BARK, GRAIN][k],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_paintings_share_the_same_bridge_and_landings() {
        assert_eq!([level(0.), level(32.), level(64.)], [0., 9., 0.]);
        let mut west = Model::default();
        let mut east = Model::default();
        bridge(&mut west, 480.);
        bridge(&mut east, 0.);
        // The entire span, including the raised pegs, fits in the former
        // budget of 328 instances on either bank.
        assert!(west.faces.len() <= 328);
        assert_eq!(west.faces.len(), east.faces.len());
        let mut caps = 0;
        let mut timbers = 0;
        for (a, b) in west.faces.iter().zip(&east.faces) {
            assert_eq!(a.points().map(|[x, y, z]| [x - 480., y, z]), b.points());
            assert_eq!(a.words[4..8], b.words[4..8]);
            if b.words[4] >> 24 == 3 {
                timbers += 1;
                for (u, v) in a.words[8..].iter().zip(&b.words[8..]) {
                    assert_eq!(u - v, 480 * 32);
                }
                for [x, _, z] in b.points() {
                    assert!((level(x) - z).abs() < 0.04);
                }
            } else if b
                .points()
                .iter()
                .all(|&[x, y, z]| (191.0..225.).contains(&y) && z > level(x) + 0.3)
            {
                caps += 1;
            }
        }
        assert_eq!((timbers, caps), (10, 10));
    }

    #[test]
    fn only_the_bridge_footprint_extends_the_water() {
        for (id, width, edge) in [(3, 552, 480), (325, 552, 480), (2, 672, 0), (324, 672, 0)] {
            let mut layers = vec![[0, 0]; (width * 504) as usize];
            for y in 176..184 {
                layers[(y * width + edge + 32) as usize] = [(y + 40) as u8, 0];
            }
            let map = Map {
                id,
                width,
                height: 504,
                layers: &layers,
            };
            assert_eq!(floor(&map, edge + 32, 183), None);
            assert_eq!(floor(&map, edge + 32, 184), Some(216));
            assert_eq!(floor(&map, edge + 32, 231), Some(223));
            assert_eq!(floor(&map, edge + 32, 232), None);
            assert_eq!(floor(&map, edge + 64, 208), None);
        }
    }
}
