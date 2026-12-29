use super::super::{Face, PALETTE, number};
use super::*;
use crate::batch::{Batch, HEIGHT, LEFT, STRIDE, TOP};

fn foreground_area(face: &Face) -> Option<Rect> {
    let q = &face.words;
    if q[4] >> 24 & 15 != 4 {
        return None;
    }
    Some([
        number(q[8]) as i32,
        number(q[8] >> 16) as i32,
        number(q[10]) as i32,
        number(q[10] >> 16) as i32,
    ])
}

#[test]
fn guild_timbers_have_separate_feet_crosspieces_and_open_gaps() {
    // Synthetic mask, not a stored tile. The same upper floor has two
    // different points of contact, and no bridge between the two poles.
    let mut layers = vec![[7, 0]; 696 * 456];
    for (x, top, count, bottom) in [(331, 32, 11, 163), (365, 129, 4, 179)] {
        for y in top..=bottom + 1 {
            layers[y * 696 + x][1] = 178;
        }
        for n in 0..count {
            let at = (bottom - n * 12) * 696 + x;
            layers[at - 7..=at + 7].fill([7, 179]);
        }
    }
    let map = Map {
        id: 202,
        width: 696,
        height: 456,
        layers: &layers,
    };
    let mut m = Model::default();
    let regions = ladder::build(&mut m, &map);
    assert_eq!(regions.len(), 2);
    for f in &m.faces {
        assert!(foreground_area(f).is_none());
        assert!(f.bounds[2] < 350 || f.bounds[0] >= 350);
    }
    for (x, foot, count) in [(331., 175., 11), (365., 182., 4)] {
        assert!(
            m.faces
                .iter()
                .flat_map(Face::points)
                .any(|p| p[2] == 0. && (p[0] - x).abs() < 4. && (p[1] - foot).abs() < 4.)
        );
        let mut rungs = Vec::new();
        for f in &m.faces {
            // The first edge follows the cross-section, AD spans the log.
            let [a, _, _, b] = f.points();
            if (a[0] - b[0]).abs() < 18. || ((a[0] + b[0]) * 0.5 + 0.079 * a[2] - x).abs() > 4. {
                continue;
            }
            assert!((a[1] - b[1]).abs() > 2.);
            if rungs.iter().all(|z: &f32| (*z - a[2]).abs() > 7.) {
                rungs.push(a[2]);
            }
        }
        assert_eq!(rungs.len(), count);
    }
    // A filled aperture cannot inherit yesterday's freestanding ladder.
    layers[157 * 696 + 339][1] = 178;
    let map = Map {
        id: 202,
        width: 696,
        height: 456,
        layers: &layers,
    };
    m.clear();
    assert!(ladder::build(&mut m, &map).is_empty());
    assert!(m.faces.is_empty());
    foreground(&mut m, &map);
    assert!(
        m.faces
            .iter()
            .filter_map(foreground_area)
            .any(|[l, t, r, b]| (l..r).contains(&339) && (t..b).contains(&157))
    );
}

#[test]
fn background_animation_and_transparency_survive_the_sparse_repairs() {
    let mut layers = vec![[7, 0]; 648 * 432];
    layers[0] = [1, 0];
    layers[191 * 648 + 228] = [0, 188];
    let mut m = Model::default();
    m.build(204, (648, 432), &layers).unwrap();
    let mut b = Batch::default();
    let palette = std::array::from_fn(|i| 0xff11_2200 | i as u32);
    // Odd crop and two animation phases. One pixel has a missing floor,
    // the neighbouring one is live BG3 under a different piece of BG2.
    for (x, y) in [(119, 103), (205, 167), (227, 191)] {
        let j = (TOP + 191 - y) * STRIDE + LEFT + 228 - x;
        let k = j + HEIGHT * STRIDE;
        for back in [0xff51_0077, 0xff07_6634] {
            b.begin();
            let a = b.atlas_mut();
            a[j] = 0xff00_0000;
            a[k] = palette[188];
            a[j + 1] = back;
            a[k + 1] = palette[11];
            a[j + 2] = back;
            m.project(a, (x as i32, y as i32), &palette).unwrap();
            assert_eq!(a[PALETTE + 7], palette[7]);
            assert_eq!(a[j] & 0xffffff, palette[7] & 0xffffff);
            assert_eq!(a[k], palette[188]);
            assert_eq!(a[j + 1] & 0xffffff, back & 0xffffff);
            assert_eq!(a[k + 1], palette[11]);
            assert_eq!(a[k + 2], back & 0xffffff);
        }
    }
}

#[test]
fn even_a_spark_absent_on_entry_can_reach_the_burning_bowl() {
    let mut cells = vec![[7, 0]; 408 * 384];
    for (x, y) in [(102, 216), (105, 185), (143, 197), (262, 199), (303, 212)] {
        cells[y * 408 + x][1] = 166;
    }
    let mut m = Model::default();
    m.build(208, (408, 384), &cells).unwrap();
    for x in [136, 261] {
        assert_eq!(
            m.faces
                .iter()
                .filter_map(foreground_area)
                .filter(|[l, t, r, b]| (*l..*r).contains(&x) && (*t..*b).contains(&154))
                .count(),
            1
        );
    }
    m.build(207, (408, 384), &cells).unwrap();
    assert!(
        !m.faces
            .iter()
            .filter_map(foreground_area)
            .any(|[_, t, _, _]| t <= 154)
    );
}

#[test]
fn rear_bank_aliases_reveal_the_same_void_without_erasing_dark_ink() {
    assert!(outside(202, 1, 65));
    assert!(outside(209, 97, 1));
    assert!(!outside(202, 1, 49));
    assert!(!outside(203, 1, 65));
    assert!(!outside(202, 13, 65));
}
