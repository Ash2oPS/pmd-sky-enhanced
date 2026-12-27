//! Test-only scalar reference. Keep the per-pixel sweeps independent of the
//! production column grouping, slice traversal and cap merging.
use super::{Face, Field, LIMIT, NORTH, Point, SIDE, SOUTH, Sample, Surface, UNIT, border};

fn ramps(data: &[Sample], stride: usize, top: usize) -> Vec<i16> {
    let mut previous = vec![NORTH as u8; stride];
    let mut relief = Vec::new();
    for (y, row) in data.chunks_exact(stride).enumerate() {
        for (d, s) in previous.iter_mut().zip(row) {
            *d = if s.surface == Surface::Wall {
                d.saturating_add(1)
            } else {
                0
            };
        }
        if y < top {
            continue;
        }
        for &d in &previous {
            relief.push(if d == 0 {
                i16::MAX
            } else {
                Surface::Wall.level(d - 1)
            });
        }
    }
    for line in relief.chunks_exact_mut(stride) {
        for x in 1..stride {
            if line[x] != i16::MAX {
                line[x] = line[x].min(line[x - 1].saturating_add(26));
            }
        }
        for x in (0..stride - 1).rev() {
            if line[x] != i16::MAX {
                line[x] = line[x].min(line[x + 1].saturating_add(26));
            }
        }
    }
    for i in (0..relief.len() - stride).rev() {
        if relief[i] != i16::MAX {
            relief[i] = relief[i].min(relief[i + stride].saturating_add(14));
        }
    }
    relief
}

fn verify(field: &mut Field, w: usize, h: usize, margin: bool, data: &[Sample]) {
    let (left, top) = if margin { (SIDE, NORTH) } else { (0, 0) };
    let stride = w + 2 * left;
    let reference = ramps(data, stride, top);
    field.rebuild(data, w, h, margin).unwrap();
    // Includes both margins and every height hidden beneath a floor ink.
    assert_eq!(field.relief, reference);
    for y in 0..h {
        for x in 0..w {
            let s = data[(y + top) * stride + x + left];
            let surface = if s.floor_ink && border(data, stride, x + left, y + top, s.surface) {
                Surface::Floor
            } else {
                s.surface
            };
            let height = if surface == Surface::Wall {
                reference[y * stride + x + left]
            } else {
                surface.level(0)
            };
            let encoded_height = ((height + 32 * UNIT + UNIT / 2) / UNIT) as u8;
            assert_eq!(
                field.get(x, y),
                Some(Point {
                    surface,
                    height,
                    encoded_height
                })
            );
        }
    }
    for y in 0..=h {
        let top = y.saturating_sub(1) * w;
        let bottom = y.min(h - 1) * w;
        let (mut prev, mut count) = (0, 0);
        for x in 0..=w {
            let (mut sum, mut n) = (0, 0);
            if x < w {
                for p in [field.points[top + x], field.points[bottom + x]] {
                    if p.surface == Surface::Wall {
                        sum += p.height;
                        n += 1;
                    }
                }
            }
            let z = f32::from(prev + sum) / f32::from(((count + n) * UNIT).max(1));
            assert_eq!(field.corners[y * (w + 1) + x].to_bits(), z.to_bits());
            (prev, count) = (sum, n);
        }
    }
}

fn terrain(w: usize, h: usize, margin: bool, dx: usize, dy: usize) -> Vec<Sample> {
    let width = w + if margin { 2 * SIDE } else { 0 };
    let height = h + if margin { NORTH + SOUTH } else { 0 };
    let mut result = Vec::with_capacity(width * height);
    for y in dy..dy + height {
        for x in dx..dx + width {
            let surface = match ((x / 13) * 5 + y / 29 + x / 43) % 17 {
                0 => Surface::Floor,
                1 => Surface::Water,
                2 => Surface::Lava,
                3 => Surface::Recess,
                4 => Surface::Void,
                5 => Surface::Shoal,
                _ => Surface::Wall,
            };
            // Adjacent columns can have different floor ink within a run.
            result.push(Sample {
                surface,
                floor_ink: (x * 3 + y) % 19 < 13,
            });
        }
    }
    result
}

#[test]
fn scrolling_forward_and_back_matches_all_three_scalar_sweeps() {
    let mut field = Field::default();
    for margin in [false, true] {
        let (w, h) = (97, 105);
        let mut start = None;
        for (x, y) in [(0, 0), (0, 2), (24, 2), (48, 28), (24, 2), (0, 2), (0, 0)] {
            verify(&mut field, w, h, margin, &terrain(w, h, margin, x, y));
            let mut mesh = Vec::new();
            field.mesh(&mut mesh, usize::MAX).unwrap();
            check_order(&field, &mesh);
            if (x, y) == (0, 0) {
                if let Some(first) = &start {
                    assert_eq!(&mesh, first);
                } else {
                    start = Some(mesh);
                }
            }
        }
    }
}

#[test]
fn one_run_and_one_run_per_column_survive_resize_and_saturation() {
    let mut field = Field::default();
    for margin in [false, true] {
        for (w, h) in [(1, 1), (LIMIT, 2), (3, LIMIT), (13, 12), (1, 26)] {
            let stride = w + if margin { 2 * SIDE } else { 0 };
            let rows = h + if margin { NORTH + SOUTH } else { 0 };
            let mut data = vec![Surface::Wall.into(); stride * rows];
            verify(&mut field, w, h, margin, &data);
            // Without the north margin, the cut is on the first visible row.
            for x in (0..stride).step_by(2) {
                data[x] = Surface::Floor.into();
            }
            verify(&mut field, w, h, margin, &data);
            data.fill(Surface::Floor.into());
            verify(&mut field, w, h, margin, &data);
        }
    }
}

#[test]
fn diagonal_ink_can_reach_exactly_half_a_tile_into_the_margin() {
    let mut field = Field::default();
    let w = 1 + 2 * SIDE;
    let mut data = vec![Sample::from(Surface::Wall); w * (1 + NORTH + SOUTH)];
    let at = NORTH * w + SIDE;
    for step in [1, w, w - 1, w + 1] {
        for sign in [-1, 1] {
            for distance in [1, 12, 13] {
                data.fill(Surface::Wall.into());
                let index = |i: isize| at.wrapping_add_signed(i * sign * step as isize);
                for i in 0..distance {
                    data[index(i)].floor_ink = true;
                }
                data[index(distance)] = Surface::Water.into();
                verify(&mut field, 1, 1, true, &data);
                assert_eq!(field.points[0].surface == Surface::Floor, distance <= 12);
            }
        }
    }
}

// Compare every candidate extension against all four corners, including the
// two already checked by the previous iteration. Preserve cap and edge order.
fn check_order(field: &Field, mesh: &[super::Quad]) {
    let (w, h) = (field.width, field.height);
    let at = |x, y| field.points[y * w + x];
    let mut stream = mesh.iter();
    for y in 0..h {
        let mut x = 0;
        while x < w {
            let p = at(x, y);
            let z = |i: usize, j: usize| {
                if p.surface == Surface::Wall {
                    field.corners[j * (w + 1) + i]
                } else {
                    p.elevation()
                }
            };
            let mut n = x + 1;
            while n < w
                && at(n, y).surface == p.surface
                && (p.surface != Surface::Wall
                    || (z(n, y) == z(x, y)
                        && z(n, y + 1) == z(x, y + 1)
                        && z(n + 1, y) == z(x, y)
                        && z(n + 1, y + 1) == z(x, y + 1)))
            {
                n += 1;
            }
            let q = stream.next().unwrap();
            assert_eq!(q.face, Face::Cap(p.surface));
            for (v, (i, j)) in q
                .vertices
                .iter()
                .zip([(x, y), (n, y), (n, y + 1), (x, y + 1)])
            {
                assert_eq!(
                    v.position.map(f32::to_bits),
                    [i as f32, j as f32, z(i, j)].map(f32::to_bits)
                );
                assert_eq!(v.uv, [i as f32, j as f32]);
            }
            x = n;
        }
        for x in 0..w {
            let p = at(x, y);
            for (i, j) in [(x + 1, y), (x, y + 1)] {
                if i < w && j < h && at(i, j).surface != p.surface {
                    let Face::Edge { normal, .. } = stream.next().unwrap().face else {
                        panic!("missing edge")
                    };
                    let direction = if p.height > at(i, j).height { 1 } else { -1 };
                    assert_eq!(
                        normal,
                        [direction * (i - x) as i8, direction * (j - y) as i8]
                    );
                }
            }
        }
    }
    assert!(stream.next().is_none());
}
