//! Private comparison with ordinary commands from a new machine. No slot I/O.
use super::{menu_video::replay, *};
use crate::{
    boot::{half, word},
    machine::shortcuts::{Gesture, Shortcuts},
    video::diamond::{Mode, Status},
};
use std::path::PathBuf;

const INFO: usize = 0x7f4;
const MOVE: usize = INFO + 0x124;
const ENTITY: usize = 0x12dcc;
const BEGIN: usize = 28276;
const CYCLE: usize = 400;
const LAUNCH: usize = 28340;

fn path(k: &str) -> PathBuf {
    std::env::var_os(k)
        .expect("missing local check input")
        .into()
}

fn scene(m: &Machine) -> usize {
    let r = &m.hw.mem.bytes;
    let a = word(r, 0x354138);
    assert_eq!(word(r, 0x35413c), a);
    assert_eq!(word(r, 0xafad4), 14);
    (a - MAIN) as usize
}

fn new_machine() -> Machine {
    Machine::new(
        Cartridge::open(
            &path("SKY_QOL_IMAGE"),
            &std::env::var("SKY_QOL_SHA").unwrap(),
        )
        .unwrap(),
    )
}

#[derive(PartialEq, Eq)]
struct Outcome {
    turn: u16,
    wind: u16,
    team: [(u16, u16, u32, u16, [u8; 32]); 20],
    draws: [u8; 40],
}
fn read(m: &Machine) -> Outcome {
    let r = &m.hw.mem.bytes;
    let d = &r[scene(m)..];
    Outcome {
        turn: half(d, 0x780),
        wind: half(d, 0x784),
        team: std::array::from_fn(|i| {
            let a = ENTITY + 184 * i;
            let k = INFO + 0x240 * i;
            if word(d, a) != 1 {
                return Default::default();
            }
            (
                half(d, a + 0x26),
                half(d, k + 4),
                word(d, a + 4),
                half(d, k + 16),
                *d[k + 0x124..].first_chunk().unwrap(),
            )
        }),
        draws: *r[0x354170..].first_chunk().unwrap(),
    }
}
fn compare(a: &Outcome, b: &Outcome) {
    assert_eq!((a.turn, a.wind), (b.turn, b.wind));
    for (i, (a, b)) in a.team.iter().zip(b.team.iter()).enumerate() {
        assert!(
            a.0 == b.0 && a.1 == b.1 && a.2 == b.2 && a.3 == b.3,
            "actor {i} hp or identity or position"
        );
        assert!(a.4 == b.4, "actor {i} moves");
    }
    assert!(a.draws == b.draws, "dungeon random sequence");
}

// The ready-to-play dungeon waits at the same place for all three routes.
// Keep global and dungeon draws separate: simply opening X changes the global
// counter one tick later. Only compare every global step at identical inputs.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Route {
    Menu,
    Favorite,
    Diamond,
}

fn sample(m: &mut Machine, moves: &mut Shortcuts, keys: u16, g: Gesture) {
    moves
        .frame(m, keys, None, g, |m, k, t| m.frame(k, t, false))
        .unwrap();
}

fn reject_and_cancel(m: &mut Machine, moves: &mut Shortcuts) {
    let base = scene(m);
    let at = base + MOVE;
    let before = read(m);
    let trigger = Gesture {
        pressed: true,
        held: true,
        ..Gesture::default()
    };
    let held = Gesture {
        held: true,
        ..Gesture::default()
    };
    let none = Gesture::default();
    let first = half(&m.hw.mem.bytes, base + INFO + 0x4c);
    assert_eq!(first, 3);
    for mask in [16, 80, 64, 96, 32, 160, 128, 144] {
        sample(m, moves, mask, if mask == 16 { trigger } else { held });
        let view = moves.overlay().unwrap();
        assert_eq!(view.display.mode, Mode::Open);
        assert_eq!(half(&m.hw.mem.bytes, base + INFO + 0x4c), first);
    }
    // A held direction survives the trigger release but never reaches DS.
    sample(m, moves, 144, none);
    sample(m, moves, 144, none);
    assert!(moves.overlay().is_none());
    sample(m, moves, 0, none);
    assert_eq!(half(&m.hw.mem.bytes, base + INFO + 0x4c), first);
    compare(&before, &read(m));
    for (slot, changed, flag, status) in [
        (3, 0, 5, Status::Empty),
        (0, 6, 0, Status::Exhausted),
        (1, 10, 1, Status::Sealed),
        (0, 8, 7, Status::Linked),
        (0, 0, 37, Status::Unavailable),
    ] {
        let old = m.hw.mem.bytes[at + changed];
        m.hw.mem.store::<1>(at + changed, flag);
        let start = read(m);
        let key = [1, 2, 1024, 2048][slot];
        sample(
            m,
            moves,
            key,
            Gesture {
                slot: Some(slot as u8),
                ..trigger
            },
        );
        let show = moves.overlay().unwrap().display;
        assert_eq!(show.mode, Mode::Refused(slot as u8));
        assert_eq!(show.slots[slot].status, status);
        sample(m, moves, key, none);
        sample(m, moves, key, none);
        sample(m, moves, 0, none);
        compare(&start, &read(m));
        m.hw.mem.store::<1>(at + changed, old.into());
    }
    // The operator must make a new decision if an offer changed.
    sample(m, moves, 0, trigger);
    m.hw.mem.store::<1>(at + 6, 16);
    sample(
        m,
        moves,
        1,
        Gesture {
            slot: Some(0),
            ..held
        },
    );
    assert!(moves.overlay().is_none());
    m.hw.mem.store::<1>(at + 6, 17);
    sample(m, moves, 0, none);
    sample(m, moves, 0, trigger);
    sample(
        m,
        moves,
        1,
        Gesture {
            cancelled: true,
            ..none
        },
    );
    assert!(moves.overlay().is_none());
    sample(m, moves, 0, none);
    compare(&before, &read(m));
}

fn ordinary(i: usize, slot: usize) -> u16 {
    match i {
        0 => 1024,
        35 | 164 | 214 => 1,
        // The guest remembers the cursor from the preceding selection.
        90 if slot > 0 => 128,
        _ => 0,
    }
}

fn route(route: Route) -> (Vec<Outcome>, Vec<u16>) {
    let mut m = new_machine();
    let mut moves = Shortcuts::new(&m);
    let input = replay(&path("SKY_QOL_INPUT"), BEGIN);
    let mut result = Vec::new();
    let mut global = Vec::new();
    for (k, t) in input {
        m.frame(k, t, false).unwrap();
    }
    let base = scene(&m);
    let first = base + MOVE;
    assert_eq!(
        &m.hw.mem.bytes[first..first + 8],
        &[5, 0, 0, 0, 188, 0, 17, 0]
    );
    assert_eq!(m.hw.mem.bytes[first + 24] & 1, 0);
    if route == Route::Diamond {
        reject_and_cancel(&mut m, &mut moves);
    }
    while m.frames() < LAUNCH as u64 - 1 {
        m.frame(0, None, false).unwrap();
    }
    // All three sessions use the same test-only fourth move and initial
    // favorite. These changes apply exclusively to volatile lab memory.
    let mem = &mut m.hw.mem;
    mem.store::<1>(first, 13);
    mem.store::<4>(first + 24, 5);
    mem.store::<4>(first + 28, 190 + (13 << 16));
    let mut expected_pp = [17, 20, 22, 13];
    let mut wind = half(&m.hw.mem.bytes, base + 0x784);
    for slot in 0..4 {
        if route == Route::Favorite {
            // Independent, stock L+A with the requested move already set.
            for j in 0..4 {
                let pos = first + 8 * j;
                let flags = m.hw.mem.bytes[pos] & !8;
                m.hw.mem
                    .store::<1>(pos, u32::from(flags) + if j == slot { 8 } else { 0 });
            }
        }
        let mut accepted = false;
        for phase in 0..CYCLE {
            match route {
                Route::Menu => m.frame(ordinary(phase, slot), None, false).unwrap(),
                Route::Favorite => m
                    .frame(if phase == 226 { 513 } else { 0 }, None, false)
                    .unwrap(),
                Route::Diamond => {
                    let start = if slot % 2 == 0 { 190 } else { 226 };
                    let g = Gesture {
                        pressed: phase == start,
                        held: (start..=250).contains(&phase),
                        slot: (phase == 226).then_some(slot as u8),
                        cancelled: false,
                    };
                    let keys = if (226..=274).contains(&phase) {
                        [1, 2, 1024, 2048][slot]
                    } else {
                        0
                    };
                    sample(&mut m, &mut moves, keys, g);
                    if phase == 226 {
                        assert_eq!(
                            moves.overlay().unwrap().display.mode,
                            Mode::Selected(slot as u8)
                        );
                    }
                }
            }
            global.push(half(&m.hw.mem.bytes, 0xaf7cc));
            let d = &m.hw.mem.bytes[base..];
            let action = half(d, INFO + 0x4a);
            if action == 20 {
                assert_eq!(d[INFO + 0x54], slot as u8);
                accepted = true;
            }
            if route != Route::Favorite {
                assert_eq!([0, 1, 2, 3].map(|j| d[MOVE + 8 * j] & 8), [8, 0, 0, 0]);
            }
        }
        assert!(accepted);
        expected_pp[slot] -= 1;
        wind -= 1;
        let d = &m.hw.mem.bytes[base..];
        assert_eq!(half(d, 0x784), wind);
        assert_eq!([0, 1, 2, 3].map(|j| d[MOVE + 8 * j + 6]), expected_pp);
        let mut out = read(&m);
        if route == Route::Favorite {
            // The one deliberate fixture difference is the selected hotkey.
            for j in 0..4 {
                out.team[0].4[8 * j] &= !8;
            }
            out.team[0].4[0] |= 8;
        }
        result.push(out);
    }
    if route == Route::Diamond {
        m.frame(1024, None, false).unwrap();
        for _ in 0..35 {
            m.frame(0, None, false).unwrap();
        }
        let mut dispatched = false;
        moves
            .frame(
                &mut m,
                2,
                None,
                Gesture {
                    pressed: true,
                    held: true,
                    slot: Some(1),
                    cancelled: false,
                },
                |m, k, t| {
                    dispatched = k == 2;
                    m.frame(k, t, false)
                },
            )
            .unwrap();
        assert!(dispatched && moves.overlay().is_none());
    }
    assert_eq!(m.revision(), 0);
    (result, global)
}

#[test]
#[ignore = "local C2SP image, digest and native opening inputs"]
fn compare_slots() {
    let (menu, stock, shortcut) = std::thread::scope(|s| {
        let menu = s.spawn(|| route(Route::Menu));
        let stock = s.spawn(|| route(Route::Favorite));
        let fast = route(Route::Diamond);
        (menu.join().unwrap(), stock.join().unwrap(), fast)
    });
    assert_eq!(shortcut.0.len(), 4);
    for i in 0..4 {
        compare(&menu.0[i], &shortcut.0[i]);
        compare(&stock.0[i], &shortcut.0[i]);
    }
    assert_eq!(
        menu.1.iter().zip(&stock.1).position(|(a, b)| a != b),
        Some(1)
    );
    assert!(
        stock.1 == shortcut.1,
        "global state must match original L+A at every frame"
    );
}

// The original controller and the shortcut must hit the same opponent.
// An attempted diagonal while holding the trigger must not change the attack.
fn beach(diamond: bool) -> (Outcome, usize) {
    let mut m = new_machine();
    let mut controls = Shortcuts::new(&m);
    for (keys, touch) in replay(&path("SKY_QOL_INPUT"), 38380) {
        m.frame(keys, touch, false).unwrap();
    }
    let base = scene(&m);
    let initial = read(&m);
    let team_pos = initial.team[0].2;
    let target = (4..20)
        .find(|&j| initial.team[j].2 == team_pos - 0x10000)
        .unwrap();
    let other = (4..20)
        .find(|&j| initial.team[j].2 == team_pos - 0x10001)
        .unwrap();
    let initial_pp = m.hw.mem.bytes[base + MOVE + 6];
    assert_eq!(initial_pp, 17);
    assert_eq!(m.hw.mem.bytes[base + MOVE] & 8, 0);
    if !diamond {
        m.hw.mem.store::<1>(base + MOVE, 13);
    }
    let mut hit = None;
    let mut actual = None;
    for step in 1..=600 {
        if diamond {
            let press = step == 10;
            let act = step == 60;
            let gesture = Gesture {
                pressed: press,
                held: (10..=61).contains(&step),
                slot: act.then_some(0),
                cancelled: false,
            };
            let keys = if act {
                1
            } else if (19..=25).contains(&step) {
                96
            } else {
                0
            };
            sample(&mut m, &mut controls, keys, gesture);
            if step == 25 {
                assert_eq!(controls.overlay().unwrap().display.mode, Mode::Open);
                assert_eq!(m.hw.mem.bytes[base + INFO + 0x4c], 4);
            }
            assert_eq!(m.hw.mem.bytes[base + MOVE] & 8, 0);
        } else {
            m.frame(
                match step {
                    60 => 513,
                    _ => 0,
                },
                None,
                false,
            )
            .unwrap();
        }
        let d = &m.hw.mem.bytes[base..];
        if step == 60 {
            assert_eq!(half(d, INFO + 0x4a), 20);
            assert_eq!(d[INFO + 0x4c], 4);
            assert_eq!(d[INFO + 0x54], 0);
        }
        if step <= 60 {
            assert_eq!(half(d, 0x784), initial.wind);
            assert_eq!(word(d, ENTITY + 4), team_pos);
        }
        if half(d, INFO + 0x240 * target + 16) < initial.team[target].3 && hit.is_none() {
            hit = Some(step);
            assert_eq!(half(d, INFO + 0x240 * other + 16), initial.team[other].3);
        }
        if d[MOVE + 6] == initial_pp - 1 && actual.is_none() {
            actual = Some(step);
        }
    }
    let mut end = read(&m);
    assert_eq!(end.wind + 1, initial.wind);
    assert_eq!(end.team[0].4[6] + 1, initial_pp);
    assert!(actual.is_some());
    end.team[0].4[0] &= !8;
    assert_eq!(m.revision(), 0);
    (
        end,
        hit.expect("expected damage to the opponent directly ahead"),
    )
}

#[test]
#[ignore = "local C2SP image, digest and native opening inputs"]
fn beach_uses_native_facing() {
    let (a, b) = std::thread::scope(|s| {
        let original = s.spawn(|| beach(false));
        let shortcut = beach(true);
        (original.join().unwrap(), shortcut)
    });
    compare(&a.0, &b.0);
    assert_eq!(a.1, b.1);
}
