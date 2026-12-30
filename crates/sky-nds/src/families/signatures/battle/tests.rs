//! Drive the real first-floor loop with ordinary L+A commands. This test
//! takes an existing scene, never opens a slot, and keeps only counters.
use super::*;
use crate::families::tests::{advance_to, call, in_dungeon, write};
use crate::machine::Machine;
use std::cell::Cell;

mod synthetic;

const INFO: u32 = 0x7f4;
const ENT: u32 = 0x12dcc;
const SIZE: u32 = 184;
const FIRST_ROLL: u32 = 0x0232_fd88;
const APPLY_HIT: u32 = 0x0233_3868;

#[derive(Clone, Copy, Debug, Default)]
struct Record {
    id: u16,
    targets: usize,
    proposed: u32,
    pinned: usize,
    checks: usize,
    hits: usize,
    mask: u32,
    roll: usize,
    effects: usize,
    damage: usize,
}

thread_local! {
    static AUDIT: Cell<Option<Record>> = const { Cell::new(None) };
}

pub(super) fn record(a: &Actions, mem: &Memory, r: &[u32; 16], pc: u32) {
    let Some(mut log) = AUDIT.get() else {
        return;
    };
    let Some(s) = Dungeon::read(mem) else {
        return;
    };
    let expected = Some(log.id);
    let primary = s.move_id(r[8]) == expected;
    match pc {
        TARGETS if s.move_id(r[2]) == expected => {
            log.targets += 1;
            let at = mapped(mem, r[0], 80).unwrap();
            for i in 0..20 {
                let ptr = word(&mem.bytes, at + 4 * i);
                if ptr == 0 {
                    break;
                }
                let t = s.actor(ptr).expect("live native target");
                log.proposed |= 1 << t.id.slot;
            }
        }
        FIRST_ROLL if primary => {
            log.checks += 1;
            log.pinned += usize::from(a.pinned.is_some());
        }
        FIRST_CASE..=LAST_CASE if primary => {
            log.effects += 1;
        }
        APPLY_HIT if s.actor(r[0]).is_some_and(|u| u.id.slot == 0) => {
            let at = mapped(mem, r[13], 80).unwrap();
            if word(&mem.bytes, at + 4) == u32::from(log.id) {
                let t = s.actor(r[1]).unwrap();
                log.hits += 1;
                log.mask |= 1 << t.id.slot;
                log.damage += word(&mem.bytes, at + 60) as usize;
            }
        }
        CHANCE if primary => {
            log.roll += 1;
        }
        _ => {}
    }
    AUDIT.set(Some(log));
}

fn get(m: &Machine, at: u32, width: u8) -> u32 {
    m.peek::<true>(at, width).unwrap()
}

fn boost(m: &mut Machine, d: u32) {
    for i in [0, 1, 4, 5, 6] {
        let info = d + INFO + i * 0x240;
        for offset in [16, 18] {
            write(m, info + offset, &999u16.to_le_bytes());
        }
    }
    write(m, d + 0x1a21c + 0x40, &999u16.to_le_bytes());
}

fn tile(d: u32, p: u32) -> u32 {
    let (x, y) = (p & 65535, p >> 16);
    assert!(x < 56 && y < 32);
    d + 0x40e0 + (y * 56 + x) * 20
}

fn locate(m: &mut Machine, d: u32, slot: u32, p: u32) {
    let e = d + ENT + SIZE * slot;
    assert_eq!(get(m, e, 4), 1);
    let from = tile(d, get(m, e + 4, 4));
    let to = tile(d, p);
    if from == to {
        return;
    }
    assert_eq!(get(m, from + 12, 4), e);
    assert_eq!(get(m, to + 12, 4), 0);
    assert_eq!(get(m, to, 2) & 3, 1);
    write(m, from + 12, &0u32.to_le_bytes());
    write(m, to + 12, &e.to_le_bytes());
    for off in [4, 8] {
        write(m, e + off, &p.to_le_bytes());
    }
    for off in [12, 20] {
        write(m, e + off, &((24 * (p & 65535) + 12) << 8).to_le_bytes());
        write(m, e + off + 4, &((24 * (p >> 16) + 16) << 8).to_le_bytes());
    }
    write(m, e + 0x25, &[get(m, to + 7, 1) as u8]);
}

// Choose a clear, straight lane without modifying any floor tiles.
fn lane(m: &Machine, d: u32) -> (u32, u32, u8) {
    let start = get(m, d + ENT + 4, 4);
    let mut choices = Vec::new();
    for y in 1..26u32 {
        for x in 1..50u32 {
            for (step, face) in [(1, 2), (65536, 0)] {
                let p = x + (y << 16);
                if (0..=5).all(|n| {
                    let t = tile(d, p + n * step);
                    let who = get(m, t + 12, 4);
                    get(m, t, 2) & 3 == 1
                        && get(m, t + 16, 4) == 0
                        && (who == 0 || (n == 0 && who == d + ENT))
                }) {
                    choices.push((
                        x.abs_diff(start & 65535) + y.abs_diff(start >> 16),
                        p,
                        step,
                        face,
                    ));
                }
            }
        }
    }
    let (_, p, step, face) = choices.into_iter().min().unwrap();
    (p, step, face)
}

fn shot(m: &mut Machine, d: u32, id: u16) -> Record {
    let h = d + INFO;
    let pp = super::super::MOVES[usize::from(id - FIRST)].pp;
    write(
        m,
        h + 0x124,
        &[13, 0, 0, 0, id as u8, (id >> 8) as u8, pp, 0],
    );
    let range = call(m, 0x0232_2d0c, &[d + ENT, h + 0x124, 0]);
    assert_eq!(range, if matches!(id, 413 | 415) { 4 } else { 0 });
    AUDIT.set(Some(Record {
        id,
        ..Default::default()
    }));
    for frame in 0..340 {
        m.frame(if frame < 3 { 513 } else { 0 }, None, false)
            .unwrap();
    }
    let log = AUDIT.take().unwrap();
    println!("result {log:?}");
    assert_eq!(get(m, h + 0x128, 2), u32::from(id));
    assert_eq!(get(m, h + 0x12a, 1), u32::from(pp) - 1);
    log
}

fn area(m: &mut Machine, d: u32) {
    let center = (2..30)
        .flat_map(|y| (2..54).map(move |x| x + (y << 16)))
        .find(|&p| {
            [p, p - 1, p + 1, p + 65536].into_iter().all(|q| {
                let t = tile(d, q);
                get(m, t, 2) & 3 == 1 && get(m, t + 12, 4) == 0 && get(m, t + 16, 4) == 0
            })
        })
        .unwrap();
    for (slot, place) in [
        (0, center),
        (1, center - 1),
        (5, center + 1),
        (6, center + 65536),
    ] {
        locate(m, d, slot, place);
    }
    write(m, d + INFO + 0x4c, &[2]);
    let area = shot(m, d, 417);
    let pair = (1 << 5) | (1 << 6);
    assert_eq!(area.proposed, pair);
    assert_eq!(area.checks, 2);
    assert_eq!(area.mask, pair);
}

#[test]
#[ignore = "requires a verified C2SP cartridge and first floor inputs"]
fn private_native_signature_actions() {
    let mut m = in_dungeon();
    advance_to(&mut m, 27661);
    let d = get(&m, 0x02354138, 4);
    let h = d + INFO;
    let f = h + 4 * 0x240;
    boost(&mut m, d);
    for _ in 0..180 {
        m.frame(0, None, false).unwrap();
    }
    assert_eq!(get(&m, h + 0x4a, 2), 0);
    for (i, id) in [
        413u16, 414, 415, 416, 417, 413, 414, 415, 416, 417, 417, 417, 417,
    ]
    .into_iter()
    .enumerate()
    {
        let hp = get(&m, f + 16, 2);
        let stage = get(&m, f + 0x26, 2);
        let accuracy = get(&m, f + 0x2c, 2);
        let log = shot(&mut m, d, id);
        let hits = if id == 415 { 2 } else { 1 };
        assert_eq!((log.checks, log.effects, log.hits), (hits, hits, hits));
        assert_eq!(log.mask, 1 << 4);
        assert!(log.damage > 0);
        assert_eq!(hp - get(&m, f + 16, 2), log.damage as u32);
        match id {
            413 => assert_eq!(get(&m, f + 0xc4, 1), 2),
            414 => assert_eq!(get(&m, f + 0x26, 2), stage - 1),
            415 => assert_eq!(log.pinned, 2),
            417 => {
                assert_eq!(log.roll, usize::from(i == 4));
                assert_eq!(get(&m, f + 0x2c, 2), accuracy - u32::from(i == 4));
            }
            _ => {}
        }
    }
    let (start, step, face) = lane(&m, d);
    locate(&mut m, d, 0, start);
    for (id, dist) in [
        (413u16, 5),
        (415, 5),
        (416, 3),
        (414, 3),
        (416, 2),
        (414, 2),
        (413, 4),
        (415, 4),
    ] {
        locate(&mut m, d, 4, start + dist * step);
        write(&mut m, h + 0x4c, &[face]);
        let log = shot(&mut m, d, id);
        if matches!(dist, 5 | 3) {
            assert_eq!((log.checks, log.hits, log.damage), (0, 0, 0));
        } else {
            assert_eq!(log.hits, if id == 415 { 2 } else { 1 });
            assert_eq!(log.mask, 1 << 4);
            if dist == 4 {
                let moved = get(&m, d + ENT + 4 * SIZE + 4, 4) != start + dist * step;
                assert_eq!(moved, id == 415, "the hold blocks exactly one approach");
            }
        }
    }
    // A second opponent is behind the first, which has just one HP.
    locate(&mut m, d, 4, start + step);
    locate(&mut m, d, 5, start + step * 2);
    write(&mut m, h + 0x4c, &[face]);
    write(&mut m, f + 16, &1u16.to_le_bytes());
    let log = shot(&mut m, d, 415);
    assert_eq!((log.targets, log.checks, log.hits), (2, 1, 1));
    assert_eq!(log.proposed, (1 << 4) | (1 << 5));
    assert_eq!(log.mask, 1 << 4);
    assert_eq!(get(&m, d + ENT + 4 * SIZE, 4), 0);
    area(&mut m, d);
    assert_eq!(m.revision(), 0);
}
