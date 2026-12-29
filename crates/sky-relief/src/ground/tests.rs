use super::*;
use crate::batch::{Batch, Camera};

fn silhouette(sample: impl Fn(usize, usize) -> Patch) -> Landscape {
    let mut scene = Landscape::default();
    scene
        .rebuild(300, (352, 240), |x, y| {
            Some(std::array::from_fn(|i| {
                sample(2 * x + i % 2, 2 * y + i / 2)
            }))
        })
        .unwrap();
    scene
}

#[test]
fn touching_crowns_and_thin_links_do_not_move_the_rear_foot() {
    for (offset, bridge) in [(0, 0), (3, 5), (3, 16)] {
        let scene = silhouette(|x, y| {
            let rear = (6..18).contains(&x) && (6..20).contains(&y);
            let near = (18 + offset..34).contains(&x) && (20..40).contains(&y);
            let link = (18..18 + offset).contains(&x) && y == 19;
            let leaf = x == 5 && y == 5;
            Patch {
                coverage: if rear || near {
                    16
                } else if link {
                    bridge
                } else if leaf {
                    3
                } else {
                    0
                },
                ..Patch::default()
            }
        });
        let z = |x: usize, y: usize| scene.points[y * scene.pitch + x].shape[1].height;
        assert_eq!(z(12, 20), 0.);
        assert_eq!(z(26, 40), 0.);
        assert!(z(12, 8) > 24.);
        assert!(z(26, 24) > 24.);
        assert!(z(5, 5) >= z(6, 6));
        assert!(scene.points.iter().all(|p| p.shape[0].height == 0.));
    }
}

#[test]
fn narrow_ground_trim_cannot_cast_a_wall_shadow_across_a_path() {
    let scene = silhouette(|x, y| {
        let tree = (8..24).contains(&x) && (12..32).contains(&y);
        let rim = y == 15 && (24..55).contains(&x) || x == 55 && (15..49).contains(&y);
        let flower = (25..29).contains(&x) && (14..18).contains(&y);
        let ink = tree || rim || flower;
        Patch {
            blocked: Some(ink),
            coverage: if ink { 16 } else { 0 },
            ..Patch::default()
        }
    });
    let at = |x: usize, y: usize| scene.points[y * scene.pitch + x];
    assert_eq!(at(16, 32).shape[1].height, 0.);
    assert_eq!(at(25, 14).shape[1].height, 0.);
    assert_eq!(at(42, 15).shape[1].height, 0.);
    assert!((17..42).all(|y| at(42, y).packed[0] >> 24 == 0));
    assert!(at(20, 33).packed[0] >> 24 > 0);
    assert_eq!(at(15, 17).packed[1] >> 24, 0);
}

#[test]
fn a_small_reserved_hole_and_suspended_animation_keep_continuous_edges() {
    let scene = silhouette(|x, y| {
        let prop = (8..30).contains(&x) && (0..32).contains(&y);
        let animated = (30..34).contains(&x) && (8..10).contains(&y);
        Patch {
            coverage: if prop {
                16
            } else if animated {
                1
            } else {
                0
            },
            reserved: (x, y) == (11, 6),
            ..Patch::default()
        }
    });
    let rise = |i: usize| scene.points[i].packed[1] & 8191;
    for (i, _) in scene.points.iter().enumerate().filter(|(_, p)| p.front) {
        let corners = [i, i + 1, i + scene.pitch + 1, i + scene.pitch];
        for j in 0..4 {
            let a = corners[j];
            let b = corners[(j + 1) % 4];
            assert!(rise(a).abs_diff(rise(b)) <= STEP as u32 * 32);
            if scene.hints[i].patch.reserved {
                assert_eq!(rise(a), scene.points[a].packed[0] & 8191);
            }
        }
    }
    assert!(rise(25) > 64 * 32);
}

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
    assert!(scene.points.iter().all(|p| p.packed[0] == p.packed[1]));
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
