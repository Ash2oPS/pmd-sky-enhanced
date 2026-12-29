//! The masonry stays continuous behind the joinery. The painted edges of
//! the uprights are fixed to the wall, their centres stand proud of it.
//! Read only the backing here: no vines or ladders on the support texture.
use super::{Map, Model, Paint, Uv, upright, wall};
use Paint::{Detail, Ink};
use std::f32::consts::PI;

fn moulding(m: &mut Model, map: &Map<'_>, bounds: [f32; 4], depth: f32, vertical: bool) {
    let [l, t, r, b] = bounds;
    let sections = if vertical {
        [0., 0.22, 0.70, 1.]
    } else {
        [0., 0.17, 0.79, 1.]
    };
    let stand = [0.35, depth, depth * 0.92, 0.35];
    for i in 0..3 {
        let corner = |j: usize, end: bool| {
            let at = sections[j];
            let uv = if vertical {
                [l + (r - l) * at, if end { b } else { t }]
            } else {
                [if end { r } else { l }, t + (b - t) * at]
            };
            let z = wall(map, uv)[2] + stand[j];
            (upright(uv, z), uv)
        };
        let face = [
            corner(i, false),
            corner(i + 1, false),
            corner(i + 1, true),
            corner(i, true),
        ];
        m.quad(face.map(|p| p.0), Paint::Backing(face.map(|p| p.1)));
    }
}

fn notices(m: &mut Model, map: &Map<'_>, x: f32, left: bool) {
    let w = if left { 25. } else { 31. };
    let frame = |u: f32, v: f32| {
        let uv = [x + u, v];
        upright(uv, wall(map, uv)[2] + 7.5)
    };
    let uv = [[x - w, 151.], [x + w, 151.], [x + w, 182.], [x - w, 182.]];
    let q = uv.map(|[u, v]| frame(u - x, v));
    let dark = if left { 211 } else { 18 };
    super::joinery::plank(m, q, 4., Paint::Backing(uv), [dark, dark]);
    // The top rail and pins sit above the sheets, with exposed edges.
    moulding(m, map, [x - w - 1., 143., x + w + 1., 153.], 11., false);
    for side in [-1., 1.] {
        let at = x + side * (w - 3.);
        moulding(m, map, [at - 3.5, 151., at + 3.5, 184.], 12., true);
    }
}

pub(super) fn build(m: &mut Model, map: &Map<'_>) {
    match map.id {
        201 => {
            for x in [166., 242.] {
                moulding(m, map, [x - 4., 36., x + 4., 131.], 6., true);
            }
        }
        202 => {
            for x in [203., 300., 396., 493.] {
                moulding(m, map, [x - 6., 105., x + 6., 187.], 9., true);
            }
            for x in [252., 444.] {
                moulding(m, map, [x - 43., 124., x + 43., 139.], 6., false);
                notices(m, map, x, x < 348.);
            }
        }
        203..=206 => {
            for x in [180., 276., 372., 468.] {
                moulding(m, map, [x - 6., 102., x + 6., 177.], 6., true);
            }
            for x in [228., 420.] {
                moulding(m, map, [x - 42., 116., x + 42., 128.], 4., false);
            }
        }
        209 | 210 => {
            for x in [156., 252., 348.] {
                moulding(m, map, [x - 6., 77., x + 6., 153.], 6., true);
            }
        }
        _ => {}
    }
}

// One voussoir with a narrow chamfer, projected from the painted arc.
// Its front and reveal use the same local palette as the doorway.
fn block(m: &mut Model, uv: [Uv; 4], color: u8, frame: u8, inset: f32) {
    let center = uv
        .iter()
        .fold([0., 0.], |[x, y], v| [x + v[0] * 0.25, y + v[1] * 0.25]);
    let at = |[x, y]: Uv, d: f32| upright([x, y], (184. - y) * 1.23 + d);
    let front = uv.map(|[x, y]| {
        at(
            [x * 0.81 + center[0] * 0.19, y * 0.81 + center[1] * 0.19],
            7. + inset,
        )
    });
    let lip = uv.map(|v| at(v, 5.4 + inset));
    let inner = lip.map(|[x, y, z]| [x, y - 4., z]);
    m.quad(front, Detail(color));
    for i in 0..4 {
        let j = (i + 1) % 4;
        m.quad([front[i], front[j], lip[j], lip[i]], Ink(frame));
        m.quad(
            [inner[i], inner[j], lip[j], lip[i]],
            Ink(if i == 1 { frame } else { 146 }),
        );
    }
}

pub(super) fn door(m: &mut Model, map: &Map<'_>) {
    // The same recess can be occupied by a closed door or left open.
    // The sky in the opening and the path are always the lower painting.
    if map.front(420, 165) != 0 {
        let point = |u: f32, v: f32| upright([u, v], (184. - v) * 1.15 + 1.);
        for i in 0..4 {
            let x = 403. + 8.5 * i as f32;
            let uv = [[x, 149.], [x + 8.5, 149.], [x + 8.5, 184.], [x, 184.]];
            m.quad(uv.map(|[u, v]| point(u, v)), Paint::Cutout(uv));
        }
    } else {
        for side in [-1., 1.] {
            let inside = |u: f32, v: f32, h: f32| upright([420. + u * side, v], h);
            m.quad(
                [
                    inside(18., 156., 38.),
                    inside(7.5, 150., 35.),
                    inside(7.5, 170., 13.),
                    inside(18., 182., 3.),
                ],
                Ink(149),
            );
            m.quad(
                [
                    inside(16., 155., 39.),
                    inside(14., 155., 38.),
                    inside(14., 176., 8.),
                    inside(16., 180., 6.),
                ],
                Ink(147),
            );
        }
    }
    for side in [-1., 1.] {
        let x = 420. + side * 17.;
        for (i, (a, b)) in [(164., 176.), (176., 184.)].into_iter().enumerate() {
            let uv = [[x, a], [x + 11. * side, a], [x + 11. * side, b], [x, b]];
            block(
                m,
                uv,
                if i == 0 { 158 } else { 154 },
                if i == 0 { 156 } else { 151 },
                0.,
            );
        }
    }
    let arch = |i: usize, outer: bool| {
        let (s, c) = (PI * i as f32 / 9.).sin_cos();
        let [w, h] = if outer { [28., 25.] } else { [17., 14.] };
        [420. + c * w, 164. - s * h]
    };
    for i in 0..9 {
        let uv = [
            arch(i, false),
            arch(i, true),
            arch(i + 1, true),
            arch(i + 1, false),
        ];
        let (face, side) = if i % 2 == 1 { (155, 154) } else { (158, 156) };
        block(m, uv, face, side, if i == 4 { 1.8 } else { 0. });
    }
}
