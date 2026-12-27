//! Relief for fixed-room paintings. Coordinates are map pixels, including
//! the painted margin. The two versions of the tower summit have their own
//! renderer. No room actions or collision rules are inferred here.
use super::{bump, ramp};

pub(crate) fn arena(theme: u16) -> Option<(u16, u16)> {
    Some(match theme {
        170 | 191 => (456, 480),
        171 => (696, 648),
        172 => (648, 624),
        173 | 180 => (552, 504),
        174 => (600, 600),
        175 => (696, 504),
        176 => (648, 528),
        177 => (552, 744),
        178 => (504, 528),
        181 => (600, 648),
        182 => (552, 576),
        184 | 185 | 195 => (504, 504),
        186 => (456, 504),
        187 => (456, 432),
        188 => (504, 408),
        189 => (504, 480),
        190 | 198 => (504, 456),
        192 | 194 => (456, 456),
        193 => (456, 528),
        196 | 197 => (552, 552),
        _ => return None,
    })
}

// Only full-size, pixel-identical views. Map 36 looks similar to arena
// 174, but the two paintings are not interchangeable.
pub(crate) fn counterpart(id: u16, size: (u16, u16)) -> Option<u16> {
    let theme = match id {
        13 => 170,
        17 => 171,
        28 => 172,
        31 => 173,
        44 => 175,
        49 => 176,
        58 => 177,
        66 => 178,
        76 => 180,
        87 => 181,
        103 => 182,
        106 => 184,
        107 => 198,
        112 => 185,
        115 | 116 => 186,
        120 => 187,
        124 => 188,
        132 | 133 => 189,
        140 => 190,
        144 => 191,
        146 => 192,
        147 => 193,
        149 => 194,
        167 => 195,
        _ => return None,
    };
    (arena(theme)? == size).then_some(theme)
}

fn distance(x: f32, y: f32) -> f32 {
    (x * x + y * y).sqrt()
}

// Two staggered rows of rounded facets. A facet reaches zero with a flat
// tangent before the coordinate wraps, even on a cropped strip of wall.
fn facets(x: f32, y: f32) -> f32 {
    let u = 2. * (x - x.round()).abs();
    let v = 2. * (y - y.round()).abs();
    bump(1.16 * u, 1.16 * v) + 0.78 * bump(1.3 * (1. - u), 1.3 * (1. - v))
}

fn wall(edge: f32, u: f32, v: f32) -> f32 {
    ramp(0., 60., edge) * (32. + 7.5 * facets(u, v))
}

// Exposed rim, with the nearer lip kept low enough to see into the arena.
fn rim(u: f32, v: f32, radius: f32, width: f32, scale: f32) -> f32 {
    let d = distance(u, v) - radius;
    let ridge = wall(d, u / scale, v / 64.);
    let fade = ramp(width * 0.50, width + 25., d);
    ridge * (1. - fade) * (1. - 0.52 * ramp(-42., 100., v))
        - 9. * ramp(width * 0.74, width + 43., d)
}

fn coast(a: f32, y: f32) -> f32 {
    // The sea enters between two shelves. The stacks at the mouth are
    // separate from the shelves, including the two smaller outcrops.
    let gap = ramp(165., 228., y) * ramp(311., 248., y);
    let shelf = wall((a - 79.).max(y - 390.), a / 96., (y - 43.) / 90.);
    let stacks =
        22. * bump(a / 31., (y - 71.) / 27.) + 10. * bump((a - 34.) / 14., (y - 105.) / 14.);
    let stones = 9. * bump((a - 72.) / 15., (y - 228.) / 15.)
        + 10. * bump((a - 55.) / 16., (y - 396.) / 17.);
    shelf * ramp(16., 86., y) * (1. - gap) + stacks + stones
}

fn woodland(x: f32, y: f32) -> f32 {
    // Split the canopies at the western path. Uprights repeat under two
    // runs of lintels at different depths.
    let grove = wall(
        (x - 371.).max(71. - y).max(y - 384.),
        (x - 23.) / 96.,
        (y - 39.) / 96.,
    );
    let lintel = |v: f32| {
        let span = ramp(24., 84., v) * ramp(138., 92., v);
        span * (31. + 6. * facets((x - 36.) / 48., 0.))
    };
    grove
        .max(lintel(y) * ramp(391., 332., x))
        .max(lintel(y - 240.) * ramp(151., 94., x))
}

fn temple(a: f32, y: f32) -> f32 {
    let ribs = 7. * facets((a - 72.) / 144., (y - 100.) / 96.);
    let rear = ramp(166., 80., y) * (47. + ribs);
    let side = ramp(148., 205., a) * (34. + 5. * facets((a - 190.) / 72., (y - 225.) / 48.));
    let pillars = 29. * bump((a - 164.) / 40., (y - 137.) / 38.);
    rear.max(side).max(pillars).max(28. * ramp(524., 572., y))
}

fn volcanic_island(a: f32, y: f32) -> f32 {
    let foot = 478. - 86. * ramp(30., 107., a);
    let drop = -25. * ramp(0., 70., (y - foot).max(a - 150.));
    let crown = wall((152. - y).min(157. - a), a / 72., (y - 98.) / 65.);
    let sides = 11. * bump((a - 146.) / 20., 0.) * ramp(82., 156., y) * ramp(433., 374., y);
    crown * ramp(28., 83., y) + sides + drop
}

fn peak(u: f32, y: f32) -> f32 {
    // Summit, three crags and the descending near face. The distant
    // mountain silhouettes share one depth so the mist stays continuous.
    let v = y - 244.;
    let ledge = distance(u, if v < 0. { 0.64 * v } else { v }) - 108.;
    let top = 36. * bump(u / 51., (y - 105.) / 49.);
    let crags = 23. * bump((u + 85.) / 32., (y - 238.) / 39.)
        + 18. * bump((u - 60.) / 26., (y - 308.) / 28.);
    top + crags - 38. * ramp(0., 79., ledge)
}

fn badlands(u: f32, y: f32, long: bool) -> f32 {
    // Two rows of weathered pillars surround a clear, narrow pass. The
    // longer room has an extra section between the two rows.
    let a = u.abs();
    let lower = y - if long { 72. } else { 0. };
    let pile = |x: f32, v: f32| {
        let crown = 25. * bump(x / 39., v / 41.);
        let chips = 13. * bump((x.abs() - 21.) / 21., (v - 18.) / 21.);
        crown.max(chips)
    };
    let north = pile(u + 84., y - 116.).max(pile(u - 76., y - 123.));
    let south = pile(u + 83., lower - 334.).max(pile(u - 84., lower - 330.));
    let east = if long { 267. } else { 219. };
    let sides = pile(u + 120., lower - 251.).max(pile(u - 121., y - east));
    let back = pile(a - 105., y - 38.).max(pile(a - 183., y - 78.));
    let outer = pile(a - 187., y - 235.).max(pile(a - 158., lower - 337.));
    let front = pile(u + 48., lower - 390.).max(pile(u - 121., lower - 410.));
    north.max(south).max(sides).max(back).max(outer).max(front)
}

pub(crate) fn height(theme: u16, x: f32, y: f32) -> f32 {
    let Some((w, _)) = arena(theme) else {
        return 0.;
    };
    let u = x - f32::from(w) * 0.5;
    let a = u.abs();
    let z = match theme {
        170 => coast(a, y),
        171 => {
            let door = 34. * bump(a / 48., 0.);
            let edge = (a - 130.).max(120. - y - door).max(y - 436.);
            wall(edge, (x - 22.) / 72., (y - 45.) / 96.)
        }
        172 => {
            let passage = (0.72 * y - 50.).clamp(54., 158.);
            let near = y - 503. - 48. * ramp(82., 13., a);
            wall((a - passage).max(near), (x - 28.) / 96., y / 106.) - 17. * ramp(115., 51., y)
        }
        173 => {
            let mound = |x: f32, v: f32, w: f32, h: f32| bump((a - x) / w, (y - v) / h);
            let ridge = 29. * mound(0., 56., 84., 65.) + 26. * mound(94., 73., 48., 66.);
            let ledges = mound(154., 176., 51., 56.).max(mound(142., 306., 40., 28.));
            let stone = 18. * bump((u - 36.) / 25., (y - 236.) / 29.);
            ridge.max(22. * ledges).max(stone) + 18. * mound(0., 425., 52., 44.)
        }
        174 => {
            let cliff = wall((a - 130.).max(y - 485.), a / 74., y / 72.);
            let pillars = 40. * bump((a - 140.) / 56., 0.) * ramp(129., 64., y);
            cliff * ramp(158., 221., y) + pillars + 13. * bump((a - 225.) / 21., (y - 47.) / 36.)
        }
        175 => {
            let edge = (a - 151. + 48. * ramp(257., 346., y)).max(124. - y);
            let entry = y - 386. - 45. * ramp(72., 12., a);
            let prisms = 24. * bump((a - 130.) / 37., (y - 119.) / 33.);
            // Two oblique crystals cross above the southern entrance.
            let cross =
                11. * bump(a / 98., ((y - 422.).abs() - 0.59 * a) / 17.) * ramp(376., 399., y);
            wall(edge.max(entry), (x - 59.) / 96., (y - 44.) / 96.)
                .max(prisms)
                .max(cross)
        }
        176 => {
            let gap = ramp(155., 219., y) * ramp(320., 259., y);
            let edge = (a - 126.).max(121. - y).max(y - 380.);
            wall(edge, x / 100., y / 96.) * (1. - gap)
        }
        177 => {
            let entrance = 115. - y - 48. * ramp(84., 24., a);
            let edge = (a - 127.).max(entrance).max(y - 600.);
            // Projections alternate between the two rows of pools.
            let row = (y - if u > 0. { 242. } else { 362. }) / 240.;
            let crag = 17. * bump((a - 113.) / 28., (row - row.round()) * 8.);
            let ridge = wall(edge, a / 95., (y - 70.) / 120.) * ramp(733., 638., y);
            ridge.max(crag * ramp(164., 212., y))
        }
        178 => woodland(x, y),
        180 => rim(u, y - 264., 124., 113., 64.),
        181 => temple(a, y),
        182 => volcanic_island(a, y),
        184 => rim(u, y - 264., 124., 84., 76.),
        185 => {
            let throat = 0.96 - 0.55 * ramp(87., 8., a) * ramp(167., 62., y);
            rim(u, y - 276., 126., 92., 78.) * throat
        }
        186 => {
            let edge = a - 103. + 18. * facets(0., (y - 204.) / 96.);
            let shard = bump((a - 41.) / 27., (y - 69.) / 47.);
            wall(edge, a / 133., (y - 48.) / 192.).max(16. * shard)
        }
        187 => {
            let edge = a - 99. + 38. * ramp(266., 351., y);
            wall(edge, (x - 36.) / 96., (y - 126.) / 192.)
        }
        188 => {
            let edge = (a - 110.).max(119. - y).max(y - 284.);
            let gap = ramp(161., 228., y) * ramp(322., 255., y);
            let crystal = bump((a - 133.) / 32., (y - 151.) / 34.);
            (wall(edge, x / 95., (y - 47.) / 145.) * (1. - gap)).max(22. * crystal)
        }
        189 => peak(u, y),
        190 => {
            let width = 60. + 48. * ramp(181., 252., y) - 46. * ramp(367., 448., y);
            wall(a - width, a / 84., (y - 20.) / 90.)
        }
        191 => {
            let mut steps = 0.;
            for edge in [180., 193., 206.] {
                steps += 4. * (ramp(edge + 6., edge - 5., y) - ramp(edge + 184., edge + 196., y));
            }
            let stack = bump((a - 82.) / 18., (y - 110.) / 28.);
            wall(a - 107., (a - 168.) / 72., y / 96.) + steps + 12. * stack
        }
        192..=194 => badlands(u, y, theme == 193),
        195 => {
            let edge = distance(u, y - 270.);
            let stones = 11. * bump((a - 110.) / 30., (y - 191.) / 32.);
            stones - 27. * ramp(122., 186., edge)
        }
        196 | 197 => {
            let edge = (a - 151.).max(165. - y).max(y - 395.);
            let pools = 14. * bump((u - 72.) / 25., (y - 179.) / 23.);
            let foliage = 8. * bump((u + 96.) / 63., (y - 269.) / 18.);
            wall(edge, x / 84., y / 73.) * ramp(117., 48., edge) + pools + foliage
        }
        198 => rim(u, y - 252., 105., 89., 92.),
        _ => 0.,
    };
    z.clamp(-40., 60.)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_known_equivalent_paintings_share_the_mesh() {
        assert_eq!(counterpart(13, (456, 480)), Some(170));
        assert_eq!(counterpart(13, (456, 504)), None);
        assert_eq!(counterpart(36, (600, 600)), None);
        for id in [132, 133] {
            assert_eq!(counterpart(id, (504, 480)), Some(189));
        }
        for theme in [169, 179, 183, 199] {
            assert_eq!(arena(theme), None);
        }
    }

    #[test]
    fn entrances_and_the_foot_of_each_landmark_stay_open() {
        let z = height;
        assert!(z(170, 228., 72.) > z(170, 228., 156.));
        assert!(z(174, 160., 48.) > z(174, 300., 48.));
        assert!(z(175, 348., 420.) > z(175, 348., 396.));
        assert!(z(189, 252., 104.) > 30. && z(189, 252., 440.) < -30.);
        for (t, x, y) in [
            (173, 156., 276.),
            (175, 276., 372.),
            (192, 180., 300.),
            (193, 180., 372.),
        ] {
            assert_eq!(z(t, x, y), 0.);
        }
    }

    #[test]
    fn all_painted_meshes_respect_the_slope_limits() {
        let mut count = 0;
        for t in 170..=198 {
            let Some((w, h)) = arena(t) else {
                continue;
            };
            count += 1;
            assert_eq!(height(t, f32::from(w / 2), f32::from(h / 2)), 0.);
            for y in (0..=h).step_by(4).map(f32::from) {
                for x in (0..=w).step_by(4).map(f32::from) {
                    let z = height(t, x, y);
                    assert!((-40.0..=60.0).contains(&z));
                    assert!(
                        x == 0. || (z - height(t, x - 4., y)).abs() <= 4.5,
                        "x {t} {x} {y}"
                    );
                    assert!(
                        y == 0. || (z - height(t, x, y - 4.)).abs() <= 5.,
                        "y {t} {x} {y}"
                    );
                }
            }
        }
        assert_eq!(count, 27);
    }
}
