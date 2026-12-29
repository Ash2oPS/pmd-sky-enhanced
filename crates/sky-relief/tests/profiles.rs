use sky_relief::{Cell, Error, Face, Field, NORTH, SIDE, SOUTH, Sample, Secondary, Surface, Wall};

#[test]
fn the_same_obstacle_can_be_a_cliff_or_a_drop() {
    for (profile, expected) in [
        (Wall::Raised, Surface::Wall),
        (Wall::Recessed, Surface::Recess),
        (Wall::Shoal, Surface::Shoal),
        (Wall::Open, Surface::Void),
    ] {
        assert_eq!(
            Surface::resolve(Cell::Wall, Some(profile), None),
            Some(expected)
        );
    }
    assert_eq!(
        Surface::resolve(Cell::Wall, None, Some(Secondary::Lava)),
        None
    );
    assert_eq!(
        Surface::resolve(Cell::Secondary, Some(Wall::Open), None),
        None
    );
    assert_eq!(
        Surface::resolve(Cell::Floor, None, None),
        Some(Surface::Floor)
    );
    assert_eq!(
        Surface::resolve(Cell::Chasm, Some(Wall::Raised), Some(Secondary::Water)),
        Some(Surface::Void)
    );
}

#[test]
fn secondary_uses_the_effective_override_and_never_its_hue() {
    let mut field = Field::default();
    for (active, surface, depth) in [
        (Secondary::Water, Surface::Water, -9.),
        (Secondary::Lava, Surface::Lava, -8.),
        (Secondary::Void, Surface::Void, -25.),
    ] {
        let s = Surface::resolve(Cell::Secondary, None, Some(active)).unwrap();
        assert_eq!(s, surface);
        field.rebuild(&[s.into()], 1, 1, false).unwrap();
        assert_eq!(field.get(0, 0).unwrap().elevation(), depth);
    }
}

#[test]
fn material_rims_follow_both_neighbours_even_when_lava_is_above_water() {
    use Surface::{Floor, Lava, Recess, Shoal, Void, Water};
    let materials = [Floor, Shoal, Water, Lava, Recess, Void, Floor];
    let levels = [0., 3., -9., -8., -10., -25., 0.];
    for w in [1, materials.len()] {
        let g = field(&materials, w);
        let mut out = Vec::new();
        g.mesh(&mut out, 13).unwrap();
        let mut i = 0;
        for q in out {
            let Face::Edge { upper, lower, .. } = q.face else {
                continue;
            };
            let (lo, hi) = if levels[i] < levels[i + 1] {
                (i, i + 1)
            } else {
                (i + 1, i)
            };
            assert_eq!((upper, lower), (materials[hi], materials[lo]));
            assert_eq!(
                q.vertices.map(|v| v.position[2]),
                [levels[lo], levels[lo], levels[hi], levels[hi]]
            );
            i += 1;
        }
        assert_eq!(i, materials.len() - 1);
    }
}

fn field(input: &[Surface], w: usize) -> Field {
    let samples = input.iter().copied().map(Sample::from).collect::<Vec<_>>();
    let mut grid = Field::default();
    grid.rebuild(&samples, w, samples.len() / w, false).unwrap();
    grid
}

#[test]
fn foreground_falls_away_even_with_no_actor_in_the_lane() {
    let mut cells = vec![Surface::Wall; 120];
    cells[23..47].fill(Surface::Floor);
    let g = field(&cells, 1);
    let z = |y| g.get(0, y).unwrap().elevation();
    assert_eq!(z(22), 24.);
    assert_eq!(z(46), 0.);
    assert_eq!(z(47), 4.);
    assert_eq!(z(59), 4.);
    assert_eq!(z(119), 24.);
    for y in 48..120 {
        assert!((0.0..0.351).contains(&(z(y) - z(y - 1))))
    }
}

#[test]
fn parallel_paths_do_not_fold_the_top_into_a_roof() {
    let mut cells = [Surface::Wall; 24 * 3];
    for row in cells.chunks_mut(3) {
        row[0] = Surface::Floor;
        row[2] = Surface::Floor;
    }
    let g = field(&cells, 3);
    for y in 0..24 {
        assert_eq!(g.get(1, y).unwrap().elevation(), 24.);
    }
}

#[test]
fn floor_ink_keeps_interior_highlights() {
    let mut cells = [Sample::from(Surface::Wall); 7];
    cells[0] = Surface::Floor.into();
    for x in [1, 2, 4] {
        cells[x].floor_ink = true;
    }
    let mut f = Field::default();
    f.rebuild(&cells, 7, 1, false).unwrap();
    assert_eq!(f.get(2, 0).unwrap().surface, Surface::Floor);
    assert_eq!(f.get(4, 0).unwrap().surface, Surface::Wall);
}

#[test]
fn one_cap_per_location_and_one_edge_per_change_in_each_direction() {
    let materials = [
        Surface::Floor,
        Surface::Shoal,
        Surface::Void,
        Surface::Recess,
        Surface::Lava,
        Surface::Water,
        Surface::Wall,
    ];
    for a in materials {
        for b in materials {
            for w in 1..=2 {
                let g = field(&[a, b], w);
                let mut out = Vec::new();
                g.mesh(&mut out, 4).unwrap();
                let edges = out
                    .iter()
                    .filter(|q| matches!(q.face, Face::Edge { .. }))
                    .count();
                assert_eq!(edges, usize::from(a != b));
                let mut area = 0.;
                for q in out {
                    let at = |n: usize| q.vertices[n].position;
                    match q.face {
                        Face::Cap(_) => {
                            area += (at(2)[0] - at(0)[0]) * (at(2)[1] - at(0)[1]);
                        }
                        Face::Edge {
                            upper,
                            lower,
                            normal,
                        } => {
                            assert!(at(3)[2] > at(0)[2] && at(2)[2] > at(1)[2]);
                            assert!(normal[0].abs() + normal[1].abs() == 1);
                            assert_eq!(normal[0] != 0, w == 2);
                            assert_ne!(upper, lower);
                            let u = q.vertices[0].uv;
                            let here = g.get(u[0] as usize, u[1] as usize).unwrap();
                            assert_eq!(here.surface, upper);
                            assert_eq!(here.elevation(), at(2)[2]);
                        }
                    }
                }
                assert_eq!(area, 2.);
            }
        }
    }
}

#[test]
fn a_malformed_crop_or_over_budget_output_must_fall_back() {
    let mut g = field(&[Surface::Floor, Surface::Void], 1);
    let mut out = Vec::new();
    g.mesh(&mut out, 3).unwrap();
    assert_eq!(out.len(), 3);
    assert_eq!(g.mesh(&mut out, 2), Err(Error::GeometryLimit));
    assert!(out.is_empty());
    assert_eq!(g.rebuild(&[], usize::MAX, 1, false), Err(Error::Dimensions));
    assert_eq!(g.rebuild(&[], 0, 1, false), Err(Error::Dimensions));
    assert_eq!(g.rebuild(&[], 1, 1, true), Err(Error::Incomplete));
    assert!(g.get(0, 0).is_none());
    assert_eq!(g.mesh(&mut out, 3), Err(Error::Incomplete));
}

#[test]
fn scrolling_the_crop_keeps_the_same_world_heights() {
    let (w, h) = (34, 55);
    let mut f = Field::default();
    let mut previous = Vec::new();
    for dy in 0..8 {
        let mut data = Vec::new();
        for y in dy..dy + h + NORTH + SOUTH {
            for x in 0..w + 2 * SIDE {
                let lane = y == NORTH - 13 || (x < SIDE + 12 && y < NORTH + 10);
                data.push(Sample::from(if lane {
                    Surface::Floor
                } else {
                    Surface::Wall
                }));
            }
        }
        f.rebuild(&data, w, h, true).unwrap();
        let now = (0..h * w)
            .map(|i| f.get(i % w, i / w).unwrap())
            .collect::<Vec<_>>();
        if dy > 0 {
            assert_eq!(previous[w..], now[..now.len() - w]);
        }
        previous = now;
    }
}
