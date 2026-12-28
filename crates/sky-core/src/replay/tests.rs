use super::*;
use wire::{HEADER, ROW};

const CONTEXT: Context = Context {
    engine: 4,
    profile: [1; 32],
    content: [2; 32],
    origin: Origin::Fresh,
    seed: 70_019,
};

fn stamp(rank: u32) -> Stamp {
    Stamp {
        tick: 12,
        phase: Phase::Before,
        rank,
    }
}

fn sample(actions: &[Action]) -> Vec<u8> {
    let mut capture = Recorder::new(CONTEXT, actions.len()).unwrap();
    for (i, &action) in actions.iter().enumerate() {
        capture.push(stamp(i as u32), action, i as u64).unwrap();
    }
    capture.finish(15, actions.len() as u64).unwrap()
}

fn seal(bytes: &mut [u8]) {
    let (body, checksum) = bytes.split_at_mut(bytes.len() - 32);
    checksum.copy_from_slice(&Sha256::digest(body));
}

#[test]
fn all_inputs_round_trip_in_effective_order_and_end_is_observed() {
    let actions = [
        Action::Buttons(0xfff),
        Action::Buttons(0),
        Action::Touch { x: 255, y: 191 },
        Action::Lift,
        Action::Cancel,
        Action::Decision {
            target: u32::MAX,
            choice: u16::MAX,
        },
        Action::RepeatTicks(255),
        Action::Response {
            request: 1,
            result: External::Entropy(0),
        },
        Action::Response {
            request: 2,
            result: External::ClockSeconds(u32::MAX),
        },
        Action::Response {
            request: 3,
            result: External::StorageFailure,
        },
    ];
    let bytes = sample(&actions);
    assert_eq!(bytes.len(), 494);
    // Independent Python struct.pack fixture: <6s5HI32s32sQ32sQ then
    // eleven <QBIBIIQ rows. Pin the wire layout, not just self-consistency.
    assert_eq!(
        &bytes[462..],
        &[
            206, 35, 178, 43, 81, 62, 249, 122, 203, 98, 108, 41, 106, 194, 109, 111, 36, 196, 73,
            153, 237, 162, 244, 44, 182, 220, 253, 203, 236, 197, 36, 251,
        ]
    );
    let mut count = 0;
    Replay::open(&bytes, CONTEXT)
        .unwrap()
        .verify(|at, action| {
            assert_eq!(at.rank as usize, count);
            assert!(action == actions.get(count).copied().unwrap_or(Action::End));
            if action == Action::End {
                assert_eq!(at.tick, 15);
            }
            count += 1;
            Some(u64::from(at.rank))
        })
        .unwrap();
    assert_eq!(count, 11);
}

#[test]
fn every_truncation_and_single_byte_edit_fails_before_execution() {
    let bytes = sample(&[Action::Buttons(0), Action::Lift]);
    for n in 0..bytes.len() {
        assert!(Replay::open(&bytes[..n], CONTEXT).is_err());
        let mut edited = bytes.clone();
        edited[n] ^= 1;
        assert!(Replay::open(&edited, CONTEXT).is_err());
    }
    for (offset, expected) in [
        (0, Error::Signature),
        (6, Error::Version),
        (8, Error::Version),
        (10, Error::Version),
        (12, Error::Version),
        (14, Error::Version),
        (16, Error::Version),
        (20, Error::Profile),
        (52, Error::Content),
        (84, Error::Origin),
        (92, Error::Origin),
        (124, Error::Seed),
    ] {
        let mut edited = bytes.clone();
        edited[offset] ^= 1;
        seal(&mut edited);
        assert_eq!(Replay::open(&edited, CONTEXT).err(), Some(expected));
    }
}

#[test]
fn malformed_rows_are_rejected_even_with_a_correct_checksum() {
    let bytes = sample(&[
        Action::Buttons(1),
        Action::Response {
            request: 1,
            result: External::Entropy(41),
        },
    ]);
    for (offset, value) in [
        (8, 2),
        (9, 1),
        (13, 42),
        (13, 255),
        (15, 16),
        (16, 1),
        (18, 1),
        (ROW, 11),
        (ROW + 9, 0),
        (ROW + 14, 2),
        (ROW * 2 + 8, 0),
        (ROW * 2 + 13, 1),
    ] {
        let mut edited = bytes.clone();
        edited[HEADER + offset] = value;
        seal(&mut edited);
        assert!(Replay::open(&edited, CONTEXT).is_err(), "{offset}");
    }
    let mut extended = bytes.clone();
    extended.splice(
        extended.len() - 32..extended.len() - 32,
        wire::encode(
            Stamp {
                rank: 3,
                tick: 16,
                phase: Phase::After,
            },
            Action::End,
            0,
        )
        .unwrap(),
    );
    seal(&mut extended);
    assert_eq!(
        Replay::open(&extended, CONTEXT).err(),
        Some(Error::Incomplete)
    );
    let mut partial = bytes.clone();
    partial.insert(HEADER, 0);
    seal(&mut partial);
    assert_eq!(
        Replay::open(&partial, CONTEXT).err(),
        Some(Error::Incomplete)
    );
}

#[test]
fn capacity_is_exact_and_failed_admission_cannot_publish_a_prefix() {
    assert_eq!(Recorder::new(CONTEXT, usize::MAX).err(), Some(Error::Limit));
    let mut full = Recorder::new(CONTEXT, MAX_EVENTS).unwrap();
    for i in 0..MAX_EVENTS {
        full.push(stamp(i as u32), Action::Cancel, 0).unwrap();
    }
    let mut bytes = full.finish(u64::MAX, u64::MAX).unwrap();
    assert_eq!(bytes.len(), MAX_BYTES);
    assert!(Replay::open(&bytes, CONTEXT).is_ok());
    bytes.push(0);
    assert_eq!(Replay::open(&bytes, CONTEXT).err(), Some(Error::Limit));
    for action in [
        Action::End,
        Action::Buttons(4096),
        Action::Touch { x: 0, y: 192 },
        Action::RepeatTicks(0),
        Action::Decision {
            target: 0,
            choice: 0,
        },
        Action::Response {
            request: 2,
            result: External::StorageFailure,
        },
    ] {
        let mut capture = Recorder::new(CONTEXT, 2).unwrap();
        capture.push(stamp(0), Action::Lift, 0).unwrap();
        assert!(capture.push(stamp(1), action, 0).is_err());
        assert_eq!(capture.finish(16, 0), Err(Error::Incomplete));
    }
    let mut empty = Recorder::new(CONTEXT, 0).unwrap();
    assert_eq!(empty.push(stamp(0), Action::Cancel, 0), Err(Error::Limit));
    assert_eq!(empty.finish(16, 0), Err(Error::Incomplete));
}

#[test]
fn phase_request_identity_and_origin_are_not_interchangeable() {
    let native = |generation| Context {
        origin: Origin::Native {
            generation,
            digest: [9; 32],
        },
        ..CONTEXT
    };
    assert_eq!(Recorder::new(native(0), 1).err(), Some(Error::Origin));
    let bytes = Recorder::new(native(1), 0).unwrap().finish(30, 0).unwrap();
    assert!(Replay::open(&bytes, native(1)).is_ok());
    for other in [native(2), CONTEXT] {
        assert_eq!(Replay::open(&bytes, other).err(), Some(Error::Origin));
    }
    let mut capture = Recorder::new(CONTEXT, 2).unwrap();
    capture
        .push(
            Stamp {
                phase: Phase::After,
                ..stamp(0)
            },
            Action::Cancel,
            0,
        )
        .unwrap();
    assert_eq!(
        capture.push(stamp(1), Action::Lift, 0),
        Err(Error::Order(stamp(1)))
    );
    let mut capture = Recorder::new(CONTEXT, 2).unwrap();
    let reply = Action::Response {
        request: 1,
        result: External::Entropy(17),
    };
    capture.push(stamp(0), reply, 0).unwrap();
    assert_eq!(
        capture.push(stamp(1), reply, 0),
        Err(Error::Request(stamp(1)))
    );
}

#[test]
fn first_error_wins_even_after_convergence() {
    let original = sample(&[Action::Buttons(1), Action::Lift, Action::Cancel]);
    let swapped = sample(&[Action::Lift, Action::Buttons(1), Action::Cancel]);
    let replay = Replay::open(&original, CONTEXT).unwrap();
    assert_eq!(
        replay.compare(&Replay::open(&swapped, CONTEXT).unwrap()),
        Err(Error::Input(stamp(0)))
    );
    let mut count = 0;
    assert_eq!(
        replay.verify(|at, _| {
            count += 1;
            Some(if at.rank == 1 { 3 } else { at.rank as u64 })
        }),
        Err(Error::Effect(stamp(1)))
    );
    assert_eq!(count, 2);
    assert_eq!(replay.verify(|_, _| None), Err(Error::Input(stamp(0))));
}
