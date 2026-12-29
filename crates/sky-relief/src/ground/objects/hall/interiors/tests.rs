use super::*;
use crate::ground::objects::{Face, number};

fn placed(id: u16, width: i32, height: i32, layers: &[[u8; 2]]) -> Map<'_> {
    Map {
        id,
        width,
        height,
        layers,
    }
}

#[test]
fn the_counter_is_only_repainted_when_free_standing_props_take_over() {
    let mut cells = vec![[26, 0]; 696 * 456];
    fn room(p: &[[u8; 2]]) -> Map<'_> {
        placed(227, 696, 456, p)
    }
    let mut m = Model::default();
    assert!(build(&mut m, &room(&cells)).is_empty());
    assert!(m.faces.is_empty());
    assert_eq!(floor(&room(&cells), 203, 161), None);
    for (x, y) in [
        (215, 206),
        (264, 255),
        (431, 255),
        (480, 206),
        (156, 180),
        (527, 245),
        (402, 150),
    ] {
        cells[y * 696 + x] = [161, 89];
    }
    let map = room(&cells);
    let masks = build(&mut m, &map);
    assert!(masks.iter().all(|r| r.iter().all(|x| x % 4 == 0)));
    assert!(masks.contains(&[192, 188, 240, 236]));
    assert_eq!(floor(&map, 203, 161), Some(26));
    assert_eq!(floor(&map, 215, 206), Some(26));
    assert_eq!(floor(&map, 350, 220), None);
    // The leg, top and cup are distinct surfaces, not one raised decal.
    let all = m
        .faces
        .iter()
        .flat_map(|f| f.points())
        .filter(|p| (190.0..240.).contains(&p[0]) && (192.0..236.).contains(&p[1]))
        .map(|p| p[2]);
    for z in [0., 19., 26.5] {
        assert!(all.clone().any(|e| e == z));
    }
    // At the left edge of the room the opposite counter is cropped.
    // Its stacked boxes must not sample a lid from the far end of the bar.
    for f in &m.faces {
        if matches!((f.words[4] >> 24) & 15, 3 | 4) {
            for ([x, y, z], &uv) in f.points().into_iter().zip(&f.words[8..]) {
                assert!((x + 0.098 * z - number(uv)).abs() < 32.);
                assert!((y - 0.729 * z - number(uv >> 16)).abs() < 32.);
            }
        }
    }
    let count = m.faces.len();
    let mut different = cells.clone();
    different[220 * 696 + 350][1] = 4;
    assert!(build(&mut m, &room(&different)).is_empty());
    assert_eq!(floor(&room(&different), 215, 206), None);
    assert_eq!(m.faces.len(), count);
}

#[test]
fn open_gate_has_no_metal_across_the_gap_and_cannot_reuse_closed_ink() {
    let mut layers = vec![[7, 0]; 504 * 456];
    for (x, y) in [(208, 148), (224, 137), (296, 143)] {
        layers[y * 504 + x][1] = 20;
    }
    let mut m = Model::default();
    assert!(build(&mut m, &placed(233, 504, 456, &layers)).is_empty());
    assert!(!build(&mut m, &placed(234, 504, 456, &layers)).is_empty());
    let in_gap = |f: &Face| f.bounds[0] < 270 && f.bounds[2] > 234;
    assert!(!m.faces.iter().any(in_gap));
    m.clear();
    for x in [248, 256] {
        layers[155 * 504 + x][1] = 27;
    }
    assert!(build(&mut m, &placed(234, 504, 456, &layers)).is_empty());
    assert!(!build(&mut m, &placed(233, 504, 456, &layers)).is_empty());
    assert!(m.faces.iter().any(in_gap));
}

#[test]
fn a_new_spark_is_addressable_even_if_the_first_frame_was_transparent() {
    let mut layers = vec![[8, 0]; 504 * 432];
    for (x, y) in [(290, 100), (309, 112), (342, 243), (148, 211), (249, 125)] {
        layers[y * 504 + x][1] = 8;
    }
    for id in [326, 327] {
        if id == 327 {
            layers[128 * 504 + 185][1] = 171;
            layers[140 * 504 + 220][1] = 171;
        }
        let mut m = Model::default();
        let masks = build(&mut m, &placed(id, 504, 432, &layers));
        assert!(!masks.is_empty());
        for (x, y) in [(99, 168), (140, 100), (262, 82), (363, 100), (404, 168)] {
            assert_eq!(layers[(y * 504 + x) as usize][1], 0);
            assert!(
                masks
                    .iter()
                    .any(|&[l, t, r, b]| (l..r).contains(&x) && (t..b).contains(&y))
            );
            assert_eq!(
                m.faces
                    .iter()
                    .filter(|f| {
                        let w = &f.words;
                        let [u, v] = [x as f32 + 0.5, y as f32 + 0.5];
                        (w[4] >> 24) & 15 == 4
                            && number(w[8]) < u
                            && number(w[10]) > u
                            && number(w[8] >> 16) < v
                            && number(w[10] >> 16) > v
                    })
                    .count(),
                1
            );
        }
    }
}
