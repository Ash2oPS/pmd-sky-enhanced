use super::*;

// Independent straight-line search, including one-pixel islands and hidden gaps.
fn reference(meta: &[u32], x: usize, y: usize) -> u32 {
    let source = meta[y * STRIDE + x];
    if source & HIDDEN != 0 {
        return 0;
    }
    let mut edge = 1600;
    let mut wet = 1600;
    for j in y.saturating_sub(38)..=(y + 38).min(HEIGHT - 1) {
        for i in x.saturating_sub(38)..=(x + 38).min(WIDTH - 1) {
            let neighbor = meta[j * STRIDE + i];
            if neighbor & HIDDEN != 0 {
                continue;
            }
            let delta = i.abs_diff(x).pow(2) + j.abs_diff(y).pow(2);
            let kind = neighbor >> 8 & 7;
            if (kind == 1) != (source >> 8 & 7 == 1) {
                edge = edge.min(delta);
            }
            if matches!(kind, 2 | 3 | 4 | 6) {
                wet = wet.min(delta);
            }
        }
    }
    let t = (((edge as f64).sqrt() - 0.5) / 28.).clamp(0., 1.);
    let a = (63. * (1. - t * t * (3. - 2. * t))).round() as u32;
    let b = ((wet as f64).sqrt() / 0.6).round().min(63.) as u32;
    (a << 11) | (b << 17)
}

fn scene(x0: i32, y0: i32, noise: u32) -> Vec<u32> {
    let mut atlas = vec![0x94bb4c37; 2 * OFFSET + 17];
    for y in 0..HEIGHT {
        let v = y as i32 + y0;
        for x in 0..WIDTH {
            let u = x as i32 + x0;
            let surface = match (u, v) {
                (0, 0) | (423, 319) => 6,
                (1..=57, 1) if u % 5 == 1 => 4,
                (0, 2..=23) | (405..=423, 318) => 3,
                (9..=14, 11..=41) | (405, 290..=300) => 0,
                (0..=71, 1..=52) | (368..=423, 273..=319) => 1,
                (0..=80, 0..=53) | (351..=423, 271..=319) => 2,
                _ => HIDDEN >> 8 | 2,
            };
            atlas[OFFSET + y * STRIDE + x] = (surface << 8) | (noise & !TYPE);
        }
    }
    atlas
}

#[test]
fn quantization_matches_the_reference_for_every_squared_distance() {
    for k in 0..OUTPUT {
        let d = (k as f64).sqrt();
        let t = ((d - 0.5) / 28.).clamp(0., 1.);
        assert_eq!(EDGE[k], (63. * (1. - t * t * (3. - 2. * t))).round() as u8);
        assert_eq!(WET[k], (d / 0.6).round().min(63.) as u8);
    }
}

#[test]
fn moving_corners_match_fresh_fields_without_touching_neighbors() {
    let mut reach = Reach::default();
    let mut rebuilt = Reach::default();
    let (mut x0, mut y0) = (0, 0);
    for (dx, dy) in [
        (0, 0),
        (0, 0),
        (1, 0),
        (0, 1),
        (-1, -1),
        (1, 1),
        (-2, 0),
        (1, -1),
        (0, -2),
        (-1, 1),
        (4, 0),
        (-2, 2),
        (-1, -3),
        (0, 4),
    ] {
        x0 += dx;
        y0 += dy;
        let mut frame = scene(x0, y0, (dx as u32) ^ 0xe173ab71);
        let mut expected = frame.clone();
        reach.write(&mut frame, (dx, dy));
        rebuilt.cold(expected[OFFSET..2 * OFFSET].as_chunks_mut::<STRIDE>().0);
        assert!(frame == expected, "camera ({x0},{y0}) after ({dx},{dy})");
        let meta = &frame[OFFSET..];
        for &(x, y) in &[
            (0, 0),
            (1, 2),
            (4, 3),
            (12, 17),
            (14, 21),
            (32, 13),
            (43, 7),
            (369, 311),
            (394, 305),
            (405, 282),
            (420, 312),
            (423, 319),
        ] {
            assert_eq!(
                meta[y * STRIDE + x] & MASK,
                reference(meta, x, y),
                "{x} {y}"
            );
        }
    }
}

#[test]
fn clipped_edges_are_repaired_as_exactly_as_a_full_rebuild() {
    // Brush boundaries can gain or lose sites inside the shared crop.
    // Include both ends of each axis, a diagonal step and a small interior edit.
    let mut previous = Reach::default();
    let mut oracle = Reach::default();
    for (dx, dy, y) in [
        (0, 1, 0),
        (0, -1, 6),
        (0, 1, 314),
        (1, 0, 285),
        (-1, 0, 75),
        (2, -2, 41),
        (-1, 3, 278),
        (0, 4, 160),
    ] {
        let mut a = scene(0, 0, 0xabcc1234);
        previous.write(&mut a, (0, 0));
        let mut b = scene(dx, dy, 0x52447612);
        for x in [2, 16, 29, 68, 96, 316, 394, 421] {
            let at = OFFSET + y * STRIDE + x;
            b[at] = (b[at] & !TYPE) | (if x % 2 == 0 { 2 } else { 1 }) << 8;
            b[at + STRIDE] |= HIDDEN;
        }
        let mut expected = b.clone();
        previous.write(&mut b, (dx, dy));
        oracle.cold(expected[OFFSET..2 * OFFSET].as_chunks_mut::<STRIDE>().0);
        assert!(b == expected, "wrong band after ({dx}, {dy}) at {y}");
        previous.write(&mut b, (0, 0));
        assert!(b == expected, "stale cache after ({dx}, {dy}) at {y}");
    }
}

#[test]
fn edits_and_veil_changes_invalidate_at_the_same_position() {
    let mut reach = Reach::default();
    let mut atlas = vec![HIDDEN | MASK; 2 * OFFSET + 8];
    let row = OFFSET + STRIDE * 90;
    for x in 8..109 {
        atlas[row + x] = 0xab7ff132;
    }
    for (point, delta) in [
        (0x200, (0, 0)),
        (HIDDEN | 0x200, (0, 0)),
        (0x600, (0, 0)),
        (0x200, (26, -12)),
        (0x100, (0, 0)),
    ] {
        atlas[row + 23] = point | MASK;
        let before = atlas.clone();
        reach.write(&mut atlas, delta);
        for (k, (&prev, &next)) in before.iter().zip(&atlas).enumerate() {
            if !(OFFSET..2 * OFFSET).contains(&k) || k % STRIDE >= WIDTH {
                assert_eq!(prev, next);
            } else {
                assert_eq!(prev & !MASK, next & !MASK);
                if prev & HIDDEN != 0 {
                    assert_eq!(next & MASK, 0);
                }
            }
        }
        let meta = &atlas[OFFSET..];
        for x in 8..109 {
            assert_eq!(atlas[row + x] & MASK, reference(meta, x, 90), "{point} {x}");
        }
    }
}
