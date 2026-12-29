//! Fire, water and the openings keep their live texels. The individual
//! logs, pots, bones, stone piles and torch holders have separate supports.
use super::super::wall;
use super::{Map, Model, Paint, Rect, band, cap, relief, ring, upright, wood};
use Paint::{Detail, Ink};

// Include the entire swept flame of every animation, even the sparks
// which are transparent when the room happens to be constructed.
const FLAMES: [Rect; 5] = [
    [96, 168, 132, 212],
    [140, 96, 164, 144],
    [240, 80, 264, 128],
    [340, 96, 364, 144],
    [372, 168, 408, 212],
];
const CAMP: &[Rect] = &[
    FLAMES[0],
    FLAMES[1],
    FLAMES[2],
    FLAMES[3],
    FLAMES[4],
    [168, 80, 240, 152],
    [264, 88, 336, 160],
    [328, 216, 360, 256],
    [144, 240, 168, 264],
    [168, 248, 192, 284],
    [132, 192, 184, 240],
    [168, 240, 184, 248],
    [152, 160, 176, 192],
    [320, 160, 360, 216],
    [296, 272, 312, 288],
];

pub(super) fn camp(m: &mut Model, map: &Map<'_>) -> &'static [Rect] {
    for [l, t, r, b] in FLAMES {
        let c = (l + r) / 2;
        relief(m, &[l, c, r], &[t, b - 14, b], |p| {
            let mount = wall(map, p)[2].max(0.);
            let post = (b as f32 - p[1]).max(0.);
            5. + mount.max(post) + if p[0] == c as f32 { 3. } else { 0. }
        });
    }
    if map.id == 326 {
        for x in [184, 200, 216] {
            relief(m, &[x, x + 8, x + 16], &[120, 126, 144, 152], |p| {
                let upright = (152. - p[1]) * 1.15;
                2. + upright.max(wall(map, p)[2]) + if p[0] == (x + 8) as f32 { 2. } else { 0. }
            });
        }
    } else {
        // The second opening replaces all three bones on this variant.
        relief(m, &[168, 182, 204, 226, 240], &[80, 101, 132, 152], |p| {
            4. + wall(map, p)[2].max(0.)
        });
    }
    // A tall arch surrounds the much deeper doorway. Keep its threshold level.
    relief(
        m,
        &[264, 274, 281, 290, 300, 310, 319, 326, 336],
        &[88, 100, 107, 117, 138, 146, 160],
        |p| {
            let d = (p[0] - 300.).abs();
            let post = (1. - (d - 26.).abs() / 7.).max(0.);
            let lintel = ((117. - p[1]) / 15.).clamp(0., 1.);
            let skull = (1. - d / 10.).max(0.) * ((117. - p[1]) / 10.).clamp(0., 1.);
            let strength = ((148. - p[1]) / 15.).clamp(0., 1.);
            2. + wall(map, p)[2] + strength * (11. * post + 12. * lintel + 9. * skull)
        },
    );
    for [x, z] in [
        [334., 5.],
        [344., 5.],
        [354., 5.],
        [339., 13.5],
        [349., 13.5],
        [344., 22.],
    ] {
        wood::log(
            m,
            [x, 255., z],
            [0., -24.],
            5.,
            [149, 159],
            [342, 220, 349, 239],
        );
    }
    wood::log(
        m,
        [184., 281., 4.],
        [-1., -26.],
        4.6,
        [149, 159],
        [181, 261, 187, 276],
    );
    wood::log(
        m,
        [173., 281., 9.],
        [15., -23.],
        4.6,
        [149, 159],
        [181, 261, 187, 276],
    );
    // The small vessels stand at the edge of the stone pool.
    for pos in [[149., 247.], [161., 245.], [157., 254.]] {
        let [x, y, _] = upright(pos, 9.);
        let lip = ring::<8>([x, y, 9.], [5.3, 4.2]);
        band(m, ring([x, y, 0.], [4.3, 3.8]), lip, Ink(152));
        let inner = ring([x, y, 9.], [4., 3.2]);
        band(m, lip, inner, Detail(158));
        let liquid = ring([x, y, 6.8], [3.7, 2.9]);
        band(m, inner, liquid, Ink(146));
        cap(m, liquid, Detail(155));
    }
    // The pool contains animated tiles. Leave the water horizontal while
    // lifting the shoulders of the surrounding stones above it.
    relief(
        m,
        &[132, 140, 149, 157, 167, 175, 184],
        &[192, 199, 205, 218, 226, 232],
        |p| {
            if (149.0..=167.).contains(&p[0]) && (205.0..=218.).contains(&p[1]) {
                return 1.;
            }
            let x = (p[0] - 157.) / 18.;
            let y = (p[1] - 212.) / 16.;
            let d = x * x + y * y;
            1. + (1. - (d - 1.).abs() * 1.55).max(0.) * 12.
        },
    );
    // Narrow the last rock above the cups to exclude their rims.
    let shore = |[x, y]: [f32; 2]| (246. - y) * 0.63 + if x == 174. { 5.5 } else { 1.5 };
    relief(m, &[164, 168, 174, 184], &[232, 240], shore);
    relief(m, &[168, 174, 184], &[240, 246], shore);
    for [l, t, r, b] in [
        [152, 160, 176, 192],
        [320, 160, 360, 216],
        [296, 272, 312, 288],
    ] {
        relief(m, &[l, (l + r) / 2, r], &[t, (t + b) / 2, b], |[x, y]| {
            let horizontal = (x - (l + r) as f32 / 2.).abs();
            1.5 + (b as f32 - y) * 0.63 + if horizontal < 1. { 4. } else { 0. }
        });
    }
    CAMP
}

const HIDEOUT: &[Rect] = &[
    [200, 80, 272, 148],
    [272, 88, 376, 148],
    [312, 148, 376, 176],
    [260, 172, 296, 200],
    [312, 176, 368, 228],
    [272, 220, 328, 256],
    [228, 224, 272, 256],
];

pub(super) fn hideout(m: &mut Model, map: &Map<'_>) -> &'static [Rect] {
    let stand = |p| wall(map, p)[2].max(0.) + 4.;
    // Uprights, hanging fabric, the rope and the bundle at the foot of
    // the screen bow by different amounts in front of the cave wall.
    relief(
        m,
        &[200, 212, 222, 228, 235, 248, 260, 272],
        &[80, 104, 115, 126, 136, 148],
        |p| {
            let post = if matches!(p[0] as i32, 212 | 260) {
                8.
            } else {
                0.
            };
            let coil = if p[0] == 228. { 9. } else { 0. };
            let bundle = if p[0] == 248. && (115.0..=136.).contains(&p[1]) {
                14.
            } else {
                0.
            };
            stand(p) + post + coil + bundle
        },
    );
    // At the left corner of the chest, both trays use the same end
    // vertex. A discontinuity here cuts a moving line through the lid.
    let shelf = |p: [f32; 2]| {
        let jar = if p[0] == 280. || p[0] == 296. {
            10.
        } else {
            3.
        };
        let lip = if p[0] < 305. && p[1] >= 113. { jar } else { 0. };
        let chest = if (305.0..=341.).contains(&p[0]) && p[1] >= 105. {
            6. + (1. - (p[1] - 134.).abs() / 16.).max(0.) * 9.
        } else {
            0.
        };
        let bedding = if p[1] >= 152. {
            12. - (p[0] - 338.).abs() * 0.22
        } else {
            0.
        };
        stand(p) + lip + chest + bedding
    };
    relief(
        m,
        &[272, 280, 288, 296, 305, 312],
        &[88, 105, 113, 120, 128, 134, 141, 148],
        shelf,
    );
    relief(
        m,
        &[312, 321, 334, 341, 350, 360, 376],
        &[88, 105, 113, 120, 128, 134, 141, 148, 152, 164, 176],
        shelf,
    );
    // Keep the loose stones between the stacked boxes.
    relief(m, &[312, 328], &[192, 208], |p| stand(p) + 1.);
    let [x, y, z] = upright([340., 188.], 43.);
    for center in [[x, y, z], [x + 11., y + 7., z], [x + 13., y + 2., z + 18.]] {
        wood::case(
            m,
            center,
            [10.5, 6.8, 18.],
            [[346., 176.], [357., 170.], [365., 177.], [355., 181.]],
            10.,
        );
    }
    for i in 0..4 {
        let d = i as f32 * 3.1;
        wood::log(
            m,
            [321. + d, 217. + d, 5.],
            [15., -10.],
            2.2,
            [134, 154],
            [330, 210, 336, 219],
        );
    }
    // A lip of stones surrounds the charred wood. The far papers and
    // the open scroll case have independent supports near the ledge.
    relief(
        m,
        &[260, 268, 277, 286, 296],
        &[172, 179, 187, 194, 200],
        |[x, y]| {
            let dx = (x - 277.) / 14.;
            let dy = (y - 186.) / 12.;
            1.5 + 7. * (1. - (dx * dx + dy * dy - 0.44).abs()).max(0.)
        },
    );
    for [l, t, r, b] in [[272, 220, 328, 256], [228, 224, 272, 256]] {
        let half = (r - l) / 2;
        relief(
            m,
            &[l, l + half / 2, l + half, r - half / 2, r],
            &[t, (t + b) / 2, b],
            |p| {
                let dx = (p[0] - (l + half) as f32) / half as f32;
                stand(p).max((b as f32 - p[1]) * 0.76 + 4. * (1. - dx * dx))
            },
        );
    }
    HIDEOUT
}

pub(super) fn spring(m: &mut Model, map: &Map<'_>) -> &'static [Rect] {
    let stand = |p| wall(map, p)[2].max(0.) + 3.;
    // Let the water descend over the lip and spread out at the basin.
    // The root crosses it on the left. The animation never changes the
    // shape of the stream or of the two rocks near its foot.
    relief(
        m,
        &[80, 96, 108, 116, 124, 130, 142, 151, 162, 176],
        &[80, 104, 121, 142, 153, 164, 172, 181, 190, 196],
        |p| {
            let root = if p[0] <= 124. && p[1] >= 153. {
                10.
            } else {
                0.
            };
            let rock = if p[0] >= 151. && p[1] >= 172. { 7. } else { 0. };
            stand(p) + root + rock
        },
    );
    relief(
        m,
        &[240, 252, 264, 275, 292],
        &[56, 78, 94, 105, 120],
        |p| stand(p) + if p[0] == 264. { 13. } else { 7. },
    );
    relief(m, &[264, 280], &[120, 128], |p| stand(p) + 7.);
    for [l, t, r, b] in [
        [116, 40, 164, 72],
        [280, 120, 312, 160],
        [228, 120, 264, 138],
        [256, 138, 272, 150],
        [240, 150, 276, 174],
        [244, 176, 272, 192],
        [156, 200, 176, 216],
        [224, 204, 244, 220],
    ] {
        let mid = (l + r) / 2;
        relief(m, &[l, mid, r], &[t, (t + b) / 2, b], |p| {
            let crown = if p[0] == mid as f32 { 5. } else { 0. };
            stand(p) + (b as f32 - p[1]) * 0.27 + crown
        });
    }
    &[[80, 40, 176, 216], [224, 56, 312, 220]]
}
