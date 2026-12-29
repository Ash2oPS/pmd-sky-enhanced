//! Guild crossroads, its opened shortcut and the wooded path. Anchor points
//! use pixels of the original painting so both variants share the same steps.
use super::{Map, Model, Paint, Point, Uv};

mod mill;
mod props;
mod timber;
mod trees;
pub(super) use mill::rotor;
pub(super) use timber::arrows;
pub(super) const ROTOR_FACES: usize = 4 * 17;

pub(super) fn supports(id: u16, size: (u16, u16)) -> bool {
    matches!((id, size), (224 | 226, (432, 456)) | (225, (432, 432)))
}

const RISE: f32 = 3.;
const SHEAR: f32 = 0.729325;
const RUN: f32 = 8. - SHEAR * RISE;

// Extrude along the camera axis. The near edge of a tread and the foot
// below it retain their native coordinates in the two different views.
fn lift([u, v]: Uv, z: f32) -> Point {
    [u - 0.098 * z, v + SHEAR * z, z]
}

fn rect(l: f32, t: f32, r: f32, b: f32) -> [Uv; 4] {
    [[l, t], [r, t], [r, b], [l, b]]
}

fn surface(m: &mut Model, uv: [Uv; 4], heights: [f32; 4], paint: Paint) {
    m.quad(core::array::from_fn(|i| lift(uv[i], heights[i])), paint);
}

fn stair(m: &mut Model, start: f32) {
    for step in 0..10 {
        let v = start + 8. * step as f32;
        let z = RISE * (10 - step) as f32;
        let lip = v + RUN;
        // The middle six tiles carry the step pattern. The side tiles
        // include the dressed edge against the hillside.
        let top = rect(184., v, 248., lip);
        surface(m, top, [z; 4], Paint::Texture(top));
        let riser = rect(184., lip, 248., v + 8.);
        let bottom = z - RISE;
        surface(m, riser, [z, z, bottom, bottom], Paint::Texture(riser));
    }
}

// The plateau has a scalloped edge: the two far ledges start a full
// 64 pixels above the entrance. Each joint has a shared world height.
fn ledge(x: f32, y: f32, start: f32) -> f32 {
    let edge = x.min(432. - x);
    let rim = if start == 0. {
        0.
    } else {
        match edge {
            ..16. => 272.,
            16. ..32. => 272. - (edge - 16.) * 1.5,
            32. ..88. => 248.,
            88. ..136. => 248. + (edge - 88.) * (4. / 3.),
            136. ..168. => 312.,
            _ => 312. - (edge - 168.) * 1.5,
        }
    };
    let reach = start + 80.;
    let descent = ((y - rim) / (reach - rim)).clamp(0., 1.);
    let relief = 30. * (1. - descent);
    // Project the cap over the shoulder, then open out into a rough
    // wall. Neither the grass beyond the lip nor the path is sampled.
    let ridge = (x * 0.19).sin() * 2.8 + (x * 0.39 + y * 0.1).cos() * 1.4;
    (relief + ridge * (descent * core::f32::consts::PI).sin()).max(0.)
}

fn cliffs(m: &mut Model, map: &Map<'_>, start: i32) {
    let top = if start == 0 { 0 } else { 248 };
    for y in (top..start + 80).step_by(8) {
        for x in (0..432).step_by(8) {
            // The mill's painted shadow borrows the cliff bank. Sampling
            // those tiles here would put the old legs above the new frame.
            if (264..320).contains(&x) && (264..288).contains(&y) {
                continue;
            }
            if (184..248).contains(&x) || !matches!(map.back(x, y) >> 4, 1..=3) {
                continue;
            }
            let (l, t) = (x as f32, y as f32);
            let uv = rect(l, t, l + 8., t + 8.);
            let heights = uv.map(|[u, v]| ledge(u, v, start as f32));
            surface(m, uv, heights, Paint::Texture(uv));
        }
    }
}

// Embedded rocks at the foot of the stairs belong to the background.
// The rim follows their original outline, while the lit cap occupies a
// smaller, slightly offset polygon. The planted edge stays on the path.
fn rock(m: &mut Model, x: f32, y: f32, r: f32) {
    let rim: [Uv; 8] = core::array::from_fn(|i| {
        let (sin, cos) = (i as f32 * core::f32::consts::FRAC_PI_4 + x * 0.17).sin_cos();
        [x + r * cos, y + r * 0.92 * sin]
    });
    let cap = rim.map(|[u, v]| [x + (u - x) * 0.59 - r * 0.05, y + (v - y) * 0.51 - r * 0.21]);
    let peak = [x - r * 0.12, y - r * 0.31];
    for i in 0..8 {
        let j = (i + 1) % 8;
        let edge = [rim[i], rim[j], cap[j], cap[i]];
        surface(m, edge, [0.125, 0.125, r, r], Paint::Texture(edge));
    }
    // Two neighbouring triangles share the summit-to-rim diagonal.
    for i in (0..8).step_by(2) {
        let pair = [peak, cap[i], cap[i + 1], cap[(i + 2) % 8]];
        surface(m, pair, [r * 1.35, r, r, r], Paint::Texture(pair));
    }
}

pub(super) fn floor(map: &Map<'_>, x: i32, y: i32) -> Option<u8> {
    if let Some(k) = trees::floor(map, x, y) {
        return Some(k);
    }
    if map.id != 225 {
        let k = map.back(x, y);
        // Continue a neighbouring strip of soil or grass under the marks
        // replaced by the four feet of the mill, shelter, sign and fence.
        if (258..319).contains(&x) && (261..287).contains(&y) && matches!(k, 17 | 18 | 82) {
            return Some(map.back(264 + (x & 7), 240 + (y & 7)));
        }
        if matches!(k, 83..=85 | 87 | 89 | 92 | 93)
            && matches!(
                (x, y),
                (120..=159, 136..=159) | (269..=335, 111..=147) | (16..=63, 232..=239)
            )
        {
            return Some(map.back(96 + (x & 7), 120 + (y & 7)));
        }
    }
    // Keep unmodified pixels on the live fast path. Reserve the complete
    // sweep even if a petal or blade is transparent in the initial pose.
    let foreground = map.front(x, y);
    let animated = (136..304).contains(&y)
        && ((map.id != 225 && (256..296).contains(&x) && (216..272).contains(&y))
            || props::beds(map.id)
                .iter()
                .any(|&[l, t, r, b]| (t..b).contains(&y) && (l..r).contains(&x)));
    ((foreground != 0 && foreground >> 4 != 13) || animated).then(|| map.back(x, y))
}

pub(super) fn build(m: &mut Model, map: &Map<'_>) {
    if map.id != 225 {
        for start in [0, 288] {
            cliffs(m, map, start);
            stair(m, start as f32);
            for (x, y, r) in [
                (174., 73., 7.),
                (177., 81., 7.),
                (168., 82., 6.),
                (164., 94., 8.),
                (175., 89., 5.),
                (183., 96., 5.),
            ] {
                rock(m, x, y + start as f32, r);
                rock(m, 432. - x, y + start as f32, r);
            }
        }
        if map.id == 224 {
            for (x, y, r) in [(136., 224., 6.), (132., 239., 8.), (160., 231., 15.)] {
                rock(m, x, y, r);
            }
        }
    }
    trees::build(m, map);
    props::build(m, map);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_two_crossroads_and_their_wooded_path() {
        for id in [224, 226] {
            assert!(supports(id, (432, 456)));
            assert!(!supports(id, (432, 432)));
        }
        assert!(supports(225, (432, 432)));
        assert!(!supports(225, (432, 456)));
        assert!(!supports(223, (432, 456)));
    }

    #[test]
    fn nosings_follow_the_original_eight_pixel_spacing() {
        let mut m = Model::default();
        for start in [0., 288.] {
            m.faces.clear();
            stair(&mut m, start);
            assert_eq!(m.faces.len(), 20);
            for (i, step) in m.faces.as_chunks::<2>().0.iter().enumerate() {
                let top = step[0].points();
                let face = step[1].points();
                assert_eq!(top[3], face[0]);
                assert_eq!(top[2], face[1]);
                assert_eq!(face[0][1], face[3][1]);
                assert_eq!(face[0][2] - face[3][2], RISE);
                let [x, y, z] = face[3];
                assert!((x + 0.098 * z - 184.).abs() < 0.02);
                assert!((y - SHEAR * z - (start + 8. * (i + 1) as f32)).abs() < 0.02);
            }
            assert_eq!(m.faces.last().unwrap().points()[2][2], 0.);
        }
    }
}
