//! C2SP dungeon team and discovered map on engine B (EXP-0054).
//! Only current source rectangles and verified team indices reach the host.
#![forbid(unsafe_code)]

use super::{GROUP, TOP_OPTION, half, word};
use crate::world::{
    dungeon::party::Party,
    letters::{Glyph, Letters},
};
use sha2::{Digest, Sha256};

#[cfg(test)]
#[path = "party/tests.rs"]
mod tests;

const DUNGEON: usize = 0x35_4138;
const STATUS: usize = 0x35_4154;
const WINDOWS: usize = 0x2a_921c;
const MAP: usize = 0x21264;
const FLAGS: usize = 0x286a8;
const FOCUS: usize = 0x1a21c;
const CELLS: usize = 0x40e0;
const TEXT_BYTES: usize = 192 * 48;

fn entity(slot: usize) -> usize {
    0x12dcc + slot * 184
}

type Tile = (usize, usize);

fn point(data: &[u8], at: usize) -> Tile {
    (usize::from(half(data, at)), usize::from(half(data, at + 2)))
}

/// Source pixels on the current, fully composited B screen. No redraw of
/// markers, interpolation across frames, or lookup of names by entity ID.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Panel {
    /// [x, y, width, height]. None for a verified blank map with no marker.
    pub map: Option<[i32; 4]>,
    /// Native row order. A vacant row has neither text nor a linked slot.
    pub rows: [Option<Row>; 4],
    pub witness: Witness,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Row {
    /// Index into Party::members for this frame only.
    pub slot: u8,
    pub name: [i32; 4],
    pub level: [i32; 4],
    pub hp: [i32; 4],
}

/// Numbers authenticated against the B tiles, never a name or an image.
/// Only valid for the immediately following step on the same floor.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Witness {
    printed: Party,
    generations: [u16; 4],
    order: [Option<u8>; 4],
    positions: [Tile; 4],
    center: Tile,
    text_digest: [u8; 32],
    lag: Option<Lag>,
    // The leader alone has left the stairs. B has not latched the symbol yet.
    stair_exit: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lag {
    Level(u8),
    Health(u8),
    Heal(u8),
}

impl Witness {
    fn same_team(&self, data: &[u8], current: &Party, generations: [u16; 4]) -> bool {
        self.printed.floor == current.floor
            && self.generations == generations
            && current.members.iter().enumerate().all(|(i, now)| {
                match (self.printed.members[i], now) {
                    (None, None) => true,
                    (Some(a), Some(b)) => {
                        a.kind == b.kind
                            && a.leader == b.leader
                            && word(data, entity(i)) == 1
                            && generations[i] != 0
                            && !generations[..i].contains(&generations[i])
                    }
                    _ => false,
                }
            })
    }

    // The level message can start while the leader still has focus. The HP
    // increase follows later, with the camera already on that teammate.
    fn lag(&self, data: &[u8], current: &Party, returning: bool) -> Option<Lag> {
        if data[FOCUS + 0x20] != 3 || data[FOCUS + 0x2c] > 1 || data[FOCUS + 0x35] != 0 {
            return None;
        }
        let mut change = None;
        for (i, &now) in current.members.iter().enumerate() {
            let old = self.printed.members[i];
            if old == now {
                continue;
            }
            let (a, b) = (old?, now?);
            if change.is_some() || b.hp > b.max_hp {
                return None;
            }
            // Even the new tuple must still be unique among live members.
            if current
                .members
                .iter()
                .flatten()
                .filter(|m| (m.level, m.hp, m.max_hp) == (b.level, b.hp, b.max_hp))
                .count()
                != 1
            {
                return None;
            }
            let target = word(data, 0x12b28 + 4 * i);
            let focused =
                data[FOCUS + 0x2f] == 0 && target != 0 && word(data, FOCUS + 16) == target;
            change = Some(
                if data[FOCUS + 0x2f] == 1
                    && a.level == b.level
                    && a.hp.checked_add(1) == Some(b.hp)
                    && a.max_hp == b.max_hp
                    && self.lag.is_none()
                {
                    Lag::Heal(i as u8)
                } else if !b.leader
                    && data[FOCUS + 0x2c] == 0
                    && (focused || data[FOCUS + 0x2f] == 1)
                    && a.level.checked_add(1) == Some(b.level)
                    && a.hp == b.hp
                    && a.max_hp == b.max_hp
                {
                    Lag::Level(i as u8)
                } else if !b.leader
                    && data[FOCUS + 0x2c] == 0
                    && (focused || returning)
                    && a.level == b.level
                    && a.hp.checked_add(3) == Some(b.hp)
                    && a.max_hp.checked_add(3) == Some(b.max_hp)
                {
                    Lag::Health(i as u8)
                } else {
                    return None;
                },
            );
        }
        // Never chain one unchecked transition into another. A new stage
        // requires a fresh exact match between the party and the B glyphs.
        change.filter(|&c| self.lag.is_none_or(|previous| previous == c))
    }

    fn returning(&self, data: &[u8], positions: [Tile; 4]) -> bool {
        matches!(self.lag, Some(Lag::Health(_)))
            && self.positions == positions
            && point(data, FOCUS) == self.center
            && data[FLAGS + 1] == 1
            && data[FOCUS + 0x2f] == 1
            && data[FOCUS + 0x3c..FOCUS + 0x44] == [0xff; 8]
    }

    // The logical party can have reserved the destination before B is
    // latched. Verify each moving member's previous tile independently.
    fn movement(&self, data: &[u8], positions: [Tile; 4]) -> Option<Movement> {
        if self.lag.is_some()
            || data[FOCUS + 0x20] != 3
            || data[FOCUS + 0x2f] != 1
            || data[FOCUS + 0x35] != 0
        {
            return None;
        }
        let leader = self
            .printed
            .members
            .iter()
            .position(|m| m.is_some_and(|m| m.leader))?;
        let mut origins = self.positions;
        if self.stair_exit {
            // The first step verified the reservation. Only the camera may
            // advance on the second step of this one outstanding transfer.
            if self.positions != positions
                || data[FOCUS + 0x2c] != 1
                || point(data, FOCUS) != positions[leader]
            {
                return None;
            }
            origins[leader] = self.center;
        }
        if self.center != origins[leader] || self.center == positions[leader] {
            return None;
        }
        for (i, &to) in positions.iter().enumerate() {
            if self.printed.members[i].is_none() {
                continue;
            }
            let from = origins[i];
            if !known(data, from.0, from.1)
                || !known(data, to.0, to.1)
                || from.0.abs_diff(to.0) > 1
                || from.1.abs_diff(to.1) > 1
                || (from != to && point(data, entity(i) + 8) != from)
                || origins[..i].contains(&from)
                || positions[..i].contains(&to)
            {
                return None;
            }
        }
        let mut step = Movement {
            from: origins,
            to: positions,
            destination: positions[leader],
        };
        // The leader is an OAM marker, not a follower on the tilemap.
        step.from[leader] = (0, 0);
        step.to[leader] = (0, 0);
        Some(step)
    }
}

/// The caller supplies Dungeon::party() and Dungeon::delayed_marker() from the
/// same frame, plus a little-endian halfword reader at BG B byte offsets.
/// This B layout owns a dedicated text window and map, independent of an
/// open menu on A. A miss keeps native B.
pub(crate) fn probe(
    ram: &[u8],
    io: &[u8],
    oam: &[u8],
    mut bg: impl FnMut(usize) -> u16,
    party: &Party,
    pending_scroll: bool,
    previous: Option<&Witness>,
) -> Option<Panel> {
    let ram = ram.get(..0x40_0000)?;
    if word(ram, GROUP) != 14 || ram[TOP_OPTION] != 3 || !ready(io.get(..0x106e)?) {
        return None;
    }
    let status = block(ram, word(ram, STATUS), 0x24)?;
    if word(status, 4) != 5
        || word(status, 0x10) != 3
        || word(status, 0x14) != 0x022e_8944
        || word(status, 0x18) != 0x022e_89c8
        || word(status, 0x20) != 0x022e_8a80
        || word(ram, DUNGEON) != word(ram, DUNGEON + 4)
    {
        return None;
    }
    let data = block(ram, word(ram, DUNGEON), FLAGS + 5)?;
    // The B upload passes from queued (1,0) to applied (0,1).
    // Only the queued phase can still show a just-removed marker.
    if data[FOCUS + 0x31] != 0
        || !matches!(
            &data[FLAGS..],
            [1, 0..=1, 0, 0..=1, 1] | [1, 0, 1, 0..=1, 1]
        )
    {
        return None;
    }
    let text = window(ram)?;
    let generations =
        std::array::from_fn(|i| party.members[i].map_or(0, |_| half(data, entity(i) + 0x26)));
    let positions =
        std::array::from_fn(|i| party.members[i].map_or((0, 0), |_| point(data, entity(i) + 4)));
    let previous = previous.filter(|old| old.same_team(data, party, generations));
    let returning = previous.is_some_and(|old| old.returning(data, positions));
    let movement = previous.and_then(|old| old.movement(data, positions));
    // The move list can focus a teammate on A. The marker on B still
    // denotes the sole leader already validated by Dungeon::party().
    // A walking latch has the preceding tile centered in the software
    // camera. A reservation with an uncentered camera also needs exact
    // correspondence to the previous party footprint, not just a count.
    let centered = i32::from(half(data, FOCUS + 8) as i16)
        == 24 * i32::from(half(data, FOCUS + 4)) - 116
        && i32::from(half(data, FOCUS + 10) as i16) == 24 * i32::from(half(data, FOCUS + 6)) - 92;
    let ordinary_scroll =
        pending_scroll && (data[FOCUS + 0x2c] == 1 || (data[FOCUS + 0x2c] == 0 && centered));
    let at = match (data[FOCUS + 0x2f], pending_scroll) {
        (1, false) => FOCUS,
        (1, true) if returning => FOCUS,
        (1, true) if ordinary_scroll => FOCUS + 4,
        (1, true)
            if data[FOCUS + 0x2c] == 0
                && movement.is_some()
                && previous?.center == point(data, FOCUS + 4) =>
        {
            FOCUS + 4
        }
        (0, false) => {
            let slot = party
                .members
                .iter()
                .position(|m| m.is_some_and(|m| m.leader))?;
            let entity = entity(slot);
            if word(data, entity) != 1 {
                return None;
            }
            entity + 4
        }
        _ => return None,
    };
    let center = point(data, at);
    if !known(data, center.0, center.1) {
        return None;
    }
    let marker = marker(center, oam.get(1024..2048)?)?;
    if !planes(&mut bg) {
        return None;
    }
    let movement = movement.filter(|_| previous.is_some_and(|old| old.center == center));
    let before_scroll =
        !pending_scroll && data[FOCUS + 0x2c] == 0 && point(data, FOCUS + 4) == center;
    let stairs = movement
        .as_ref()
        .filter(|_| ordinary_scroll || before_scroll)
        .and_then(|step| step.stairs(data, &mut bg, center, before_scroll));
    let exit = stairs == Some(center);
    let (visible, reserved) = discovered(
        data,
        &mut bg,
        center,
        ordinary_scroll,
        movement.as_ref(),
        returning,
        stairs,
    )?;
    if !visible && marker {
        return None;
    }
    // Pixel rows 128..135 of the map tile range share the top frame edge.
    // They were checked transparent above. Keep the eight-pixel top margin.
    let map = visible.then_some([16, 0, 224, 128]);
    let font = Letters::read(ram)?;
    let same = text
        .as_chunks::<2>()
        .0
        .iter()
        .enumerate()
        .all(|(i, pair)| bg(64 + i * 2) == u16::from_le_bytes(*pair));
    // A transfer can stop midway through blanking or redrawing the RAM
    // buffer. Use only complete, currently displayed tiles. The digest never
    // leaves this reader and does not replace the per-row glyph checks.
    let mut live = [0; TEXT_BYTES];
    let shown = if same {
        text
    } else {
        previous?;
        for (i, pair) in live.as_chunks_mut::<2>().0.iter_mut().enumerate() {
            *pair = bg(64 + 2 * i).to_le_bytes();
        }
        &live
    };
    let text_digest = Sha256::digest(shown).into();
    let (next, printed, lag) = if same && let Some(next) = rows(shown, &font, party) {
        (next, *party, None)
    } else {
        let old = previous?;
        if text_digest != old.text_digest {
            return None;
        }
        let lag = old.lag(data, party, returning)?;
        match lag {
            // A whole-party reservation can precede even the first write
            // to the B text buffer. Require the exact moving formation.
            Lag::Heal(_) if !same => {}
            Lag::Heal(slot)
                if reserved
                    && !pending_scroll
                    && data[FOCUS + 0x2c] == 0
                    && old.positions[usize::from(slot)] != positions[usize::from(slot)] => {}
            Lag::Health(_) if returning => {}
            Lag::Level(_) | Lag::Health(_) if same && !pending_scroll => {}
            _ => return None,
        }
        let next = rows(shown, &font, &old.printed)?;
        if next.map(|r| r.map(|r| r.slot)) != old.order {
            return None;
        }
        (next, old.printed, Some(lag))
    };
    let turn = movement
        .as_ref()
        .is_some_and(|step| step.turn(stairs, center));
    if exit || turn {
        // Without an incoming marker at the center, require the hardware
        // cursor and an unchanged team window. An exit can span two steps,
        // but the second stage cannot renew itself.
        let old = previous?;
        if !marker
            || (exit && old.stair_exit != pending_scroll)
            || !same
            || old.printed != *party
            || old.text_digest != text_digest
            || next.map(|r| r.map(|r| r.slot)) != old.order
        {
            return None;
        }
    } else if before_scroll && stairs.is_some() {
        let Some(Lag::Heal(slot)) = lag else {
            return None;
        };
        let i = usize::from(slot);
        if same || previous?.positions[i] == positions[i] {
            return None;
        }
    }
    let witness = Witness {
        printed,
        generations,
        order: next.map(|r| r.map(|r| r.slot)),
        positions,
        center,
        text_digest,
        lag,
        stair_exit: exit && before_scroll,
    };
    Some(Panel {
        map,
        rows: next,
        witness,
    })
}

fn block(ram: &[u8], address: u32, length: usize) -> Option<&[u8]> {
    let at = address.checked_sub(0x0200_0000)? as usize;
    if at < 0x9_0000 || at & 3 != 0 {
        return None;
    }
    ram.get(..0x2d_cb80)?.get(at..at.checked_add(length)?)
}

fn ready(io: &[u8]) -> bool {
    let b = &io[0x1000..];
    half(io, 0x304) & 0x8200 == 0x0200
        && io[0x242] == 0x84
        && io[0x243] & 0x87 != 0x84
        && io[0x248] == 0x82
        && io[0x249] == 0x82
        && word(b, 0) == 0x40a1_1f10
        && word(b, 8) == 0x1b8d_1a80
        && word(b, 12) == 0x5e1b_5c12
        && b[0x10..0x20] == [0; 16]
        && word(b, 0x50) == 0x0808_3f40
        && half(b, 0x54) == 0
        && half(b, 0x6c) == 0
}

fn window(ram: &[u8]) -> Option<&[u8]> {
    let mut buffer = None;
    for s in ram[WINDOWS..WINDOWS + 20 * 0xe0].as_chunks::<0xe0>().0 {
        if s[0xb6] == 0 || s[8] == 0 {
            continue;
        }
        // The general window reader intentionally rejects this Text style.
        // Qualify only the one B window and its exact backing-store contract.
        if buffer.is_some()
            || s[0xb6] != 2
            || word(s, 0) != 0x0202_fd50
            || s[4..10] != [4, 17, 24, 6, 1, 0xff]
            || s[0xb4] != 3
            || half(s, 0x12) != 1
            || half(s, 0x30) != 1
            || half(s, 0x70) != 2
            || half(s, 0xb0) != 6
            || half(s, 0x9e) != 10
            || half(s, 0x5e) != 9
            || word(s, 0x18) != 0x0620_0040
            || word(s, 0x1c) != TEXT_BYTES as u32
        {
            return None;
        }
        buffer = Some(block(ram, word(s, 0x14), TEXT_BYTES)?);
    }
    buffer
}

fn known(data: &[u8], x: usize, y: usize) -> bool {
    // Restrict this profile to normally explored cells, as in Dungeon::known.
    // A special reveal on an otherwise unexplored floor needs its own witness.
    x < 56 && (2..32).contains(&y) && half(data, CELLS + 20 * (y * 56 + x) + 2) == 3
}

fn marker((x, y): (usize, usize), objects: &[u8]) -> Option<bool> {
    let mut present = false;
    for (i, obj) in objects.as_chunks::<8>().0.iter().enumerate() {
        let a = half(obj, 0);
        if a & 0x300 == 0x200 {
            continue;
        }
        if i != 0
            || x * 4 + 8 > 224
            || y * 4 + 8 > 128
            || usize::from(a) != y * 4
            || usize::from(half(obj, 2)) != 16 + x * 4
            || half(obj, 4) != 0xc070
        {
            return None;
        }
        present = true;
    }
    Some(present)
}

fn frame(x: usize, y: usize) -> u16 {
    if !(3..29).contains(&x) || !(16..24).contains(&y) {
        return 0;
    }
    match (x, y) {
        (3, 16) => 2,
        (28, 16) => 4,
        (_, 16) => 3,
        (3, 23) => 7,
        (28, 23) => 9,
        (_, 23) => 8,
        (3, _) => 5,
        (28, _) => 6,
        _ => 1,
    }
}

fn planes(bg: &mut impl FnMut(usize) -> u16) -> bool {
    // Character zero must really be transparent on all three overlays.
    for i in (0..64).step_by(2) {
        if bg(i) != 0 || bg(0xc000 + i) != 0 || (i < 32 && bg(0x10000 + i) != 0) {
            return false;
        }
    }
    for y in 0..24 {
        for x in 0..32 {
            let at = 2 * (y * 32 + x);
            let tile = match (x, y) {
                (2..=29, 1..=16) => 0x1140 + (y - 1) * 28 + x - 2,
                (4..=27, 17..=22) => 1 + (y - 17) * 24 + x - 4,
                _ => 0,
            };
            if bg(0xd000 + at) != tile as u16
                || bg(0xd800 + at) != frame(x, y)
                || bg(0xe000 + at) != 0
                || bg(0xf000 + at) != 0x6027
            {
                return false;
            }
        }
    }
    true
}

// A step can advance the RAM matrix one step before the BG and OAM latch.
// Qualify just the observed balanced exchange of 12-pixel party markers
// and whole newly discovered cells. Neither kind of change is rendered here.
#[derive(Default, Clone, Copy)]
struct Change {
    cell: (usize, usize),
    count: u8,
    incoming: u8,
    outgoing: u8,
    added: u8,
    cleared: u16,
    appeared: u16,
    footprint: u16,
    item: u16,
}

impl Change {
    fn compare(&mut self, live: u16, next: u16, offset: usize) -> Option<()> {
        for (i, (a, b)) in live
            .to_le_bytes()
            .into_iter()
            .zip(next.to_le_bytes())
            .enumerate()
        {
            let at = 1u16 << (offset + i);
            if a != b && (a == 6 || b == 6) {
                self.footprint |= at;
            }
            match (a, b) {
                _ if a == b => continue,
                (7 | 14, 6) => self.incoming += 1,
                (5, 6) => {
                    self.incoming += 1;
                    self.item |= at;
                }
                (2, 7 | 14) => self.cleared |= at,
                (7 | 14, 2) => self.appeared |= at,
                (6, 7 | 14) => self.outgoing += 1,
                (0, 7 | 14) => self.added += 1,
                (7, 14) | (14, 7) => {}
                _ => return None,
            }
            self.count += 1;
        }
        Some(())
    }
}

fn exchanged(changes: &[Change], center: (usize, usize)) -> bool {
    let mut at_center = false;
    let mut balance = 0;
    for c in changes {
        if c.cleared != 0 || c.appeared != 0 || !matches!(c.item, 0 | 0x0660) {
            return false;
        }
        match (c.count, c.incoming, c.outgoing, c.added) {
            (0, _, _, _) | (16, 0, 0, 16) => {}
            // The other four pixels can keep or change their terrain shade.
            (12..=16, 12, 0, 0) => {
                at_center |= c.cell == center;
                balance += 1;
            }
            (12..=16, 0, 12, 0) => balance -= 1,
            _ => return false,
        }
    }
    at_center && balance == 0
}

struct Movement {
    from: [Tile; 4],
    to: [Tile; 4],
    destination: Tile,
}

impl Movement {
    // On a turn onto stairs the followers can stay off the old center.
    // The marker exchange must belong to exactly one moving follower.
    fn turn(&self, stairs: Option<Tile>, center: Tile) -> bool {
        stairs == Some(self.destination)
            && !self.to.contains(&center)
            && (0..4).filter(|&i| self.from[i] != self.to[i]).count() == 1
    }

    // On the ordinary, already discovered stairs a follower covers the
    // symbol with its marker. The leader instead leaves a plain floor under
    // its hardware cursor. Verify all 16 pixels on BOTH sides of the latch.
    fn stairs(
        &self,
        data: &[u8],
        bg: &mut impl FnMut(usize) -> u16,
        center: Tile,
        before_scroll: bool,
    ) -> Option<Tile> {
        let tile @ (x, y) = point(data, 0x40c4 + 0x8c20);
        if !known(data, x, y) || self.to.contains(&tile) {
            return None;
        }
        let cell = CELLS + 20 * (y * 56 + x);
        if half(data, cell) != 0x201 || word(data, cell + 16) != 0 {
            return None;
        }
        let occupant = word(data, cell + 12);
        let leaving = self.from.contains(&tile);
        let exit = tile == center;
        if exit {
            // The only queued map change is the staircase reappearing
            // under the still visible OAM cursor. No follower moved.
            if occupant != 0
                || self.from != self.to
                || data[FLAGS..] != [1, 1, 0, 0, 1]
                || (!before_scroll && data[FOCUS + 0x2c] != 1)
            {
                return None;
            }
        } else if before_scroll && data[FLAGS..] != [1, 0, 0, 1, 1] {
            return None;
        } else if leaving {
            if occupant != 0 || tile == self.destination {
                return None;
            }
        } else if tile != self.destination
            || (!before_scroll && tile != point(data, FOCUS))
            || occupant == 0
            || occupant != word(data, FOCUS + 16)
        {
            return None;
        }
        let at = 64 * ((y - 2) / 2 * 28 + x / 2) + 32 * (y % 2) + 4 * (x % 2);
        for i in (0..16).step_by(2) {
            let offset = at + (i / 4) * 8 + i % 4;
            let live = bg(0x5000 + offset).to_le_bytes();
            for j in 0..2 {
                let bit = 1 << (i + j);
                let stair = if bit & 0xf99f != 0 { 5 } else { 14 };
                let marker = if bit & 0x6ff6 != 0 { 6 } else { 14 };
                let expected = if exit {
                    (14, stair)
                } else if leaving {
                    (marker, stair)
                } else {
                    (stair, 14)
                };
                if (live[j], data[MAP + offset + j]) != expected {
                    return None;
                }
            }
        }
        Some(tile)
    }

    // Both sets exclude the leader. Common positions retain the same
    // follower marker even if the party members occupying them have swapped.
    fn matches(&self, changes: &[Change]) -> bool {
        let changed =
            |old: &[Tile; 4], new: &[Tile; 4]| old.iter().filter(|p| !new.contains(p)).count();
        let count = changed(&self.from, &self.to) + changed(&self.to, &self.from);
        count == changes.iter().filter(|c| c.count != 0).count()
            && changes.iter().filter(|c| c.count != 0).all(|c| {
                c.footprint == 0x6ff6
                    && c.item == 0
                    && matches!(
                        (
                            self.from.contains(&c.cell),
                            self.to.contains(&c.cell),
                            c.incoming,
                            c.outgoing
                        ),
                        (false, true, 12, 0) | (true, false, 0, 12)
                    )
            })
    }
}

fn discovered(
    data: &[u8],
    bg: &mut impl FnMut(usize) -> u16,
    center: (usize, usize),
    pending: bool,
    movement: Option<&Movement>,
    returning: bool,
    stairs: Option<Tile>,
) -> Option<(bool, bool)> {
    let mut visible = false;
    let mut nearby = true;
    let mut reserved = false;
    // Four members can vacate four distinct tiles and enter four more.
    // Only the verified stair transfers may omit the centered marker.
    let mut changes = [Change::default(); 8];
    for (n, tile) in data[MAP..MAP + 0x7000]
        .as_chunks::<64>()
        .0
        .iter()
        .enumerate()
    {
        for j in (0..64).step_by(2) {
            let next = half(tile, j);
            let live = bg(0x5000 + 64 * n + j);
            if live | next != 0 {
                // Both pixels belong to one 4x4 cell. Disallow the last
                // eight rows, where no in-bounds floor cell can be shown.
                let x = 2 * (n % 28) + j % 8 / 4;
                let y = 2 * (n / 28) + j / 32 + 2;
                if !known(data, x, y) {
                    return None;
                }
                visible |= live != 0;
                if live != next {
                    // Strip the verified staircase symbol only for counting
                    // party exchanges. Display the unmodified B plane.
                    let (live, next) = if stairs == Some((x, y)) {
                        let floor = |pixels: u16| {
                            u16::from_le_bytes(
                                pixels.to_le_bytes().map(|p| if p == 5 { 14 } else { p }),
                            )
                        };
                        (floor(live), floor(next))
                    } else {
                        (live, next)
                    };
                    if live == next {
                        continue;
                    }
                    let (px, py) = center;
                    nearby &= x.abs_diff(px) <= 3 && y.abs_diff(py) <= 3;
                    if !nearby && movement.is_none() {
                        return None;
                    }
                    let c = changes
                        .iter_mut()
                        .find(|c| c.count == 0 || c.cell == (x, y))?;
                    c.cell = (x, y);
                    c.compare(live, next, j % 4 + 4 * (j / 8 % 4))?;
                }
            }
        }
    }
    if changes[0].count != 0 || returning || stairs.is_some() {
        let c = changes[0];
        let valid = if stairs == Some(center) {
            c.count == 0
        } else if returning {
            // A complete enemy marker is queued while the camera returns
            // to the leader. Only the already visible B plane is published.
            changes[1].count == 0
                && c.appeared == 0x6ff6
                && c.cleared == 0
                && c.added == 0
                && c.footprint == 0
        } else if pending || movement.is_some() {
            reserved = movement.is_some_and(|step| step.matches(&changes));
            let turn = reserved
                && pending
                && data[FOCUS + 0x2c] == 1
                && data[FLAGS..] == [1, 0, 0, 0, 1]
                && movement.is_some_and(|step| step.turn(stairs, center))
                && changes[0].count == 12
                && changes[1].count == 12;
            turn || exchanged(&changes, center)
                && ((pending && nearby && stairs.is_none()) || reserved)
        } else {
            // One complete 4x4 enemy marker disappears while the B plane
            // still shows its twelve pixels. Only those live pixels are used.
            data[FLAGS + 1] == 1
                && changes[1].count == 0
                && c.cleared == 0x6ff6
                && c.appeared == 0
                && c.incoming == 0
                && c.outgoing == 0
                && c.added == 0
        };
        if !valid {
            return None;
        }
    }
    Some((visible, reserved))
}

fn rows(text: &[u8], font: &Letters<'_>, party: &Party) -> Option<[Option<Row>; 4]> {
    let pixel = |x: i32, y: i32| {
        let x = (x - 32) as usize;
        let y = (y - 136) as usize;
        text[64 * (24 * (y / 8) + x / 8) + 8 * (y & 7) + (x & 7)]
    };
    // Never transcribe names. Read just the three numeric fields and their
    // separators. Every glyph must belong to exactly one of the four rows.
    let mut scratch = [Glyph::default(); 48];
    let report = font.decode([100, 136, 124, 48], pixel, &mut scratch)?;
    if report.decorations != 0 {
        return None;
    }
    let mut tail = &scratch[..report.count];
    let mut rows = [None; 4];
    let mut used = [false; 4];
    for (i, row) in rows.iter_mut().enumerate() {
        let y = 136 + 12 * i as i32;
        let (fields, rest) = tail.split_at(tail.partition_point(|g| g.y <= y));
        tail = rest;
        let name = (y..y + 12).any(|py| (32..100).any(|x| pixel(x, py) != 0));
        if !name && fields.is_empty() {
            continue;
        }
        if !name || fields.iter().any(|g| g.y != y) {
            return None;
        }
        let slot = link(fields, party)?;
        if used[slot] {
            return None;
        }
        used[slot] = true;
        *row = Some(Row {
            slot: slot as u8,
            name: [32, y, 68, 12],
            level: [100, y, 48, 12],
            hp: [148, y, 76, 12],
        });
    }
    if !tail.is_empty() || used != party.members.map(|m| m.is_some()) {
        return None;
    }
    Some(rows)
}

fn link(fields: &[Glyph], party: &Party) -> Option<usize> {
    let [prefix, dot, body @ ..] = fields else {
        return None;
    };
    if (prefix.character()?, prefix.x, dot.character()?, dot.x) != ('N', 100, '.', 106) {
        return None;
    }
    let (level, hp) = body.split_at(body.partition_point(|g| g.x < 148));
    let (current, rest) = hp.split_at(hp.partition_point(|g| g.x < 178));
    let (slash, max) = rest.split_first()?;
    if (slash.character()?, slash.x) != ('/', 178) {
        return None;
    }
    let level = number(level, 113)?;
    let hp = number(current, 178 - 6 * current.len() as i32)?;
    let max = number(max, 201 - 6 * max.len() as i32)?;
    let mut matches = party.members.iter().enumerate().filter(|(_, member)| {
        member.is_some_and(|m| (u16::from(m.level), m.hp, m.max_hp) == (level, hp, max))
    });
    let (index, _) = matches.next()?;
    matches.next().is_none().then_some(index)
}

fn number(glyphs: &[Glyph], left: i32) -> Option<u16> {
    if !(1..=3).contains(&glyphs.len()) {
        return None;
    }
    let mut value = 0;
    for (i, glyph) in glyphs.iter().enumerate() {
        let digit = glyph.character()?.to_digit(10)? as u16;
        if glyph.x != left + 6 * i as i32 || glyph.advance != 6 || (i == 0 && digit == 0) {
            return None;
        }
        value = value * 10 + digit;
    }
    Some(value)
}
