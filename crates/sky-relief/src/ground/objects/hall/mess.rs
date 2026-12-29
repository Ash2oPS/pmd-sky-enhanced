//! A low table, plank seams, individual place settings and baskets.
//! The original backdrop carries no duplicate wood or dishes.
use super::{Map, Model, Paint, Rect, band, cap, ring};
use Paint::{Detail, Ink};

fn table(m: &mut Model) {
    for x in [186., 326.] {
        for y in [196., 226.] {
            let end = if x < 256. { x - 7. } else { x + 7. };
            let foot = ring::<6>([end, y, 0.], [3.8, 3.8]);
            band(m, foot, ring([x, y, 11.], [3., 3.]), Ink(148));
        }
    }
    for i in 0..4 {
        let start = 193. + i as f32 * 8.5;
        let end = start + 8.5;
        let l = 182. + (i % 2) as f32;
        let r = 330. - (i % 3) as f32;
        let rim = |s: f32, z| {
            [
                [l + s, start + s, z],
                [r - s, start + s, z],
                [r - s, end - s, z],
                [l + s, end - s, z],
            ]
        };
        let bottom = rim(0., 8.);
        let bevel = rim(0., 12.);
        let top = rim(0.65, 13.);
        band(m, bottom, bevel, Ink(148));
        band(m, bevel, top, Ink(152));
        // Sample only the unoccupied planks between two painted dishes.
        // Reversing the ends keeps the knots from lining up across rows.
        for k in 0..3 {
            let left = top[0][0] + (top[1][0] - top[0][0]) * k as f32 / 3.;
            let right = top[0][0] + (top[1][0] - top[0][0]) * (k + 1) as f32 / 3.;
            let [u, v] = if (k + i) % 2 == 0 {
                [197., 244.]
            } else {
                [314., 268.]
            };
            let uv = [[u, 197.], [v, 197.], [v, 207.], [u, 207.]];
            m.quad(
                [
                    [left, top[0][1], 13.],
                    [right, top[0][1], 13.],
                    [right, top[2][1], 13.],
                    [left, top[2][1], 13.],
                ],
                Paint::Cutout(uv),
            );
        }
        // Pegs and short grain marks at the ends of the boards.
        for x in [l + 2., r - 7.] {
            m.quad(
                [
                    [x, start + 3., 13.1],
                    [x + 5., start + 3., 13.1],
                    [x + 5., start + 4., 13.1],
                    [x, start + 4., 13.1],
                ],
                Ink(149),
            );
        }
    }
}

fn dish(m: &mut Model, x: f32, y: f32, r: f32) {
    let edge = ring::<8>([x, y, 15.2], [r, r]);
    let inside = ring::<8>([x, y, 14.2], [r - 1.35, r - 1.35]);
    cap(
        m,
        ring::<8>([x + 0.7, y + 0.8, 13.1], [r + 0.3, r]),
        Detail(149),
    );
    band(m, ring([x, y, 13.], [r - 1., r - 1.]), edge, Ink(151));
    band(m, edge, inside, Ink(156));
    cap(m, inside, Detail(157));
}

fn basket(m: &mut Model, x: f32, y: f32) {
    let hoop = |z, r| ring::<8>([x, y, z], [r, r]);
    let base = hoop(0., 5.8);
    let seam = hoop(4., 7.1);
    let rim = hoop(8., 7.6);
    band(m, base, seam, Ink(135));
    let stripe = hoop(5.5, 7.3);
    band(m, seam, stripe, Detail(142));
    band(m, stripe, rim, Ink(136));
    band(m, rim, hoop(8., 6.4), Detail(142));
    // The four fruit colours and highlights come from the basket bank.
    for (dx, dy, z, body, light) in [
        (-3., -1., 10., 131, 137),
        (2.8, -1., 10., 134, 138),
        (-0.5, 2.4, 10., 140, 142),
        (0., -0.8, 14., 142, 143),
    ] {
        let center = [x + dx, y + dy, z];
        let upper = [center[0] - 0.45, center[1], z + 2.75];
        let edge = ring::<5>(center, [3.45, 3.45]);
        let head = ring::<5>(upper, [2., 2.]);
        band(m, edge, head, Detail(body));
        m.tri([head[0], head[1], head[2]], Detail(light));
        m.quad([head[0], head[2], head[3], head[4]], Ink(body));
    }
}

pub(super) fn build(m: &mut Model, map: &Map<'_>) -> &'static [Rect] {
    if !matches!(map.id, 209 | 210) || ![188, 256, 320].iter().all(|&x| map.front(x, 205) >> 4 == 9)
    {
        return &[];
    }
    table(m);
    for x in [196., 220., 244., 268., 292., 316.] {
        dish(m, x, 198., 5.8);
        dish(m, x, 221., 5.8);
    }
    for x in [188., 256., 324.] {
        dish(m, x, 209.5, if x == 256. { 7.3 } else { 5.8 });
    }
    for [x, y] in [
        [112., 169.],
        [104., 176.],
        [128., 176.],
        [120., 184.],
        [160., 184.],
        [152., 192.],
        [128., 208.],
        [120., 216.],
    ] {
        basket(m, x, y);
    }
    &[
        [172, 184, 336, 232],
        [96, 144, 136, 184],
        [144, 160, 168, 192],
        [112, 184, 136, 216],
    ]
}
