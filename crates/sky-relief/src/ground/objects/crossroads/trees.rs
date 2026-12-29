//! Staggered forest rows. The trail uses a different palette layout from
//! the crossroads, including the pixels shared by bark and leaf shadows.
use super::{Map, Model, Paint, Point, Uv};

pub(super) fn floor(map: &Map<'_>, x: i32, y: i32) -> Option<u8> {
    let path = map.id == 225;
    let slot = map.back(x, y);
    if !(matches!(slot >> 4, 6 | 7) || path && slot >> 4 == 5) {
        return None;
    }
    if !path {
        // The cliffs disappear into the crowns. Extend the visible rock
        // behind those first leaves. Otherwise a stepped gap of grass
        // opens between the canopy and the original stonework.
        let u = x.min(431 - x);
        let v = if y >= 288 { y - 288 } else { y };
        if (y < 80 || (312..368).contains(&y)) && v < 64 + (u / 16).min(8) {
            let sample = match u {
                ..25 => 100 + (u & 7),
                25..88 => 48 + (u & 31),
                88..128 => 88 + (u % 24),
                _ => 160 + (u % 24),
            };
            return Some(map.back(sample, v % 24));
        }
        if matches!(slot, 99 | 101..=105 | 107 | 108 | 110)
            && (u - 164).pow(2) + (v - 86).pow(2) <= 81
        {
            return None;
        }
    }
    // A neighbouring clean patch of the native grass covers each old
    // shadow and trunk. Keep the receiver separate from the canopy.
    let [u, v] = if path { [152, 48] } else { [96, 120] };
    Some(map.back(u + (x & 7), v + (y & 7)))
}

fn leafy(path: bool, slot: u8) -> bool {
    if path {
        matches!(slot, 81 | 83 | 85 | 87 | 97..=99 | 101 | 102 | 105..=107
                | 111 | 113..=115 | 117 | 119 | 120 | 126)
    } else {
        matches!(
            slot,
            97 | 98 | 100 | 106 | 109 | 111 | 113 | 115 | 117 | 119 | 122 | 124 | 127
        )
    }
}

// Use the original foliage over the visible side of each branch. The
// lower leaves curl under the branch. Their UVs fold back into its own
// green pixels instead of carrying the grass or a sign over the rim.
fn leaf_paint(map: &Map<'_>, points: [Point; 4], anchor: Uv, shade: u8) -> Paint {
    let uv = points.map(|[x, y, z]| [x + 0.098 * z, y - super::SHEAR * z]);
    let valid = |[u, v]: Uv| {
        let x = u.floor() as i32;
        let y = v.floor() as i32;
        leafy(map.id == 225, map.back(x, y)) && map.front(x, y) == 0
    };
    for keep in [1., 0.78, 0.6] {
        let chart = uv.map(|[x, y]| {
            [
                anchor[0] + (x - anchor[0]) * keep,
                anchor[1] + (y - anchor[1]) * keep,
            ]
        });
        if chart.into_iter().all(valid) {
            return Paint::Texture(chart);
        }
    }
    // A fan at the outer edge (or behind the roof) can be missing
    // several pixels. Slide its chart to another part of this crown.
    let [u, v] = anchor;
    for [dx, dy] in [
        [0., -7.],
        [0., 7.],
        [-9., 0.],
        [9., 0.],
        [-11., -8.],
        [11., -8.],
        [-13., 7.],
        [13., 7.],
        [0., -16.],
        [-18., -3.],
        [18., -3.],
        [-26., 0.],
        [26., 0.],
        [0., 26.],
        [0., -26.],
    ] {
        let chart = uv.map(|[x, y]| [u + dx + (x - u) * 0.84, v + dy + (y - v) * 0.84]);
        if chart.into_iter().all(valid) && valid([u + dx, v + dy]) {
            return Paint::Texture(chart);
        }
    }
    Paint::Leaf(shade)
}

// Branches and roots use the darker slots on their flanks. Tilting the
// rings as a unit lets a bare fork remain visible below the side leaves.
fn wood(m: &mut Model, [a, b]: [Point; 2], [r, s]: [f32; 2], bark: u8) {
    let ring = |[x, y, z]: Point, radius: f32| -> [Point; 6] {
        core::array::from_fn(|i| {
            let (sin, cos) = (i as f32 * core::f32::consts::TAU / 6.).sin_cos();
            [x + cos * radius, y + sin * radius, z]
        })
    };
    let (near, far) = (ring(a, r), ring(b, s));
    for (i, tint) in [2, 2, 7, 0, 0, 2].into_iter().enumerate() {
        let j = (i + 1) % 6;
        m.quad([near[i], near[j], far[j], far[i]], Paint::Ink(bark + tint));
    }
}

// The skirt folds under an opaque crown. The lens, including the extreme
// off-axis setting, gives |dx/dz| < 0.45 and 0.47 < dy/dz < 0.99 over the
// visible area. Pad the cone and keep the baked light independent of it.
fn hidden([a, b, c, d]: [Point; 4]) -> bool {
    let away = |p: Point, q: Point| {
        let [ux, uy, uz] = [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
        let [vx, vy, vz] = [q[0] - a[0], q[1] - a[1], q[2] - a[2]];
        let [x, y, z] = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
        let view = 0.55 * x.abs() + (0.4 * y).max(1.15 * y);
        let light = -0.26 * x - 0.34 * y;
        z + view.max(light) < -0.04 * (x.abs() + y.abs() + z.abs())
    };
    away(b, c) && away(c, d)
}

// Broad, uneven fans hang from separate limbs. Their edge zigzags in
// depth as well as in height, and their crests lean towards the light.
fn fan(m: &mut Model, map: &Map<'_>, [x, y, z]: Point, [rx, ry, rz]: Point, angle: f32) {
    let shade = if map.id == 225 { 81 } else { 113 };
    let anchor = [x + 0.098 * z, y - super::SHEAR * z];
    let ring = |size: f32, lift: f32, twist: f32| -> [Point; 8] {
        core::array::from_fn(|i| {
            let a = i as f32 * core::f32::consts::FRAC_PI_4 + angle + twist;
            let (s, c) = a.sin_cos();
            let fold = if i % 2 == 0 { 1. } else { -1. };
            let r = size * (1. + 0.105 * fold + 0.06 * (3. * a).cos());
            [
                x + rx * (c * r - 0.12 * lift),
                y + ry * (s * r - 0.16 * lift),
                z + rz * (lift + 0.18 * fold + 0.08 * c),
            ]
        })
    };
    let skirt = ring(0.7, -0.87, 0.1);
    let rim = ring(1., -0.18, 0.);
    let crown = ring(0.79, 0.59, -0.19);
    let peak = [x - rx * 0.23, y - ry * 0.14, z + rz];
    let skirt: [_; 8] = core::array::from_fn(|i| {
        let j = (i + 1) % 8;
        [skirt[i], skirt[j], rim[j], rim[i]]
    });
    let unseen = skirt.map(hidden);
    for i in 0..8 {
        let j = (i + 1) % 8;
        // Retain a neighbour of every exposed facet: at grazing angles
        // either side of a quantized edge may own its final screen pixel.
        if !(unseen[i] && unseen[j] && unseen[(i + 7) % 8]) {
            m.quad(
                skirt[i],
                leaf_paint(map, skirt[i], anchor, shade + 2 * (i as u8 % 2)),
            );
        }
        let edge = [rim[i], rim[j], crown[j], crown[i]];
        m.quad(edge, leaf_paint(map, edge, anchor, shade + 2));
    }
    // Pack adjacent top facets together only if both texels along their
    // shared edge coincide. A displaced foliage chart keeps its own face.
    for i in (0..8).step_by(2) {
        let [a, b, c] = [crown[i], crown[i + 1], crown[(i + 2) % 8]];
        let left = leaf_paint(map, [a, b, peak, peak], anchor, shade + 4);
        let right = leaf_paint(map, [b, c, peak, peak], anchor, shade + 4);
        let pair = [peak, a, b, c];
        match (left, right) {
            (Paint::Texture(p), Paint::Texture(q)) if p[1] == q[0] && p[2] == q[2] => {
                m.quad(pair, Paint::Texture([p[2], p[0], p[1], q[1]]));
            }
            (Paint::Leaf(p), Paint::Leaf(q)) if p == q => m.quad(pair, left),
            _ => {
                m.tri([a, b, peak], left);
                m.tri([b, c, peak], right);
            }
        }
    }
}

fn tree(m: &mut Model, map: &Map<'_>, x: i32, y: i32) {
    let bark = if map.id == 225 { 82 } else { 114 };
    // The front branches behind the well end above the eaves. Move this
    // fork slightly uphill to keep it clear of the separate roof planks.
    let shelter = map.id != 225 && (x, y) == (312, 120);
    let angle = ((x * 23 + y * 13).rem_euclid(43) as f32 - 21.) * 0.035;
    let (x, y) = (x as f32, y as f32);
    let y = if shelter { y - 7. } else { y };
    let base = [x, y - 4., 0.];
    let joint = [x - 0.8, y - 5., 9.];
    let fork = [x - 2. + angle, y - 6., 28.];
    wood(m, [base, joint], [8., 5.], bark);
    wood(m, [joint, fork], [5., 4.], bark);
    for offset in [-0.95, 0.12, 0.86] {
        let a = offset + angle * 0.25;
        let toe = [x + 9. * a, y + 1.5 - 2. * a.abs(), 0.];
        let knee = [x + 5. * a, y - 2.2, 6.];
        let left = [x + 6. * a - 2., y - 1., 0.];
        let right = [x + 6. * a + 2., y - 1., 0.];
        m.tri([left, toe, knee], Paint::Ink(bark + 7));
        m.tri([right, toe, knee], Paint::Ink(bark));
    }
    for side in [-1., 1.] {
        let end = [fork[0] + side * 18., y - 14., 39.];
        wood(m, [fork, end], [3., 1.4], bark);
    }
    // A high central spray, two lower tiers and overhanging side limbs.
    for (i, ([dx, dy, dz], radii)) in [
        ([0., -9., 48.], [29., 14., 14.]),
        ([-22., -8., 43.], [14., 13., 13.]),
        ([22., -8., 43.], [14., 13., 13.]),
        ([-16., 5., 43.], [17., 11., 11.]),
        ([16., 5., 43.], [17., 11., 11.]),
        ([0., 6., 39.], [16., 10., 10.]),
        ([-1., -6., 61.], [21., 12., 13.]),
        ([-18., 0., 58.], [10., 8., 10.]),
        ([16., 2., 55.], [11., 9., 9.]),
    ]
    .into_iter()
    .enumerate()
    {
        let spin = angle + i as f32 * 0.84;
        // The outer branches droop away on either side while the
        // central spray reaches higher. Preserve the painted silhouette
        // but give the cast shadow its own arched, irregular outline.
        let bend = -4. - 0.025 * dx * dx + 2. * (spin * 3.).sin();
        let z = dz + bend + 2. * spin.sin() + if shelter && dy > 0. { 9. } else { 0. };
        fan(
            m,
            map,
            [
                x + dx - 0.098 * z + angle * 2.,
                y + dy + super::SHEAR * bend,
                z,
            ],
            radii,
            spin,
        );
    }
}

pub(super) fn build(m: &mut Model, map: &Map<'_>) {
    if map.id == 225 {
        for (i, (start, upper, lower)) in [
            (56, 120, 408),
            (24, 152, 376),
            (56, 120, 344),
            (56, 0, 312),
            (56, 0, 280),
            (56, 440, 500),
            (24, 472, 500),
            (56, 440, 500),
        ]
        .into_iter()
        .enumerate()
        {
            let x = i as i32 * 64 - 8;
            for y in (start..=upper).step_by(64).chain((lower..=472).step_by(64)) {
                tree(m, map, x, y);
            }
        }
    } else {
        for (x, feet) in [
            (-8, &[56, 120, 408, 472][..]),
            (56, &[88, 152, 376, 440, 504]),
            (120, &[120, 408, 472]),
        ] {
            for &y in feet {
                tree(m, map, x, y);
                tree(m, map, 432 - x, y);
            }
        }
    }
}
