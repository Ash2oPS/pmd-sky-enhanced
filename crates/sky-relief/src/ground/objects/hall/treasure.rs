//! The chest has a hinged lid and a separate load. The three feet of each
//! fire bowl land on the grass. Only its flame needs the live alpha plane.
use super::{Map, Model, Paint, Point, Rect, band, cap, rect, ring, upright};
use Paint::{Cutout, Detail, Ink};

fn lump(m: &mut Model, [x, y, z]: Point, r: f32, [body, gloss]: [u8; 2]) {
    let edge = ring::<6>([x, y, z], [r, r * 0.91]);
    let tip = ring::<6>(
        [x - r * 0.12, y - r * 0.1, z + r * 0.76],
        [r * 0.59, r * 0.49],
    );
    for i in 0..6 {
        let j = (i + 1) % 6;
        m.quad(
            [edge[i], edge[j], tip[j], tip[i]],
            if i == 2 { Detail(gloss) } else { Ink(body) },
        );
        m.tri([edge[j], edge[i], [x, y, z - r * 0.76]], Ink(body));
    }
    cap(m, tip, Detail(body));
    if body != 179 {
        let [u, v, h] = tip[2];
        m.tri(
            [
                [u, v, h + 0.12],
                [u + 1.6, v, h + 0.12],
                [u, v - 1.6, h + 0.12],
            ],
            Detail(174),
        );
    }
}

fn chest(m: &mut Model, mirror: f32) {
    // The hinges face the rear wall, the catches turn towards the carpet.
    let at = |u: f32, v: f32, z: f32| {
        [
            204. + mirror * (95. - 0.89 * u - 0.58 * v),
            219. - 0.48 * u + 0.78 * v,
            z,
        ]
    };
    let board = |m: &mut Model,
                 l: f32,
                 r: f32,
                 back: f32,
                 front: f32,
                 base: f32,
                 top: f32,
                 color: Paint| {
        let rim = |z| {
            [
                at(l, back, z),
                at(r, back, z),
                at(r, front, z),
                at(l, front, z),
            ]
        };
        let up = rim(top);
        band(m, rim(base), up, color);
        m.quad(up, Detail(171));
    };
    board(m, -14., 14., -10., 10., 0., 12., Ink(170));
    // Metal straps and a centred catch on the exposed plank.
    for u in [-13., -9., 9., 13.] {
        let strap = [
            at(u - 0.9, 10.2, 0.),
            at(u + 0.9, 10.2, 0.),
            at(u + 0.9, 10.2, 12.),
            at(u - 0.9, 10.2, 12.),
        ];
        m.quad(strap, Detail(164));
    }
    board(m, -2.5, 2.5, 10., 11., 4., 11., Ink(162));
    board(m, -1., 1., 11., 11.3, 6., 9., Detail(170));
    let cavity = [
        at(-12., -8., 12.2),
        at(12., -8., 12.2),
        at(12., 8., 12.2),
        at(-12., 8., 12.2),
    ];
    m.quad(cavity, Ink(161));
    let lid = |u| {
        [
            at(u, -9., 12.),
            at(u, -13., 31.),
            at(u, -17., 30.),
            at(u, -19., 25.),
            at(u, -15., 16.),
            at(u, -12., 12.),
        ]
    };
    let a = lid(-14.);
    let b = lid(14.);
    band(m, a, b, Ink(164));
    cap(m, a, Ink(162));
    cap(m, b, Ink(162));
    for u in [-13., 13.] {
        band(m, lid(u - 1.), lid(u + 1.), Detail(171));
    }
    for (i, u) in [-12., -4., 4.].into_iter().enumerate() {
        m.quad(
            [
                at(u, -8.6, 13.),
                at(u + 7.6, -8.6, 13.),
                at(u + 7.6, -12.1, 29.),
                at(u, -12.1, 29.),
            ],
            Detail(if i == 1 { 170 } else { 169 }),
        );
        m.quad(
            [
                at(u, -11.7, 27.),
                at(u + 7.6, -11.7, 27.),
                at(u + 7.6, -12., 29.),
                at(u, -12., 29.),
            ],
            Ink(164),
        );
    }
    for (x, y, z, r, colors) in [
        (-8., -4., 15., 4.2, [168, 172]),
        (7., -4., 16., 5., [165, 167]),
        (-1., -3., 18., 5.6, [163, 166]),
        (9., 3., 15., 3.4, [165, 174]),
        (-8., 4., 15., 3.4, [167, 174]),
        (-2., 4., 15., 4., [166, 174]),
        (4., 4., 15., 4., [170, 173]),
    ] {
        lump(m, at(x, y, z), r, colors);
    }
}

fn brazier(m: &mut Model, x: f32, lit: bool) {
    for [dx, dy] in [[-11., 3.], [11., 3.], [0., 11.]] {
        let leg = ring::<4>([x + dx, 201. + dy, 0.], [1.55, 1.55]);
        band(m, leg, ring([x, 201., 13.], [1.8, 1.8]), Ink(178));
    }
    let hoop = |r: f32, h| ring::<10>([x, 201., h], [r, r * 0.91]);
    let foot = hoop(5., 9.);
    let body = hoop(10., 13.);
    let bowl = hoop(12.5, 18.);
    let edge = hoop(13., 20.);
    let inside = hoop(11., 20.);
    band(m, foot, body, Ink(177));
    band(m, body, bowl, Ink(180));
    band(m, bowl, edge, Ink(177));
    band(m, edge, inside, Detail(182));
    cap(m, inside, Ink(178));
    if lit {
        // This is the union of the animation frames, including the sparks
        // above the first frame and the holes between the flames.
        let u = x as i32;
        let uv = rect([u - 16, 152, u + 16, 192]);
        m.quad(
            uv.map(|p| upright(p, 21. + (192. - p[1]) * 1.1)),
            Cutout(uv),
        );
    } else {
        for [dx, dy, r] in [[-4., -2., 5.], [4., -2., 5.5], [1., 2., 4.]] {
            lump(m, [x + dx, 201. + dy, 22.], r, [179, 181]);
        }
    }
}

pub(super) fn build(m: &mut Model, map: &Map<'_>) -> &'static [Rect] {
    if !matches!(map.id, 207 | 208)
        || ![[102, 216], [105, 185], [143, 197], [262, 199], [303, 212]]
            .iter()
            .all(|&[x, y]| map.front(x, y) != 0)
        || map.front(124, 186) != 0
    {
        return &[];
    }
    for mirror in [-1., 1.] {
        chest(m, mirror);
        brazier(m, 204. + 60. * mirror, map.id == 208);
    }
    &[
        [84, 184, 128, 232],
        [280, 184, 324, 232],
        [128, 152, 160, 212],
        [248, 152, 280, 212],
    ]
}
