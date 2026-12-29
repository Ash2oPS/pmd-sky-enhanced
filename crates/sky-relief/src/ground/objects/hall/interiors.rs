//! The secondary rooms use the same projected ink as the guild. Only a
//! matching foreground owns props. Do not mask an unrecognised layout.
use super::{Map, Model, Paint, Point, Rect, Uv, band, cap, rect, relief, ring, upright};

mod cave;
mod gate;
mod home;
mod tavern;
#[cfg(test)]
mod tests;
mod wood;

fn recognised(map: &Map<'_>) -> bool {
    let (ink, gaps): (&[[i32; 2]], &[[i32; 2]]) = match map.id {
        227 => (
            &[
                [215, 206],
                [264, 255],
                [431, 255],
                [480, 206],
                [156, 180],
                [527, 245],
                [402, 150],
            ],
            &[[350, 220], [505, 205]],
        ),
        233 => (
            &[[208, 148], [224, 137], [248, 155], [256, 155], [296, 143]],
            &[[286, 160]],
        ),
        234 => (
            &[[208, 148], [224, 137], [296, 143]],
            &[[248, 155], [256, 155], [252, 118]],
        ),
        251 => (
            &[
                [288, 203],
                [180, 172],
                [174, 236],
                [328, 98],
                [312, 150],
                [350, 264],
                [252, 137],
            ],
            &[[260, 163], [340, 238]],
        ),
        255 => (
            &[
                [276, 184],
                [334, 164],
                [357, 184],
                [320, 142],
                [249, 125],
                [247, 234],
            ],
            &[[238, 121], [231, 129], [301, 213]],
        ),
        326 => (
            &[[290, 100], [309, 112], [342, 243], [148, 211], [249, 125]],
            &[[185, 128], [220, 140]],
        ),
        327 => (
            &[
                [290, 100],
                [309, 112],
                [342, 243],
                [148, 211],
                [249, 125],
                [185, 128],
                [220, 140],
            ],
            &[[255, 144]],
        ),
        328 => (
            &[
                [135, 58],
                [262, 86],
                [257, 161],
                [163, 208],
                [235, 212],
                [297, 145],
            ],
            &[[185, 161], [226, 100]],
        ),
        _ => return false,
    };
    ink.iter().all(|&[x, y]| map.front(x, y) != 0)
        && gaps.iter().all(|&[x, y]| map.front(x, y) == 0)
}

// Repair only the footprints reserved for the furniture. The original upper
// plane retains the exact composite, even where we replace the receiver.
pub(super) fn floor(map: &Map<'_>, x: i32, y: i32) -> Option<u8> {
    match map.id {
        227 if (136..=286).contains(&y) => tavern::floor(map, x, y),
        251 if (80..=275).contains(&y) => home::floor(map, x, y),
        _ => None,
    }
}

pub(super) fn build(m: &mut Model, map: &Map<'_>) -> &'static [Rect] {
    if !recognised(map) {
        return &[];
    }
    match map.id {
        227 => tavern::build(m),
        233 | 234 => gate::build(m, map.id == 234),
        251 => home::build(m),
        255 => cave::hideout(m, map),
        326 | 327 => cave::camp(m, map),
        328 => cave::spring(m, map),
        _ => &[],
    }
}
