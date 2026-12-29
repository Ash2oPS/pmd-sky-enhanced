//! Curved walls meet the level walking surface at a continuous sill.
//! The far wall, the near ledge and each piece of foreground furniture
//! have separate texel domains. No part of the floor follows a ladder.
use super::{Map, Model, Paint, Point, Uv};

mod counter;
mod interiors;
mod joinery;
mod ladder;
mod mess;
mod quarters;
mod structure;
#[cfg(test)]
mod tests;
mod treasure;

type Rect = [i32; 4];

pub(super) fn supports(id: u16, size: (u16, u16)) -> bool {
    matches!(
        (id, size),
        (201, (408, 312))
            | (202, (696, 456))
            | (203..=206, (648, 432))
            | (207 | 208, (408, 384))
            | (209 | 210, (504, 360))
            | (211 | 212, (384, 312))
            | (213, (256, 360))
            | (214..=217, (432, 336))
            | (227, (696, 456))
            | (233 | 234, (504, 456))
            | (251, (504, 384))
            | (255, (480, 360))
            | (326 | 327, (504, 432))
            | (328, (408, 360))
    )
}

pub(super) fn repairs(id: u16, y: usize) -> bool {
    matches!(
        (id, y),
        (203..=206, 139..=239) | (227, 136..=286) | (251, 80..=275)
    )
}

pub(super) fn floor(map: &Map<'_>, x: i32, y: i32) -> Option<u8> {
    if matches!(map.id, 227 | 251) {
        return interiors::floor(map, x, y);
    }
    if (203..=206).contains(&map.id)
        && (392..448).contains(&x)
        && (139..184).contains(&y)
        && map.back(x, y) == 1
        && map.front(x, y) != 0
    {
        // The portal reserves dark empty corners under the cut-out. Fill
        // the reveal, leaving the view through to the next room live.
        return Some(if (403..437).contains(&x) { 4 } else { 6 });
    }
    // The guest reserves a black rectangle behind the stone basin.
    // Extend the grass from the adjacent unoccupied tile under its rim.
    if (203..=206).contains(&map.id)
        && (189..267).contains(&x)
        && (161..240).contains(&y)
        && matches!(map.back(x, y), 0 | 1)
    {
        return Some(map.back(293 + x % 9, 208 + y % 8));
    }
    None
}

// Empty corners can use another bank on the same sheet. Check the
// verified roles, never RGB equality during the guest's palette fades.
pub(super) fn outside(id: u16, background: u8, k: u8) -> bool {
    k == background
        || matches!(
            (id, background, k),
            (201, 1, 145)
                | (202, 1, 65)
                | (207 | 208, 1, 129)
                | (209 | 210, 97, 1)
                | (213, 1, 177)
                | (214 | 215, 177, 33 | 129)
                | (216 | 217, 1, 49)
                | (255, 3, 50 | 113)
        )
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Width and position of the back recess, lateral return, and front lip.
fn edges(map: &Map<'_>, x: f32) -> [f32; 2] {
    let d = (x - map.width as f32 * 0.5).abs();
    let turn = |wall: f32, wing: f32, span: f32, side: f32, inset: f32| {
        let k = ((d - wing) / span).clamp(0., 1.);
        wall + side * k * k - inset * ease(55., 21., d)
    };
    let (a, b) = match map.id {
        201 => (
            turn(161., 32., 87., 36., 12.),
            243. - 32. * ease(45., 122., d),
        ),
        202 => (
            turn(194., 148., 88., 57., 19.),
            338. - 48. * ease(75., 158., d) - 27. * ease(211., 250., d),
        ),
        203..=206 => (
            turn(187., 139., 99., 67., 28.),
            347. - 18. * ease(79., 20., d) - 56. * ease(183., 257., d),
        ),
        207 | 208 => (
            turn(163., 55., 86., 55., 2.),
            356. - 71. * ease(29., 65., d) - 53. * ease(62., 123., d),
        ),
        209 | 210 => (
            turn(168., 126., 54., 54., 0.),
            288. - 16. * ease(127., 185., d),
        ),
        211 | 212 => (
            turn(148., 89., 56., 29., 0.),
            250. - 12. * ease(105., 148., d),
        ),
        213 => (
            turn(166., 38., 32., 18., 22.),
            250. - 36. * ease(20., 50., d),
        ),
        214 | 215 => (
            turn(124., 40., 55., 46., 5.),
            302. - 75. * ease(20., 101., d),
        ),
        216 | 217 => (
            turn(151., 34., 64., 47., 18.),
            277. - 37. * ease(53., 97., d),
        ),
        227 => (
            turn(135., 139., 74., 48., 2.),
            346. - 38. * ease(36., 176., d) - 48. * ease(168., 216., d),
        ),
        233 | 234 => (
            turn(166., 43., 58., 72., 4.),
            323. - 37. * ease(42., 94., d),
        ),
        251 => (
            turn(132., 106., 45., 67., 0.),
            286. - 15. * ease(41., 105., d),
        ),
        255 => (
            turn(169., 48., 66., 56., 21.),
            282. - 45. * ease(14., 106., d),
        ),
        326 | 327 => (
            turn(152., 32., 95., 79., 16.),
            347. - 79. * ease(36., 116., d),
        ),
        _ => (
            turn(147., 27., 84., 81., 5.),
            327. - 67. * ease(46., 98., d),
        ),
    };
    [a, b.max(a + 7.)]
}

// Place a native pixel along the camera ray, with a small projection
// correction for the chosen oblique view. Heights here are in map pixels.
fn upright([x, y]: Uv, z: f32) -> Point {
    [x - 0.085 * z, y + 0.706 * z, z]
}

fn wall(map: &Map<'_>, xy: Uv) -> Point {
    let [x, y] = xy;
    let [sill, lip] = edges(map, x);
    let above = (sill - y).max(0.);
    // Round the foot of the wall on the masonry side of the sill. The
    // slope and height both reach zero before the first floor vertex.
    let mut z = 1.1
        * if above < 16. {
            above * above / 32.
        } else {
            above - 8.
        };
    if y > lip {
        // A short upward rim before the near wall drops away.
        let t = y - lip;
        z = 7.5 * ease(0., 9., t) - 0.58 * (t - 12.).clamp(0., 25.);
    }
    let mut p = upright(xy, z);
    if y > lip {
        p[1] -= z * 0.12;
    }
    p
}

fn environment(m: &mut Model, map: &Map<'_>) {
    let h = map.height as f32;
    let column = |x: f32| {
        let [a, b] = edges(map, x);
        [
            0.,
            a - 66.,
            a - 16.,
            a - 8.,
            a - 3.,
            a,
            b,
            b + 9.,
            b + 12.,
            (b + 37.).min(h),
            h,
        ]
    };
    // Author all strips at the same column boundaries. Adjacent walls,
    // paths and balconies share their boundary vertices exactly.
    let mut x = 0i32;
    while x < map.width {
        let r = (x + 12).min(map.width);
        let a = column(x as f32);
        let b = column(r as f32);
        for i in 1..a.len() {
            let quad = [
                [x as f32, a[i - 1]],
                [r as f32, b[i - 1]],
                [r as f32, b[i]],
                [x as f32, a[i]],
            ];
            let y0 = a[i - 1].min(b[i - 1]).floor() as i32;
            let y1 = a[i].max(b[i]).ceil() as i32;
            let blank = map.back(0, 0);
            if (y0..y1).all(|y| (x..r).all(|u| outside(map.id, blank, map.back(u, y)))) {
                continue;
            }
            m.quad(quad.map(|uv| wall(map, uv)), Paint::Backing(quad));
        }
        x = r;
    }
}

fn foreground(m: &mut Model, map: &Map<'_>) {
    let ladders = ladder::build(m, map);
    let door: &[Rect] =
        if (203..=206).contains(&map.id) && map.front(398, 172) != 0 && map.front(440, 172) != 0 {
            structure::door(m, map);
            &[[392, 136, 448, 184]]
        } else {
            &[]
        };
    let furnished = match map.id {
        201 | 202 => joinery::build(m, map),
        203..=206 => counter::build(m, map),
        207 | 208 => treasure::build(m, map),
        209 | 210 => mess::build(m, map),
        _ => interiors::build(m, map),
    };
    let masks = || ladders.iter().chain(door).chain(furnished);
    // Keep the remaining alpha at texel resolution. Split only at a
    // change of support or a boundary of a replaced object.
    let span = |from: i32, limit: i32, axis: usize| {
        masks()
            .flat_map(|area| [area[axis], area[axis + 2]])
            .filter(|&p| p > from)
            .fold((from + 8).min(limit), i32::min)
    };
    let mut bottom = 0;
    while bottom < map.height {
        let y = bottom;
        bottom = span(y, map.height, 1);
        let mut right = 0;
        while right < map.width {
            let x = right;
            right = span(x, map.width, 0);
            if (y..bottom).all(|v| (x..right).all(|u| map.front(u, v) == 0)) {
                continue;
            }
            if masks().any(|&[l, t, r, b]| (l..r).contains(&x) && (t..b).contains(&y)) {
                continue;
            }
            let [u, v, r, b] = [x, y, right, bottom].map(|i| i as f32);
            let quad = [[u, v], [r, v], [r, b], [u, b]];
            let points = quad.map(|uv| {
                let mut p = wall(map, uv);
                let support = 2.8 + 11. * ease(0., 14., p[2]);
                p[0] -= 0.075 * support;
                p[1] += 0.62 * support;
                p[2] += support;
                p
            });
            m.quad(points, Paint::Cutout(quad));
        }
    }
}

pub(super) fn build(m: &mut Model, map: &Map<'_>) {
    environment(m, map);
    structure::build(m, map);
    quarters::build(m, map);
    foreground(m, map);
}

fn rect([l, t, r, b]: Rect) -> [Uv; 4] {
    let [l, t, r, b] = [l, t, r, b].map(|i| i as f32);
    [[l, t], [r, t], [r, b], [l, b]]
}

// Project a complete painted silhouette on a few adjoining facets.
// Shared edges are evaluated at exactly the same source coordinates.
fn relief(m: &mut Model, xs: &[i32], ys: &[i32], height: impl Fn(Uv) -> f32) {
    for x in xs.windows(2) {
        for y in ys.windows(2) {
            let uv = rect([x[0], y[0], x[1], y[1]]);
            m.quad(uv.map(|p| upright(p, height(p))), Paint::Cutout(uv));
        }
    }
}

fn ring<const N: usize>([x, y, z]: Point, [rx, ry]: Uv) -> [Point; N] {
    std::array::from_fn(|i| {
        let (s, c) = (std::f32::consts::TAU * i as f32 / N as f32).sin_cos();
        [x + c * rx, y + s * ry, z]
    })
}

fn band<const N: usize>(m: &mut Model, a: [Point; N], b: [Point; N], color: Paint) {
    for i in 0..N {
        let j = (i + 1) % N;
        m.quad([a[i], a[j], b[j], b[i]], color);
    }
}

fn cap<const N: usize>(m: &mut Model, p: [Point; N], paint: Paint) {
    // All rings are planar and even-sided. Span them with pairs of edges.
    for i in 0..N / 2 - 1 {
        m.quad([p[i], p[i + 1], p[N - 2 - i], p[N - 1 - i]], paint);
    }
}
