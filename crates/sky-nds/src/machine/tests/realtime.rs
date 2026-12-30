//! Offline, in-memory checks on new machines. No slot owner, writer or state restore.
use super::{menu_video::replay, *};
use crate::{
    boot::{half, word},
    machine::shortcuts::{Gesture, Shortcuts},
    video::diamond::Mode,
};
use std::{env, path::PathBuf};
mod combat;
mod inputs;
mod interruption;
mod movement;
mod parity;
mod pilot;
mod speed;
const MON: usize = 0x7f4;
const ENTITY: usize = 0x12dcc;
const TABLE: usize = 0x354138;
const FOE: usize = MON + 4 * 0x240;
const MOVES: usize = 0x124;
const BLANK: Gesture = Gesture {
    pressed: false,
    held: false,
    slot: None,
    cancelled: false,
};
const OPEN: Gesture = Gesture {
    pressed: true,
    held: true,
    ..BLANK
};
const HOLD: Gesture = Gesture {
    held: true,
    ..BLANK
};

fn path(n: &str) -> PathBuf {
    env::var_os(n).expect("missing local check input").into()
}
fn new_machine() -> Machine {
    Machine::new(
        Cartridge::open(&path("SKY_QOL_IMAGE"), &env::var("SKY_QOL_SHA").unwrap()).unwrap(),
    )
}
fn resumed() -> Machine {
    let mut m = new_machine();
    let file = super::isolated_replay::source_file(
        &path("SKY_CUT_SAVE"),
        crate::storage::context(m.fingerprint()),
        1,
    );
    assert!(m.load_save(file.raw()));
    for (keys, touch) in replay(&path("SKY_NATIVE_INPUTS"), 2651) {
        m.frame(keys, touch, false).unwrap();
    }
    assert!(m.save_idle());
    assert_eq!(floor(&m)[0x749], 2);
    m
}
fn base(m: &Machine) -> usize {
    let r = &m.hw.mem.bytes;
    let addr = word(r, TABLE);
    assert_eq!(word(r, TABLE + 4), addr);
    assert_eq!(word(r, 0xafad4), 14);
    (addr - MAIN) as usize
}
fn floor(m: &Machine) -> &[u8] {
    &m.hw.mem.bytes[base(m)..]
}
fn step(m: &mut Machine, c: &mut Shortcuts, keys: u16, g: Gesture) {
    c.frame(m, keys, None, g, |m, k, t| m.frame(k, t, false))
        .unwrap();
}
fn advance(m: &mut Machine, c: &mut Shortcuts, frames: usize, keys: u16, g: Gesture) {
    for _ in 0..frames {
        step(m, c, keys, g)
    }
}
fn hero(d: &[u8]) -> [u32; 6] {
    [
        word(d, ENTITY + 4),
        u32::from(half(d, MON + 16)),
        word(d, MON + 0x146),
        u32::from(half(d, 0x784)),
        word(d, MON + MOVES + 4),
        word(d, MON + MOVES + 12),
    ]
}
fn actors(d: &[u8]) -> [(u32, u16, u8); 20] {
    std::array::from_fn(|i| {
        let e = ENTITY + 184 * i;
        let info = MON + i * 0x240;
        if word(d, e) != 1 {
            return (0, 0, 0);
        }
        (word(d, e + 4), half(d, info + 16), d[info + MOVES + 6])
    })
}

#[test]
#[ignore = "local C2SP cartridge, read-only interruption and resume inputs"]
fn resumed_pace() {
    let mut m = resumed();
    let rev = m.revision();
    let mut c = Shortcuts::new(&m);
    let initial = hero(floor(&m));
    let before = actors(floor(&m));
    let mut phase = half(floor(&m), 0x780);
    c.set_realtime(true);
    step(&mut m, &mut c, 0, OPEN);
    advance(&mut m, &mut c, 400, 0, HOLD);
    assert_eq!(c.overlay().unwrap().display.mode, Mode::Open);
    assert!(actors(floor(&m)) == before);
    assert_eq!(half(floor(&m), 0x780), phase);
    step(&mut m, &mut c, 0, BLANK);
    let mut idle = Vec::new();
    for i in 1..=196 {
        step(&mut m, &mut c, 0, BLANK);
        let d = floor(&m);
        if half(d, 0x780) != phase {
            phase = half(d, 0x780);
            idle.push(i);
        }
        assert_eq!(hero(d), initial);
    }
    println!("idle phases {idle:?}");
    assert!(idle.len() >= 3 && idle[0] >= 45);
    assert!(actors(floor(&m)) != before);
    step(&mut m, &mut c, 1024, BLANK);
    advance(&mut m, &mut c, 36, 0, BLANK);
    assert!(shortcuts::foreground(&m.hw.mem.bytes).is_none());
    let before = actors(floor(&m));
    advance(&mut m, &mut c, 160, 0, BLANK);
    assert!(actors(floor(&m)) == before);
    assert_eq!(half(floor(&m), 0x780), phase);
    advance(&mut m, &mut c, 5, 2, BLANK);
    advance(&mut m, &mut c, 110, 0, BLANK);
    assert_ne!(half(floor(&m), 0x780), phase);
    c.set_realtime(false);
    advance(&mut m, &mut c, 40, 0, BLANK);
    let stable = actors(floor(&m));
    let phase = half(floor(&m), 0x780);
    advance(&mut m, &mut c, 135, 0, BLANK);
    assert!(actors(floor(&m)) == stable);
    assert_eq!(half(floor(&m), 0x780), phase);
    assert_eq!(m.revision(), rev);
}

// Local lab only. Move one existing opponent to an open tile beside the
// leader, preserving the native AI, its actor identity and both occupants.
fn lane(machine: &mut Machine) {
    let origin = base(machine);
    let m = &mut machine.hw.mem;
    let d = &m.bytes[origin..];
    let actor = ENTITY + 184 * 4;
    let cell = |x: usize, y: usize| 0x40e0 + (y * 56 + x) * 20;
    let ptr = MAIN + (origin + actor) as u32;
    let from = cell(half(d, actor + 4) as usize, half(d, actor + 6) as usize);
    let x = usize::from(half(d, ENTITY + 4)) - 1;
    let y = usize::from(half(d, ENTITY + 6));
    let to = cell(x, y);
    assert_eq!(word(d, from + 12), ptr);
    assert_eq!(half(d, to) & 3, 1);
    assert_eq!(word(d, to + 12), 0);
    assert_eq!(word(d, to + 16), 0);
    m.store::<4>(origin + from + 12, 0);
    m.store::<4>(origin + to + 12, ptr);
    for off in [4, 8] {
        m.store::<4>(origin + actor + off, (x as u32) | ((y as u32) << 16));
    }
    for off in [12, 20] {
        m.store::<4>(origin + actor + off, ((24 * x + 12) as u32) << 8);
        m.store::<4>(origin + actor + off + 4, ((24 * y + 16) as u32) << 8);
    }
    let table = (word(&m.bytes, 0xaffb0) - MAIN) as usize;
    // All four slots agree, so a different legal AI choice cannot make
    // this range and cost check accidentally exercise a status move.
    let j = 1u16;
    let spec = table + 26 * usize::from(j);
    assert_eq!(half(&m.bytes, spec + 22), j);
    assert_eq!(m.bytes[spec + 4], 0);
    assert!(half(&m.bytes, spec) >= 8);
    let pp = m.bytes[spec + 8];
    for i in 0..4 {
        let at = origin + FOE + MOVES + i * 8;
        m.store::<4>(at, 5);
        m.store::<4>(at + 4, u32::from(j) | (u32::from(pp) << 16));
    }
    m.store::<2>(origin + MON + 16, 27);
    m.store::<2>(origin + 0x1a21c + 0x40, 27);
    m.store::<2>(origin + FOE + 16, 250);
    m.store::<2>(origin + FOE + 18, 250);
}
