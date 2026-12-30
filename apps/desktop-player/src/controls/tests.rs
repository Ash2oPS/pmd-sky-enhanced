use super::*;
use sky_core::input::Arrangement;
use sky_nds::boot::Cartridge;

const MOUSE: Pointer = Pointer { device: 1, id: 0 };

fn setup() -> (Controls, Token) {
    let mut c = Controls::default();
    let token = c
        .attach(
            Output::Primary,
            Layout::fit(1024, 384, Arrangement::SideBySide, Role::Main).unwrap(),
        )
        .unwrap();
    c.focus(true);
    c.pad(0, Some((0, 0, 0)));
    (c, token)
}

#[test]
fn live_stick_keeps_angle_and_strength_without_changing_ds_keys() {
    let (mut c, _) = setup();
    c.pad(0, Some((0, 0, 7849)));
    assert_eq!(c.sample_motion(), (0, 0, false));
    c.pad(0, Some((0, 15000, 7000)));
    let (x, y, dash) = c.sample_motion();
    assert!(x > 0 && y < 0 && x > -y && x < 64 && !dash);
    assert_eq!(c.sample().buttons, 0);
    c.pad(1, Some((0, 0, 0)));
    c.pad(1, Some((0, i16::MIN, i16::MAX)));
    assert_eq!(c.sample_motion(), (-90, -90, false));
    assert_eq!(c.sample().buttons, LEFT | UP);
    c.pad(1, None);
    assert_eq!(c.sample_motion(), (x, y, false));
    c.pad(0, Some((0, 0, i16::MIN)));
    assert_eq!(c.sample_motion(), (0, 127, false));
    c.pad(0, None);
    assert_eq!(c.sample_motion(), (0, 0, false));
}

#[test]
fn dash_is_separate_from_start_and_rt_and_cannot_replay_after_focus_loss() {
    let (mut c, t) = setup();
    c.key(t, 0x2e << 16, true);
    c.key(t, 0x2e << 16, false);
    assert_eq!(c.sample().buttons, 0);
    assert!(c.sample_motion().2);
    assert!(!c.sample_motion().2);
    c.key(t, 0x39 << 16, true);
    assert_eq!(c.sample().buttons, 8);
    assert!(!c.sample_motion().2);
    c.key(t, 0x39 << 16, false);
    for (pressure, active) in [(165, false), (166, true), (115, true), (114, false)] {
        c.report(0, Some((0, 0, 0, 0, pressure)));
        assert_eq!(c.sample_motion().2, active);
        assert_eq!(c.sample_with_moves().1, Gesture::default());
    }
    c.report(0, Some((0, 12000, 0, 255, 255)));
    assert!(c.sample_motion().2);
    assert!(c.sample_with_moves().1.held);
    c.key(t, 0x2e << 16, true);
    c.focus(false);
    c.focus(true);
    c.key(t, (0x2e << 16) | (1 << 30), true);
    for _ in 0..2 {
        c.report(0, Some((0, 12000, 0, 0, 255)));
        assert_eq!(c.sample_motion(), (0, 0, false));
    }
    c.pad(0, Some((0, 0, 0)));
    c.report(0, Some((0, 32767, 0, 0, 255)));
    assert_eq!(c.sample_motion(), (127, 0, true));
    c.pad(0, None);
    assert!(c.take_disconnect());
    assert_eq!(c.sample_motion(), (0, 0, false));
}

#[test]
fn options_chord_needs_two_fresh_clicks_on_the_same_pad() {
    let (mut c, _) = setup();
    c.pad(1, Some((0, 0, 0)));
    for (a, b) in [(0x40, 0x80), (0x80, 0x40)] {
        c.pad(0, Some((a, 0, 0)));
        c.pad(1, Some((b, 0, 0)));
        assert!(!c.take_options());
        c.pad(0, Some((a | b, 0, 0)));
        assert!(c.take_options());
        assert!(!c.take_options());
        assert_eq!(c.sample(), Sample::default());
        c.pad(0, Some((a | b, 0, 0)));
        assert!(!c.take_options());
        c.focus(false);
        c.focus(true);
        c.pad(0, Some((a | b, 0, 0)));
        assert!(!c.take_options());
        c.pad(0, Some((0, 0, 0)));
        c.pad(1, Some((0, 0, 0)));
    }
}

#[test]
fn only_the_last_active_pad_can_trigger_a_safety_pause() {
    let (mut c, token) = setup();
    c.pad(0, None);
    assert!(!c.take_disconnect());
    for index in 0..4 {
        c.pad(0, Some((0, 0, 0)));
        c.pad_rt(0, Some((0, 0, 0, 220)));
        match index {
            0 => c.using_mouse(),
            1 => {
                c.key(token, 0x14b << 16, true);
                c.key(token, 0x14b << 16, false);
            }
            2 => {
                c.pad(1, Some((0, 0, 0)));
                c.pad(1, Some((0, 24576, 0)));
            }
            _ => {
                c.focus(false);
                c.focus(true);
            }
        }
        c.pad(0, None);
        assert_eq!(c.take_disconnect(), index == 3);
        assert!(!c.take_disconnect());
        assert!(!c.take_options());
    }
}

#[test]
fn keyboard_aliases_do_not_repeat_or_steal_a_release() {
    let (mut c, t) = setup();
    assert!(!c.key(t, 0x3c << 16, true));
    for (code, button) in KEYS {
        assert!(c.key(t, (code as isize) << 16, true));
        assert_eq!(c.sample().buttons, button);
        assert!(c.key(t, (code as isize) << 16 | 1 << 30, true));
        assert_eq!(c.sample().buttons, button);
        c.key(t, (code as isize) << 16, false);
        assert_eq!(c.sample().buttons, 0);
    }
    c.key(t, 0x1c << 16, true);
    c.key(t, 0x2c << 16, true);
    c.key(t, 0x1c << 16, false);
    assert_eq!(c.sample().buttons, 1);
    c.key(t, 0x2c << 16, false);
    assert_eq!(c.sample().buttons, 0);
    for _ in 0..2 {
        c.key(t, 1 << 16, true);
        c.key(t, 1 << 16, false);
    }
    assert_eq!(
        std::array::from_fn::<_, 4, _>(|_| c.sample().buttons),
        [2, 0, 2, 0]
    );
}

#[test]
fn both_shifts_and_number_row_use_fresh_physical_edges_without_ds_keys() {
    let (mut c, t) = setup();
    c.key(t, 2 << 16, true);
    c.key(t, 0x2a << 16, true);
    c.key(t, 0x36 << 16, true);
    c.key(t, 0x2a << 16, false);
    c.key(t, (2 << 16) | (1 << 30), true);
    let (sample, held, layout) = c.sample_with_moves();
    assert_eq!(sample, Sample::default());
    assert_eq!(layout, Guide::Keyboard);
    assert!(held.pressed && held.held && held.slot.is_none());
    c.key(t, 2 << 16, false);
    for slot in 0..4 {
        let scan = (slot + 2) << 16;
        assert!(c.key(t, scan, true));
        c.key(t, scan, false);
        let (sample, next, _) = c.sample_with_moves();
        assert_eq!(sample, Sample::default());
        assert!(next.held && !next.pressed && next.slot == Some(slot as u8));
        assert_eq!(c.sample_with_moves().1.slot, None);
    }
    c.key(t, 0x36 << 16, false);
    assert_eq!(c.sample_with_moves().1, Gesture::default());
    for (code, down) in [(0x2a, true), (4, true), (5, true), (0x2a, false)] {
        c.key(t, code << 16, down);
    }
    let quick = c.sample_with_moves().1;
    assert!(quick.pressed && !quick.held && quick.slot == Some(2));
    assert_eq!(c.sample_with_moves().1, Gesture::default());
}

#[test]
fn right_trigger_owns_one_controller_and_keeps_raw_faces_for_menus() {
    let (mut c, t) = setup();
    c.pad_rt(0, Some((0x1000, 0, 0, 165)));
    assert_eq!(c.sample_with_moves().1, Gesture::default());
    c.pad_rt(0, Some((0x1000, 0, 0, 166)));
    c.pad(1, Some((0, 0, 0)));
    c.pad_rt(1, Some((0x4000, 0, 0, 255)));
    c.key(t, 0x2a << 16, true);
    c.key(t, 2 << 16, true);
    let (sample, held, layout) = c.sample_with_moves();
    assert_eq!(sample.buttons, 1 | 1024);
    assert_eq!(layout, Guide::Xbox);
    assert!(held.pressed && held.held && held.slot.is_none());
    c.pad(1, None);
    for (slot, (mask, expected)) in [(0x1000, 1), (0x2000, 2), (0x4000, 1024), (0x8000, 2048)]
        .into_iter()
        .enumerate()
    {
        c.pad_rt(0, Some((0, 0, 0, 115)));
        assert!(c.sample_with_moves().1.held);
        c.pad_rt(0, Some((mask | 1, 0, 0, 240)));
        let (sample, g, profile) = c.sample_with_moves();
        assert_eq!(sample.buttons, expected | UP);
        assert_eq!(profile, Guide::Xbox);
        assert_eq!(g.slot, Some(slot as u8));
        assert!(g.held && !g.pressed);
        c.pad_rt(0, Some((mask, 0, 0, 250)));
        assert_eq!(c.sample_with_moves().1.slot, None);
    }
    c.pad_rt(0, Some((0, 0, 0, 114)));
    assert_eq!(c.sample_with_moves().1, Gesture::default());
    c.pad_rt(0, Some((0x2000, 0, 0, 255)));
    let simultaneous = c.sample_with_moves().1;
    assert!(simultaneous.pressed && simultaneous.slot == Some(1));
    c.pad_rt(0, Some((0x8000, 0, 0, 240)));
    c.pad(0, None);
    let cancelled = c.sample_with_moves().1;
    assert!(cancelled.cancelled && cancelled.slot.is_none());
    c.pad_rt(0, Some((0x1000, 0, 0, 255)));
    assert_eq!(c.sample_with_moves().1, Gesture::default());
    c.pad(0, Some((0, 0, 0)));
    c.pad_rt(0, Some((0x1000, 0, 0, 255)));
    c.focus(false);
    c.focus(true);
    assert_eq!(c.sample_with_moves().1, Gesture::default());
}

#[test]
fn pad_and_keyboard_can_hold_a_diagonal_and_cancel_opposite_axes() {
    let (mut c, t) = setup();
    for (report, guest) in [
        (0x1000, 1),
        (0x2000, 2),
        (0x20, 4),
        (0x10, 8),
        (8, 16),
        (4, 32),
        (1, 64),
        (2, 128),
        (0x200, 256),
        (0x100, 512),
        (0x4000, 1024),
        (0x8000, 2048),
    ] {
        c.pad(0, Some((report, 0, 0)));
        assert_eq!(c.sample().buttons, guest);
        c.pad(0, Some((0, 0, 0)));
        assert_eq!(c.sample().buttons, 0);
    }
    c.key(t, 0x148 << 16, true);
    for (x, y, expected) in [
        (16000, 0, UP),
        (20000, 0, UP | RIGHT),
        (12000, 0, UP | RIGHT),
        (11000, 0, UP),
        (i16::MIN, i16::MIN, LEFT),
        (0, 0, UP),
    ] {
        c.pad(0, Some((0, x, y)));
        assert_eq!(c.sample().buttons, expected);
    }
    c.pad(0, Some((2, 0, 0)));
    assert_eq!(c.sample().buttons, 0);
    c.pad(0, None);
    assert_eq!(c.sample().buttons, UP);
}

#[test]
fn disconnect_and_focus_loss_drop_pending_actions_and_require_neutral() {
    let (mut c, t) = setup();
    c.pad(0, Some((0x1000, 0, 0)));
    c.pad(0, None);
    assert_eq!(c.sample(), Sample::default());
    c.pad(0, Some((0x1000, 0, 0)));
    assert_eq!(c.sample(), Sample::default());
    c.pad(0, Some((0, 0, 0)));
    c.pad(0, Some((0x2000, 0, 0)));
    c.key(t, 0x1c << 16, true);
    c.pointer(t, MOUSE, Phase::Down((512, 0))).unwrap();
    c.focus(false);
    assert!(!c.key(t, 0x1c << 16, false));
    c.focus(true);
    c.key(t, (0x1c << 16) | (1 << 30), true);
    c.pad(0, Some((0x2000, 0, 0)));
    c.pointer(t, MOUSE, Phase::Up((512, 0))).unwrap();
    assert_eq!(c.sample(), Sample::default());
}

#[test]
fn touch_tracks_the_lower_screen_and_rejects_stale_events() {
    let (mut c, t) = setup();
    c.pointer(t, MOUSE, Phase::Down((511, 0))).unwrap();
    assert_eq!(c.sample().point, None);
    c.pointer(t, MOUSE, Phase::Up((511, 0))).unwrap();
    c.pointer(t, MOUSE, Phase::Down((512, 0))).unwrap();
    c.pointer(t, MOUSE, Phase::Move((1023, 383))).unwrap();
    assert_eq!(c.sample().point, Some((0, 0)));
    assert_eq!(c.sample().point, Some((255, 191)));
    c.pointer(t, MOUSE, Phase::Up((512, 384))).unwrap();
    assert_eq!(c.sample().point, None);
    c.pointer(t, MOUSE, Phase::Down((512, 2))).unwrap();
    c.detach(t).unwrap();
    let fresh = c
        .attach(
            Output::Primary,
            Layout::fit(512, 192, Arrangement::SideBySide, Role::Info).unwrap(),
        )
        .unwrap();
    assert!(!c.key(t, 0x1c << 16, true));
    assert_eq!(
        c.pointer(t, MOUSE, Phase::Up((514, 2))),
        Err(InputError::Stale)
    );
    assert_eq!(c.sample(), Sample::default());
    for phase in [Phase::Down((92, 48)), Phase::Up((92, 48))] {
        c.pointer(fresh, MOUSE, phase).unwrap();
    }
    assert_eq!(c.sample().point, Some((92, 48)));
    assert_eq!(c.sample().point, None);
}

#[test]
fn cancelling_an_old_stylus_contact_does_not_cancel_the_shortcut() {
    let (mut c, t) = setup();
    c.pointer(t, MOUSE, Phase::Down((512, 0))).unwrap();
    c.key(t, 0x2a << 16, true);
    c.cancel_pointer();
    c.pointer(t, MOUSE, Phase::Move((513, 10))).unwrap();
    let (sample, gesture, _) = c.sample_with_moves();
    assert_eq!(sample, Sample::default());
    assert!(gesture.pressed && gesture.held);
    c.pointer(t, MOUSE, Phase::Up((513, 10))).unwrap();
    c.key(t, 0x2a << 16, false);
    assert_eq!(c.sample(), Sample::default());
}

#[test]
fn benchmark_samples_at_frame_boundaries() {
    let (mut c, t) = setup();
    let start = std::time::Instant::now();
    let mut count = 0;
    for i in 0..100_000 {
        let pressed = std::hint::black_box(i % 2 == 0);
        c.key(t, 0x1c << 16, pressed);
        c.pad(0, Some((0, i16::MAX, 0)));
        count += u32::from(std::hint::black_box(c.sample().buttons));
    }
    assert_eq!(count, 1_650_000);
    println!("samples=100000 elapsed_us={}", start.elapsed().as_micros());
}

#[test]
#[ignore = "explicit private EU image and expected SHA-256"]
fn private_keyboard_pad_and_pointer_reach_the_same_menu_actions() {
    let path = std::env::var_os("SKY_MENU_IMAGE").unwrap();
    let sha = std::env::var("SKY_MENU_SHA").unwrap();
    let open = || Machine::new(Cartridge::open(std::path::Path::new(&path), &sha).unwrap());
    let mut reference = open();
    let mut actual = open();
    let (mut c, t) = setup();
    for i in 1_u64..=1494 {
        let initial = (55..=891).contains(&i) && (i - 55) % 52 < 5;
        let enter = initial || (1279..=1282).contains(&i);
        let down = (1251..=1254).contains(&i);
        let cancel = (1334..=1337).contains(&i) || (1442..=1446).contains(&i);
        let point = (1388..=1392).contains(&i).then_some((57, 38));
        let mask = u16::from(enter) | (u16::from(cancel) << 1) | (u16::from(down) << 7);
        if i == 1240 {
            c.key(t, 0x1c << 16, true);
            c.focus(false);
            assert!(c.step(&mut actual, true).unwrap().is_none());
            assert_eq!(actual.frames(), i - 1);
            c.focus(true);
        }
        c.key(t, 0x1c << 16, enter);
        c.key(t, 1 << 16, cancel);
        c.pad(0, Some((if down { 2 } else { 0 }, 0, 0)));
        if i == 1388 {
            c.pointer(t, MOUSE, Phase::Down((626, 76))).unwrap();
        } else if i == 1393 {
            c.pointer(t, MOUSE, Phase::Up((626, 76))).unwrap();
        }
        let render = matches!(i, 1180 | 1268 | 1302 | 1348 | 1432 | 1494);
        reference.frame(mask, point, render).unwrap();
        assert_eq!(
            c.step(&mut actual, render).unwrap(),
            Some(Sample {
                buttons: mask,
                point
            })
        );
        assert_eq!(
            actual.register9(0x130).unwrap() & 1023,
            u32::from(!mask & 1023)
        );
        if render {
            assert!(actual.screens() == reference.screens(), "panels at {i}");
            assert!(
                actual
                    .screens()
                    .1
                    .iter()
                    .any(|v| *v != actual.screens().1[0])
            );
        }
    }
    assert_eq!(actual.revision(), 0);
}
