//! Stone counter around the shopkeeper. Keep the carved expression and
//! inscription from the painting, but leave the centre of the booth open.
use super::{Map, Model, Paint, Rect, band, cap, rect, relief, ring, upright};
use Paint::{Cutout, Detail, Ink};

fn bowl(m: &mut Model) {
    let rim = |z, r: f32| ring::<10>([224., 223., z], [r, r * 0.68]);
    let foot = rim(26., 7.);
    let body = rim(32., 12.);
    let neck = rim(42., 10.);
    let lip = rim(46., 12.);
    let hollow = rim(46., 9.);
    let liquid = rim(45., 8.5);
    band(m, foot, body, Ink(186));
    band(m, body, neck, Detail(187));
    band(m, neck, lip, Ink(185));
    band(m, lip, hollow, Detail(181));
    band(m, hollow, liquid, Ink(185));
    cap(m, liquid, Detail(188));
    for [x, y, r] in [[221., 221., 2.], [226., 225., 1.5], [229., 223., 1.]] {
        cap(m, ring::<4>([x, y, 45.3], [r, r * 0.8]), Detail(190));
    }
}

fn railing(m: &mut Model, side: f32) {
    let mut previous: Option<[f32; 2]> = None;
    for [dx, dy, height, r] in [
        [29., 205., 25., 5.6],
        [29., 222., 18., 5.7],
        [24., 232., 12., 5.6],
    ] {
        let x = 228. + side * dx;
        let section = |z, r| ring::<6>([x, dy, z], [r, r]);
        let base = section(0., r);
        let rim = section(height - 2., r);
        let top = section(height, r * 0.7);
        band(m, base, rim, Ink(180));
        band(m, rim, top, Ink(182));
        cap(m, top, Detail(183));
        if let Some([l, t]) = previous {
            let beam = |x, y| {
                [
                    [x - 2., y, 3.],
                    [x - 2., y, 11.],
                    [x + 2., y, 11.],
                    [x + 2., y, 3.],
                ]
            };
            band(m, beam(l, t), beam(x, dy), Ink(179));
        }
        previous = Some([x, dy]);
    }
}

pub(super) fn build(m: &mut Model, map: &Map<'_>) -> &'static [Rect] {
    if ![[216, 168], [228, 166], [242, 170], [228, 191], [228, 233]]
        .iter()
        .all(|&[x, y]| map.front(x, y) >> 4 == 11)
        || map.front(228, 216) != 0
    {
        return &[];
    }
    // The brow and cheeks turn separately from the rows of stones behind.
    relief(
        m,
        &[192, 201, 206, 214, 224, 232, 242, 250, 255, 264],
        &[152, 158, 164, 170, 178, 183, 187, 198, 207, 216],
        |[x, y]| {
            let cheek = (1. - ((x - 228.) / 24.).powi(2)).max(0.);
            let brow = (1. - ((y - 171.) / 17.).powi(2)).max(0.);
            (216. - y) * 1.12 + 6. + cheek * (4. + brow * 13.)
        },
    );
    bowl(m);
    for side in [-1., 1.] {
        railing(m, side);
    }
    let uv = rect([211, 226, 245, 239]);
    let face = uv.map(|p| upright(p, 1. + (239. - p[1]) * 0.85));
    super::joinery::plank(m, face, 2., Cutout(uv), [180, 179]);
    &[[192, 152, 264, 240]]
}
