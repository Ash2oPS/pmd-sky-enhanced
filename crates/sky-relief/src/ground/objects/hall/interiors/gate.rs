//! Two metal leaves. Each bar has a dark return, bevel and narrow highlight.
//! Hinges stay on the jambs when the middle of the opening is clear.
use super::{Model, Paint, Rect, Uv, upright};

pub(super) fn build(m: &mut Model, open: bool) -> &'static [Rect] {
    for right in [false, true] {
        let local = |[x, y]: Uv| [if right { 504. - x } else { x }, y];
        let half = if open { 1.65 } else { 2.8 };
        let bars = if open {
            [
                [208., 135., 165.],
                [214., 124., 157.],
                [220., 120., 149.],
                [225., 117., 141.],
            ]
        } else {
            [
                [209., 140., 165.],
                [224., 117., 165.],
                [236., 114., 165.],
                [249., 114., 165.],
            ]
        };
        for [x, top, bottom] in bars {
            rail(m, &[[x, top], [x, bottom]].map(local), half, 0.);
        }
        let arch = if open {
            [
                [208., 135.],
                [209., 130.],
                [211., 126.],
                [216., 122.],
                [221., 119.],
                [225., 117.],
            ]
        } else {
            [
                [209., 140.],
                [211., 131.],
                [217., 122.],
                [226., 116.],
                [237., 113.],
                [249., 114.],
            ]
        };
        rail(m, &arch.map(local), half, 2.);
        let spans = if open {
            [[[208., 145.], [225., 126.]], [[208., 165.], [225., 141.]]]
        } else {
            [[[209., 145.], [249., 145.]], [[209., 165.], [249., 165.]]]
        };
        for span in spans {
            rail(m, &span.map(local), half, 3.);
        }
    }
    &[[204, 108, 300, 168]]
}

fn rail(m: &mut Model, path: &[Uv], half: f32, offset: f32) {
    // At a bend both adjoining segments share the same cross section.
    let section = |i: usize| {
        let [x, y] = path[i];
        let a = path[i.saturating_sub(1)];
        let b = path[(i + 1).min(path.len() - 1)];
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let scale = half / dx.hypot(dy);
        let z = (168. - y) * 1.16 + offset;
        let edge = |t: f32, h| upright([x - t * dy * scale, y + t * dx * scale], z + h);
        [
            edge(-1., -2.),
            edge(-0.74, 0.),
            edge(-0.28, 1.),
            edge(0.13, 1.3),
            edge(0.76, 0.),
            edge(1., -2.),
        ]
    };
    let mut a = section(0);
    for j in 1..path.len() {
        let b = section(j);
        for (i, pigment) in [18, 23, 29, 25, 19].into_iter().enumerate() {
            m.quad([a[i], a[i + 1], b[i + 1], b[i]], Paint::Detail(pigment));
        }
        a = b;
    }
}
