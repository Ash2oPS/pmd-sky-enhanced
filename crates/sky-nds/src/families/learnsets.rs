//! The C2SP WAZA files have one triple per primary species, shared by
//! both genders. Keep their size, move table, and SIR0 pointer sites fixed.
use super::Form;
use crate::boot::{half, invalid, word};
use std::io;

const MOVES: usize = 559;
const RECORD: usize = 26;
const SPECIES: usize = 552;
const FIRST: usize = 537;
const SLOTS: usize = 15;
// All fifteen placeholder triples occupy exactly this many bytes in each file.
const ROOM: usize = 181;

struct Layout {
    moves: usize,
    table: usize,
}

// MSB-first groups. SIR0 relocation deltas need up to three bytes here.
// For learnsets the same encoding represents independent positive IDs.
fn next(input: &mut &[u8]) -> Option<usize> {
    if input.first() == Some(&0x80) {
        return None;
    }
    let mut value = 0;
    for _ in 0..3 {
        let (&part, tail) = input.split_first()?;
        *input = tail;
        value = (value << 7) | usize::from(part & 127);
        if part < 128 {
            return Some(value);
        }
    }
    None
}

fn layout(data: &[u8]) -> Option<Layout> {
    if !data.starts_with(b"SIR0")
        || !(32..=128 * 1024).contains(&data.len())
        || !data.len().is_multiple_of(16)
        || data[12..19] != [0; 7]
    {
        return None;
    }
    let header = word(data, 4) as usize;
    let reloc = word(data, 8) as usize;
    let footer = data.get(header..reloc)?;
    if footer.len() != 16 || footer[8..] != [0xaa; 8] {
        return None;
    }
    let moves = word(footer, 0) as usize;
    let table = word(footer, 4) as usize;
    let defs = data.get(moves..table)?;
    let index = data.get(table..header)?;
    if moves < 19
        || !moves.is_multiple_of(16)
        || defs.len() != (MOVES * RECORD).next_multiple_of(16)
        || defs[MOVES * RECORD..] != [0xaa; 10]
        || index.len() != (SPECIES + 1) * 12 + 4
        || index[..12] != [0; 12]
        || index[index.len() - 4..] != [0xaa; 4]
    {
        return None;
    }
    // The guest relocates each list pointer in memory. Row zero is null.
    let mut tail = &data[reloc..];
    let mut prev = 0;
    for site in [4, 8]
        .into_iter()
        .chain((table + 12..header - 4).step_by(4))
        .chain([header, header + 4])
    {
        if next(&mut tail)? != site - prev {
            return None;
        }
        prev = site;
    }
    if next(&mut tail)? != 0 || tail.len() >= 16 || tail.iter().any(|&v| v != 0xaa) {
        return None;
    }
    Some(Layout { moves, table })
}

pub(super) fn definitions(data: &mut [u8]) -> io::Result<&mut [u8]> {
    let start = layout(data)
        .ok_or_else(|| invalid("invalid WAZA layout"))?
        .moves;
    Ok(&mut data[start..start + MOVES * RECORD])
}

impl Layout {
    fn available(&self, data: &[u8], id: usize) -> bool {
        let at = self.moves + id * RECORD;
        (1..MOVES).contains(&id)
            && usize::from(half(data, at + 22)) == id
            && (1..=99).contains(&data[at + 8])
    }

    // Walk every source triple before reusing space. An alias from an
    // unrelated list or a form that is already occupied cancels the edit.
    fn inspect(&self, data: &[u8]) -> Option<[bool; MOVES]> {
        let mut machines = [false; MOVES];
        let mut input = &data[19..self.moves];
        let mut blank = None;
        for species in 1..=SPECIES {
            let start = self.moves - input.len();
            for list in 0..3 {
                let offset = word(data, self.table + 12 * species + 4 * list) as usize;
                if offset != self.moves - input.len() {
                    return None;
                }
                let mut last = 0;
                loop {
                    let id = next(&mut input)?;
                    if id == 0 {
                        break;
                    }
                    if !self.available(data, id) {
                        return None;
                    }
                    if list == 0 {
                        let level = next(&mut input)?;
                        if !(1..=100).contains(&level) || level < last {
                            return None;
                        }
                        last = level;
                    } else {
                        if id <= last {
                            return None;
                        }
                        if list == 1 {
                            machines[id] = true;
                        }
                        last = id;
                    }
                }
                if list == 0 && last == 0 {
                    return None;
                }
            }
            if (FIRST..FIRST + SLOTS).contains(&species) {
                let triple = &data[start..self.moves - input.len()];
                if triple.len() != ROOM || blank.is_some_and(|s| s != triple) {
                    return None;
                }
                blank = Some(triple);
            }
        }
        (input.len() < 16 && input.iter().all(|&b| b == 0xaa)).then_some(machines)
    }
}

fn push_id(out: &mut Vec<u8>, id: u16) {
    if id >= 128 {
        out.push(0x80 | (id >> 7) as u8);
    }
    out.push((id & 127) as u8);
}

fn encode(
    form: &Form,
    valid: impl Fn(u16) -> bool,
    machines: &[bool; MOVES],
) -> Option<([usize; 3], Vec<u8>)> {
    if form.moves.first()?.0 != 1
        || form.moves.len() > 26
        || form.machines.len() > 103
        || form.eggs.len() > 13
    {
        return None;
    }
    let mut body = Vec::with_capacity(ROOM);
    let mut offsets = [0; 3];
    let mut last = 0;
    let mut same = 0;
    for &(level, id) in &form.moves {
        same = if level == last { same + 1 } else { 1 };
        if level < last || level > 100 || same > 4 || !valid(id) {
            return None;
        }
        push_id(&mut body, id);
        body.push(level);
        last = level;
    }
    body.push(0);
    for (i, ids) in [&form.machines, &form.eggs].into_iter().enumerate() {
        offsets[i + 1] = body.len();
        let mut sorted = ids.clone();
        sorted.sort_unstable();
        let mut prev = 0;
        for id in sorted {
            if id == prev || !valid(id) || (i == 0 && !machines[usize::from(id)]) {
                return None;
            }
            push_id(&mut body, id);
            prev = id;
        }
        body.push(0);
    }
    (body.len() <= ROOM).then_some((offsets, body))
}

pub(super) fn apply(data: &mut [u8], forms: &[Form]) -> io::Result<()> {
    let layout = layout(data).ok_or_else(|| invalid("invalid WAZA layout"))?;
    let machines = layout
        .inspect(data)
        .ok_or_else(|| invalid("incompatible WAZA lists"))?;
    if forms.len() != SLOTS {
        return Err(invalid("wrong WAZA form count"));
    }
    let mut staged = [const { None }; SLOTS];
    for form in forms {
        let slot = usize::from(form.primary).wrapping_sub(FIRST);
        let target = staged
            .get_mut(slot)
            .filter(|entry| entry.is_none())
            .ok_or_else(|| invalid("unknown or duplicate WAZA form"))?;
        let valid = |id| layout.available(data, usize::from(id));
        *target =
            Some(encode(form, valid, &machines).ok_or_else(|| invalid("invalid WAZA learnset"))?);
    }
    // Every primary was validated before the first write. The next species
    // keeps its original start; unused bytes after the egg terminator are zero.
    for (i, (offsets, body)) in staged.into_iter().flatten().enumerate() {
        let at = layout.table + (FIRST + i) * 12;
        let start = word(data, at) as usize;
        data[start..start + body.len()].copy_from_slice(&body);
        data[start + body.len()..start + ROOM].fill(0);
        for (n, offset) in offsets.into_iter().enumerate() {
            let p = at + 4 * n;
            data[p..p + 4].copy_from_slice(&((start + offset) as u32).to_le_bytes());
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "learnsets/tests.rs"]
mod tests;
