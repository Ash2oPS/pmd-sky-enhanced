use super::*;
use crate::{NORTH, SIDE, SOUTH};

fn samples(surface: Surface) -> Vec<Sample> {
    vec![surface.into(); (WIDTH + 2 * SIDE) * (HEIGHT + NORTH + SOUTH)]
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
