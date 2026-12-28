//! Distinguish an occupied cell from a stale six-byte record. No images,
//! locations or identities escape the test process.
use super::*;
const START: usize = 29_382;
const END: usize = 31_450;
const ENTITIES: usize = 0x12dcc;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Located {
    cell: usize,
    item: Item,
}

fn cell(data: &[u8], entity: usize) -> Option<usize> {
    let x = usize::from(half(data, entity + 4));
    let y = usize::from(half(data, entity + 6));
    (x < 56 && y < 32).then_some(y * 56 + x)
}

fn located(data: &[u8], base: u32, n: usize) -> Option<Located> {
    let entity = ENTITIES + (n + 20) * 184;
    let ptr = base + entity as u32;
    let slot = 0x3e40 + n * 6;
    let cell = cell(data, entity)?;
    if word(data, entity) != 3
        || word(data, entity + 0xb4) != base + slot as u32
        || word(data, 0x12bc8 + n * 4) != ptr
        || word(data, 0x40e0 + cell * 20 + 16) != ptr
        || data[slot] & 1 == 0
    {
        return None;
    }
    Some(Located {
        cell,
        item: *data[slot..].first_chunk().unwrap(),
    })
}

#[derive(PartialEq, Eq)]
struct Witness {
    bag: [Item; 50],
    located: [Option<Located>; 64],
    team: [Option<usize>; 2],
    floor: u16,
    turn: [u16; 2],
}

fn observe(ram: &[u8]) -> Witness {
    let data = scene(ram).expect("pickup outside dungeon");
    let base = word(ram, 0x354138);
    assert!(word(ram, 0x2a44e8) == MAIN + 0x2a4164);
    Witness {
        bag: *ram[0x2a4164..].as_chunks::<6>().0.first_chunk().unwrap(),
        located: std::array::from_fn(|i| located(data, base, i)),
        team: std::array::from_fn(|i| cell(data, ENTITIES + i * 184)),
        floor: half(data, 0x748),
        turn: [half(data, 0x780), half(data, 0x784)],
    }
}

fn replay_pickup(cached: bool) -> Vec<Witness> {
    let mut m = Machine::new(
        Cartridge::open(&path("IMAGE"), &std::env::var("SKY_PROGRESS_SHA").unwrap()).unwrap(),
    );
    m.set_translation(cached);
    let mut log = Vec::new();
    for (i, (keys, touch)) in replay(&path("NORMAL"), END).into_iter().enumerate() {
        assert!(m.frame(keys, touch, false).is_ok());
        assert_eq!(m.revision(), 0);
        if i + 1 >= START {
            log.push(observe(&m.hw.mem.bytes[..RAM]));
        }
    }
    log
}

#[test]
#[ignore = "explicit private command stream through first inventory gain"]
fn private_pickup() {
    let log = std::thread::scope(|s| {
        let cached = s.spawn(|| replay_pickup(true));
        let other = replay_pickup(false);
        let fast = cached.join().unwrap();
        assert_eq!(fast.iter().zip(&other).position(|(a, b)| a != b), None);
        fast
    });
    assert!(log.iter().all(|w| w.floor == log[0].floor));
    let occupied = |row: &Witness| row.bag.iter().filter(|v| v[0] & 1 != 0).count();
    assert!(occupied(&log[0]) == 0 && occupied(log.last().unwrap()) == 1);
    let at = log.iter().position(|w| occupied(w) != 0).unwrap();
    let item = log[at].bag.iter().find(|v| v[0] & 1 != 0).unwrap();
    let mut removed = Vec::new();
    let mut nearby = Vec::new();
    for (i, rows) in log.windows(2).enumerate() {
        for old in rows[0].located.iter().flatten() {
            if old.item[4..] == item[4..] && !rows[1].located.contains(&Some(*old)) {
                removed.push(START + i + 1);
                if log[i.saturating_sub(8)..(i + 10).min(log.len())]
                    .iter()
                    .any(|w| w.team.contains(&Some(old.cell)))
                {
                    nearby.push(START + i + 1);
                }
            }
        }
    }
    let turn = log
        .windows(2)
        .enumerate()
        .filter(|(_, r)| r[0].turn != r[1].turn)
        .map(|(i, _)| i + 1)
        .min_by_key(|i| i.abs_diff(at));
    assert!(nearby.contains(&(START + at)) && turn.is_some_and(|t| t.abs_diff(at) <= 30));
    println!(
        "bag_gain={} matching_removals={removed:?} team_overlap={nearby:?} nearest_turn={:?}",
        START + at,
        turn.map(|i| START + i)
    );
}

fn fresh(cached: bool, raw: &[u8]) -> Machine {
    let mut m = Machine::new(
        Cartridge::open(&path("IMAGE"), &std::env::var("SKY_PROGRESS_SHA").unwrap()).unwrap(),
    );
    m.set_translation(cached);
    assert!(m.load_save(raw));
    m
}

fn confirm(cached: bool) -> Vec<(usize, State)> {
    let origin = path(if cached { "A" } else { "B" });
    let expected = generation(&origin, "trial", 2);
    let mut cold = fresh(cached, &expected);
    for (keys, touch) in replay(&path("INITIAL"), 3050) {
        assert!(cold.frame(keys, touch, false).is_ok());
    }
    let target = state(&cold);
    assert!(cold.save() == expected);
    drop(cold);
    let mut m = fresh(cached, &generation(&origin, "trial", 1));
    let mut turns = Vec::new();
    let mut before = None;
    let mut after = None;
    let mut changes = Vec::new();
    let mut matching = None;
    let controls = replay(&path("SECOND"), 49397);
    let screens = [49402, 49457, 49579, 50001];
    let mut last = None;
    for frame in 1..=50001 {
        let (keys, touch) = match frame {
            1..=49397 => controls[frame - 1],
            49398..=49401 => (1, None),
            _ => (0, None),
        };
        let render = screens.contains(&frame);
        assert!(m.frame(keys, touch, render).is_ok(), "stop {frame}");
        if (29900..=32500).contains(&frame) {
            let ram = &m.hw.mem.bytes[..RAM];
            let record = observe(ram);
            if last.is_some_and(|t| t != record.turn) {
                turns.push(frame);
            }
            last = Some(record.turn);
            match frame {
                30129 => assert!(
                    floor(ram)
                        .unwrap()
                        .action
                        .iter()
                        .any(|a| matches!(a, 13 | 14 | 16 | 18 | 35 | 44 | 49))
                ),
                30187 => before = Some(record),
                30188 => after = Some(record),
                _ => {}
            }
        }
        if frame < 49397 {
            continue;
        }
        assert_eq!(m.revision(), 23);
        if render {
            let pixels = capture(&path("CONTROL").join(format!("{frame}.bmp")));
            let (top, bottom) = m.screens();
            assert!(
                top.iter().chain(bottom).eq(&pixels),
                "control screens {frame}"
            );
        }
        let now = state(&m);
        checks::persistent(&now, &target);
        if changes.last().is_none_or(|(_, prev)| prev != &now) {
            let delta = now
                .progress
                .main
                .iter()
                .zip(target.progress.main)
                .map(|(a, b)| (a ^ b).count_ones())
                .sum::<u32>();
            println!(
                "blocks={cached} after_confirmation={frame} main_delta_bits={delta} same_state={}",
                now == target
            );
            if now == target {
                matching.get_or_insert(frame);
            }
            changes.push((frame, now));
        }
    }
    let before = before.unwrap();
    let after = after.unwrap();
    let carried = |w: &Witness| w.bag.iter().filter(|v| v[0] & 1 != 0).count();
    assert!(before.floor == after.floor && carried(&before) == 3 && carried(&after) == 2);
    assert!(
        before.located == after.located,
        "item was transferred to a floor cell"
    );
    let previous = turns.iter().rev().find(|&&n| n < 30129);
    let next = turns.iter().find(|&&n| n >= 30129);
    // The item has already left the bag when the next turn becomes visible.
    // A fixed 120-frame association window would miss this case.
    assert_eq!(next.copied(), Some(30306));
    assert_eq!(matching, Some(49405));
    assert!(
        changes
            .last()
            .is_some_and(|(_, observed)| observed == &target)
    );
    println!(
        "blocks={cached} action=30129 bag_loss=30188 previous_turn={previous:?} next_turn={next:?} match={matching:?}"
    );
    assert!(m.save() == expected && generation(&origin, "trial", 2) == expected);
    changes
}

#[test]
#[ignore = "explicit private command stream, passive confirmation and cold reload"]
fn private_confirmation() {
    std::thread::scope(|s| {
        let fast = s.spawn(|| confirm(true));
        let slow = confirm(false);
        assert!(fast.join().unwrap() == slow);
    });
}

#[test]
fn progression_pickup_needs_a_current_record_and_occupant() {
    let mut data = vec![0; 0x1a21c];
    let base = 0x02100000;
    let entity = ENTITIES + 20 * 184;
    for (at, value) in [
        (entity, 3u32),
        (entity + 0xb4, base + 0x3e40),
        (0x12bc8, base + entity as u32),
        (0x40e0 + 16, base + entity as u32),
    ] {
        data[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }
    data[0x3e40] = 1;
    assert!(located(&data, base, 0).is_some());
    for at in [
        0x3e40,
        entity,
        entity + 4,
        entity + 0xb4,
        0x12bc8,
        0x40e0 + 16,
    ] {
        data[at] ^= 1;
        assert!(located(&data, base, 0).is_none());
        data[at] ^= 1;
    }
}
