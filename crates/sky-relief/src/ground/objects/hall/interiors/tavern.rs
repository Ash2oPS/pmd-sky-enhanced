//! Round tables, crockery, casks, notice boards and the two counters.
use super::{
    Map, Model, Paint, Rect, Uv, band, cap, recognised, rect, relief, ring, upright, wood,
};
use Paint::{Cutout, Detail, Ink, Texture};

const PARTS: &[Rect] = &[
    [192, 188, 240, 236],
    [456, 188, 504, 236],
    [240, 236, 288, 284],
    [408, 236, 456, 284],
    [152, 152, 192, 232],
    [148, 168, 152, 232],
    [504, 152, 544, 224],
    [544, 168, 548, 224],
    [496, 224, 544, 264],
    [496, 264, 536, 284],
    [484, 272, 512, 300],
    [196, 120, 232, 164],
    [272, 120, 308, 164],
    [232, 148, 272, 164],
    [384, 144, 504, 164],
    [400, 140, 408, 144],
    [480, 140, 492, 144],
];

pub(super) fn floor(map: &Map<'_>, x: i32, y: i32) -> Option<u8> {
    let counter = (152..176).contains(&y) && ((192..312).contains(&x) || (384..504).contains(&x));
    let d = x.min(695 - x);
    let shadow = matches!(map.back(x,y),145..=151 | 157 | 161..=165)
        && ((148..192).contains(&d) && (164..232).contains(&y)
            || (496..544).contains(&x) && (224..284).contains(&y) && x * 3 + y * 4 <= 2685);
    let table = matches!(map.back(x,y),145..=157 | 161..=166)
        && ((192..240).contains(&d) && (188..234).contains(&y)
            || (240..288).contains(&d) && (236..284).contains(&y));
    if !counter && !table && !shadow && (map.back(x, y) != 161 || map.front(x, y) == 0) {
        return None;
    }
    if !recognised(map) {
        return None;
    }
    // Both tables overlap the same pool of light. Its opposite half
    // is clear on each affected scanline, and has the same plank joints.
    if table {
        let opposite = if y < 236 {
            (476 - d).max(240)
        } else {
            (476 - d).min(239)
        };
        let lit = map.back(opposite, y);
        if (152..=156).contains(&lit) {
            return Some(lit);
        }
    }
    // Continue the eight-pixel floorboards outside the painted shadows.
    Some(map.back(315 + x % 9, 192 + y % 8))
}

pub(super) fn build(m: &mut Model) -> &'static [Rect] {
    for (x, y, served) in [
        (215.5, 205.5, true),
        (480.5, 206.5, false),
        (264.5, 254.5, false),
        (431.5, 254.5, true),
    ] {
        wood::table(m, [x, y], false, !served);
        if served {
            let [u, v, z] = upright([x, y], 19.);
            // Plate and beaker belong to the top, even as the lens moves.
            let dish = ring::<8>([u - 7., v + 2., z + 1.6], [5., 3.8]);
            band(m, ring([u - 7., v + 2., z], [4., 3.]), dish, Ink(88));
            let small = ring([u - 7., v + 2., z + 1.6], [3.3, 2.1]);
            band(m, dish, small, Detail(91));
            cap(m, small, Detail(88));
            let rim = ring::<8>([u + 9., v - 1., z + 7.5], [4., 3.]);
            band(m, ring([u + 9., v - 1., z], [3.3, 2.5]), rim, Ink(91));
            let inside = ring([u + 9., v - 1., z + 7.5], [2.7, 1.9]);
            band(m, rim, inside, Detail(91));
            cap(m, inside, Detail(88));
        }
    }
    for s in [1., -1.] {
        let x = |u| if s < 0. { 696. - u } else { u };
        cask(m, [x(176.), 157.], 24.);
        cask(m, [x(160.), 172.], 24.);
        easel(m, x);
    }
    for x in [216., 288.] {
        cask(m, [x, 125.], 25.);
    }
    // The bottom of the top crate is exactly level with both lower lids.
    let [x, y, z] = upright([513., 257.], 22.);
    for center in [[x, y, z], [x + 15., y - 11., z], [x + 7.5, y - 5.5, z * 2.]] {
        wood::case(
            m,
            center,
            [15., 11., z],
            [[507., 233.], [521., 223.], [535., 233.], [521., 242.]],
            13.,
        );
    }
    // Keep the leaves crossing the lower crate in their own plane.
    relief(m, &[484, 498, 504], &[272, 286, 300], |p| {
        (300. - p[1]) * 0.86 + 1.
    });
    relief(m, &[504, 512], &[280, 300], |p| (300. - p[1]) * 0.86 + 1.);
    for x in [192., 384.] {
        counter(m, x);
    }
    PARTS
}

fn cask(m: &mut Model, uv: Uv, height: f32) {
    let [x, y, _] = upright(uv, height);
    let hoop = |z, r| ring::<8>([x, y, z], [r, r * 0.77]);
    let mut last = hoop(0., 9.);
    for (h, r, shade) in [
        (0.18, 10.5, 20),
        (0.31, 11.3, 17),
        (0.66, 11.6, 21),
        (0.76, 11.3, 18),
        (0.96, 9.6, 22),
        (1., 8.4, 18),
        (1., 6.7, 23),
    ] {
        let next = hoop(h * height, r);
        if shade == 21 {
            for i in 0..8 {
                let j = (i + 1) % 8;
                let panel = [last[i], last[j], next[j], next[i]];
                let grain = panel.map(|[u, v, z]| {
                    [
                        uv[0] + (u - x) * 0.82,
                        uv[1] + ((height - z) * 0.5 + (v - y) * 0.68).min(10.5),
                    ]
                });
                m.quad(panel, Texture(grain));
            }
        } else {
            band(m, last, next, Ink(shade));
        }
        last = next;
    }
    for i in 0..3 {
        let plank = [last[i], last[i + 1], last[6 - i], last[7 - i]];
        let grain = plank.map(|[u, v, _]| [uv[0] + (u - x) * 0.89, uv[1] + (v - y) * 0.86]);
        m.quad(plank, Texture(grain));
    }
}

fn easel(m: &mut Model, x: impl Fn(f32) -> f32) {
    let uv = [[157., 196.], [173., 185.], [182., 211.5], [167., 222.5]].map(|[u, v]| [x(u), v]);
    let [a, b, c, d] = uv;
    let board = [
        upright(a, 32.),
        upright(b, 32.),
        upright(c, 4.),
        upright(d, 4.),
    ];
    let behind = board.map(|[u, v, z]| [u, v - 2., z]);
    band(m, board, behind, Ink(19));
    m.quad(board, Texture(uv));
    for (top, foot) in [(board[0], board[3]), (board[1], board[2])] {
        let tip = |u: f32| [top[0] + u, top[1], top[2]];
        let leg = |u: f32, rear| {
            if rear {
                [top[0] + u + (x(0.) - x(6.)), foot[1] - 13., 0.]
            } else {
                [foot[0] + u, foot[1] + 2., 0.]
            }
        };
        for rear in [true, false] {
            m.quad(
                [tip(-1.5), tip(1.5), leg(1.5, rear), leg(-1.5, rear)],
                Ink(18),
            );
        }
        m.quad(
            [
                leg(-1., true),
                leg(-1., false),
                leg(1., false),
                leg(1., true),
            ]
            .map(|[a, b, z]| [a, b, z + 3.]),
            Ink(20),
        );
    }
}

fn counter(m: &mut Model, x: f32) {
    let u = x - 1.;
    let v = u + 120.;
    let rim = [
        [u, 161., 16.],
        [v, 161., 16.],
        [v, 175., 16.],
        [u, 175., 16.],
    ];
    let base = rim.map(|[a, b, _]| [a, b, 0.]);
    m.quad(rim, Ink(122));
    for i in [1, 2, 3] {
        let j = (i + 1) % 4;
        let paint = if i == 2 {
            Texture([[x + 119., 163.], [x, 163.], [x, 175.], [x + 119., 175.]])
        } else {
            Ink(117)
        };
        m.quad([rim[i], rim[j], base[j], base[i]], paint);
    }
    let label = if x == 192. {
        [240, 154, 264, 161]
    } else {
        [422, 153, 477, 161]
    };
    let uv = rect(label);
    m.quad(uv.map(|p| upright(p, 16.3)), Cutout(uv));
    if x == 192. {
        for (u, pigment, body) in [
            (205., 93, 83),
            (223., 90, 94),
            (281., 205, 195),
            (299., 206, 197),
        ] {
            let [a, b, _] = upright([u, 145.], 31.);
            let glass = ring::<8>([a, b, 31.], [7., 5.]);
            let lower = ring::<8>([a, b, 18.], [7., 5.]);
            let lip = ring([a, b, 28.5], [7., 5.]);
            band(m, ring([a, b, 16.], [8.6, 6.]), lower, Ink(84));
            for i in 0..8 {
                let j = (i + 1) % 8;
                let panel = [lower[i], lower[j], lip[j], lip[i]];
                // Preserve the white specular streak on the painted glass.
                let paint = if i < 4 {
                    Texture(panel.map(|[s, t, z]| {
                        [u + (s - a) * 0.94, 145. + (t - b) * 0.6 + (28.5 - z) * 0.75]
                    }))
                } else {
                    Ink(body)
                };
                m.quad(panel, paint);
            }
            band(m, lip, glass, Detail(88));
            let inner = ring([a, b, 31.], [5.3, 3.8]);
            band(m, glass, inner, Detail(91));
            cap(m, inner, Detail(pigment));
        }
        for u in [232, 264] {
            relief(m, &[u, u + 8], &[148, 162], |p| 16.5 + (162. - p[1]) * 0.8);
        }
    } else {
        // Keep the smaller lids local. The far end of this counter is
        // outside the sampled atlas when seen from the other shop.
        let small = [[399., 153.], [404., 150.], [409., 153.], [404., 157.]];
        for row in 0..3 {
            for col in 0..3 - row {
                let center = [
                    390.5 + 5.5 * row as f32 + 11. * col as f32,
                    169.,
                    24. + row as f32 * 8.,
                ];
                wood::case(m, center, [5.5, 4., 8.], small, 4.);
            }
        }
        let lid = [[480., 147.], [488., 142.], [499., 148.], [490., 154.]];
        wood::case(m, [487., 168., 29.], [10.5, 6., 13.], lid, 6.);
    }
}
