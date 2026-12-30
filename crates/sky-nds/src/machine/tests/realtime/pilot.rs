//! End-to-end floor transitions using only native inputs. A small test-only
//! pathfinder keeps the routes independent of input timings and changing AI.
//! No cell data or coordinates are printed or passed to the live controller.
use super::*;
const KEYS: [u16; 8] = [128, 144, 16, 80, 64, 96, 32, 160];
fn xy(d: &[u8], off: usize) -> (i32, i32) {
    (half(d, off) as i16 as i32, half(d, off + 2) as i16 as i32)
}
fn index(p: (i32, i32)) -> Option<usize> {
    ((0..56).contains(&p.0) && (0..32).contains(&p.1)).then_some((p.0 + p.1 * 56) as usize)
}
fn offset(n: usize) -> usize {
    0x40e0 + n * 20
}
fn stepdir(p: (i32, i32), dir: usize) -> (i32, i32) {
    let delta = [
        (0, 1),
        (1, 1),
        (1, 0),
        (1, -1),
        (0, -1),
        (-1, -1),
        (-1, 0),
        (-1, 1),
    ][dir];
    (p.0 + delta.0, p.1 + delta.1)
}
fn dir(p: (i32, i32), q: (i32, i32)) -> usize {
    let t = (p.0 + (q.0 - p.0).signum(), p.1 + (q.1 - p.1).signum());
    (0..8).find(|i| stepdir(p, *i) == t).unwrap_or(0)
}
fn distance(p: (i32, i32), q: (i32, i32)) -> i32 {
    (p.0 - q.0).abs().max((p.1 - q.1).abs())
}
fn route(d: &[u8], p: (i32, i32), q: (i32, i32)) -> Option<u16> {
    let mut queue = std::collections::VecDeque::from([(p, 0)]);
    let mut seen = [false; 1792];
    seen[index(p)?] = true;
    let walk = |point| index(point).is_some_and(|n| half(d, offset(n)) & 3 == 1);
    while let Some((at, first)) = queue.pop_front() {
        for i in [0, 2, 4, 6, 1, 3, 5, 7] {
            let next = stepdir(at, i);
            let Some(j) = index(next) else { continue };
            if seen[j] || !walk(next) {
                continue;
            }
            if i % 2 == 1 && (!walk((next.0, at.1)) || !walk((at.0, next.1))) {
                continue;
            }
            let input = if first == 0 { KEYS[i] } else { first };
            if next == q {
                return Some(input);
            }
            seen[j] = true;
            queue.push_back((next, input));
        }
    }
    None
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Route {
    Opening,
    Resumed,
    Second,
}

fn enter(route: Route, observe: &mut impl FnMut(&Machine)) -> (Machine, Shortcuts) {
    let mut m = if route == Route::Resumed {
        resumed()
    } else {
        new_machine()
    };
    let mut c = Shortcuts::new(&m);
    c.set_realtime(true);
    let (source, frames) = match route {
        Route::Opening => ("SKY_QOL_INPUT", 27860),
        Route::Second => {
            let start = super::super::isolated_replay::source_file(
                &path("SKY_NORMAL_SAVE"),
                crate::storage::context(m.fingerprint()),
                1,
            );
            assert!(m.load_save(start.raw()));
            ("SKY_SECOND_INPUTS", 14948)
        }
        Route::Resumed => return (m, c),
    };
    for (keys, touch) in replay(&path(source), frames) {
        c.frame(&mut m, keys, touch, BLANK, |m, k, t| m.frame(k, t, false))
            .unwrap();
        observe(&m);
    }
    (m, c)
}

fn play(run: Route) {
    observe_route(run, |_| {});
}

fn observe_route(run: Route, mut observe: impl FnMut(&Machine)) -> Machine {
    let (mut m, mut c) = enter(run, &mut observe);
    let start = m.frames();
    let revision = m.revision();
    let mut last_input = 0;
    let mut place = 0;
    let mut last_p = (0, 0);
    let mut since = start;
    let mut seen = 0u32;
    let mut moves = 0;
    let mut skills = 0;
    let mut boss_arrived = false;
    let mut boss_defeated = false;
    let mut exited = false;
    let mut headings = 0u8;
    for _ in 0..25000 {
        observe(&m);
        let f = m.frames() + 1;
        let mut input = 0;
        let mut g = BLANK;
        if c.in_dungeon(&m) {
            let d = floor(&m);
            let here = half(d, 0x748);
            let p = xy(d, ENTITY + 4);
            let stairs = xy(d, 0x40c4 + 0x8c20);
            let modal = shortcuts::foreground(&m.hw.mem.bytes).is_none();
            let free = !modal
                && half(d, MON + 0x4a) == 0
                && word(d, 0xc4) == MAIN + (base(&m) + ENTITY) as u32
                && d[0x1a21c + 0x20] == 3;
            if here != place {
                place = here;
                since = f;
            }
            if p != last_p {
                last_p = p;
                since = f;
                moves += 1;
            }
            if d[0x748] == if run == Route::Second { 3 } else { 1 } && free {
                seen |= 1u32.checked_shl(u32::from(d[0x749])).unwrap();
            }
            let foe = (4..20)
                .filter(|&n| {
                    word(d, ENTITY + 184 * n) == 1
                        && half(d, MON + 0x240 * n + 0x10) > 0
                        && d[MON + 0x240 * n + 8] == 0
                })
                .map(|n| xy(d, ENTITY + 184 * n + 4))
                .min_by_key(|q| (distance(p, *q), q.0 != p.0));
            if d[0x748] == 2 && half(d, MON + 16) > 0 {
                boss_arrived |= foe.is_some() && free;
                boss_defeated |= boss_arrived && foe.is_none();
            }
            let to_stairs = index(stairs).is_some() && stairs != (0, 0);
            let age = f - last_input;
            if free {
                if let Some(q) = foe.filter(|q| distance(p, *q) == 1) {
                    let k = dir(p, q);
                    // Release the previous button before the next edge.
                    if age >= 4 {
                        if d[MON + 0x4c] as usize != k {
                            input = 2048 | KEYS[k];
                        } else if d[MON + MOVES + 6] > 0 {
                            g = Gesture {
                                slot: Some(0),
                                ..OPEN
                            };
                        } else {
                            input = 1;
                        }
                    }
                } else if to_stairs && p != stairs {
                    input = route(d, p, stairs).unwrap_or(1);
                } else if let Some(q) = foe.filter(|_| !to_stairs) {
                    input = route(d, p, q).unwrap_or(1);
                } else if age > 32 {
                    input = 1;
                }
                if f - since > 670 && f % 260 < 12 {
                    input = KEYS[((f / 260) % 8) as usize];
                }
                // Aim at the next waypoint from the actual body position.
                // In a bend, a single digital pulse no longer completes a step.
                if let Some(k) = KEYS.iter().position(|key| *key == input)
                    && let Some((x, y)) = c.center(0, half(d, ENTITY + 0x26))
                {
                    let (tx, ty) = stepdir(p, k);
                    let (dx, dy) = (24 * tx + 12 - x, 24 * ty + 12 - y);
                    let radius = (dx * dx + dy * dy).isqrt().max(1);
                    c.set_motion((dx * 127 / radius) as i8, (dy * 127 / radius) as i8, false);
                }
            } else if !free && age >= 31 && (modal || d[0x1a21c + 0x20] != 3) {
                input = if f - since > 1600 && f % 320 < 60 {
                    2
                } else {
                    1
                };
            }
            assert!(
                f - since <= 6000,
                "stalled at floor {} after {moves} moves and {skills} skills",
                d[0x749]
            );
        } else if place != 0 && f - start > 600 {
            if f - since > 2000 {
                exited = true;
                break;
            }
            if f - last_input >= 31 {
                input = 1;
            }
        } else if f - last_input >= 31 {
            input = 1;
        }
        if input != 0 || g.pressed {
            last_input = f;
        }
        if let Some(n) = KEYS.iter().position(|k| *k == input) {
            headings |= 1 << n;
        }
        step(&mut m, &mut c, input, g);
        if g.pressed
            && c.overlay()
                .is_some_and(|o| o.display.mode == Mode::Selected(0))
        {
            skills += 1;
        }
    }
    println!(
        "route frames={} floors={} headings={} position changes={moves} shortcuts={skills} arena cleared={boss_defeated}",
        m.frames() - start,
        seen.count_ones(),
        headings.count_ones()
    );
    assert!(exited && !c.in_dungeon(&m) && c.charge().is_none());
    assert_eq!(
        seen,
        match run {
            Route::Opening => 0b11110,
            Route::Resumed => 0b11100,
            Route::Second => 0b1111110,
        }
    );
    assert!(moves >= 35 && headings.count_ones() >= 5);
    if run != Route::Second {
        assert!(boss_defeated && skills >= 2);
    }
    assert_eq!(m.revision(), revision);
    assert!(m.save_idle());
    m
}

#[test]
#[ignore = "local C2SP cartridge and prologue inputs"]
fn continuous_opening_and_arena() {
    play(Route::Opening)
}
#[test]
#[ignore = "local C2SP cartridge and isolated native interruption"]
fn native_resume_and_arena() {
    play(Route::Resumed)
}
#[test]
#[ignore = "local C2SP cartridge, first normal save and second mission inputs"]
fn second_mission() {
    play(Route::Second)
}

#[test]
#[ignore = "local C2SP cartridge, first normal save, second mission and resume inputs"]
fn private_realtime_floor_autosaves() {
    let mut checks = crate::machine::autosave::dungeon::tests::Campaign::default();
    let end = observe_route(Route::Second, |machine| checks.observe(machine));
    checks.verify(end.into_cartridge(), 6);
}
