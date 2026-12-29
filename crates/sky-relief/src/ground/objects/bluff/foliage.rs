//! Separate woody branches, overlapping crowns and live flower beds.
use super::{Paint, Point, Scene, project};
use core::f32::consts::TAU;

pub(super) fn tree(s: &mut Scene<'_, '_>, x: f32, y: f32) {
    // The trunk must remain visible below the lower course of leaves.
    s.pole([x, y, 0.], [x - 1.6, y - 1., 23.], 5., 4.1, 7, 97);
    s.pole([x - 1.6, y - 1., 22.], [x + 1., y, 45.], 4.3, 2.1, 7, 101);
    s.pole(
        [x - 2., y + 4., 1.],
        [x - 3., y + 2., 19.],
        1.6,
        1.1,
        4,
        106,
    );
    // Cover the distant side of the crown behind the forked branches.
    // Leaving this row out exposes a stripe of sky through the trunk.
    for dx in [-16., 0., 16.] {
        s.rock(
            [x + dx - 2., y - 7., 17.],
            [13., 9., 23.],
            [98, 99, 100, 102],
        );
    }
    for [dx, dy] in [[-10., 1.], [-5., 6.], [3., 8.], [9., 3.], [4., -6.]] {
        s.pole([x + dx, y + dy, 0.], [x - 0.7, y, 11.], 1.2, 3.8, 5, 101);
        s.pole(
            [x + dx * 0.8, y + dy * 0.83, 1.],
            [x - 0.5, y + 0.9, 10.],
            0.7,
            1.,
            4,
            106,
        );
    }
    for [dx, dy, z] in [
        [-19., 0., 34.],
        [-12., -7., 45.],
        [22., -1., 36.],
        [12., 6., 39.],
    ] {
        let fork = [x + dx * 0.64, y + dy * 0.9, 28.];
        s.pole([x - 1., y, 19.], fork, 3.2, 2.7, 6, 101);
        s.pole(fork, [x + dx, y + dy, z], 2.7, 1.4, 6, 106);
    }
    // Each mass samples a nearby patch of the crown. A sample from
    // the opposite side would leave the atlas during a fast pan.
    for ([u, v, z, r], [a, b]) in [
        ([-27., -5., 32., 12.], [331., 114.]),
        ([25., -7., 34., 12.], [383., 106.]),
        ([-13., -11., 41., 16.], [337., 108.]),
        ([9., -10., 44., 18.], [371., 103.]),
        ([-23., 4., 29., 11.], [337., 108.]),
        ([26., 4., 28., 10.], [386., 117.]),
        ([-13., 7., 31., 11.], [343., 128.]),
        ([13., 5., 35., 12.], [373., 130.]),
        ([0., 6., 28., 12.], [363., 130.]),
        ([-21., -4., 47., 11.], [342., 104.]),
        ([20., -3., 46., 10.], [375., 101.]),
        ([-8., -3., 52., 13.], [353., 101.]),
        ([7., -4., 54., 12.], [368., 100.]),
        ([-3., -4., 62., 9.], [355., 100.]),
        ([-30., 3., 41., 6.], [331., 114.]),
        ([31., -4., 43., 7.], [386., 117.]),
    ] {
        let sample = [(a + x - 360.).min(496.), b + y - 149.];
        tuft(s, [x + u - 0.08 * z, y + v, z], r, sample);
    }
}

fn tuft(s: &mut Scene<'_, '_>, [x, y, z]: Point, r: f32, [u, v]: [f32; 2]) {
    // Keep the leafy highlights clear of sky, earth and trunk texels.
    let rim = |i: usize| {
        let (sn, cs) = (TAU * (i % 7) as f32 / 7. + x * 0.7).sin_cos();
        let k = r * (1. + 0.10 * (cs * 5. + y).sin());
        let dx = cs * k;
        let dy = sn * k * 0.77;
        let p = [x + dx, y + dy, z + 1.4 * sn];
        let q = [x + dx * 0.76, y + dy * 0.68, z + r * (0.62 + cs * 0.12)];
        let uv = [u + cs * 6., v + sn * 4.8];
        (p, q, uv)
    };
    let mut a = rim(0);
    for i in 1..=7 {
        let b = rim(i);
        let shade = if (a.0[1] + b.0[1]) * 0.5 > y { 99 } else { 98 };
        s.face(
            [a.0, b.0, [x, y, z - r * 0.46], [x, y, z - r * 0.46]],
            Paint::Leaf(shade),
        );
        let low = |[x, y]: [f32; 2]| [x, y + 3.];
        s.face(
            [a.0, b.0, b.1, a.1],
            Paint::Texture([low(a.2), low(b.2), b.2, a.2]),
        );
        let tip = [x - 0.19 * r, y - 0.12 * r, z + r * 0.91];
        s.face(
            [a.1, b.1, tip, tip],
            Paint::Texture([a.2, b.2, [u, v], [u, v]]),
        );
        a = b;
    }
}

impl Scene<'_, '_> {
    // Keep the complete moving ink of all four frames on the same facets.
    // The corners tuck into the path. Only the raised petals and leaves
    // need a second surface above the original animation.
    pub(super) fn bloom(&mut self, x: f32, y: f32, w: f32) {
        let at = |i, j| {
            let a = i as f32 * 0.25;
            let b = j as f32 / 3.;
            let uv = [x + a * w, y + b * 16.];
            let h = if i == 0 || j == 0 || i == 4 || j == 3 {
                if (i == 0 || i == 4) && (j == 0 || j == 3) {
                    -4.
                } else {
                    -1.
                }
            } else if j == 1 && i != 2 {
                8.6
            } else {
                5.
            };
            (project(uv, h), uv)
        };
        for j in 0..3 {
            for i in 0..4 {
                let v = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                self.face(v.map(|q| q.0), Paint::Cutout(v.map(|q| q.1)));
            }
        }
    }
}
