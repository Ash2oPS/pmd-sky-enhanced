//! Project the original lettering onto separate planks. The shafts,
//! their supports and the stone surrounds have solid cross sections.
use super::{Map, Model, Paint, Point, Uv, upright};
use Paint::{Detail, Ink};
use std::f32::consts::TAU;

pub(super) fn post(m: &mut Model, [x, y]: Uv, height: f32, radius: f32, colors: [u8; 3]) {
    let [rim, wood, cut] = colors;
    let base = [
        [-0.8, -1.],
        [0.8, -1.],
        [1., 0.4],
        [0.48, 1.],
        [-0.48, 1.],
        [-1., 0.4],
    ]
    .map(|[dx, dy]| [x + radius * dx, y + radius * dy, 0.]);
    let cap = base.map(|[x, y, _]| [x - 0.071 * height, y - 0.075 * height, height]);
    for (i, k) in [rim, rim, rim, wood, wood, rim].into_iter().enumerate() {
        let j = (i + 1) % 6;
        m.quad([base[i], base[j], cap[j], cap[i]], Ink(k));
    }
    m.quad([cap[0], cap[1], cap[2], cap[3]], Detail(cut));
    m.quad([cap[0], cap[3], cap[4], cap[5]], Detail(cut));
}

// Extrude backwards from the portrait of a board. Each edge shares the
// vertices of the painted face even for tilted signs and skewed lids.
pub(super) fn plank(m: &mut Model, face: [Point; 4], depth: f32, art: Paint, [top, side]: [u8; 2]) {
    let back = face.map(|[x, y, z]| [x, y - depth, z]);
    m.quad(face, art);
    for i in [0, 1, 3] {
        let j = (i + 1) % 4;
        m.quad(
            [face[i], back[i], back[j], face[j]],
            Ink(if i == 0 { top } else { side }),
        );
    }
}

fn bulletin(m: &mut Model, hall: bool) {
    let (x, y, bark, wood, bright, cut) = if hall {
        (179., 253., 161, 166, 170, 175)
    } else {
        (156., 197., 162, 166, 167, 174)
    };
    for side in [-16., 16.] {
        post(m, [x + side, y], 61., 3., [bark, wood, cut]);
    }
    let at = |u: f32, v: f32, relief: f32| {
        let rise = v * 1.24;
        [x + u - 0.071 * rise, y - 0.075 * rise + relief, rise]
    };
    for (l, t, r, b, tilt) in [
        (-23., 43., 23., 34., 0.42),
        (-26., 33.6, 26., 24.6, -0.5),
        (-23., 24., 23., 15.4, 0.),
        (-3., 15., 20., 8., 0.32),
    ] {
        let face =
            [[l, t - tilt], [r, t + tilt], [r, b + tilt], [l, b - tilt]].map(|[u, v]| at(u, v, 4.));
        let color = if b < 10. {
            let [u, v] = if hall { [178., 239.] } else { [154., 184.] };
            Paint::Cutout([[u, v], [u + 19., v], [u + 19., v + 6.], [u, v + 6.]])
        } else {
            Detail(if t > 40. { bright } else { wood })
        };
        plank(m, face, 3., color, [cut, bark]);
        // Keep the dark lower edge and the pegs clear of the writing.
        let under = face.map(|[x, y, z]| [x, y + 0.12, z - 0.95]);
        m.quad([face[3], face[2], under[2], under[3]], Ink(bark));
        if b > 10. {
            for dx in [-16., 16.] {
                let v = (b + t) * 0.5;
                m.quad(
                    [
                        [dx - 1., v + 1.],
                        [dx + 1., v + 1.],
                        [dx + 1., v - 1.],
                        [dx - 1., v - 1.],
                    ]
                    .map(|[u, v]| at(u, v, 4.2)),
                    Detail(bark),
                );
            }
        }
    }
    // A pinched upper edge and a folded lower corner give the sheet its
    // own contact shadow. Both guild notices have different writing.
    let [u, v] = if hall { [168., 215.] } else { [141., 159.] };
    let us = if hall {
        [0., 4., 20., 22.]
    } else {
        [0., 4., 25., 29.]
    };
    let width = us[3];
    for i in 0..3 {
        let edge = |j: usize, h: f32| {
            let d = us[j] - width * 0.5 + if hall { 0.5 } else { 0. };
            let curl = if j == 0 || j == 3 { 1.2 } else { 0. };
            (at(d, 38. - h, 4.45 + curl), [u + us[j], v + h])
        };
        let strip = [edge(i, 0.), edge(i + 1, 0.), edge(i + 1, 22.), edge(i, 22.)];
        m.quad(strip.map(|p| p.0), Paint::Cutout(strip.map(|p| p.1)));
    }
    if hall {
        // The vine wraps over the top left corner, independently of the posts.
        for [l, t, r, b] in [[152., 202., 178., 215.], [152., 215., 168., 240.]] {
            let uv = [[l, t], [r, t], [r, b], [l, b]];
            m.quad(
                uv.map(|[u, v]| at(u - x, y - v + 4., 7.)),
                Paint::Cutout(uv),
            );
        }
    }
}

fn directions(m: &mut Model, hall: bool) {
    let (x, y, side, wood, light) = if hall {
        (516., 228., 178, 182, 189)
    } else {
        (267., 197., 162, 166, 174)
    };
    for dx in [-8., 8.] {
        post(
            m,
            [x + dx, y],
            if hall { 42. } else { 38. },
            2.4,
            [side, wood, light],
        );
    }
    let sign = |m: &mut Model, uv: [Uv; 4], offset: f32| {
        let front = uv.map(|[u, v]| {
            let mut p = upright([u, v], (y - v) * 1.24);
            p[1] += offset;
            p[2] += offset * 1.4;
            p
        });
        plank(m, front, 2.5, Paint::Cutout(uv), [light, side]);
    };
    if hall {
        sign(
            m,
            [[497., 193.], [531., 193.], [532., 202.], [498., 202.]],
            4.5,
        );
        sign(
            m,
            [[501., 207.], [534., 207.], [535., 215.], [501., 215.]],
            4.5,
        );
        sign(
            m,
            [[493., 206.], [510., 201.], [513., 210.], [495., 214.]],
            7.,
        );
    } else {
        sign(
            m,
            [[259., 184.], [282., 184.], [282., 192.], [259., 192.]],
            4.,
        );
        sign(
            m,
            [[251., 174.], [280., 166.], [283., 174.], [253., 183.]],
            5.,
        );
        let uv = [[241., 183.], [249., 170.], [256., 190.]];
        let [a, b, c] = uv.map(|[u, v]| upright([u, v], (y - v) * 1.24 + 9.));
        m.tri([a, b, c], Paint::Cutout([uv[0], uv[1], uv[2], uv[2]]));
        let side = |[x, y, z]: Point| [x, y - 3., z];
        m.quad([a, b, side(b), side(a)], Ink(light));
    }
}

// One wedge of a dry-stone rim. The top bevel, side faces and the
// aperture remain distinct in an off-axis view.
fn stones(m: &mut Model, [cx, cy]: Uv, radius: Uv, steps: usize, half: bool, colors: [u8; 4]) {
    let [edge, side, cap, light] = colors;
    let angle = if half { TAU * 0.42 } else { TAU };
    let phase = if half { TAU * 0.04 } else { 0. };
    for i in 0..steps {
        let at = |t: f32, r: f32, h: f32| {
            let (s, c) = (phase + angle * (i as f32 + t) / steps as f32).sin_cos();
            [cx + radius[0] * c * r, cy + radius[1] * s * r, h]
        };
        let h = if half { 9. } else { 5.4 + (i % 3) as f32 * 1.1 };
        let inner = if half { 0.67 } else { 0.54 };
        let section = |gap: f32, out: f32, z: f32| {
            [
                at(gap, inner, z),
                at(gap, out, z),
                at(1. - gap, out, z),
                at(1. - gap, inner, z),
            ]
        };
        let base = section(0., 1., 0.);
        let mid = section(0.018, 1., h - 2.6);
        let mut top = section(0.07, 0.925, h);
        if !half {
            top[0] = at(0.12, 0.58, h - 0.8);
            top[1] = at(0.08, 0.88, h - 0.45);
            top[2] = at(0.87, 0.85 + 0.035 * (i % 3) as f32, h + 0.8);
            top[3] = at(0.78, 0.60, h + 0.4);
        }
        for j in 0..4 {
            let k = (j + 1) % 4;
            m.quad(
                [base[j], base[k], mid[k], mid[j]],
                Ink(if j == 1 { side } else { edge }),
            );
            m.quad(
                [mid[j], mid[k], top[k], top[j]],
                Ink(if j == 1 { cap } else { side }),
            );
        }
        m.quad(top, Ink(if i % 3 == 1 { cap } else { light }));
    }
}

pub(super) fn build(m: &mut Model, map: &Map<'_>) -> &'static [[i32; 4]] {
    match map.id {
        201 if map.front(156, 170) != 0 && map.front(266, 175) != 0 && map.front(204, 151) != 0 => {
            stones(m, [204., 167.], [26., 14.], 11, false, [97, 101, 108, 110]);
            bulletin(m, false);
            directions(m, false);
            &[[128, 144, 184, 200], [240, 164, 284, 200]]
        }
        202 if map.front(178, 224) != 0 && map.front(517, 197) != 0 && map.front(516, 245) != 0 => {
            stones(m, [364., 177.], [21., 14.], 10, false, [49, 50, 53, 59]);
            stones(m, [516., 229.], [27., 25.], 7, true, [178, 181, 186, 188]);
            bulletin(m, true);
            directions(m, true);
            &[
                [152, 200, 208, 256],
                [492, 192, 536, 228],
                [488, 228, 544, 256],
            ]
        }
        _ => &[],
    }
}
