//! Motion pack parsing, identity and timing regressions.
use super::*;

const SINGLE: Form = Form(39, 39);

fn parse(bytes: Vec<u8>) -> Option<Motions> {
    Motions::parse(bytes, |form| {
        matches!(form, Form(39, 0 | 39) | Form(201, 201 | 202))
    })
}

fn pack(entries: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = b"SKYMOTN1".to_vec();
    bytes.extend_from_slice(&(entries.len() as u32).to_le_bytes());
    for entry in entries {
        bytes.extend_from_slice(entry);
    }
    bytes
}

fn animation(form: Form, index: u8, directions: u8, ends: &[u16]) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&form.0.to_le_bytes());
    bytes.extend_from_slice(&form.1.to_le_bytes());
    bytes.extend_from_slice(&[index, 3, directions, ends.len() as u8]);
    for end in ends {
        bytes.extend_from_slice(&end.to_le_bytes());
    }
    for d in 0..directions {
        for step in 0..ends.len() as u8 {
            let width = 1 + step % 4;
            bytes.extend_from_slice(&[width, 1, step, d]);
            for i in 0..width {
                bytes.extend_from_slice(&[step, d, i, 255]);
            }
        }
    }
    bytes
}

fn first() -> Request {
    Request {
        animation: 0,
        direction: 0,
        frame: 0,
        frames: 1,
        elapsed: 0,
        duration: 1,
    }
}

#[test]
fn extended_team_needs_complete_directions_and_never_borrows_a_sibling_action() {
    let a = Form(745, 548);
    let b = Form(745, 549);
    let rows = [a, b]
        .into_iter()
        .flat_map(|form| {
            [0, 1, 6, 7].into_iter().map(move |action| {
                let directions = if form == b && action == 6 { 1 } else { 8 };
                animation(form, action, directions, &[1, 3])
            })
        })
        .collect::<Vec<_>>();
    let art = Motions::parse(pack(&rows), |form| form == a || form == b).unwrap();
    assert!(art.covers_team_form(a));
    assert!(!art.covers_team_form(b));
    assert!(!art.covers_team_form(Form(745, 547)));
    let hit = Request {
        animation: 6,
        direction: 7,
        ..first()
    };
    assert!(art.pose(a, hit).is_some());
    assert!(art.pose(b, hit).is_none());
    assert!(art.pose(Form(745, 0), hit).is_none());
}

#[test]
fn exact_form_precedes_unique_fallback_without_crossing_forms() {
    let mut exact = animation(SINGLE, 0, 1, &[1]);
    exact[16] = 123;
    let art = parse(pack(&[
        animation(Form(39, 0), 0, 1, &[1]),
        animation(Form(39, 0), 1, 1, &[1]),
        exact,
        animation(Form(201, 202), 7, 8, &[20]),
    ]))
    .unwrap();
    let request = first();
    let pose = art.pose(SINGLE, request).unwrap();
    assert_eq!(pose.pixels, &[0, 0, 123, 255]);
    assert!(std::ptr::eq(
        pose.pixels,
        art.pose(SINGLE, request).unwrap().pixels
    ));
    let attack = Request {
        animation: 1,
        ..request
    };
    assert!(art.pose(SINGLE, attack).is_some());
    for form in [
        Form(39, 202),
        Form(201, 201),
        Form(0, 39),
        Form(u16::MAX, 39),
    ] {
        assert!(art.pose(form, attack).is_none());
    }
    let idle = Request {
        animation: 7,
        direction: 7,
        ..request
    };
    assert!(art.pose(Form(201, 201), idle).is_none());
    assert_eq!(art.pose(Form(201, 202), idle).unwrap().pixels[1], 7);
}

#[test]
fn equal_step_counts_keep_visible_step_otherwise_use_exclusive_end_ticks() {
    let art = parse(pack(&[animation(SINGLE, 0, 1, &[1, 4, 9])])).unwrap();
    // The local first step would still be active under normalized timing.
    let displayed = Request {
        frames: 3,
        frame: 1,
        elapsed: 1,
        duration: 255,
        ..first()
    };
    assert_eq!(art.pose(SINGLE, displayed).unwrap().pixels[0], 1);
    for (tick, expected) in [0, 1, 1, 1, 2, 2, 2, 2, 2].into_iter().enumerate() {
        let request = Request {
            elapsed: tick as u16,
            duration: 9,
            ..first()
        };
        assert_eq!(art.pose(SINGLE, request).unwrap().pixels[0], expected);
    }
}

#[test]
fn all_directions_and_blocks_agree_with_linear_rational_reference() {
    let ends: Vec<u16> = (1..=64u32).map(|k| (k * k * 65535 / 4096) as u16).collect();
    let art = parse(pack(&[animation(SINGLE, 4, 8, &ends)])).unwrap();
    assert_eq!(art.blocks.len(), 64);
    for elapsed in 0..8160u16 {
        let expected = ends
            .iter()
            .position(|&end| u64::from(end) * 8160 > u64::from(elapsed) * 65535)
            .unwrap() as u8;
        for direction in 0..8 {
            let request = Request {
                animation: 4,
                direction,
                frame: (elapsed / 255) as u8,
                frames: 32,
                elapsed,
                duration: 8160,
            };
            let pose = art.pose(SINGLE, request).unwrap();
            assert_eq!(pose.anchor_x, i32::from(expected));
            assert_eq!(pose.anchor_y, i32::from(direction));
            assert_eq!(pose.width, usize::from(1 + expected % 4));
            assert_eq!(pose.height, 1);
            for (i, pixel) in pose.pixels.as_chunks::<4>().0.iter().enumerate() {
                assert_eq!(pixel, &[expected, direction, i as u8, 255]);
            }
        }
    }
}

#[test]
fn reject_impossible_stock_clock_and_missing_orientation() {
    let art = parse(pack(&[animation(SINGLE, 0, 1, &[1])])).unwrap();
    let r = first();
    for invalid in [
        Request { animation: 2, ..r },
        Request { direction: 1, ..r },
        Request { direction: 8, ..r },
        Request { duration: 0, ..r },
        Request { frames: 0, ..r },
        Request {
            frames: 33,
            duration: 33,
            ..r
        },
        Request { frame: 1, ..r },
        Request { elapsed: 1, ..r },
        Request {
            frames: 2,
            frame: 1,
            duration: 2,
            ..r
        },
        Request {
            frames: 2,
            duration: 2,
            elapsed: 1,
            ..r
        },
        Request {
            frames: 2,
            frame: 1,
            elapsed: 1,
            duration: 257,
            ..r
        },
        Request {
            frames: 2,
            elapsed: 255,
            duration: 257,
            ..r
        },
        Request {
            frames: 2,
            frame: 1,
            elapsed: 256,
            duration: 511,
            ..r
        },
    ] {
        assert!(art.pose(SINGLE, invalid).is_none());
    }
    assert!(art.pose(SINGLE, r).is_some());
}

#[test]
fn all_truncations_invalid_keys_and_corrupt_tail_cancel_the_whole_pack() {
    let a = animation(SINGLE, 0, 1, &[1]);
    let b = animation(SINGLE, 6, 8, &[1, 6, 7]);
    let mut bytes = pack(&[a.clone(), b.clone()]);
    assert!(parse(bytes.clone()).is_some());
    for len in 0..bytes.len() {
        assert!(
            parse(bytes[..len].to_vec()).is_none(),
            "accepted {len} bytes"
        );
    }
    *bytes.last_mut().unwrap() = 0xfe;
    assert!(parse(bytes).is_none());
    let mut bytes = pack(std::slice::from_ref(&a));
    for (pos, value) in [
        (0, 0),
        (7, b'2'),
        (8, 2),
        (11, 255),
        (12, 0),
        (14, 201),
        (16, 2),
        (17, 0),
        (17, 4),
        (18, 0),
        (18, 2),
        (19, 0),
        (19, 65),
        (20, 0),
        (22, 0),
        (23, 0),
        (24, 128),
        (25, 128),
        (29, 128),
    ] {
        let original = bytes[pos];
        bytes[pos] = value;
        assert!(
            parse(bytes.clone()).is_none(),
            "offset {pos} accepted {value}"
        );
        bytes[pos] = original;
    }
    bytes.push(0);
    assert!(parse(bytes).is_none());
    for bad in [
        pack(&[]),
        pack(&[b, a.clone()]),
        pack(&[a.clone(), a]),
        pack(&[animation(Form(201, 0), 1, 8, &[1])]),
        pack(&[animation(SINGLE, 0, 1, &[0, 1])]),
        pack(&[animation(SINGLE, 0, 1, &[1, 1])]),
        pack(&[animation(SINGLE, 0, 1, &[2, 1])]),
        pack(&[animation(SINGLE, 0, 1, &(1..=65).collect::<Vec<_>>())]),
    ] {
        assert!(parse(bad).is_none());
    }
}

#[test]
fn reject_hidden_colors_blank_margins_and_impossible_source_geometry() {
    let mut a = animation(SINGLE, 0, 1, &[1]);
    a[12] = (-127i8) as u8;
    a[13] = 127;
    let art = parse(pack(std::slice::from_ref(&a))).unwrap();
    let pose = art.pose(SINGLE, first()).unwrap();
    assert_eq!((pose.anchor_x, pose.anchor_y), (-127, 127));
    a[17] = 0;
    assert!(parse(pack(std::slice::from_ref(&a))).is_none());
    a[14] = 1;
    assert!(parse(pack(std::slice::from_ref(&a))).is_none());
    a.truncate(10);
    a.extend_from_slice(&[2, 2, 0, 0]);
    a.extend_from_slice(&[1, 2, 3, 255, 0, 0, 0, 0, 0, 0, 0, 0, 4, 5, 6, 255]);
    assert!(parse(pack(std::slice::from_ref(&a))).is_some());
    for at in [14, 26] {
        let mut bad = a.clone();
        bad[at..at + 4].fill(0);
        assert!(parse(pack(&[bad])).is_none());
    }
    for (dirs, frames) in [(1, 33), (8, 9)] {
        let mut source = animation(SINGLE, 0, dirs, &(1..=frames).collect::<Vec<_>>());
        let at = 8 + 2 * frames as usize;
        source[at + 2..at + 4].fill(127);
        assert!(parse(pack(&[source])).is_none());
    }
}
