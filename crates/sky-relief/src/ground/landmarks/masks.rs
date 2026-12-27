//! Summit silhouettes. Use native palette slots and world coordinates so
//! a flash, fade or moving viewport cannot change the layer of a pixel.

pub(crate) fn sky(id: u16, k: usize) -> bool {
    match id {
        69 => matches!(k, 10 | 78 | 161..=175),
        70..=72 | 179 => {
            matches!(k, 56 | 97..=111 | 167) || matches!((id, k), (70, 119) | (71, 120))
        }
        73 | 183 => matches!(k, 56 | 97..=111 | 151 | 169 | 190),
        _ => false,
    }
}

// Piecewise-linear edges of a fractured shaft, from its highest chip to
// the full cylinder. Bounds are inclusive and relative to the shaft axis.
fn broken(x: i32, y: i32, edges: &[(i32, i32, i32)]) -> bool {
    let (mut top, mut left, mut right) = edges[0];
    if y < top {
        return false;
    }
    for &(bottom, a, b) in &edges[1..] {
        if y <= bottom {
            let span = bottom - top;
            let at = |u: i32, v: i32| u + ((v - u) * (y - top) + span / 2).div_euclid(span);
            return (at(left, a)..=at(right, b)).contains(&x);
        }
        (top, left, right) = (bottom, a, b);
    }
    true
}

fn column(id: u16, x: i32, y: i32) -> bool {
    let west = x < 276;
    let north = y < 264;
    let dx = x - if west { 168 } else { 384 };
    let row = y - if north { 144 } else { 312 };
    let radius = dx.max(-1 - dx);
    if radius >= 18 || !(0..109).contains(&row) {
        return false;
    }
    if row < 68 {
        // North-east and south-west start broken. The other shafts fall
        // separately, exposing different, asymmetric fractures.
        let edges: &[_] = match (north, west, id) {
            (true, true, 69 | 71) => &[
                (38, 1, 4),
                (39, -7, 6),
                (47, -14, 6),
                (50, -14, 11),
                (54, -14, 13),
            ],
            (false, false, 69..=71) => &[
                (35, 2, 6),
                (39, 0, 9),
                (44, -3, 13),
                (47, -3, 13),
                (48, -7, 13),
                (54, -14, 13),
            ],
            _ if north != west => &[
                (32, -4, 4),
                (33, -5, 5),
                (34, -8, 7),
                (35, -9, 8),
                (36, -10, 7),
                (37, -12, 7),
                (38, -13, 9),
                (39, -13, 9),
                (40, -13, 11),
                (41, -13, 13),
                (42, -14, 13),
            ],
            _ => &[],
        };
        if !edges.is_empty() {
            return radius < 14 && (row >= 54 || broken(dx, row, edges));
        }
    }
    // Capital, fluting, lower collar and rounded foot. Keep the square
    // plinth on the deck even when the column stands clear of it.
    let r = match row {
        0..=9 => [0, 5, 8, 10, 12, 13, 14, 15, 15, 16][row as usize],
        10..=20 => 17,
        21..=22 => 16,
        23..=24 => 15,
        68..=71 | 90..=93 => [15, 16, 17, 17][if row < 90 { row - 68 } else { row - 90 } as usize],
        72..=79 | 94..=98 => 18,
        80..=85 => [17, 16, 16, 15, 14, 14][(row - 80) as usize],
        99..=108 => [17, 17, 16, 15, 14, 13, 12, 11, 10, 10][(row - 99) as usize],
        _ => 14,
    };
    radius < r
}

pub(crate) fn part(id: u16, x: i32, y: i32, is_sky: bool) -> u8 {
    if !(0..552).contains(&x) || !(0..576).contains(&y) {
        return 0;
    }
    // Four isolated chips share a sky entry on the golden, broken deck.
    if is_sky && !(id == 69 && matches!((x, y), (191, 162) | (401, 179) | (413, 183) | (412, 184)))
    {
        return 0;
    }
    let r = (x - 276).max(275 - x);
    if r >= 204 || y < 48 || (y < 144 && r >= 68) {
        return 1; // Suspended rocks.
    }
    if r < 60 && (50..176).contains(&y) && (y < 144 || r >= 28 + 8 * ((y - 144) / 8)) {
        return 4; // The opening widens at each stair tread.
    }
    if column(id, x, y) { 3 } else { 2 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cutscene_and_battle_use_matching_sky_slots() {
        for k in 0..256 {
            assert_eq!(sky(72, k), sky(179, k));
            assert_eq!(sky(73, k), sky(183, k));
        }
        assert!(sky(70, 119) && !sky(71, 119) && sky(71, 120));
        assert!(sky(69, 161) && !sky(69, 95) && !sky(69, 0));
        assert_eq!(part(69, 191, 162, true), 2);
    }

    #[test]
    fn only_the_shaft_and_round_foot_leave_the_deck() {
        let p = |id, x, y| part(id, x, y, false);
        assert_eq!([72, 70, 71].map(|id| p(id, 168, 160)), [3, 3, 2]);
        assert_eq!([72, 70, 71].map(|id| p(id, 384, 328)), [3, 2, 2]);
        assert_eq!(p(72, 384, 176), 3);
        assert_eq!(p(72, 168, 343), 2);
        assert_eq!(p(69, 168, 242), 3);
        assert_eq!(p(69, 384, 410), 3);
        assert_eq!(p(69, 384, 424), 2);
    }

    #[test]
    fn portal_follows_the_staircase_and_sky_has_priority() {
        assert_eq!(part(72, -1, 20, false), 0);
        assert_eq!(part(72, 100, 75, false), 1);
        assert_eq!(part(72, 100, 75, true), 0);
        assert_eq!(part(72, 276, 60, true), 0);
        for y in [144, 152, 160, 168] {
            let edge = 304 + (y - 144);
            assert_eq!(part(72, edge, y, false), 4);
            assert_eq!(part(72, edge - 1, y, false), 2);
        }
    }
}
