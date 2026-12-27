use super::*;
use crate::batch::{Batch, Camera};

#[test]
fn rigid_foregrounds_never_fold_the_floor_or_open_a_reserved_hole() {
    let mut scene = Landscape::default();
    for (reserved, blocked, raised) in [
        (false, true, true),
        (false, false, false),
        (true, true, false),
    ] {
        scene
            .rebuild(300, (352, 240), |x, y| {
                let front = (9..=14).contains(&x) && (7..=13).contains(&y);
                Some(
                    [Patch {
                        blocked: Some(blocked && front),
                        coverage: if front { 16 } else { 0 },
                        reserved,
                    }; 4],
                )
            })
            .unwrap();
        assert!(scene.points.iter().all(|p| p.shape[0].height == 0.));
        let level = |x: usize, y: usize| scene.points[y * scene.pitch + x].shape[1].height;
        assert_eq!(level(18, 14) > 0., raised);
        assert_eq!(level(18, 14), level(29, 14));
        assert_eq!(level(20, 28), 0.);
        assert_eq!(level(15, 14), 0.);
    }
}

#[test]
fn an_ambiguous_full_foreground_does_not_break_the_crop_at_any_edge() {
    let mut scene = Landscape::default();
    scene
        .rebuild(300, (432, 432), |_, _| {
            Some(
                [Patch {
                    coverage: 16,
                    ..Patch::default()
                }; 4],
            )
        })
        .unwrap();
    let mut data = Vec::new();
    for at in [(0, 0), (176, 240), (3, 7), (157, 13)] {
        data.clear();
        let back = scene.emit(&mut data, at).unwrap();
        assert!(back >= 2160);
        assert!(data.len() / 12 > back);
        assert!(data.len() / 12 <= 32768 - 42);
    }
}

#[test]
fn an_unreadable_tile_cannot_republish_the_previous_place() {
    let mut scene = Landscape::default();
    let mut batch = Batch::default();
    scene
        .rebuild(0, (264, 192), |_, _| Some([Patch::default(); 4]))
        .unwrap();
    batch.begin();
    batch.ground(&scene, Camera::default()).unwrap();
    assert!(batch.seal());
    assert_eq!(batch.packet().unwrap()[12], 1);
    assert_eq!(
        scene.rebuild(1, (264, 192), |_, _| None),
        Err(Error::Incomplete)
    );
    batch.begin();
    assert!(batch.ground(&scene, Camera::default()).is_err());
    assert!(batch.packet().is_none());
}
