//! An idle pair and a companion about to be hit. The hardware still
//! owns both idle pictures, despite the new frame in the second control.
use super::super::super::super::super::{HIDDEN, terrain::Terrain};
use super::super::super::GRAPHICS;
use super::*;

#[path = "run.rs"]
mod run;

const GFX: usize = ASSET + 0x1000;
const LIST: usize = GFX + 0x100;
const HIT: usize = CLOCK + 72;
const ALLY: usize = E + ENTITY_SIZE;
const CTRL: usize = ALLY + 0x2c;
const INFO: usize = M + MONSTER_SIZE;
type Commands = [[u16; 3]; 128];

fn impact() -> (Vec<u8>, Commands) {
    let mut r = fixture();
    for (at, value) in [
        (GRAPHICS, RAM_BASE + GFX as u32),
        (GFX + 0x20, 112),
        (GFX + 0x38, 0x0700_0000),
        (GFX + 0x3c, RAM_BASE + LIST as u32),
        (GFX + 0x40, 8),
        (GFX + 0x64, 0x0640_0000),
        (D + CAMERA + 4, 10 | 9 << 16),
        (D + CAMERA + 12, 124 | 124 << 16),
        (E + 8, 10 | 9 << 16),
        (E + 20, 252 << 8),
        (E + 24, 232 << 8),
        (A + 4, 512),
        (B, RAM_BASE + DATA as u32 + 512),
        (B + 4, 512),
        (DATA + 0x400, RAM_BASE + DATA as u32 + 0x500),
        (DATA + 0x404, 0x0010_0000),
        (DATA + 0x408, 0x00ff_0000),
    ] {
        write(&mut r, at, value);
    }
    for i in 0..112 {
        short(&mut r, LIST + i * 8, 0x200);
    }
    for frame in [FIRST, SECOND] {
        short(&mut r, frame + 4, 0x01f0);
        short(&mut r, frame + 6, 0x88f0);
    }
    r[DATA..DATA + 512].fill(0x33);
    r[DATA + 512..DATA + 1024].fill(0x77);
    r[D + CAMERA + 0x20] = 3;
    r[D + CAMERA + 0x2f] = 1;
    r[M + 0x160] = 1;
    r[M + 0x220] = 1;
    r[MD + 8 + 37 * SPECIES_BYTES + 0x2e] = 1;
    r.copy_within(E..E + ENTITY_SIZE, ALLY);
    r.copy_within(M..M + MONSTER_SIZE, INFO);
    for at in [
        D + TABLE + 4,
        D + TABLE + 0x54,
        D + CELLS + 20 * cell((11, 9)).unwrap() + 12,
    ] {
        write(&mut r, at, RAM_BASE + ALLY as u32);
    }
    for at in [ALLY + 4, ALLY + 8] {
        write(&mut r, at, 11 | 9 << 16);
    }
    for at in [ALLY + 12, ALLY + 20] {
        write(&mut r, at, 276 << 8);
    }
    write(&mut r, ALLY + 0xb4, RAM_BASE + INFO as u32);
    write(&mut r, GROUPS + 48, RAM_BASE + DIR as u32 + 32);
    write(&mut r, DIR + 40, RAM_BASE + HIT as u32);
    write(&mut r, CTRL + 0x48, RAM_BASE + HIT as u32);
    write(&mut r, CTRL + 0x4c, RAM_BASE + HIT as u32 + 12);
    r[INFO + 7] = 0;
    for (at, value) in [
        (GROUPS + 52, 8),
        (HIT, 2),
        (HIT + 2, 1),
        (HIT + 4, 2),
        (HIT + 8, 2),
        (ALLY + 0x26, 32),
        (ALLY + 0xae, 0x0606),
        (INFO + 12, 1),
        (CTRL + 6, 1),
        (CTRL + 8, 0),
        (CTRL + 12, 1),
        (CTRL + 0x1c, 152),
        (CTRL + 0x20, 2),
        (CTRL + 0x24, 2),
        (CTRL + 0x32, 0x60),
        (CTRL + 0x3a, 1),
        (CTRL + 0x3c, 1),
        (CTRL + 0x76, 6),
    ] {
        short(&mut r, at, value);
    }
    let mut attrs = [[0x200, 0, 0]; 128];
    attrs[..4].copy_from_slice(&[
        [0x205c, 0x8070, 0xc50],
        [0x205c, 0x8088, 0xc60],
        [0x6068, 120, 0xc00 | 469],
        [0x6068, 144, 0xc00 | 469],
    ]);
    (r, attrs)
}

fn impact_room(r: &[u8]) -> Dungeon<'_> {
    let mut d = map(r);
    let mut io = [0; 0x54];
    write(&mut io, 0, 0x0f08);
    short(&mut io, 12, 0x4002);
    short(&mut io, 0x50, 0x3e41);
    short(&mut io, 0x52, 0x0808);
    d.terrain = Terrain::read(&d.scene, &io, &mut |_| 0);
    d
}

fn pixels(bad: usize) -> impl Fn(usize) -> u8 + Copy {
    move |at| {
        if at == bad {
            return 0;
        }
        if (469 * 128..469 * 128 + 96).contains(&at) {
            return (at % 3 + 1) as u8;
        }
        if (469 * 128..470 * 128).contains(&at) {
            return 0;
        }
        3
    }
}

fn seen(r: &[u8], attrs: &Commands, bad: usize, hidden: bool) -> u8 {
    let mut d = impact_room(r);
    if hidden {
        d.slots[cell((11, 9)).unwrap()] |= HIDDEN;
    }
    let byte = pixels(bad);
    let mut mask = 0;
    d.edge_pairs(
        attrs,
        byte,
        |_, _| 0,
        |body, disk, strip| {
            assert!(strip.is_none());
            let foot = d.footing(body, disk, strip, byte).unwrap();
            let slot = usize::from(foot.member.unwrap());
            assert_eq!(
                (body.attributes, disk.attributes),
                (attrs[slot], attrs[slot + 2])
            );
            assert_eq!((foot.x, foot.y), (128 + 24 * slot as i32, 108));
            assert_eq!(d.motion(body, disk, strip, byte).is_some(), slot == 0);
            assert_eq!(mask & (1 << slot), 0);
            mask |= 1 << slot;
        },
    );
    mask
}

#[test]
fn the_impact_reservation_keeps_only_the_two_native_idle_pairs() {
    let (mut r, attrs) = impact();
    assert_eq!(seen(&r, &attrs, 0, false), 3);
    assert_eq!(seen(&r, &attrs, 0, true), 0);
    for bad in [0x60 * 128, 0x60 * 128 + 1023, 469 * 128] {
        assert_eq!(seen(&r, &attrs, bad, false), 0);
    }
    for at in [
        LIST,
        LIST + 111 * 8 + 4,
        GFX + 0x40,
        GFX + 0x38,
        D + CAMERA + 4,
        D + CAMERA + 12,
        D + CAMERA + 0x2c,
        D + CAMERA + 0x35,
        ALLY + 8,
        ALLY + 20,
        ALLY + 0x20,
        INFO + 6,
        INFO + 7,
        CTRL + 6,
        CTRL + 12,
        CTRL + 0x20,
        CTRL + 0x3c,
        HIT + 4,
        CLOCK + 8,
        DATA + 0x500 + 4,
    ] {
        let bit = if at == DATA + 0x500 + 4 { 8 } else { 1 };
        r[at] ^= bit;
        assert_eq!(seen(&r, &attrs, 0, false), 0, "admitted change at {at:#x}");
        r[at] ^= bit;
    }
    for i in [1, 3] {
        let mut bad = attrs;
        bad[i][1] += 1;
        assert_eq!(seen(&r, &bad, 0, false), 0);
    }
    // A teammate with no physical body cannot be restored by a valid hit.
    let mut not_submitted = attrs;
    not_submitted[0][1] += 1;
    assert_eq!(seen(&r, &not_submitted, 0, false), 2);
}
