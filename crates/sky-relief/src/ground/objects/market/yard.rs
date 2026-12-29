//! Small pieces on the grass, in the same local palette as the shops.
use super::super::market_floor;
use super::{Ink, Map, Model, OAK, Paint, Site, TAU, WOOD, rect};

pub(super) fn build(m: &mut Model, map: &Map<'_>) {
    let west = map.width == 552;
    for (x, y) in market_floor::hearths(map) {
        hearth(m, x as f32, y as f32, west);
    }
    for (x, y) in market_floor::jars(map) {
        let p = Site::new(x as f32 - 0.8, y as f32 + 11.);
        // The last ring is smaller than the lip, forming an open dark mouth.
        p.loft::<7>(
            m,
            [0., 0.],
            &[
                [4.1, 3.8, 0.],
                [5.9, 5.6, 4.],
                [5.5, 5.2, 8.],
                [4., 3.9, 10.],
                [4.9, 4.7, 12.],
                [3.1, 2.9, 12.4],
                [2.7, 2.5, 10.8],
            ],
            |i, k| {
                Ink([
                    164,
                    if i < 3 { 169 } else { 166 },
                    164,
                    172,
                    if i == 1 { 175 } else { 169 },
                    162,
                    161,
                ][k])
            },
        );
    }
    if west {
        for (x, y) in [
            (116, 64),
            (132, 240),
            (28, 344),
            (76, 360),
            (364, 368),
            (204, 336),
            (276, 336),
        ] {
            stump(m, x as f32, y as f32);
        }
        for (x, y) in [(468., 276.), (476., 300.), (180., 412.)] {
            pile(m, x, y, 0.78);
        }
        rack(m);
    } else {
        for (x, y) in [(564., 68.), (292., 84.), (108., 340.)] {
            pile(m, x, y, -0.78);
        }
        // The western pile is also visible at the very edge of this map.
        pile(m, -4., 300., 0.78);
    }
}

fn hearth(m: &mut Model, x: f32, y: f32, west: bool) {
    let [base, side, top] = if west {
        [97, 101, 106]
    } else {
        [178, 183, 187]
    };
    let rim = |i: usize, r: f32, z: f32| {
        let (s, c) = (TAU * (i % 10) as f32 / 10.).sin_cos();
        [x + c * 13.8 * r, y + 1. + s * 10.8 * r, z]
    };
    let height = |i: usize| 3.5 + 0.65 * ((i + 2) % 3) as f32;
    for i in 0..10 {
        let j = i + 1;
        let bed = [
            rim(i, 0.82, 0.4),
            rim(j, 0.82, 0.4),
            [x, y + 1., 0.4],
            [x, y + 1., 0.4],
        ];
        m.quad(bed, Paint::Texture(bed.map(|[u, v, _]| [u, v - 1.])));
        let h = height(i);
        let a = rim(i, 1., 0.);
        let b = rim(j, 1., 0.);
        let c = rim(j, 0.94, h);
        let d = rim(i, 0.94, h);
        let e = rim(i, 0.68, h - 0.7);
        let f = rim(j, 0.68, h - 0.7);
        m.quad([a, b, c, d], Ink(side));
        m.quad([d, c, f, e], Ink(if i % 3 == 0 { top + 2 } else { top }));
        m.quad([e, f, rim(j, 0.68, 0.), rim(i, 0.68, 0.)], Ink(base));
        for (k, neighbor) in [(i, (i + 9) % 10), (j, j % 10)] {
            if h > height(neighbor) {
                m.quad(
                    [
                        rim(k, 0.68, 0.),
                        rim(k, 1., 0.),
                        rim(k, 0.94, h),
                        rim(k, 0.68, h - 0.7),
                    ],
                    Ink(side),
                );
            }
        }
    }
}

fn stump(m: &mut Model, x: f32, y: f32) {
    // The top ring samples only its own growth rings. Alternating roots
    // broaden at the base without projecting grass up the bark.
    let at = |i: usize| {
        let (s, c) = (TAU * (i % 10) as f32 / 10.).sin_cos();
        let k = if i.is_multiple_of(2) { 11.7 } else { 8. };
        let rim = |r, h| [x - 0.8 + c * r, y + 14. + s * r * 0.83, h];
        [rim(k, 0.), rim(6.7, 4.8), rim(6.3, 10.8)]
    };
    let uv = |[u, v, _]: [f32; 3]| [x + (u - x + 0.8) * 0.84, y + 7.5 + (v - y - 14.) * 0.84];
    for i in 0..10 {
        let [a, b, c] = at(i);
        let [d, e, f] = at(i + 1);
        m.quad([a, d, e, b], if i % 2 == 0 { OAK } else { Ink(68) });
        m.quad([b, e, f, c], if i % 2 == 0 { WOOD } else { OAK });
    }
    for i in (1..9).step_by(2) {
        let cap = [0, i, i + 1, i + 2].map(|n| at(n)[2]);
        m.quad(cap, Paint::Texture(cap.map(uv)));
    }
}

fn log(m: &mut Model, p: Site, offset: f32, z: f32, len: f32) {
    let section = |u| {
        [
            [-2.3, -1.2],
            [-2.3, 1.2],
            [-1.1, 2.6],
            [1.1, 2.6],
            [2.3, 1.2],
            [2.3, -1.2],
            [1.1, -2.6],
            [-1.1, -2.6],
        ]
        .map(|[v, h]| p.at(u, offset + v, z + h))
    };
    let a = section(-len);
    let b = section(len);
    for (i, k) in [66, 68, 71, 68, 67, 65, 66, 65].into_iter().enumerate() {
        let j = (i + 1) % 8;
        m.quad([a[i], a[j], b[j], b[i]], Ink(k));
    }
    for ends in [a, b] {
        m.quad([ends[0], ends[1], ends[2], ends[3]], Ink(79));
        m.quad([ends[0], ends[3], ends[4], ends[5]], Ink(76));
        m.quad([ends[0], ends[5], ends[6], ends[7]], Ink(73));
    }
}

fn pile(m: &mut Model, x: f32, y: f32, angle: f32) {
    let p = Site::placed(x, y, 1., angle);
    for v in [-5., 0., 5.] {
        log(m, p, v, 2.6, 7.6);
    }
}

fn rack(m: &mut Model) {
    // Square stack. The rails alternate at the crossing, leaving the
    // centre open and a light end face on every timber.
    let ground = Site::placed(431., 300., 1., TAU / 8.);
    m.quad(
        [[-12., -12.], [12., -12.], [12., 12.], [-12., 12.]].map(|[u, v]| ground.at(u, v, 0.2)),
        rect(427., 288., 437., 297.),
    );
    for i in 0..4 {
        let angle = if i % 2 == 0 { TAU / 8. } else { -TAU / 8. };
        let p = Site::placed(431., 300., 1., angle);
        for v in [-11., 11.] {
            log(m, p, v, 2.6 + 4.9 * i as f32, 18.);
        }
    }
}
