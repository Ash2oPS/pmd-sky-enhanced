//! Ordered private turn probes. Four fresh machines, native controls only.
use super::menu_video::{capture, replay};
use super::*;
use std::path::PathBuf;
use std::time::{Duration, Instant};
mod watch;
use watch::{Row, Stats};

const START: usize = 27251;
const ARRIVAL: usize = 27912;
const MAP: usize = 28325;
const BOSS: usize = 38369;
pub(super) const WAIT_END: usize = 30197;
const KNOCKOUT: usize = 40791;
const END: usize = 42682;
const SHOTS: [usize; 15] = [
    27401, 27912, 29078, 29382, 31450, 31566, 32331, 34352, 35006, 35905, 36497, 38369, 39369,
    KNOCKOUT, END,
];
const EXTRA: [usize; 9] = [
    28300, 28325, 28370, 28400, 28435, 28465, 28540, 28620, 28720,
];

fn path(key: &str) -> PathBuf {
    std::env::var_os(format!("SKY_TURNS_{key}"))
        .expect("missing private lab path")
        .into()
}

// A second route diverges only after the recorded opening walk and battle.
// Select twice, a blocked diagonal, unassigned shortcut, regular attack,
// then pass using B+A. Do not change any RAM, RNG state or timer.
pub(super) fn survey(frame: usize) -> u16 {
    match frame {
        28301..=28305 | 28371..=28374 => 4,
        28410..=28422 => 96,
        28445..=28452 => 513,
        28561..=28565 => 1,
        28625..=WAIT_END => 3,
        _ => 0,
    }
}

#[derive(Default)]
struct Trace {
    rows: Vec<Option<Row>>,
    stats: Stats,
    boss: Stats,
    elapsed: Duration,
    frames: usize,
}

#[derive(Debug, PartialEq, Eq)]
enum Drift {
    Scene,
    Turn,
    Monster,
    Random,
    Map,
    Action,
    Order,
}

fn mismatch(a: Option<&Row>, b: Option<&Row>) -> Option<Drift> {
    let (Some(a), Some(b)) = (a, b) else {
        return (a != b).then_some(Drift::Scene);
    };
    if a.floor != b.floor {
        return Some(Drift::Scene);
    }
    if a.wind != b.wind || a.phase != b.phase {
        return Some(Drift::Turn);
    }
    if a.actors != b.actors {
        return Some(Drift::Monster);
    }
    if a.draws != b.draws {
        return Some(Drift::Random);
    }
    if a.layout != b.layout {
        return Some(Drift::Map);
    }
    if a.actions != b.actions {
        return Some(Drift::Action);
    }
    (a.ordered != b.ordered).then_some(Drift::Order)
}

fn run(wait: bool, cached: bool) -> Trace {
    let sha = std::env::var("SKY_TURNS_SHA").unwrap();
    let end = if wait { WAIT_END } else { END };
    let route = replay(&path("INPUT"), end);
    let mut m = Machine::new(Cartridge::open(&path("IMAGE"), &sha).unwrap());
    m.set_translation(cached);
    let mut trace = Trace::default();
    let mut max_events = 0;
    let start = Instant::now();
    for (index, (keys, touch)) in route.into_iter().enumerate() {
        let frame = index + 1;
        if frame == START {
            m.hw.audit = Some(Vec::new());
        }
        let alt = wait && frame > 28276;
        let (keys, touch) = if alt {
            (survey(frame), None)
        } else {
            (keys, touch)
        };
        let display = if alt {
            EXTRA.contains(&frame)
        } else {
            SHOTS.contains(&frame)
        };
        let before = Instant::now();
        assert!(
            m.frame(keys, touch, display).is_ok(),
            "stopped at frame {frame}"
        );
        assert_eq!((m.revision(), m.cycles()), (0, frame as u64 * 560190));
        if frame < START {
            continue;
        }
        trace.elapsed += before.elapsed();
        trace.frames += 1;
        if display {
            let directory = path(if alt { "MAP" } else { "FRAMES" });
            let expected = capture(&directory.join(format!("{frame}.bmp")));
            let (top, bottom) = m.screens();
            assert!(
                top.iter().chain(bottom).eq(&expected),
                "private reference at frame {frame}"
            );
            if alt && matches!(frame, 28300 | 28325 | 28370 | 28400) {
                let black = bottom.iter().filter(|&&c| c == 0xff00_0000).count();
                assert_eq!(black > 49000, (MAP..28400).contains(&frame));
            }
        }
        let row = trace.stats.sample(&m);
        if matches!(
            frame,
            27401 | ARRIVAL | 28300 | 28435 | 29382 | 35006 | 35905 | BOSS | 39369
        ) {
            assert!(watch::validate(&m), "position links at frame {frame}");
        }
        if let (Some(Some(last)), Some(next)) = (trace.rows.last(), &row) {
            trace.stats.compare(last, next);
            if frame >= BOSS {
                let before = trace.boss.pp[0];
                trace.boss.compare(last, next);
                if frame > KNOCKOUT && trace.boss.pp[0] != before {
                    assert_eq!(frame, KNOCKOUT + 27, "late PP debit moved");
                    println!("post_impact_debit={frame}");
                }
            }
        }
        if !wait && frame == KNOCKOUT {
            assert_eq!(trace.boss.pp, [4, 4, 2]);
            assert_eq!(trace.boss.wind_steps, 4);
            println!("through_last_impact={:?}", trace.boss);
        }
        trace.rows.push(row);
        let audit = m.hw.audit.as_mut().unwrap();
        max_events = max_events.max(audit.len());
        audit.clear();
        if matches!(frame, START | BOSS) {
            println!(
                "wait={wait} cached={cached} frame={frame} elapsed_ms={}",
                start.elapsed().as_millis()
            );
        }
    }
    println!(
        "wait={wait} cached={cached} frames={} peak_events={max_events} engine_us={} elapsed_ms={} metrics={:?} boss_effects={:?}",
        trace.frames,
        trace.elapsed.as_micros(),
        start.elapsed().as_millis(),
        trace.stats,
        trace.boss
    );
    trace
}

fn compare(wait: bool, fast: &Trace, slow: &Trace) {
    assert_eq!(fast.rows.len(), slow.rows.len());
    for (n, (a, b)) in fast.rows.iter().zip(&slow.rows).enumerate() {
        if let Some(why) = mismatch(a.as_ref(), b.as_ref()) {
            panic!("{why:?} at frame {} wait={wait}", START + n);
        }
    }
    assert_eq!(fast.stats, slow.stats);
    assert_eq!(fast.boss, slow.boss);
    let at = |n: usize| {
        fast.rows[n - START]
            .as_ref()
            .expect("missing active dungeon")
    };
    assert!(fast.stats.random > 0 && fast.stats.moves[0] > 0 && fast.stats.regular[0] > 0);
    assert!(fast.stats.losses[0] > 0 && fast.stats.losses[2] > 0 && fast.stats.exits > 0);
    if wait {
        assert_eq!(fast.stats.wind_steps, 200);
        assert!(at(START).wind.checked_sub(at(WAIT_END).wind) == Some(200));
        assert!(fast.stats.wait > 0);
        // No move, PP loss or extra turn during map navigation, blocked
        // direction or shortcut refusal. The next valid attack takes one.
        for n in 28300..=28540 {
            assert!(
                at(n).wind == at(28300).wind && at(n).actors[0] == at(28300).actors[0],
                "cost at {n}"
            );
        }
        assert!(at(28540).wind.checked_sub(at(28620).wind) == Some(1));
    } else {
        assert!(at(BOSS).actors.iter().flatten().count() >= 4);
        assert!(
            fast.rows.last().unwrap().is_none(),
            "no return from dungeon"
        );
        assert_eq!(fast.boss.pp, [5, 4, 2]);
        assert_eq!(fast.boss.wind_steps, 4, "extra turn after last impact");
        assert_eq!(fast.boss.exits, 2);
        assert!(fast.boss.losses[2] > 0);
        assert!(fast.stats.abilities[1] > 0 && fast.stats.abilities[2] > 0);
    }
}

#[test]
#[ignore = "explicit EU image, normal route and local capture sets"]
fn private_turns() {
    std::thread::scope(|s| {
        [true, false]
            .map(|wait| {
                let fast = s.spawn(move || run(wait, true));
                let slow = s.spawn(move || run(wait, false));
                (wait, fast, slow)
            })
            .into_iter()
            .for_each(|(wait, fast, slow)| {
                compare(wait, &fast.join().unwrap(), &slow.join().unwrap())
            });
    });
}

#[test]
fn busproof_turn_rejects_transient_variation_even_after_convergence() {
    let base = Row {
        floor: 1,
        wind: 100,
        phase: 2,
        actors: [None; 20],
        draws: [0; 42],
        layout: [0; 32],
        actions: [0; 32],
        ordered: [0; 32],
    };
    let mut mutations = [base; 6];
    mutations[0].floor += 1;
    mutations[1].wind -= 1;
    mutations[2].draws[39] ^= 1;
    mutations[3].layout[19] ^= 1;
    mutations[4].actions[21] ^= 1;
    mutations[5].ordered[1] ^= 1;
    for (bad, expected) in mutations.into_iter().zip([
        Drift::Scene,
        Drift::Turn,
        Drift::Random,
        Drift::Map,
        Drift::Action,
        Drift::Order,
    ]) {
        let diff = [base, bad, base]
            .into_iter()
            .enumerate()
            .find_map(|(i, row)| mismatch(Some(&base), Some(&row)).map(|d| (i, d)));
        assert_eq!(diff, Some((1, expected)));
    }
    assert_eq!(mismatch(Some(&base), None), Some(Drift::Scene));
}
