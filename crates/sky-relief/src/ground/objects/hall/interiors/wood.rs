//! Round planked surfaces shared by the guild's neighbours.
use super::{Model, Paint, Point, Rect, Uv, cap, rect, ring, upright};
use Paint::{Detail, Ink};

// Rotated cases expose the lid and the two near sides. Reuse an unoccluded
// panel of the active painting for the boxes hidden under the stack.
pub(super) fn case(m: &mut Model, [x, y, z]: Point, [w, d, h]: Point, lid: [Uv; 4], panel: f32) {
    let top = [[x - w, y, z], [x, y - d, z], [x + w, y, z], [x, y + d, z]];
    let base = top.map(|[u, v, a]| [u, v, a - h]);
    m.quad(top, Paint::Texture(lid));
    for i in [2, 3] {
        let j = (i + 1) % 4;
        let [a, b] = [lid[i], lid[j]];
        m.quad(
            [top[i], top[j], base[j], base[i]],
            Paint::Texture([a, b, [b[0], b[1] + panel], [a[0], a[1] + panel]]),
        );
    }
}

// The near end grain is exposed. The far cap and underside are never seen.
pub(super) fn log(
    m: &mut Model,
    [x, y, z]: Point,
    [dx, dy]: Uv,
    radius: f32,
    [bark, cut]: [u8; 2],
    grain: Rect,
) {
    let len = dx.hypot(dy);
    let face = ring::<6>([0., 0., 0.], [radius, radius])
        .map(|[a, b, _]| [x - a * dy / len, y + a * dx / len, z + b]);
    let far = face.map(|[u, v, w]| [u + dx, v + dy, w]);
    for i in [0, 1, 2, 3, 5] {
        let j = (i + 1) % 6;
        let paint = match i {
            1 => Paint::Texture(rect(grain)),
            0 | 2 => Ink(bark),
            _ => Ink(bark - 2),
        };
        m.quad([face[i], face[j], far[j], far[i]], paint);
    }
    let rim = face.map(|[u, v, w]| {
        [
            0.76 * u + 0.24 * x,
            0.76 * v + 0.24 * y,
            0.76 * w + 0.24 * z,
        ]
    });
    super::band(m, face, rim, Ink(bark - 2));
    cap(m, rim, Detail(cut));
}

// Chords define plank joints and the faceted perimeter at the same time.
// Nothing painted on the tabletop (cups, plates) remains on the wood.
pub(super) fn table(m: &mut Model, pos: Uv, home: bool, mirror: bool) {
    let (h, rx, ry, leg, apron, groove, edge, plank) = if home {
        (15., 20., 15., 65, 66, 69, 71, 74)
    } else {
        (19., 21.5, 16., 82, 84, 86, 87, 89)
    };
    let [x, y, _] = upright(pos, h);
    // Three splayed feet, with the front one visible between the side legs.
    let feet = if home {
        [[-10., 9.], [10., 9.], [0., -9.]]
    } else {
        [[-17., 5.], [17., 5.], [0., 13.]]
    };
    for [dx, dy] in feet {
        let section = |s: f32, r: f32, z| {
            [[-r, -r], [r, -r], [r, r], [-r, r]].map(|[a, b]| [x + dx * s + a, y + dy * s + b, z])
        };
        let foot = section(1.05, 1.8, if home { 1.5 } else { 0. });
        let neck = section(0.94, 2.4, h - 3.);
        for i in 1..4 {
            let j = (i + 1) % 4;
            m.quad(
                [foot[i], foot[j], neck[j], neck[i]],
                Ink(if i == 2 { apron } else { leg }),
            );
        }
    }
    // Rotate the cut around the centre so neighbouring tables alternate.
    let chord = |v: f32| {
        let w = (1. - v * v).max(0.).sqrt();
        [-w, w].map(|u| {
            let q = (0.8 * u - 0.6 * v) * if mirror { -1. } else { 1. };
            [x + rx * q, y + ry * (0.6 * u + 0.8 * v), h]
        })
    };
    let mut prev = chord(-1.);
    for (v, slot) in [
        (-0.84, plank),
        (-0.54, plank),
        (-0.48, groove),
        (-0.03, plank),
        (0.03, edge),
        (0.48, plank + 1),
        (0.54, groove),
        (0.84, plank),
        (1., plank),
    ] {
        let next = chord(v);
        m.quad([prev[0], prev[1], next[1], next[0]], Detail(slot));
        let bevel = |[s, t, z]: [f32; 3]| [x + (s - x) * 1.04, y + (t - y) * 1.04, z - 1.];
        let drop = |[s, t, z]: [f32; 3]| [s, t, z - 4.];
        for i in 0..2 {
            let [a, b] = [prev[i], next[i]];
            let [u, v] = [bevel(a), bevel(b)];
            m.quad([a, b, v, u], Ink(edge));
            m.quad([u, v, drop(v), drop(u)], Ink(apron));
        }
        prev = next;
    }
}
