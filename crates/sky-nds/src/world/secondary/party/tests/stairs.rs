//! Synthetic B scans on either side of the hardware latch.
use super::*;

const STAIR_POSITION: usize = BASE + 0x40c4 + 0x8c20;
const FOCUS_AT: usize = BASE + FOCUS;

fn cell(y: usize) -> usize {
    BASE + CELLS + 20 * (y * 56 + 4)
}

fn pixels(y: usize) -> usize {
    ((y - 2) / 2 * 28 + 2) * 64 + (y % 2) * 32
}

fn paint(s: &mut Sample, y: usize) {
    for i in 0..16 {
        let at = BASE + MAP + pixels(y) + (i / 4) * 8 + i % 4;
        s.ram[at] = if 0xf99f & (1 << i) != 0 { 5 } else { 14 };
    }
}

// The leader starts at (4, 6). Column 4 is fully discovered from 5 to 10.
fn start(y: usize, formation: [u16; 4]) -> Sample {
    let mut s = Sample::new();
    s.focus(0);
    column(&mut s, formation);
    put16(&mut s.ram, STAIR_POSITION, 4);
    put16(&mut s.ram, STAIR_POSITION + 2, y as u16);
    put16(&mut s.ram, cell(y), 0x201);
    put16(&mut s.ram, FOCUS_AT + 4, 4);
    put16(&mut s.ram, FOCUS_AT + 6, 6);
    put16(&mut s.ram, FOCUS_AT + 8, (-20_i16) as u16);
    put16(&mut s.ram, FOCUS_AT + 10, 52);
    if let Some(slot) = formation.iter().position(|&n| n as usize == y) {
        ptr(&mut s.ram, cell(y) + 12, BASE + entity(slot));
    } else {
        paint(&mut s, y);
    }
    s.bg[0x5000..0xc000].copy_from_slice(&s.ram[BASE + MAP..BASE + MAP + 0x7000]);
    s
}

fn reject(s: &mut Sample, prior: &Witness, pending: bool, offsets: &[usize]) {
    for &at in offsets {
        s.ram[at] ^= 1;
        assert!(s.observed(pending, Some(prior)).is_none(), "{at:#x}");
        s.ram[at] ^= 1;
    }
}

#[test]
fn crossing_before_scroll_needs_a_single_heal_and_the_rewriting_window() {
    for leaving in [true, false] {
        let mut s = start(5, if leaving { [6, 5, 7, 8] } else { [6, 7, 8, 9] });
        s.ram[BASE + FLAGS + 3] = 1;
        let old = s.read().unwrap().witness;
        if leaving {
            column(&mut s, [7, 6, 8, 9]);
            put32(&mut s.ram, cell(5) + 12, 0);
            paint(&mut s, 5);
        } else {
            column(&mut s, [5, 6, 7, 8]);
            ptr(&mut s.ram, cell(5) + 12, BASE + entity(0));
            put16(&mut s.oam, 1024, 0x200); // The hardware marker can blink.
        }
        assert!(s.observed(false, Some(&old)).is_none());
        s.party.members[1].as_mut().unwrap().hp += 1;
        assert!(s.observed(false, Some(&old)).is_none());
        s.ram[BUFFER + TEXT_BYTES / 2..BUFFER + TEXT_BYTES].fill(0);
        let current = s.observed(false, Some(&old)).unwrap();
        assert!(current.witness.lag == Some(Lag::Heal(1)));
        assert!(s.read().is_none());
        assert!(s.observed(false, Some(&current.witness)).is_none());
        reject(
            &mut s,
            &old,
            false,
            &[
                BASE + FLAGS + 3,
                cell(5) + 2,
                cell(5) + 12,
                FOCUS_AT + 4,
                FOCUS_AT + 0x31,
                BASE + entity(1) + 0x26,
                BASE + MAP + SAMPLE + 1,
            ],
        );
        s.bg[64] ^= 1;
        assert!(s.observed(false, Some(&old)).is_none());
        s.bg[64] ^= 1;
        s.party.members[3].as_mut().unwrap().hp += 1;
        assert!(s.observed(false, Some(&old)).is_none());
    }
    // The party is crossing the stairs, but the healed follower stayed put.
    let mut s = start(5, [6, 7, 8, 9]);
    s.ram[BASE + FLAGS + 3] = 1;
    let old = s.read().unwrap().witness;
    column(&mut s, [5, 6, 8, 9]);
    ptr(&mut s.ram, cell(5) + 12, BASE + entity(0));
    s.ram[BUFFER + TEXT_BYTES / 2..BUFFER + TEXT_BYTES].fill(0);
    s.party.members[3].as_mut().unwrap().hp += 1;
    assert!(s.observed(false, Some(&old)).is_none());
    s.party.members[3].as_mut().unwrap().hp -= 1;
    s.party.members[1].as_mut().unwrap().hp += 1;
    assert!(s.observed(false, Some(&old)).is_some());
}

#[test]
fn only_the_verified_second_step_can_keep_the_queued_staircase() {
    let mut s = start(6, [6, 8, 9, 10]);
    s.ram[BASE + FLAGS + 1] = 1;
    let old = s.read().unwrap().witness;
    column(&mut s, [5, 8, 9, 10]);
    put32(&mut s.ram, cell(6) + 12, 0);
    paint(&mut s, 6);
    assert!(s.read().is_none());
    let first = s.observed(false, Some(&old)).unwrap().witness;
    assert!(first.stair_exit);
    assert!(s.observed(false, Some(&first)).is_none());
    let bad = [
        STAIR_POSITION,
        cell(6),
        cell(6) + 2,
        cell(6) + 12,
        cell(6) + 16,
        BASE + FLAGS + 1,
        BASE + MAP + SAMPLE,
        BASE + MAP + pixels(8) + 1,
        BASE + entity(0) + 8,
        BASE + entity(2) + 0x26,
        FOCUS_AT + 0x31,
    ];
    reject(&mut s, &old, false, &bad);
    put16(&mut s.ram, FOCUS_AT + 2, 5);
    put16(&mut s.ram, FOCUS_AT + 10, 28);
    s.ram[FOCUS_AT + 0x2c] = 1;
    assert!(s.read_at(true).is_none());
    assert!(s.observed(true, Some(&old)).is_none());
    let second = s.observed(true, Some(&first)).unwrap().witness;
    assert!(!second.stair_exit);
    assert!(s.observed(true, Some(&second)).is_none());
    reject(&mut s, &first, true, &bad);
    put16(&mut s.oam, 1024, 0x200);
    assert!(s.observed(true, Some(&first)).is_none());
    put16(&mut s.oam, 1024, 24);
    s.party.floor += 1;
    assert!(s.observed(true, Some(&first)).is_none());
    s.party.floor -= 1;
    // The row is still decodable and the two stores agree, but its name
    // column is no longer the same as on the verified departure.
    s.ram[BUFFER] ^= 1;
    s.bg[64] ^= 1;
    assert!(s.observed(true, Some(&first)).is_none());
    s.ram[BUFFER] ^= 1;
    s.bg[64] ^= 1;
    s.bg[0x5000..0xc000].copy_from_slice(&s.ram[BASE + MAP..BASE + MAP + 0x7000]);
    assert!(s.read_at(true).is_some());
    s.ram[FOCUS_AT + 0x31] = 1;
    assert!(s.observed(true, Some(&second)).is_none());
}

#[test]
fn a_turn_onto_stairs_needs_one_exact_off_center_exchange() {
    let mut s = start(5, [6, 8, 9, 10]);
    let old = s.read().unwrap().witness;
    column(&mut s, [5, 7, 9, 10]);
    ptr(&mut s.ram, cell(5) + 12, BASE + entity(0));
    put16(&mut s.ram, FOCUS_AT + 2, 5);
    put16(&mut s.ram, FOCUS_AT + 10, 28);
    s.ram[FOCUS_AT + 0x2c] = 1;
    assert!(s.observed(true, Some(&old)).is_some());
    assert!(s.read_at(true).is_none());
    assert!(s.observed(false, Some(&old)).is_none());
    reject(
        &mut s,
        &old,
        true,
        &[
            STAIR_POSITION + 2,
            cell(5) + 2,
            cell(5) + 12,
            BASE + FLAGS + 3,
            BASE + MAP + pixels(7) + 1,
            BASE + MAP + pixels(8) + 1,
            BASE + entity(1) + 8,
            FOCUS_AT + 0x31,
        ],
    );
    let incoming = BASE + MAP + pixels(7);
    s.ram.swap(incoming, incoming + 1);
    assert!(s.observed(true, Some(&old)).is_none());
    s.ram.swap(incoming, incoming + 1);
    put16(&mut s.oam, 1024, 0x200);
    assert!(s.observed(true, Some(&old)).is_none());
    put16(&mut s.oam, 1024, 24);
    column(&mut s, [6, 8, 9, 10]);
    column(&mut s, [5, 7, 8, 10]); // Two followers moved, one common cell.
    assert!(s.observed(true, Some(&old)).is_none());
}
