//! Curved walls meet the level walking surface at a continuous sill.
//! The far wall, the near ledge and each piece of foreground furniture
//! have separate texel domains. No part of the floor follows a ladder.
use super::{Map, Model, Paint, Point, Uv};

pub(super) fn supports(id: u16, size: (u16, u16)) -> bool {
    matches!(
        (id, size),
        (201, (408, 312))
            | (202, (696, 456))
            | (203..=206, (648, 432))
            | (207 | 208, (408, 384))
            | (209 | 210, (504, 360))
            | (211 | 212, (384, 312))
            | (213, (256, 360))
            | (214..=217, (432, 336))
            | (227, (696, 456))
            | (233 | 234, (504, 456))
            | (251, (504, 384))
            | (255, (480, 360))
            | (326 | 327, (504, 432))
            | (328, (408, 360))
    )
}

pub(super) fn floor(map: &Map<'_>, x: i32, y: i32) -> Option<u8> {
    let k = map.back(x, y);
    // The guest reserves a black rectangle behind the stone basin.
    // Extend the grass from the adjacent unoccupied tile under its rim.
    if (203..=206).contains(&map.id)
        && (189..267).contains(&x)
        && (161..240).contains(&y)
        && (k == 0 || k == map.back(0, 0))
    {
        return Some(map.back(293 + x % 9, 208 + y % 8));
    }
    Some(k)
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Width and position of the back recess, lateral return, and front lip.
fn edges(map: &Map<'_>, x: f32) -> [f32; 2] {
    let d = (x - map.width as f32 * 0.5).abs();
    let turn = |wall: f32, wing: f32, span: f32, side: f32, inset: f32| {
        let k = ((d - wing) / span).clamp(0., 1.);
        wall + side * k * k - inset * ease(55., 21., d)
    };
    let (a, b) = match map.id {
        201 => (
            turn(161., 32., 87., 36., 12.),
            243. - 32. * ease(45., 122., d),
        ),
        202 => (
            turn(194., 148., 88., 57., 19.),
            338. - 48. * ease(75., 158., d) - 27. * ease(211., 250., d),
        ),
        203..=206 => (
            turn(187., 139., 99., 67., 28.),
            347. - 18. * ease(79., 20., d) - 56. * ease(183., 257., d),
        ),
        207 | 208 => (
            turn(163., 55., 86., 55., 2.),
            356. - 71. * ease(29., 65., d) - 53. * ease(62., 123., d),
        ),
        209 | 210 => (
            turn(168., 126., 54., 54., 0.),
            288. - 16. * ease(127., 185., d),
        ),
        211 | 212 => (
            turn(169., 89., 56., 29., 0.),
            250. - 12. * ease(105., 148., d),
        ),
        213 => (
            turn(166., 38., 32., 18., 22.),
            250. - 36. * ease(20., 50., d),
        ),
        214 | 215 => (
            turn(158., 40., 55., 46., 5.),
            302. - 75. * ease(20., 101., d),
        ),
        216 | 217 => (
            turn(162., 34., 64., 47., 18.),
            277. - 37. * ease(53., 97., d),
        ),
        227 => (
            turn(182., 104., 102., 68., 6.),
            346. - 39. * ease(36., 176., d),
        ),
        233 | 234 => (
            turn(194., 33., 66., 72., 16.),
            323. - 37. * ease(42., 94., d),
        ),
        251 => (
            turn(160., 76., 59., 67., 0.),
            287. - 36. * ease(41., 105., d),
        ),
        255 => (
            turn(169., 48., 66., 56., 21.),
            282. - 45. * ease(14., 106., d),
        ),
        326 | 327 => (
            turn(152., 32., 95., 79., 16.),
            347. - 79. * ease(36., 116., d),
        ),
        _ => (
            turn(147., 27., 84., 81., 5.),
            327. - 67. * ease(46., 98., d),
        ),
    };
    [a, b.max(a + 7.)]
}

// Place a native pixel along the camera ray, with a small projection
// correction for the chosen oblique view. Heights here are in map pixels.
fn upright([x, y]: Uv, z: f32) -> Point {
    [x - 0.085 * z, y + 0.706 * z, z]
}

fn wall(map: &Map<'_>, xy: Uv) -> Point {
    let [x, y] = xy;
    let [sill, lip] = edges(map, x);
    let above = (sill - y).max(0.);
    let d = (x - map.width as f32 * 0.5).abs();
    let mut z = above * 1.1;
    if map.id == 202 && above > 0. {
        // Wooden jambs and the notice boards in front of the brickwork.
        let jamb = 1. - ease(3., 7., (d - 49.).abs()).min(ease(3., 7., (d - 146.).abs()));
        let sign =
            (1. - ease(35., 40., (d - 96.).abs())) * ease(125., 134., y) * ease(196., 186., y);
        z += (7. * jamb + 11. * sign) * ease(0., 8., above);
    }
    if y > lip {
        // A short upward rim before the near wall drops away.
        let t = y - lip;
        z = 7.5 * ease(0., 9., t) - 0.58 * (t - 12.).clamp(0., 25.);
    }
    let mut p = upright(xy, z);
    if y > lip {
        p[1] -= z * 0.12;
    }
    p
}

fn environment(m: &mut Model, map: &Map<'_>) {
    let h = map.height as f32;
    let column = |x: f32| {
        let [a, b] = edges(map, x);
        [
            0.,
            (a - 102.).max(0.),
            a - 70.,
            a - 60.,
            a - 42.,
            a - 29.,
            a - 12.,
            a - 6.,
            a,
            b,
            b + 9.,
            b + 15.,
            (b + 38.).min(h),
            h,
        ]
    };
    // Author all strips at the same column boundaries. Adjacent walls,
    // paths and balconies share their boundary vertices exactly.
    let mut x = 0i32;
    while x < map.width {
        let r = (x + 4).min(map.width);
        let a = column(x as f32);
        let b = column(r as f32);
        for i in 1..a.len() {
            let quad = [
                [x as f32, a[i - 1]],
                [r as f32, b[i - 1]],
                [r as f32, b[i]],
                [x as f32, a[i]],
            ];
            let y0 = a[i - 1].min(b[i - 1]).floor() as i32;
            let y1 = a[i].max(b[i]).ceil() as i32;
            if (y0..y1).all(|y| (x..r).all(|u| map.back(u, y) == map.back(0, 0))) {
                continue;
            }
            m.quad(quad.map(|uv| wall(map, uv)), Paint::Backing(quad));
        }
        x = r;
    }
}

#[derive(Clone, Copy)]
struct Prop {
    area: [i32; 4],
    base: f32,
    scale: f32,
    relief: f32,
}
impl Prop {
    fn contains(self, x: i32, y: i32) -> bool {
        let [l, t, r, b] = self.area;
        (l..r).contains(&x) && (t..b).contains(&y)
    }
    fn position(self, uv: Uv) -> Point {
        let [l, _, r, _] = self.area;
        let f = (uv[0] * 2. - (l + r) as f32) / (r - l) as f32;
        let rise = (self.base - uv[1]).max(0.);
        let z = rise * self.scale + self.relief * (1. - f * f) * ease(0., 14., rise);
        upright(uv, z + 1.5)
    }
}

fn furniture(id: u16) -> &'static [Prop] {
    const fn item(area: [i32; 4], base: f32, scale: f32, relief: f32) -> Prop {
        Prop {
            area,
            base,
            scale,
            relief,
        }
    }
    match id {
        201 => const { &[item([182, 21, 222, 184], 183., 1.02, 1.5)] },
        202 => {
            const {
                &[
                    item([317, 30, 346, 180], 178., 1.04, 1.5),
                    item([346, 122, 382, 188], 183., 1.03, 1.5),
                    item([149, 198, 213, 258], 253., 1.08, 4.),
                    item([484, 187, 547, 230], 231., 1.12, 3.),
                    item([484, 230, 547, 258], 254., 0.84, 5.),
                ]
            }
        }
        203..=206 => {
            const {
                &[
                    item([309, 20, 341, 173], 168., 1.03, 1.3),
                    item([190, 150, 266, 242], 236., 0.96, 9.),
                    item([385, 128, 455, 192], 188., 1.10, 3.),
                ]
            }
        }
        207 | 208 => {
            const {
                &[
                    item([127, 167, 160, 216], 211., 1.04, 2.),
                    item([247, 167, 280, 216], 211., 1.04, 2.),
                    item([82, 177, 128, 238], 231., 0.86, 5.),
                    item([280, 177, 326, 238], 231., 0.86, 5.),
                ]
            }
        }
        _ => &[],
    }
}

fn foreground(m: &mut Model, map: &Map<'_>) {
    let objects = furniture(map.id);
    // Four-pixel cut-outs retain the original one-pixel alpha.
    for y in (0..map.height).step_by(4) {
        for x in (0..map.width).step_by(4) {
            if (y..y + 4).all(|v| (x..x + 4).all(|u| map.front(u, v) == 0)) {
                continue;
            }
            let [u, v] = [x as f32, y as f32];
            let quad = [[u, v], [u + 4., v], [u + 4., v + 4.], [u, v + 4.]];
            let center = objects.iter().find(|f| f.contains(x + 2, y + 2));
            let points = if let Some(obj) = center {
                quad.map(|uv| obj.position(uv))
            } else {
                quad.map(|uv| {
                    let mut p = wall(map, uv);
                    let support = if p[2] > 1. { 8. } else { 2.8 };
                    p[1] += support * 0.52;
                    p[2] += support;
                    p
                })
            };
            m.quad(points, Paint::Cutout(quad));
        }
    }
}

pub(super) fn build(m: &mut Model, map: &Map<'_>) {
    environment(m, map);
    foreground(m, map);
}
