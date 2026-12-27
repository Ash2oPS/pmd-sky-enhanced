//! Clean ground behind the market models. Work in each painting's native
//! coordinates, before palette animation. Keep the rear layer wherever it
//! contains real scenery, including the hedges behind the shop crests.
use super::Map;

// The flower on a tent and the pots on the ground share a palette.
fn crown(east: bool, x: i32, y: i32) -> bool {
    if east {
        matches!(
            (x, y),
            (336..=367, 24..=49)
                | (88..=119 | 584..=615, 48..=73)
                | (248..=279, 96..=121)
                | (16..=47, 336..=361)
        )
    } else {
        matches!(
            (x, y),
            (64..=95 | 416..=447, 64..=89)
                | (104..=135, 264..=289)
                | (496..=527, 336..=361)
        )
    }
}

fn sign(east: bool, x: i32, y: i32) -> bool {
    (152..184).contains(&y)
        && if east {
            matches!(x, 104..=127 | 584..=607)
        } else {
            matches!(x, 96..=119 | 400..=423)
        }
}

pub(super) fn floor(map: &Map<'_>, x: i32, y: i32) -> Option<u8> {
    let east = match (map.id, map.width, map.height) {
        (2 | 324, 672, 504) => true,
        (3 | 325, 552, 504) => false,
        _ => return None,
    };
    let front = map.front(x, y);
    let lift = match (east, front >> 4) {
        (_, 10) => crown(east, x, y),
        (true, 6) => y < 168,
        (true, 7 | 11) => x >= 464 && y < 184,
        (true, 8 | 9) | (false, 5 | 7..=9 | 11) => true,
        _ => false,
    };
    if front != 0 && !lift {
        return None;
    }

    // The eastern counters are also drawn into their rugs. Reflect the
    // intact hem, then continue the eight-pixel weave from the bottom row.
    if east && (160..184).contains(&y) && matches!(x, 144..=215 | 488..=551) {
        return Some(map.ink(x, if y < 168 { 359 - y } else { 184 + (y & 7) }));
    }

    // The dojo walls and their flanking rocks form one continuous drawing.
    // Restore both outcrops from the complete group directly north of them.
    if east && (320..344).contains(&y) && matches!(x, 424..=455 | 536..=567) && (x < 560 || y < 336)
    {
        let u = (x - 424).min(567 - x);
        return Some(map.back(480 + u, y - 80));
    }

    let back = map.back(x, y);
    let hidden = match back >> 4 {
        4 => sign(east, x, y),
        // The small flower stands beside the central path also use this bank.
        5 => y < 184 || y >= if east { 352 } else { 280 },
        7 if east => (464..576).contains(&x) && (80..160).contains(&y),
        9 if east => (256..288).contains(&x) && (312..344).contains(&y),
        1 | 11 if east => matches!(
            (x, y),
            (424..=559, 272..=319) | (560..=567, 280..=319) | (448..=543, 320..=359)
        ),
        _ => false,
    };
    if hidden || (lift && back == 0) {
        // Keep the eight-pixel phase. Two tents reach the shared map edge:
        // match the light riverbank and the little tuft in the other half.
        let (u, v) = match (east, x, y) {
            (true, 64..=71, 88..=111) => (64, 80),
            (false, 544..=551, 400..=407) => (544, 56),
            (true, _, _) => (320, 32),
            (false, _, _) => (176, 24),
        };
        Some(map.back(u + (x & 7), v + (y & 7)))
    } else {
        lift.then_some(back)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lift_tents_and_signs_but_keep_the_pots_and_fence() {
        let mut layers = vec![[11, 0]; 552 * 504];
        layers[72 * 552 + 80] = [3, 0xa1];
        layers[174 * 552 + 130] = [11, 0xa1];
        layers[166 * 552 + 108] = [0x42, 0];
        layers[166 * 552 + 32] = [0x42, 0];
        for id in [3, 325] {
            let map = Map {
                id,
                width: 552,
                height: 504,
                layers: &layers,
            };
            assert_eq!(floor(&map, 80, 72), Some(3));
            assert_eq!(floor(&map, 130, 174), None);
            assert_eq!(floor(&map, 108, 166), Some(11));
            assert_eq!(floor(&map, 32, 166), None);
        }
    }

    #[test]
    fn counters_reveal_their_own_rug_and_leave_the_path_intact() {
        let mut layers = vec![[11, 0]; 672 * 504];
        layers[199 * 672 + 180] = [101, 0];
        layers[185 * 672 + 520] = [125, 0];
        for id in [2, 324] {
            let map = Map {
                id,
                width: 672,
                height: 504,
                layers: &layers,
            };
            assert_eq!(floor(&map, 180, 160), Some(101));
            assert_eq!(floor(&map, 520, 177), Some(125));
            assert_eq!(floor(&map, 520, 184), None);
            assert_eq!(floor(&map, 180, 200), None);
        }
    }
}
