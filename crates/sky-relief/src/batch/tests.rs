use super::*;
use crate::{
    NORTH, SIDE, SOUTH,
    ground::{Landscape, Patch},
};

fn samples(surface: Surface) -> Vec<Sample> {
    vec![surface.into(); (WIDTH + 2 * SIDE) * (HEIGHT + NORTH + SOUTH)]
}

#[test]
fn returning_from_a_painted_scene_rebuilds_even_an_identical_floor() {
    let floor = samples(Surface::Floor);
    let mut batch = Batch::default();
    let cam = Camera::default();
    batch.begin();
    batch.terrain(&floor, cam).unwrap();
    assert!(batch.seal());
    let original = batch.data.clone();
    let mut field = Landscape::default();
    for (id, size, kind) in [(0, (264, 192), 1), (72, (552, 576), 3)] {
        field
            .rebuild(id, size, |_, _| {
                Some(
                    [Patch {
                        coverage: 16,
                        ..Patch::default()
                    }; 4],
                )
            })
            .unwrap();
        batch.begin();
        batch.ground(&field, cam).unwrap();
        assert!(batch.seal());
        assert_eq!(batch.data[12], kind);
        if kind == 1 {
            assert!(batch.data[1] > batch.data[13]);
        }
        assert_eq!(batch.data[HEADER + TINT * STRIDE + 2], 255);
        batch.begin();
        batch.terrain(&floor, cam).unwrap();
        assert!(batch.seal());
        assert_eq!(batch.data, original);
    }
}

#[test]
fn animated_banks_preserve_the_map_fade_and_dry_scene_after_reuse() {
    let mut batch = Batch::default();
    let pitch = WIDTH + 2 * SIDE;
    let mut scene = samples(Surface::Floor);
    let flags = TINT * STRIDE + 10;
    for theme in [1, 182, 1] {
        for surface in [Surface::Lava, Surface::Floor, Surface::Water] {
            scene[NORTH * pitch + SIDE] = surface.into();
            batch.begin();
            batch.map_pixel(0, 0, 0xff556677).unwrap();
            batch.atlas_mut()[flags] = 0x0800;
            batch.dungeon(theme, &scene, Camera::default()).unwrap();
            let atlas = batch.atlas_mut();
            let wet = surface != Surface::Floor;
            assert_eq!(
                atlas[TINT * STRIDE + 1],
                255 * u32::from(surface == Surface::Lava)
            );
            assert_eq!(atlas[flags], 0x800 | u32::from(wet));
            assert_eq!(atlas[HEIGHT * STRIDE] >> 24, 0x77);
            assert_eq!(atlas[672 * STRIDE] & 255, if wet { 20 } else { 0 });
        }
    }
}

#[test]
fn fixed_rooms_preserve_visibility_and_map_channels_in_both_pipelines() {
    let mut batch = Batch::default();
    let cam = Camera {
        origin: (15, 17),
        ..Camera::default()
    };
    let floor = samples(Surface::Floor);
    let pos = HEADER + HEIGHT * STRIDE;
    for theme in 170..=198 {
        let summit = matches!(theme, 179 | 183);
        batch.begin();
        batch.data[pos] = 0x00ff00dd;
        batch.map_pixel(0, 0, 0x77553311).unwrap();
        batch.dungeon(theme, &floor, cam).unwrap();
        assert!(batch.seal());
        assert_eq!(batch.data[12], if summit { 2 } else { 4 });
        assert_eq!(batch.data[pos] & 0xffff00ff, 0x11ff00dd);
        assert_eq!(batch.data[pos + 224] >> 24, 0x33);
        assert_eq!(batch.data[pos + STRIDE * 128] >> 24, 0x55);
        assert_eq!(batch.data[pos + STRIDE * 128 + 224] >> 24, 0x77);
        let mesh = batch.data[START..].to_vec();
        batch.begin();
        batch.dungeon(theme, &floor, cam).unwrap();
        assert!(batch.seal());
        assert_eq!(batch.data[START..], mesh);
    }
}

#[test]
fn a_submerged_shore_does_not_accumulate_depth_or_recolour_the_dry_floor() {
    let mut batch = Batch::default();
    let cam = Camera {
        origin: (1, 3),
        ..Camera::default()
    };
    let at = HEADER + HEIGHT * STRIDE;
    let mut dry = None;
    for (s, drop) in [
        (Surface::Floor, 0),
        (Surface::Water, 9),
        (Surface::Lava, 8),
        (Surface::Void, 25),
        (Surface::Recess, 5),
        (Surface::Floor, 0),
    ] {
        batch.begin();
        batch.dungeon(170, &samples(s), cam).unwrap();
        assert!(batch.seal());
        assert_eq!(batch.data[at], u32::from(index(s)) << 8);
        let z = batch.data[START + 2] & 8191;
        assert_eq!(*dry.get_or_insert(z), z + drop * 32);
    }
}

// Reproduce the painted camera projection at opposite sprint limits.
// Triangle winding alternates along each strip.
fn assert_no_folds(band: &[u32; QUAD], n: usize) {
    let c = 5. / 6.;
    let s = 11_f64.sqrt() / 6.;
    for (dx, dy) in [(-26., -26.), (26., -26.), (-26., 26.), (26., 26.)] {
        let project = |i: usize| {
            let x = f64::from(band[0]) + (4 * (i / 2)) as f64 - 4. - 212. + dx;
            let y = f64::from(band[1] & 65535) - (4 * (i % 2)) as f64 - 172. + dy;
            let z = f64::from(band[i + 2] & 8191) / 32. - 64.;
            let rise = f64::from((band[i + 2] >> 13) & 1023) / 32. - 16.;
            let scale = 1. - 0.00135 * (y * s + (z - rise * s) / c);
            (x / scale, (c * y - rise) / scale)
        };
        let (mut a, mut b) = (project(0), project(1));
        for i in 2..2 * n + 2 {
            let p = project(i);
            let area = (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
            assert!(
                if i % 2 == 0 { area > 0. } else { area < 0. },
                "{a:?} {b:?} {p:?}"
            );
            (a, b) = (b, p);
        }
    }
}

#[test]
fn painted_shores_have_no_cracks_or_carry_into_the_shadow_channel() {
    let pitch = WIDTH + 2 * SIDE;
    let mut batch = Batch::default();
    for (theme, wet, drop) in [
        (170, Surface::Water, 9),
        (174, Surface::Water, 9),
        (177, Surface::Water, 9),
        (182, Surface::Lava, 8),
        (189, Surface::Void, 25),
        (191, Surface::Water, 9),
        (195, Surface::Recess, 5),
    ] {
        let dry = samples(Surface::Floor);
        let mut basin = dry.clone();
        let mut previous = std::collections::BTreeMap::new();
        for shift in 0..=4 {
            let cam = Camera {
                origin: (100 + shift, 180 + shift),
                ..Camera::default()
            };
            for (i, sample) in basin.iter_mut().enumerate() {
                let x = (i % pitch) as i32 - SIDE as i32 + cam.origin.0;
                let y = (i / pitch) as i32 - NORTH as i32 + cam.origin.1;
                *sample = if (155..=300).contains(&x) && y > 172 {
                    wet
                } else {
                    Surface::Floor
                }
                .into();
            }
            batch.begin();
            batch.dungeon(theme, &dry, cam).unwrap();
            let original = batch.data[START..].to_vec();
            batch.begin();
            batch.dungeon(theme, &basin, cam).unwrap();
            assert!(batch.seal());
            assert_eq!(batch.data[12], 4);
            assert_eq!(batch.data[START..].len(), original.len());
            let mut deepest = 0;
            for (a, b) in original
                .as_chunks::<QUAD>()
                .0
                .iter()
                .zip(batch.data[START..].as_chunks::<QUAD>().0)
            {
                assert_eq!(&a[..2], &b[..2]);
                let n = (a[1] >> 16) as usize;
                assert_no_folds(b, n);
                for i in 0..2 * n + 2 {
                    let x = a[0] as i32 + cam.origin.0 - 4 + 4 * (i / 2) as i32;
                    let y = (a[1] & 65535) as i32 + cam.origin.1 - 4 * (i % 2) as i32;
                    let (before, after) = (a[i + 2], b[i + 2]);
                    let dz = (before & 8191) - (after & 8191);
                    assert!(dz <= drop * 32);
                    deepest = deepest.max(dz);
                    assert_eq!(before >> 23, after >> 23);
                    let rise = |v: u32| (v >> 13) & 1023;
                    assert_eq!(
                        rise(before) - rise(after),
                        if theme == 195 { dz / 4 } else { (dz + 8) / 16 }
                    );
                    if !(153..=302).contains(&x) || y <= 170 {
                        assert_eq!(before, after);
                    }
                    if let Some(other) = previous.insert((x, y), after) {
                        assert_eq!(after, other, "seam {theme} {x} {y}");
                    }
                }
            }
            assert_eq!(deepest, drop * 32);
        }
    }
}

#[test]
fn solid_materials_cover_every_modular_wall_but_leave_open_water_and_chasms_alone() {
    let mut trees = 0;
    for theme in 1..=143 {
        let grove = tree_ground(theme).is_some();
        let other = walls::finish(theme).is_some();
        assert!(!(grove && other));
        assert_eq!(
            grove || other,
            !matches!(theme, 26 | 27 | 113 | 118),
            "{theme}"
        );
        trees += usize::from(grove);
    }
    assert_eq!(trees, 15);
}

#[test]
fn sculpted_spans_join_at_the_same_elevation_and_follow_map_coordinates() {
    let wall = samples(Surface::Wall);
    let mut batch = Batch::default();
    let mut previous = None;
    for dx in [0, 1] {
        let cam = Camera {
            origin: (dx, -3),
            ..Camera::default()
        };
        batch.begin();
        batch.dungeon(1, &wall, cam).unwrap();
        assert!(batch.seal());
        let mut row = Vec::new();
        let mut last = None;
        for q in batch.data[START..].as_chunks::<QUAD>().0 {
            let f = |i: usize| f32::from_bits(q[i]);
            if f(1) != 64. || f(8) != 0. {
                continue;
            }
            if let Some((x, z, base)) = last {
                assert_eq!((f(0), f(4), f(7)), (x, z, base));
            }
            last = Some((f(2), f(5), f(6)));
            if (10.0..400.0).contains(&f(0)) {
                row.push((dx + f(0) as i32, q[4]));
            }
        }
        assert!(row.len() > 40);
        if let Some(r) = previous {
            assert_eq!(row, r);
        }
        previous = Some(row);
    }
}

#[test]
fn foliage_follows_the_published_contour_across_a_seam_and_is_invalidated_by_darkness() {
    let wall = samples(Surface::Wall);
    let mut batch = Batch::default();
    let cam = Camera {
        origin: (LEFT as i32, TOP as i32),
        ..Camera::default()
    };
    for hidden in [false, false, true, false] {
        batch.begin();
        for y in 4..23 {
            for x in 16..32 {
                let ink = match (x, y) {
                    (22..=25, 18..) => 53,
                    (21..=25, 8) => 107,
                    (24, 9) => 62,
                    _ => 55,
                };
                batch.data[HEADER + (HEIGHT + y) * STRIDE + x] =
                    ink << 8 | 0x62 | if hidden { 0xff0000 } else { 0 };
            }
        }
        batch.dungeon(5, &wall, cam).unwrap();
        assert!(batch.seal());
        let role = |x: usize, y: usize| batch.data[HEADER + y * STRIDE + x] >> 30;
        for (x, y, r) in [(23, 18, 2), (24, 18, 2), (24, 8, 1), (24, 9, 3), (4, 9, 0)] {
            assert_eq!(role(x, y), if hidden { 0 } else { r });
        }
        let crown = batch.data[START..]
            .as_chunks::<QUAD>()
            .0
            .iter()
            .any(|q| f32::from_bits(q[8]) == -7.);
        assert_ne!(crown, hidden);
        assert_eq!(
            batch.data[HEADER + (HEIGHT + 8) * STRIDE + 24],
            if hidden { 0xff0062 } else { 0x62 }
        );
    }
    batch.begin();
    batch
        .dungeon(
            5,
            &wall,
            Camera {
                origin: (i32::MIN, i32::MIN),
                ..Camera::default()
            },
        )
        .unwrap();
    assert!(batch.seal());
}

#[test]
fn a_flight_has_five_treads_closed_sides_and_no_lifetime_beyond_its_frame() {
    let floor = samples(Surface::Floor);
    let mut batch = Batch::default();
    let cam = Camera::default();
    let (x, y) = (264, 264);
    let at = HEADER + y * STRIDE + x;
    for direction in [Direction::Down, Direction::Up] {
        batch.begin();
        batch.terrain(&floor, cam).unwrap();
        let size = batch.data.len();
        let stairs = Stairs {
            origin: ((x - LEFT) as i32, (y - TOP) as i32),
            direction,
        };
        assert!(batch.staircase(stairs));
        assert!(!batch.staircase(stairs));
        assert!(batch.seal());
        let flight = &batch.data[size..];
        assert_eq!(flight.len(), 21 * QUAD);
        if direction == Direction::Down {
            assert!(f32::from_bits(flight[0]) < (x + 1) as f32);
            assert!(f32::from_bits(flight[1]) < (y + 1) as f32);
            assert!(f32::from_bits(flight[3]) > (y + 23) as f32);
            assert!(f32::from_bits(flight[16 * QUAD + 2]) > (x + 23) as f32);
            assert_eq!(f32::from_bits(flight[9]), (x + 1) as f32);
        }
        for (i, q) in flight.as_chunks::<{ 4 * QUAD }>().0.iter().enumerate() {
            let expected = match direction {
                Direction::Up => 3.25 * (i + 1) as f32,
                Direction::Down => -14.5 + 3.25 * i as f32,
            };
            assert_eq!(q[4..8], [expected.to_bits(); 4]);
        }
        for q in flight.as_chunks::<QUAD>().0 {
            assert_eq!(f32::from_bits(q[8]), -8.);
            if q[0] == q[2] {
                assert_ne!(q[1], q[3]);
                assert_ne!(q[4], q[5]);
                assert_eq!((q[4], q[5]), (q[7], q[6]));
            }
        }
        for j in 0..24 {
            for i in 0..24 {
                let inside = (1..23).contains(&i) && (1..23).contains(&j);
                assert_eq!(
                    batch.data[at + j * STRIDE + i] >> 24 == 0,
                    inside && direction == Direction::Down
                );
            }
        }
        assert_eq!(
            batch.data[HEADER + TINT * STRIDE + 445].to_le_bytes()[..3],
            [8, 8, 3]
        );
        batch.begin();
        batch.terrain(&floor, cam).unwrap();
        assert!(batch.seal());
        assert_eq!(batch.data.len(), size);
        assert_eq!(batch.data[at + STRIDE + 1] >> 24, 32);
        assert_eq!(batch.data[HEADER + TINT * STRIDE + 445], 0);
    }
}

#[test]
fn an_unverified_stair_does_not_cut_a_hole_or_invalidate_the_terrain() {
    let mut batch = Batch::default();
    let stairs = Stairs {
        origin: (0, 0),
        direction: Direction::Down,
    };
    for surface in [Surface::Floor, Surface::Water, Surface::Wall] {
        batch.begin();
        batch.terrain(&samples(surface), Camera::default()).unwrap();
        let pos = HEADER + (HEIGHT + TOP + 23) * STRIDE + LEFT + 23;
        if surface == Surface::Floor {
            batch.data[pos] |= 0xff0000;
        }
        let size = batch.data.len();
        assert!(!batch.staircase(stairs));
        assert!(!batch.staircase(Stairs {
            origin: (i32::MAX, i32::MIN),
            ..stairs
        }));
        assert_eq!(batch.data.len(), size);
        assert!(batch.seal());
    }
}
