use super::*;
use crate::ground::objects::number;

#[test]
fn the_canopy_casts_on_grass_without_a_dark_shelf_across_the_trail() {
    let mut m = Model::default();
    let layers = vec![[1, 2]; 504 * 384];
    m.build(218, (504, 384), &layers).unwrap();
    let opacity = |x: usize, y: usize| m.floor[x + y * 504] >> 24;
    assert!((350..385).any(|x| opacity(x, 160) > 100));
    assert!((340..396).all(|x| (192..205).all(|y| opacity(x, y) < 40)));
}

#[test]
fn night_shifts_the_entire_shelter_and_its_live_uvs_together() {
    let mut day = Model::default();
    let mut night = Model::default();
    day.build(222, (528, 384), &vec![[18, 0]; 528 * 384])
        .unwrap();
    night
        .build(223, (744, 384), &vec![[18, 0]; 744 * 384])
        .unwrap();
    assert_eq!(day.faces.len(), night.faces.len());
    assert!(day.faces.len() < 4500);
    for (a, b) in day.faces.iter().zip(&night.faces) {
        let brush = a.words[4] >> 24 & 15;
        assert_eq!(brush, b.words[4] >> 24 & 15);
        for ([x, y, z], [u, v, w]) in a.points().into_iter().zip(b.points()) {
            assert!((u - x - 216.).abs() <= 1. / 32.);
            assert_eq!([y, z], [v, w]);
        }
        if matches!(brush, 3 | 4) {
            for (&left, &right) in a.words[8..].iter().zip(&b.words[8..]) {
                assert!((number(right) - number(left) - 216.).abs() <= 1. / 32.);
                assert_eq!(left >> 16, right >> 16);
            }
        }
    }
}

#[test]
fn a_tall_crop_keeps_the_lower_wall_swatches_within_the_atlas() {
    let mut m = Model::default();
    m.build(222, (528, 384), &vec![[18, 0]; 528 * 384]).unwrap();
    // With an origin at y=192 the first row in the atlas is y=112.
    // In a fast upward pan, fragments below the shelf are already visible.
    for face in &m.faces {
        if face.words[4] >> 24 & 15 == 3 && face.bounds[1] >= 136 && face.bounds[0] >= 305 {
            assert!(face.words[8..].iter().all(|v| number(*v >> 16) >= 112.));
        }
    }
}
