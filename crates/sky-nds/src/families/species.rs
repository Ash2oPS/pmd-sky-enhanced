//! C2SP family records. All three destinations belong to the private
//! working image. Validate every slot before mutating any byte of a table.
use super::Form;
use crate::boot::{MAIN, half, invalid, word};
use std::io;

const FIRST: usize = 537;
const COUNT: usize = 15;
const PAIR: usize = 600;
const ROW: usize = 68;
const ENTRIES: usize = 1155;
const DUSK_STONE: u16 = 162;
const DUSK_LEVEL: u16 = 25;

fn keys(forms: &[Form]) -> io::Result<()> {
    if forms.len() != COUNT
        || forms.iter().enumerate().any(|(i, f)| {
            usize::from(f.primary) != FIRST + i
                || !(1..FIRST).contains(&usize::from(f.donor))
                || !(493..=1025).contains(&f.dex)
        })
    {
        return Err(invalid("unexpected species slots"));
    }
    Ok(())
}

// Predecessors use the exact gendered entry. The root at +0x32, used
// for family matching, always points into the first bank.
fn requirements(f: &Form, forms: &[Form]) -> io::Result<[u16; 3]> {
    if f.parent == 0 && f.primary == f.root && f.level == 1 && f.item == 0 {
        return Ok([0; 3]);
    }
    let parent = forms
        .iter()
        .find(|other| other.primary == f.parent)
        .ok_or_else(|| invalid("missing pre-evolution"))?;
    if f.parent >= f.primary
        || parent.root != f.root
        || parent.level >= f.level
        || f.level > 100
        || parent.stats != f.stats
    {
        return Err(invalid("inconsistent evolution family"));
    }
    let level = u16::from(f.level);
    match f.item {
        0 => Ok([1, level, 0]),
        // The extra condition is a selector, not an item ID.
        55 => Ok([1, level, 5]),
        56 => Ok([1, level, 6]),
        DUSK_STONE if f.primary == 549 && f.parent == 546 && level == DUSK_LEVEL => {
            Ok([3, DUSK_STONE, 0])
        }
        _ => Err(invalid("unsupported evolution item")),
    }
}

// The native item method has no separate level field. During the second
// pass of the Spring check, a low-level candidate must receive the native
// level refusal before the engine selects any inventory item to consume.
pub(super) fn dusk_gate(source: u16, target: u16, level: u8, params: &[u8]) -> Option<[u16; 2]> {
    (matches!((source, target), (546, 549) | (1146, 1149))
        && (1..DUSK_LEVEL).contains(&u16::from(level))
        && params.len() == 8
        && half(params, 0) == source
        && half(params, 2) == 3
        && half(params, 4) == DUSK_STONE
        && half(params, 6) == 0)
        .then_some([1, DUSK_LEVEL])
}

fn put(record: &mut [u8; ROW], at: usize, value: u16) {
    record[at..at + 2].copy_from_slice(&value.to_le_bytes());
}

pub(super) fn apply(data: &mut [u8], forms: &[Form]) -> io::Result<()> {
    keys(forms)?;
    if data.len() != 8 + ROW * ENTRIES
        || !data.starts_with(b"MD\0\0")
        || word(data, 4) != ENTRIES as u32
    {
        return Err(invalid("invalid monster table"));
    }
    let records = data[8..].as_chunks_mut::<ROW>().0;
    let blank = records[FIRST];
    if half(&blank, 4) != 0
        || blank[0x12] != 0
        || blank[8..16] != [0; 8]
        || blank[0x34..0x3c] != [0; 8]
        || [0, PAIR].into_iter().any(|bank| {
            records[bank + FIRST..bank + FIRST + COUNT]
                .iter()
                .any(|r| r != &blank)
        })
    {
        return Err(invalid("occupied monster table"));
    }

    let mut pending = [[blank; COUNT]; 2];
    for (i, f) in forms.iter().enumerate() {
        let [method, parameter, extra] = requirements(f, forms)?;
        let can_evolve = forms.iter().any(|other| other.parent == f.primary);
        if !(1..=17).contains(&f.types[0])
            || f.types[1] > 17
            || f.types[0] == f.types[1]
            || !matches!(f.iq, 0..=7 | 10 | 11)
            || !(1..=124).contains(&f.ability)
            || f.stats.iter().any(|&v| !(1..=127).contains(&v))
        {
            return Err(invalid("invalid species attributes"));
        }
        let base = f.parent == 0;
        let yield_exp = if base {
            10
        } else if f.parent == f.root {
            40
        } else {
            90
        };
        // Tenths of a percent. A small positive rate keeps even a final
        // stage recruitable before the leader earns the level-50 bonus.
        let rates = if base { [82, 164] } else { [10, 10] };
        // The ground-bound birds follow the local owl family. Neither
        // changing type on evolution nor a donor grants wall traversal.
        let mobility = match f.types[0] {
            2 => 4,
            3 if !base => 5,
            _ => 0,
        };
        for (bank, gender) in pending.iter_mut().enumerate() {
            let donor = &records[usize::from(f.donor) + bank * PAIR];
            let sprite = half(donor, 16);
            if donor[0x12] != bank as u8 + 1
                || donor[0x13] != 1
                || donor[0x2e] > 1
                || sprite >= 599
                || half(donor, 4) == 0
                || half(donor, 4) != half(&records[usize::from(f.donor)], 4)
            {
                return Err(invalid("incompatible body reference"));
            }
            // Start from vacant records, never inherit an exclusive item,
            // a terrain rule, a recruitment lock or a donor evolution.
            let row = &mut gender[i];
            put(row, 0, f.dex);
            put(row, 4, f.dex);
            put(row, 6, 1);
            let previous = if base {
                0
            } else {
                f.parent + (bank * PAIR) as u16
            };
            put(row, 8, previous);
            put(row, 10, method);
            put(row, 12, parameter);
            put(row, 14, extra);
            put(row, 16, sprite);
            row[0x12] = bank as u8 + 1;
            row[0x13] = 1;
            row[0x14..0x16].copy_from_slice(&f.types);
            row[0x16] = mobility;
            row[0x17] = f.iq;
            row[0x18] = f.ability;
            row[0x19] = 0;
            put(row, 0x1a, if can_evolve { 0x70 } else { 0x30 });
            put(row, 0x1c, yield_exp);
            put(row, 0x1e, rates[0]);
            put(row, 0x20, u16::from(f.stats[0]));
            put(row, 0x22, rates[1]);
            row[0x24..0x28].copy_from_slice(&f.stats[1..]);
            row[0x28..0x2c].copy_from_slice(&donor[0x28..0x2c]);
            row[0x2e] = donor[0x2e];
            row[0x31] = if base { 3 } else { 5 };
            put(row, 0x32, f.root);
        }
    }
    for (bank, gender) in pending.iter().enumerate() {
        let start = FIRST + bank * PAIR;
        records[start..start + COUNT].copy_from_slice(gender);
    }
    Ok(())
}

pub(super) fn talks(data: &mut [u8], forms: &[Form]) -> io::Result<()> {
    keys(forms)?;
    // The final text-list boundary also starts the personality array.
    // There are two banks, followed by 36 non-species dialogue groups.
    if data.len() != 4634 || half(data, 0) != 830 {
        return Err(invalid("invalid talk table"));
    }
    let end = usize::from(half(data, 0));
    let start = usize::from(half(data, end - 2));
    if start + 2 * PAIR + 36 != data.len() {
        return Err(invalid("invalid talk offsets"));
    }
    let table = &mut data[start..];
    for (bank, empty) in [5, u8::MAX].into_iter().enumerate() {
        let offset = bank * PAIR;
        if table[offset + FIRST..offset + FIRST + COUNT] != [empty; COUNT]
            || forms
                .iter()
                .any(|f| table[offset + usize::from(f.donor)] > 16)
        {
            return Err(invalid("incompatible personality group"));
        }
    }
    for bank in [0, PAIR] {
        for f in forms {
            table[bank + usize::from(f.primary)] = table[bank + usize::from(f.donor)];
        }
    }
    Ok(())
}

// The C2SP ARM9 data table is indexed by primary species, independently
// of the sprite file number in monster.md. Never change the accessors.
const SIZES: usize = 0xa332c;

pub(super) fn sprite_sizes(arm9: &mut [u8], forms: &[Form]) -> io::Result<()> {
    keys(forms)?;
    if arm9.len() < SIZES + 2 * PAIR
        || word(arm9, 0x52b50) != MAIN + SIZES as u32
        || word(arm9, 0x52b70) != MAIN + SIZES as u32 + 1
    {
        return Err(invalid("incompatible body table"));
    }
    let pairs = arm9[SIZES..SIZES + 2 * PAIR].as_chunks_mut::<2>().0;
    if pairs[FIRST..FIRST + COUNT] != [[6, 25]; COUNT]
        || forms
            .iter()
            .any(|f| !matches!(pairs[usize::from(f.donor)], [6, 1..=128]))
    {
        return Err(invalid("incompatible body allocation"));
    }
    for f in forms {
        pairs[usize::from(f.primary)] = pairs[usize::from(f.donor)];
    }
    Ok(())
}

#[cfg(test)]
mod tests;
