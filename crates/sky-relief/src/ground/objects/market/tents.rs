//! Stitched canvas, side openings and flower finials in local tent coordinates.
//! Keep the dark entrances recessed behind the cloth, even at a camera edge.
use super::{
    AMBER, CREAM, Canopy, GOLD, INSIDE, Ink, LINING, Map, Model, OAK, ORANGE, Paint, Point, RED,
    Site, TAU, WOOD, badge,
};

const RIM: [[f32; 2]; 6] = [
    [-23., 1.],
    [23., 1.],
    [49., -23.],
    [24., -50.],
    [-24., -50.],
    [-49., -23.],
];

pub(super) fn pavilion(m: &mut Model, p: Site, style: Canopy) {
    // The entrance faces one bank of the river, not the player. A smaller
    // pavilion has its opening at the front instead of a round window.
    let small = style == Canopy::Small;
    let door = if small {
        0
    } else if p.sin < 0. {
        1
    } else {
        5
    };
    let bands = [
        (1., 0., OAK),
        (1., 4., AMBER),
        (1., 9., CREAM),
        (0.99, 11., ORANGE),
        (0.94, 15., RED),
        (0.86, 20., GOLD),
        (0.59, 33., CREAM),
        (0.50, 39., Ink(87)),
        (0.45, 43., RED),
        (0.37, 51., GOLD),
        (0.33, 56., ORANGE),
        (0.28, 62., LINING),
    ];
    let center = p.at(-4., -26., 61.);
    for (i, [x, y]) in RIM.into_iter().enumerate() {
        let [r, b] = RIM[(i + 1) % 6];
        let point = |k: usize, f: f32| {
            let (radius, z, _) = bands[k];
            let fold = if f == 0. || f == 1. { 1. } else { 0. };
            let t = radius + fold * 0.026;
            p.at(
                (x + (r - x) * f) * t - z * 0.063,
                (y + (b - y) * f + 26.) * t - 26.,
                z + fold * 1.35 * (z / 4.).min(1.),
            )
        };
        let open = i == door;
        let cuts: &[f32] = if open {
            &[0., 0.24, 0.76, 1.]
        } else if i == 0 {
            &[0., 0.12, 0.88, 1.]
        } else {
            &[0., 1.]
        };
        for (n, &[f, g]) in cuts.array_windows::<2>().enumerate() {
            let entry = open && n == 1;
            let first = if entry { 5 } else { 0 };
            let mut a = point(first, f);
            let mut b = point(first, g);
            if entry {
                // Follow every point of the cut hem so the ground cannot
                // appear through the sides, even during a sideways pan.
                let back = |[x, y, z]: Point| {
                    [
                        (x + p.x) * 0.5,
                        (y + p.y - 26. * p.scale) * 0.5,
                        z.max(0.55),
                    ]
                };
                let floor = |[x, y, _]: Point| [x, y, 0.55];
                let c = floor(point(0, f));
                let d = floor(point(0, g));
                m.quad([back(a), back(b), back(d), back(c)], INSIDE);
                m.quad([c, d, back(d), back(c)], INSIDE);
                m.quad([a, b, back(b), back(a)], OAK);
                for t in [f, g] {
                    for j in 0..first {
                        let lo = point(j, t);
                        let hi = point(j + 1, t);
                        m.quad([lo, hi, back(hi), back(lo)], LINING);
                    }
                }
                let lip = |[x, y, z]: Point| [x, y + 1.6 * p.scale, z - 3.2 * p.scale];
                m.quad([a, b, lip(b), lip(a)], GOLD);
            }
            for (k, &(_, _, paint)) in bands.iter().enumerate().skip(first + 1) {
                let c = point(k, g);
                let d = point(k, f);
                let pigment = match (i, n, k) {
                    (0, 0 | 2, 1..=4) => ORANGE,
                    (0, 1, 6) if small => super::rect(p.x - 8., p.y - 20., p.x + 8., p.y - 27.),
                    (_, _, 6) if open => RED,
                    (1 | 5, _, 6) if !small => {
                        let side = if i == 1 { 1. } else { -1. };
                        let mut uv = [[10., -23.], [22., -29.], [19., -37.], [10., -36.]]
                            .map(|[x, y]| [p.x + side * x, p.y + y]);
                        if side < 0. {
                            uv.swap(0, 1);
                            uv.swap(2, 3);
                        }
                        Paint::Texture(uv)
                    }
                    _ => paint,
                };
                m.quad([a, b, c, d], pigment);
                (a, b) = (d, c);
            }
            m.tri([a, b, center], LINING);
        }
        // Poles have short pointed tips just above their own canvas.
        let (x, y) = (x * 1.026, y + (y + 26.) * 0.026);
        p.block(
            m,
            [x - 1.6, y - 1.6, 0.],
            [x + 1.6, y + 1.6, 17.],
            [GOLD, WOOD, OAK],
        );
        p.loft::<4>(
            m,
            [x, y],
            &[[2.7, 2.7, 15.], [2.5, 2.5, 18.], [0.65, 0.65, 21.5]],
            |_, k| [ORANGE, CREAM, GOLD][k],
        );
    }
    if !small {
        // A separate wooden ring follows the tilt of the front panel.
        let center = p.at(-1.6, -2.7, 28.);
        let at = |i: usize, depth: f32| {
            let (sin, cos) = (TAU * (i % 10) as f32 / 10.).sin_cos();
            let spot = p.at(10.3 * cos - 1.6, -2.7 - 5.8 * sin + depth, 28. + 7.5 * sin);
            (spot, [p.x + 7.2 * cos, p.y - 27.6 - 5.9 * sin])
        };
        for i in 0..10 {
            let (a, u) = at(i, 0.);
            let (b, v) = at(i + 1, 0.);
            let uv = [p.x, p.y - 27.6];
            m.tri([a, b, center], Paint::Texture([u, v, uv, uv]));
            m.quad(
                [a, b, at(i + 1, -4.4).0, at(i, -4.4).0],
                if i < 5 { GOLD } else { LINING },
            );
        }
    }
    flower(m, p);
}

fn flower(m: &mut Model, p: Site) {
    // Seven folded leaves spread from the collar around three ochre spikes.
    for i in 0..7 {
        let (s, c) = (TAU * (i as f32 + 0.2) / 7.).sin_cos();
        let at = |u: f32, v: f32, z| p.at(-4. + u * c - v * s, -26. + u * s + v * c, z);
        let root = at(2., 0., 61.);
        let peak = at(11., 0., 72.);
        let tip = at(20., 0., 61.);
        for d in [-1., 1.] {
            let side = at(12., d * 7., 65.);
            m.tri([root, side, peak], Ink(if d < 0. { 165 } else { 163 }));
            m.tri([peak, side, tip], Ink(if d < 0. { 171 } else { 168 }));
            m.tri([root, side, tip], Ink(161));
        }
    }
    for i in [-1., 0., 1.] {
        let ring = |d: f32, r: f32, h| {
            [[r, 0.], [0., r], [-r, 0.], [0., -r]].map(|[a, b]| p.at(-4. + i * d + a, -26. + b, h))
        };
        let a = ring(2.4, 3.8, 66.);
        let b = ring(8.7, 4.2, 82. - i * i * 5.);
        let tip = p.at(-4. + i * 10., -26., 88. - i * i * 6.);
        for j in 0..4 {
            let k = (j + 1) % 4;
            m.quad([a[j], a[k], b[k], b[j]], Ink([166, 172, 164, 162][j]));
            m.tri([b[j], b[k], tip], Ink([174, 175, 169, 172][j]));
        }
    }
}

pub(super) fn stall(m: &mut Model, map: &Map<'_>, p: Site, style: Canopy) {
    let (width, top, axis, bottom, neck) = match style {
        Canopy::Green => (44, 80, 107., 139, 24),
        Canopy::Yellow => (31, 81, 106., 131, 31),
        _ => (47, 265, 290., 314, 24),
    };
    // The recess, raised valance and the two splayed side flaps all sit
    // behind the emblem. Only the small striped houses have a full roof.
    p.block(m, [-23., -34., 0.], [23., 1., 1.], [INSIDE, LINING, OAK]);
    let sill = if style == Canopy::Wings { 332. } else { 148. };
    m.quad(
        [
            p.at(-9., -9., 1.4),
            p.at(9., -9., 1.4),
            p.at(19., 1., 1.4),
            p.at(-19., 1., 1.4),
        ],
        super::rect(p.x - 9., sill - 5., p.x + 9., sill + 4.),
    );
    p.block(
        m,
        [-19., -35., 0.],
        [19., -31., 34.],
        [AMBER, INSIDE, LINING],
    );
    p.block(m, [-14., -12., 27.], [14., -8., 31.], [GOLD, CREAM, AMBER]);
    for s in [-1., 1.] {
        let at = |x, y, z| p.at(x * s - 0.075 * z, y, z);
        for (x, y, h) in [(23., 0., 13.), (44., -15., 18.)] {
            let x = s * x;
            p.block(
                m,
                [x - 1.6, y - 1.8, 0.],
                [x + 1.6, y + 1.8, h],
                [CREAM, WOOD, OAK],
            );
            p.loft::<4>(
                m,
                [x, y],
                &[[2.6, 2.6, h - 4.], [2.6, 2.6, h - 1.], [0.6, 0.6, h + 2.]],
                |_, k| [AMBER, CREAM, GOLD][k],
            );
        }
        let winged = style == Canopy::Wings;
        let flap = |t: f32, v: f32| {
            let x = 9. + 14. * v + t * (19. + 2. * v) - 9. * v * (1. - v) * (1. - t);
            let y = -11. + 11. * v - t * (15. - v);
            let z = 34. - 28. * v + t * 4. - 10. * t * (1. - t) + 2. * v * v;
            let drop = if winged { t * (1. - v) } else { 0. };
            at(x, y + 9. * drop, z - 7. * drop)
        };
        let behind = |[x, y, z]: Point| [x, y - 1.4, z - 3.1];
        // The crest overlaps the trim in the painting. Reconstruct the
        // stepped red chevron from its folds rather than enlarging the
        // few uncovered texels into a broken diagonal strip.
        let panel = |t: f32, stripe: f32| {
            let (lo, hi) = match style {
                Canopy::Green => (stripe, stripe + 0.13),
                Canopy::Yellow => (0.36, 0.75),
                _ => (0.25, 0.91),
            };
            [0., 0.22, lo, hi, 0.94, 1.].map(|v| flap(t, v))
        };
        let ribs: &[(f32, f32)] = if style == Canopy::Green {
            &[
                (0., 0.56),
                (0.10, 0.61),
                (0.29, 0.75),
                (0.48, 0.52),
                (0.70, 0.62),
                (0.90, 0.34),
                (1., 0.33),
            ]
        } else {
            &[(0., 0.), (0.10, 0.), (0.5, 0.), (0.90, 0.), (1., 0.)]
        };
        for &[(l, v), (r, w)] in ribs.array_windows::<2>() {
            let left = panel(l, v);
            let right = panel(r, w);
            for (k, ink) in [AMBER, CREAM, RED, CREAM, GOLD].into_iter().enumerate() {
                let [a, b, c, d] = [left[k], right[k], right[k + 1], left[k + 1]];
                let paint = if l == 0. || r == 1. {
                    GOLD
                } else if style == Canopy::Wings && k == 2 {
                    // This motif is fully exposed on both painted flaps.
                    let uv = |t: f32, dx: f32, dy: f32| {
                        [
                            p.x + s * (dx + 17. * (t - 0.1) / 0.8),
                            p.y + dy - 10. * (t - 0.1) / 0.8,
                        ]
                    };
                    Paint::Texture([
                        uv(l, 13., -21.),
                        uv(r, 13., -21.),
                        uv(r, 22., -9.),
                        uv(l, 22., -9.),
                    ])
                } else {
                    ink
                };
                m.quad([a, b, c, d], paint);
                if l == 0. {
                    m.quad([a, d, behind(d), behind(a)], AMBER);
                }
                if r == 1. {
                    m.quad([b, c, behind(c), behind(b)], LINING);
                }
            }
            let (a, b) = (left[5], right[5]);
            m.quad([a, b, behind(b), behind(a)], AMBER);
        }
        m.quad(
            [
                flap(0., 0.),
                flap(0., 1.),
                at(23., 0., 0.),
                at(23., -33., 0.),
            ],
            LINING,
        );
        m.quad(
            [
                flap(1., 0.),
                flap(1., 1.),
                at(44., -15., 0.),
                at(26., -34., 0.),
            ],
            WOOD,
        );
        let shoulder = if winged {
            at(21., -26., 26.)
        } else {
            at(26., -34., 36.)
        };
        m.quad(
            [flap(0., 0.), flap(1., 0.), shoulder, at(0., -34., 39.)],
            GOLD,
        );
        m.tri([flap(0., 0.), at(0., -10., 33.), at(0., -34., 39.)], AMBER);
    }
    let cx = p.x as i32;
    // Wings and scrolls recede on both sides. A separate chart for the
    // central dome prevents the tips from stretching with the centre.
    for (l, r) in [(-width, -neck), (-neck, neck), (neck, width)] {
        if l == r {
            continue;
        }
        let wing = l >= 0 || r <= 0;
        // The exposed corners of the two chests start at row 132. Only
        // the central garment continues past that row.
        let hem = if wing && style == Canopy::Green {
            132
        } else {
            bottom
        };
        badge(m, map, [cx + l, top, cx + r, hem], None, |u, v| {
            let x = u - p.x;
            let y = v - axis;
            let depth = if wing {
                let t = (x.abs() - neck as f32) / (width - neck) as f32;
                if style == Canopy::Green {
                    -4. + 24. * t * (1. - t)
                } else {
                    -5. - 9. * t + 8. * t * t
                }
            } else {
                let k = (1. - (x / neck as f32).powi(2)).max(0.);
                16. * k * (1. - (y / 29.).powi(2)).max(0.)
            };
            let z = 39. + (bottom as f32 - v) * 0.79 + depth;
            p.at(x - 0.075 * z, v - p.y + 0.693 * z, z)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lower_trim_does_not_duplicate_the_chest_lids_on_the_roof() {
        let render = |layers: &[[u8; 2]]| {
            let mut model = Model::default();
            let map = Map {
                id: 3,
                width: 552,
                height: 504,
                layers,
            };
            stall(&mut model, &map, Site::new(336., 154.), Canopy::Green);
            model.faces.into_iter().map(|f| f.words).collect::<Vec<_>>()
        };
        let mut layers = vec![[11, 0]; 552 * 504];
        let bare = render(&layers);
        for u in [296, 376] {
            layers[132 * 552 + u][1] = 119;
        }
        assert_eq!(render(&layers), bare);
        layers[138 * 552 + 336][1] = 159;
        assert!(render(&layers).len() > bare.len());
    }
}
