//! Timber sections use the active palette. Foot rings remain on the floor,
//! even when the post leans towards the roof.
use super::{Model, Paint, Point, Uv, lift, rect};

pub(super) const GOLD: [u8; 4] = [161, 163, 169, 172];

pub(super) fn beam(m: &mut Model, a: Point, b: Point, width: f32, wood: [u8; 4]) {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let run = dx.hypot(dy);
    let cross = run > (b[2] - a[2]).abs();
    let ring = |[x, y, z]: Point| {
        let r = width * 0.5;
        [[-r, -r], [r, -r], [r, r], [-r, r]].map(|[u, v]| {
            if cross {
                [x - dy * u / run, y + dx * u / run, z + v]
            } else {
                [x + u, y + v, z]
            }
        })
    };
    let (a, b) = (ring(a), ring(b));
    for (i, k) in (if cross { [0, 1, 3, 2] } else { [0, 1, 2, 3] })
        .into_iter()
        .enumerate()
    {
        let j = (i + 1) % 4;
        m.quad([a[i], a[j], b[j], b[i]], Paint::Ink(wood[k]));
    }
    if cross {
        m.quad(a, Paint::Ink(wood[1]));
    }
    m.quad(b, Paint::Detail(wood[3]));
}

// Exposed end grain and dark underside meet the painted face along the
// same outline. A triangular arrowhead repeats its final corner.
pub(super) fn board(m: &mut Model, uv: [Uv; 4], face: [Point; 4], recess: Point, wood: [u8; 4]) {
    let back = face.map(|p| core::array::from_fn(|i| p[i] + recess[i]));
    for i in 0..4 {
        let j = (i + 1) % 4;
        if face[i] != face[j] {
            m.quad(
                [face[i], face[j], back[j], back[i]],
                Paint::Ink(wood[[2, 1, 0, 1][i]]),
            );
        }
    }
    m.quad(face, Paint::Cutout(uv));
}

// Both painted signs have the same silhouette. The landing mirrors the
// woodwork, with its own lettering, palette and brush at the foot.
pub(in super::super) fn arrows(m: &mut Model, landing: bool) {
    let wood = if landing { [18, 19, 25, 28] } else { GOLD };
    let chart = |[x, y]: Uv| {
        if landing {
            [440. - x, y + 152.]
        } else {
            [x, y]
        }
    };
    let foot = chart([139.5, 149.]);
    let post = |z: f32| lift([foot[0], foot[1] - z * 0.79], z);
    beam(m, post(0.), post(67.), 5.7, wood);
    let foot = post(0.);
    let ring = |p: Point, r: f32| -> [Point; 6] {
        core::array::from_fn(|i| {
            let (s, c) = (i as f32 * core::f32::consts::TAU / 6.).sin_cos();
            [p[0] + r * c, p[1] + r * s, p[2]]
        })
    };
    let base = ring(foot, 5.);
    let collar = ring(post(6.), 3.8);
    for i in 0..6 {
        let j = (i + 1) % 6;
        m.quad(
            [base[i], base[j], collar[j], collar[i]],
            Paint::Ink(wood[i % 3]),
        );
    }
    let mut plank = |uv: [Uv; 4], offset: f32, yaw: f32| {
        let face = uv.map(|q| {
            lift(
                chart(q),
                (149. - q[1]) * 1.26 + offset + (q[0] - 140.) * yaw,
            )
        });
        board(m, uv.map(chart), face, [0., -3.5, 0.], wood);
    };
    plank(
        [[113., 116.5], [154.5, 116.5], [157.5, 126.], [117.5, 130.5]],
        4.6,
        -0.10,
    );
    plank(
        [[133., 106.5], [149.5, 99.5], [149.5, 112.], [133., 117.]],
        8.5,
        0.17,
    );
    plank(
        [[125., 112.5], [133.5, 101.5], [134., 122.], [134., 122.]],
        8.7,
        0.17,
    );
    plank(
        [[126.5, 135.5], [148., 128.5], [148., 138.5], [125.5, 146.5]],
        7.,
        -0.18,
    );
    plank(
        [
            [147.5, 127.5],
            [157.5, 134.],
            [148.5, 144.5],
            [148.5, 144.5],
        ],
        7.2,
        -0.18,
    );
}

pub(super) fn fence(m: &mut Model) {
    let wood = [178, 181, 187, 189];
    beam(m, [16., 233., 8.], [64., 233., 11.], 3., wood);
    beam(m, [16., 233., 2.], [62., 233., 3.], 2.7, wood);
    for (x, y, top, dx) in [
        (23.5, 237., 218., 0.),
        (36., 236., 216., -1.5),
        (44.5, 237., 218., 1.5),
        (55., 237., 218., 1.),
    ] {
        beam(
            m,
            [x, y, 0.],
            lift([x + dx, top + 1.], (y - top) * 1.25),
            4.5,
            wood,
        );
    }
}

pub(super) fn shortcut(m: &mut Model) {
    let a = lift([172., 230.], 0.);
    let b = lift([172., 208.], 28.);
    beam(m, a, b, 4., GOLD);
    let uv = rect(162., 212., 183., 224.);
    board(
        m,
        uv,
        uv.map(|p| lift(p, (230. - p[1]) * 1.25 + 3.5)),
        [0., -2.5, 0.],
        GOLD,
    );
}
