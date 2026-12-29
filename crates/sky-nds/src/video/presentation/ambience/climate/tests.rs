use super::*;

#[test]
fn the_live_routes_cover_the_full_non_demo_storyboard() {
    let mut seen = [false; 224];
    let mut floors = 0;
    let mut sections = 0;
    for section in 0..=u8::MAX {
        let known = matches!(section, 1..=70 | 72..=104 | 107..=164 | 174 | 180..=191);
        let first = journey(section, 1);
        assert_eq!(first.is_some(), known, "{section}");
        let Some(first) = first else { continue };
        sections += 1;
        assert!(select(section, 0, u16::from(first.theme), 0).is_none());
        for floor in 1..=first.length {
            let at = journey(section, floor).unwrap();
            let cue = select(section, floor, u16::from(at.theme), 0).unwrap();
            assert!((1..=223).contains(&cue.index));
            seen[usize::from(cue.index)] = true;
            assert!((0.0..=1.0).contains(&cue.depth));
            assert!((0.0..=1.0).contains(&cue.stage));
            assert_eq!(cue.depth == 0., floor == 1);
            assert_eq!(cue.stage == 0., floor == at.start);
            assert_eq!(cue.stage == 1., at.end > at.start && floor == at.end);
            assert!(select(section, floor, 256 + u16::from(at.theme), 0).is_none());
            floors += 1;
        }
        assert!(select(section, first.length + 1, u16::from(first.theme), 0).is_none());
    }
    assert!(seen[1..].iter().all(|&x| x));
    assert_eq!((sections, floors), (174, 1816));
}

#[test]
fn a_new_theme_restarts_its_own_arc_but_not_the_section() {
    assert_eq!(select(20, 7, 17, 0).unwrap().stage, 1.);
    let later = select(20, 8, 18, 0).unwrap();
    assert_eq!((later.index, later.depth, later.stage), (21, 0.5, 0.));
    assert!(select(20, 8, 17, 0).is_none());
    // The same layout in another place has a different identity.
    assert_eq!(select(32, 5, 34, 0).unwrap().index, 37);
    assert_eq!(select(98, 5, 34, 0).unwrap().index, 107);
    assert_eq!(select(139, 5, 34, 0).unwrap().index, 180);
    assert_eq!(select(102, 80, 7, 0).unwrap().index, 128);
    assert_eq!(select(104, 80, 7, 0).unwrap().index, 145);
    // Floors are local to the section, not global to its journey.
    assert_eq!(select(15, 1, 12, 0).unwrap().depth, 0.);
    assert_eq!(select(15, 7, 12, 0).unwrap().depth, 1.);
    assert!(select(15, 8, 12, 0).is_none());
}

#[test]
fn an_interrupted_stage_resumes_at_its_real_depth() {
    for (floor, theme, id) in [(14, 83, 131), (28, 112, 133), (45, 76, 136)] {
        assert!(select(103, floor, 114, 0).is_none());
        assert_eq!(select(103, floor, theme, 0).unwrap().index, id);
    }
    let returning = select(103, 17, 114, 0).unwrap();
    assert_eq!(returning.index, 130);
    assert_eq!(returning.stage, 9. / 42.);
    for (floor, theme, id) in [(23, 84, 221), (29, 88, 222), (40, 112, 223)] {
        assert!(select(191, floor, 79, 0).is_none());
        let special = select(191, floor, theme, 0).unwrap();
        assert_eq!((special.index, special.stage), (id, 0.));
        let next = select(191, floor + 1, 79, 0).unwrap();
        assert_eq!(next.index, 220);
        assert_eq!(next.stage, f32::from(floor) / 47.);
    }
}

#[test]
fn substitutions_require_a_real_host_and_the_matching_room() {
    for (theme, room, id) in [
        (60, 111, 224),
        (196, 112, 225),
        (197, 112, 226),
        (198, 149, 227),
        (183, 74, 228),
    ] {
        let special = select(43, 1, theme, room).unwrap();
        assert_eq!((special.index, special.depth, special.stage), (id, 0.5, 0.));
        assert!(select(43, 1, theme, 0).is_none());
        assert!(select(0, 1, theme, room).is_none());
        assert!(select(255, 1, theme, room).is_none());
    }
    assert!(select(7, 1, 183, 74).is_none());
    assert_eq!(select(127, 1, 198, 31).unwrap().index, 168);
}

#[test]
fn packet_words_ignore_spawn_and_exit_and_preserve_adjacent_channels() {
    let key = (8u64 << 56) | (20u64 << 48) | (18u64 << 32);
    let mut atlas = vec![0x11223344; FIRST + 5];
    assert!(!publish(key, 0, &mut atlas[..FIRST + 3]));
    for shift in [0, 0x1f13ff, 0xffffff] {
        assert!(publish(key | shift, 4, &mut atlas));
        assert_eq!(&atlas[FIRST..FIRST + 4], &[21, 0.5f32.to_bits(), 0, 4]);
    }
    assert!(!publish(0, 7, &mut atlas));
    assert_eq!(&atlas[FIRST..FIRST + 4], &[0; 4]);
    assert!(atlas[..FIRST].iter().all(|&v| v == 0x11223344));
    assert_eq!(atlas[FIRST + 4], 0x11223344);
}

#[test]
fn center_pairs_start_on_cell_centers_even_at_negative_coordinates() {
    let mut packet = vec![0x11223344; CENTERS + PAIRS + 1];
    let camera = (LEFT as i32 + 11, TOP as i32 - 13);
    // Both origins are one pixel short of a boundary: (-1, -2).
    let mut taps = 0;
    centers(camera, &mut packet[CENTERS..CENTERS + PAIRS], |x, y| {
        taps += 1;
        [(x + 12) as u8, (y + 22) as u8]
    });
    assert_eq!(taps, 320);
    assert_eq!(packet[CENTERS].to_le_bytes(), [11, 20, 12, 20]);
    assert_eq!(packet[CENTERS + 10].to_le_bytes(), [11, 21, 12, 21]);
    assert_eq!(packet[CENTERS + 159].to_le_bytes(), [29, 35, 30, 35]);
    assert!(packet[..CENTERS].iter().all(|&x| x == 0x11223344));
    assert_eq!(packet[CENTERS + 160], 0x11223344);
}

#[test]
fn the_same_world_position_keeps_its_anchor_across_both_scroll_boundaries() {
    let mut words = [0; PAIRS];
    for delta in -26..=26 {
        let camera = (110 + delta, 109 - delta);
        centers(camera, &mut words, |x, y| {
            if (5..10).contains(&x) && (6..10).contains(&y) {
                [15, 16]
            } else {
                [0, 0]
            }
        });
        let x = camera.0 - LEFT as i32;
        let y = camera.1 - TOP as i32;
        let fixed = ((171 - x) as usize, (183 - y) as usize);
        for (u, v) in [(0, 0), (12, 12), (WIDTH - 1, HEIGHT - 1), fixed] {
            let center = |px: i32| ((f64::from(px) - 12.) / 24.).floor() as i32;
            let col = center(x + u as i32) - center(x);
            let row = center(y + v as i32) - center(y);
            for dx in 0..=1 {
                for dy in 0..=1 {
                    let a = (col + dx) as usize;
                    let b = (row + dy) as usize;
                    assert!(a < COLS && b < ROWS);
                    let k = b * COLS + a;
                    let bytes = words[k / 2].to_le_bytes();
                    let xy = &bytes[k % 2 * 2..k % 2 * 2 + 2];
                    if (u, v) == fixed {
                        assert_eq!(xy, [15, 16]);
                    } else {
                        assert_eq!(xy, [0, 0]);
                    }
                }
            }
        }
    }
}
