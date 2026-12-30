use super::*;

#[test]
#[ignore = "local C2SP cartridge and isolated native interruption"]
fn held_trigger_survives_menu_and_each_new_action_needs_a_press() {
    let mut m = resumed();
    let mut c = Shortcuts::new(&m);
    c.set_realtime(true);
    step(&mut m, &mut c, 1024, BLANK);
    advance(&mut m, &mut c, 39, 0, BLANK);
    let before = actors(floor(&m));
    step(&mut m, &mut c, 0, OPEN);
    advance(&mut m, &mut c, 24, 0, HOLD);
    assert!(c.overlay().is_none());
    step(&mut m, &mut c, 2, HOLD);
    advance(&mut m, &mut c, 254, 0, HOLD);
    assert_eq!(c.overlay().unwrap().display.mode, Mode::Open);
    assert!(actors(floor(&m)) == before);
    let leader_before = hero(floor(&m));
    let starting = floor(&m)[MON + MOVES + 6];
    for i in 1..=3 {
        step(
            &mut m,
            &mut c,
            1,
            Gesture {
                slot: Some(0),
                ..HOLD
            },
        );
        assert_eq!(c.overlay().unwrap().display.mode, Mode::Selected(0));
        advance(&mut m, &mut c, 6, 1, HOLD);
        advance(&mut m, &mut c, 130, 0, HOLD);
        assert_eq!(c.overlay().unwrap().display.mode, Mode::Open);
        assert_eq!(floor(&m)[MON + MOVES + 6], starting - i);
    }
    assert_ne!(before[4].0, actors(floor(&m))[4].0);
    assert_eq!(hero(floor(&m))[3] + 3, leader_before[3]);
}

#[test]
#[ignore = "local C2SP cartridge and isolated native interruption"]
fn melee_recovery_and_map() {
    let mut m = resumed();
    let mut c = Shortcuts::new(&m);
    c.set_realtime(true);
    advance(&mut m, &mut c, 5, 4, BLANK);
    advance(&mut m, &mut c, 35, 0, BLANK);
    let before = actors(floor(&m));
    let phase = half(floor(&m), 0x780);
    advance(&mut m, &mut c, 180, 0, BLANK);
    assert!(actors(floor(&m)) == before);
    assert_eq!(half(floor(&m), 0x780), phase);
    advance(&mut m, &mut c, 4, 4, BLANK);
    advance(&mut m, &mut c, 34, 0, BLANK);
    let wind = hero(floor(&m))[3];
    // One held button is not a request for repeated attacks.
    advance(&mut m, &mut c, 116, 1, BLANK);
    assert_eq!(hero(floor(&m))[3], wind - 1);
    advance(&mut m, &mut c, 6, 0, BLANK);
    let mut cuts = Vec::new();
    let mut count = hero(floor(&m))[3];
    for i in 0..245 {
        step(&mut m, &mut c, u16::from(i % 4 < 2), BLANK);
        let next = hero(floor(&m))[3];
        if next != count {
            cuts.push(i);
            assert_eq!(count, next + 1);
            count = next;
        }
    }
    println!("melee costs {cuts:?}");
    assert!((3..=7).contains(&cuts.len()));
    assert!(cuts.windows(2).all(|p| p[1] - p[0] >= 32));
}

#[test]
#[ignore = "local C2SP cartridge and isolated native interruption"]
fn voluntary_rest_is_paced_and_releases_both_buttons() {
    let mut m = resumed();
    let mut c = Shortcuts::new(&m);
    c.set_realtime(true);
    let offset = base(&m);
    m.hw.mem.store::<2>(offset + MON + 16, 20);
    m.hw.mem.store::<2>(offset + 0x1a21c + 0x40, 20);
    let before = hero(floor(&m));
    advance(&mut m, &mut c, 80, 0, BLANK);
    assert!(hero(floor(&m)) == before);
    advance(&mut m, &mut c, 85, 3, BLANK);
    advance(&mut m, &mut c, 40, 1, BLANK);
    let after = hero(floor(&m));
    assert_eq!(before[3] - after[3], 3);
    assert!(after[1] > before[1] && after[2] != before[2]);
    assert!(after[0] == before[0]);
    assert!(shortcuts::foreground(&m.hw.mem.bytes).is_some());
}
