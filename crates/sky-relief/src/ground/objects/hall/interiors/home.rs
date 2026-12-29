//! A masonry oven and a well carry the room's own brickwork and water.
//! The table stands on the carpet. Neither the carpet nor the entrance
//! marker should move with a leg, a cushion or the chimney.
use super::{
    Map, Model, Paint, Rect, Uv, band, cap, recognised, rect, relief, ring, upright, wood,
};
use Paint::{Cutout, Detail, Ink, Texture};

const PARTS: &[Rect] = &[
    [148, 136, 164, 160],
    [164, 144, 168, 156],
    [220, 124, 236, 144],
    [240, 124, 268, 148],
    [276, 80, 348, 168],
    [152, 152, 204, 256],
    [232, 168, 336, 240],
    [336, 240, 376, 276],
];

pub(super) fn floor(map: &Map<'_>, x: i32, y: i32) -> Option<u8> {
    if map.back(x, y) != 1 || map.front(x, y) == 0 || !recognised(map) {
        return None;
    }
    // These are reserved black tiles behind the oven and floor props.
    // The muted wall above the sill has no floorboard seam.
    Some(if y < 132 {
        map.back(301, y.min(119))
    } else {
        map.back(212 + x % 5, y)
    })
}

pub(super) fn build(m: &mut Model) -> &'static [Rect] {
    // The right string of fruit is beside, not part of, the chimney.
    relief(m, &[276, 292], &[100, 120], |p| (132. - p[1]) * 1.15 + 8.);
    relief(m, &[276, 288], &[120, 124], |p| (132. - p[1]) * 1.15 + 8.);
    masonry(
        m,
        &[
            ([310., 145.], [39., 25.], 1.),
            ([310., 142.], [34., 20.], 7.),
            ([311., 141.], [28., 18.], 10.),
            ([312., 134.], [24., 15.], 22.),
            ([315., 124.], [15., 10.], 31.),
            ([323., 92.], [14., 11.], 73.),
            ([323., 92.], [7., 5.], 73.),
        ],
        Some(Detail(129)),
    );
    for [u, v] in [[156., 145.], [228., 132.]] {
        let [x, y, _] = upright([u, v], 14.);
        let at = |z, r| ring::<8>([x, y, z], [r, r * 0.77]);
        let mut last = at(0., 5.);
        for (z, r, shade) in [
            (5., 7.5, 149),
            (10., 5.5, 154),
            (13., 5.8, 149),
            (14., 4.7, 156),
        ] {
            let next = at(z, r);
            band(m, last, next, Ink(shade));
            last = next;
        }
        cap(m, last, Ink(145));
    }
    for (x, y) in [(181, 166), (177, 202), (173, 238)] {
        let curve = |[u, v]: Uv| {
            let dx = (u - x as f32) / 21.;
            let dy = (v - y as f32) / 15.;
            1.5 + 11. * (1. - dx * dx - dy * dy).max(0.)
        };
        // The small jar overlaps the first bounding box by five texels.
        let t = if x == 181 { 157 } else { y - 14 };
        if x == 181 {
            relief(m, &[166, 170, 181, 192, 202], &[152, t], curve);
        }
        relief(
            m,
            &[x - 21, x - 11, x, x + 11, x + 21],
            &[t, y - 6, y + 6, y + 15],
            curve,
        );
    }
    for [x, z] in [
        [246., 3.],
        [252., 3.],
        [258., 3.],
        [264., 3.],
        [249., 8.],
        [255., 8.],
        [261., 8.],
    ] {
        wood::log(
            m,
            [x, 147., z],
            [0., -16.],
            2.95,
            [149, 156],
            [251, 129, 255, 140],
        );
    }
    // Leave the original tufted edge intact around the removed painting.
    for area in [
        [232, 168, 336, 184],
        [232, 184, 264, 226],
        [312, 184, 336, 226],
        [232, 226, 336, 240],
    ] {
        let uv = rect(area);
        m.quad(uv.map(|p| upright(p, 1.5)), Cutout(uv));
    }
    m.quad(
        rect([264, 184, 312, 226]).map(|p| upright(p, 1.5)),
        Detail(60),
    );
    cap(
        m,
        ring::<12>(upright([288., 211.], 1.8), [19., 11.5]),
        Detail(57),
    );
    wood::table(m, [288., 200.], true, true);
    masonry(
        m,
        &[
            ([357., 259.], [18., 16.], 1.),
            ([357., 256.], [17., 15.], 7.),
            ([357., 256.], [12., 11.], 10.),
            ([357., 257.], [10., 9.], 7.),
        ],
        None,
    );
    PARTS
}

// Design the rings in the native painting. A shared point has both one
// position in the room and one sample in the live animation atlas.
fn masonry(m: &mut Model, layers: &[(Uv, Uv, f32)], center: Option<Paint>) {
    let course = |(center, radii, z): (Uv, Uv, f32)| {
        let uv = ring::<12>([center[0], center[1], 0.], radii).map(|[u, v, _]| [u, v]);
        (uv, uv.map(|p| upright(p, z)))
    };
    let (mut prev, mut a) = course(layers[0]);
    for &layer in &layers[1..] {
        let (next, b) = course(layer);
        for i in 0..a.len() {
            let j = (i + 1) % a.len();
            m.quad(
                [a[i], a[j], b[j], b[i]],
                Cutout([prev[i], prev[j], next[j], next[i]]),
            );
        }
        a = b;
        prev = next;
    }
    if let Some(paint) = center {
        cap(m, a, paint);
    } else {
        for i in 0..5 {
            let ids = [i, i + 1, 10 - i, 11 - i];
            m.quad(ids.map(|j| a[j]), Texture(ids.map(|j| prev[j])));
        }
    }
}
