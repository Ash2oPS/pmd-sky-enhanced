use super::*;

// The leader is deliberately the third actor. No real cartridge is needed.
const BASE: usize = 0x10_0000;
const AT: usize = BASE + INFO + 2 * STRIDE;
const MOVE: usize = AT + MOVES;
const DOWN: Gesture = Gesture {
    pressed: true,
    held: true,
    slot: None,
    cancelled: false,
};
const HOLD: Gesture = Gesture {
    pressed: false,
    ..DOWN
};
const UP: Gesture = Gesture {
    held: false,
    ..HOLD
};

fn floor() -> (Machine, Shortcuts) {
    let (catalog, ram) = crate::world::moves::fixture();
    let mut m = super::super::tests::system(&[0], &[0], false);
    m.hw.mem.bytes[..ram.len()].copy_from_slice(&ram);
    m.hw.mem
        .store::<4>(BASE + 0xc4, MAIN + (BASE + ENTITIES + 2 * 184) as u32);
    m.hw.mem.store::<1>(BASE + CAMERA + 0x20, 3);
    let mut c = Shortcuts::new(&m);
    c.catalog = Some(catalog);
    assert!(c.turn(&m).is_some());
    (m, c)
}

fn step(m: &mut Machine, c: &mut Shortcuts, keys: u16, gesture: Gesture) -> u16 {
    let mut dispatched = None;
    c.frame(m, keys, None, gesture, |_, k, _| {
        dispatched = Some(k);
        Ok(())
    })
    .unwrap();
    dispatched.unwrap()
}

#[test]
fn live_host_error_cannot_leave_a_clock_or_move_reservation_behind() {
    let (mut m, mut c) = floor();
    c.set_realtime(true);
    let moves = m.hw.mem.bytes[MOVE..MOVE + 32].to_vec();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = c.frame(
            &mut m,
            1,
            None,
            Gesture {
                slot: Some(0),
                ..DOWN
            },
            |_, _, _| panic!("simulated failure while dispatching a live move"),
        );
    }));
    assert!(result.is_err());
    assert!(m.a.clock.is_none());
    assert!(m.hw.mem.bytes[MOVE..MOVE + 32] == moves);
}

#[test]
fn choose_a_slot_without_touching_the_native_direction() {
    let (mut m, mut c) = floor();
    for i in 0..4 {
        let start = AT + MOVES;
        assert_eq!(step(&mut m, &mut c, 64, DOWN), 0);
        let g = Gesture {
            slot: Some(i),
            ..HOLD
        };
        c.frame(&mut m, 1, Some((4, 5)), g, |m, k, t| {
            assert_eq!((k, t), (SET_MOVE, None));
            let r = &mut m.hw.mem.bytes;
            assert_eq!(r[AT + 0x4c], 3);
            for j in 0..4 {
                assert_eq!(r[start + j * 8] & 8 != 0, j == i as usize);
            }
            r[AT + ACTION] = 20;
            r[AT + SELECTED] = i;
            r[start + 8 * i as usize] |= 16;
            Ok(())
        })
        .unwrap();
        let r = &mut m.hw.mem.bytes;
        assert_eq!(r[AT + 0x4c], 3);
        assert_ne!(r[start + 8 * i as usize] & 16, 0);
        for j in 0..4 {
            assert_eq!(r[start + j * 8] & 8 != 0, j == 1);
        }
        assert_eq!(c.overlay().unwrap().display.mode, Mode::Selected(i));
        r[AT + ACTION] = 0;
        r[AT + SELECTED] = 0;
        for _ in 0..16 {
            assert_eq!(step(&mut m, &mut c, 1, HOLD), 0);
        }
        assert!(c.overlay().is_none());
        assert_eq!(step(&mut m, &mut c, 0, HOLD), 0);
        assert_eq!(c.overlay().unwrap().display.mode, Mode::Open);
        step(&mut m, &mut c, 0, UP);
    }
}

#[test]
fn no_replacement_action_after_refusal_or_stale_offer() {
    let (mut m, mut c) = floor();
    let choose = Gesture {
        slot: Some(0),
        ..HOLD
    };
    step(&mut m, &mut c, 0, DOWN);
    m.hw.mem.bytes[MOVE + 6] = 0;
    assert_eq!(step(&mut m, &mut c, 1, choose), 0);
    assert!(c.overlay().is_none());
    assert_eq!(step(&mut m, &mut c, 1, UP), 0);
    step(&mut m, &mut c, 0, UP);
    assert_eq!(
        step(
            &mut m,
            &mut c,
            1,
            Gesture {
                pressed: true,
                ..choose
            }
        ),
        0
    );
    assert_eq!(c.overlay().unwrap().display.mode, Mode::Refused(0));
    assert_eq!(step(&mut m, &mut c, 1, UP), 0);
    step(&mut m, &mut c, 0, UP);
    assert_eq!(step(&mut m, &mut c, 1, UP), 1);
}

#[test]
fn cancel_does_not_move_or_confirm_a_new_prompt() {
    let (mut m, mut c) = floor();
    assert_eq!(step(&mut m, &mut c, 32, DOWN), 0);
    assert_eq!(step(&mut m, &mut c, 32, UP), 0);
    assert_eq!(step(&mut m, &mut c, 32, UP), 0);
    assert_eq!(m.hw.mem.bytes[AT + 0x4c], 3);
    step(&mut m, &mut c, 0, DOWN);
    // A dungeon dialog now owns the buttons. The previous press is consumed.
    let at = 0x2a921c;
    m.hw.mem.store::<4>(at, 0x0202_f77c);
    m.hw.mem.bytes[at + 0xb6] = 2;
    assert_eq!(
        step(
            &mut m,
            &mut c,
            2,
            Gesture {
                slot: Some(1),
                ..HOLD
            }
        ),
        0
    );
    assert!(c.overlay().is_none());
    assert_eq!(step(&mut m, &mut c, 2, UP), 0);
    step(&mut m, &mut c, 0, UP);
    assert_eq!(
        step(
            &mut m,
            &mut c,
            1,
            Gesture {
                slot: Some(0),
                ..DOWN
            }
        ),
        1
    );
    assert!(c.overlay().is_none());
}

#[test]
fn interruptions_and_busy_turns_discard_chords() {
    let (mut m, mut c) = floor();
    assert_eq!(
        step(
            &mut m,
            &mut c,
            1,
            Gesture {
                cancelled: true,
                ..UP
            }
        ),
        0
    );
    step(&mut m, &mut c, 0, UP);
    for offset in [
        BASE + 0xc4,
        AT + ACTION,
        BASE + CAMERA + 0x2d,
        BASE + CAMERA + 0x35,
    ] {
        let old = m.hw.mem.bytes[offset];
        m.hw.mem.bytes[offset] ^= 1;
        assert_eq!(
            step(
                &mut m,
                &mut c,
                1,
                Gesture {
                    slot: Some(0),
                    ..DOWN
                }
            ),
            0
        );
        assert!(c.overlay().is_none());
        m.hw.mem.bytes[offset] = old;
        assert_eq!(step(&mut m, &mut c, 1, HOLD), 0);
        assert!(c.overlay().is_none());
        step(&mut m, &mut c, 0, UP);
    }
}

#[test]
fn a_stylus_contact_during_a_chord_must_be_lifted_before_play_resumes() {
    let (mut m, mut c) = floor();
    let point = Some((126, 40));
    for (gesture, finger, expected) in [
        (DOWN, point, None),
        (UP, point, None),
        (UP, point, None),
        (UP, None, None),
        (UP, point, point),
    ] {
        c.frame(&mut m, 0, finger, gesture, |_, _, touch| {
            assert_eq!(touch, expected);
            Ok(())
        })
        .unwrap();
    }
}

#[test]
fn rejection_restores_the_original_flags_and_facing_even_on_unwind() {
    let (mut m, mut c) = floor();
    let before = m.hw.mem.bytes[AT..AT + STRIDE].to_vec();
    let mut g = Gesture {
        slot: Some(2),
        ..DOWN
    };
    assert_eq!(step(&mut m, &mut c, 128, g), SET_MOVE);
    assert_eq!(&m.hw.mem.bytes[AT..AT + STRIDE], before);
    assert!(c.overlay().is_none());
    g.slot = Some(0);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = c.frame(&mut m, 32, None, g, |_, _, _| {
            panic!("test failure inside a reservation")
        });
    }));
    assert!(result.is_err());
    assert_eq!(&m.hw.mem.bytes[AT..AT + STRIDE], before);
}
