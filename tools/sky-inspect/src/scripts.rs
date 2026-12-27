//! Structural checks for the five language sections of EU SSB files.
//! Only the aggregate counters are returned. No decoding or output of text.
use super::{Program, half, word};
use serde::Serialize;
use std::io::{self, Read, Seek, SeekFrom};

#[derive(Default, Debug, Serialize)]
pub struct LanguageTables {
    pub known_cartridge_marker: bool,
    pub consistent_scripts: usize,
    pub inconsistent_scripts: usize,
    pub with_strings: usize,
    pub strings_per_language: u64,
    pub french_block_bytes: u64,
}

pub(super) fn scan(
    source: &mut (impl Read + Seek),
    fat: &[u8],
    ids: &[usize],
    used: usize,
    arm9: &Program,
) -> io::Result<LanguageTables> {
    let mut totals = LanguageTables::default();
    if arm9.size >= 16 {
        let mut mark = [0; 2];
        source.seek(SeekFrom::Start(arm9.offset as u64 + 14))?;
        source.read_exact(&mut mark)?;
        totals.known_cartridge_marker = u16::from_le_bytes(mark) == 0x64af;
    }
    let mut scratch = Vec::new();
    let mut left = used;
    for &id in ids {
        // IDs and start/end order have been checked against the FAT.
        let start = word(fat, 8 * id);
        let len = (word(fat, 8 * id + 4) - start) as usize;
        if len > left || len > 1 << 20 {
            totals.inconsistent_scripts += 1;
            continue;
        }
        left -= len;
        scratch.resize(len, 0);
        source.seek(SeekFrom::Start(u64::from(start)))?;
        source.read_exact(&mut scratch)?;
        if let Some((count, fr)) = layout(&scratch) {
            totals.consistent_scripts += 1;
            totals.with_strings += usize::from(count > 0);
            totals.strings_per_language += count as u64;
            totals.french_block_bytes += fr as u64;
        } else {
            totals.inconsistent_scripts += 1;
        }
    }
    Ok(totals)
}

// All lengths here are u16 word counts or byte offsets. Each language uses
// the same logical offset origin. Validate the entire block before indexing.
fn layout(data: &[u8]) -> Option<(usize, usize)> {
    if data.len() < 22 {
        return None;
    }
    let constants = half(data, 0);
    let count = half(data, 2);
    let directory = 18 + 2 * half(data, 18);
    let start = 18 + 2 * half(data, 4);
    let base = start + 2 * half(data, 6);
    let routines_end = 22 + 6 * half(data, 20);
    if directory < routines_end || start != directory + 2 * constants || base > data.len() {
        return None;
    }
    let mut cursor = base;
    for language in 0..5 {
        let bytes = 2 * half(data, 8 + 2 * language);
        let block = data.get(cursor..cursor + bytes)?;
        if bytes < 2 * count {
            return None;
        }
        let mut next = 2 * count;
        for i in 0..count {
            let position = (directory + half(block, i * 2)).checked_sub(base)?;
            if position != next {
                return None;
            }
            let end = block.get(position..)?.iter().position(|&x| x == 0)?;
            next = position + end + 1;
        }
        if next.next_multiple_of(2) != bytes {
            return None;
        }
        cursor += bytes;
    }
    (cursor == data.len()).then_some((count, 2 * half(data, 10)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_have_distinct_offsets_and_may_differ_in_length() {
        let mut file = vec![0; 22];
        file[2] = 1;
        file[4] = 2;
        file[18] = 2;
        for i in 0..5 {
            file[8 + 2 * i] = 2 + u8::from(i == 1);
            file.extend_from_slice(&[2, 0, b'x']);
            if i == 1 {
                file.extend_from_slice(b"yz");
            }
            file.push(0);
        }
        assert_eq!(layout(&file), Some((1, 6)));
        for n in 0..file.len() {
            assert!(layout(&file[..n]).is_none());
        }
        for at in [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 22, 25, 26, 32, 36, 40] {
            let mut bad = file.clone();
            bad[at] = 255;
            assert!(layout(&bad).is_none(), "offset {at}");
        }
    }

    #[test]
    fn routine_directory_must_fit_before_constants() {
        let mut empty = vec![0; 22];
        empty[4] = 2;
        empty[18] = 2;
        assert_eq!(layout(&empty), Some((0, 0)));
        empty[20] = 1;
        assert!(layout(&empty).is_none());
        empty.resize(28, 0);
        empty[4] = 5;
        empty[18] = 5;
        assert_eq!(layout(&empty), Some((0, 0)));
        empty[20] = 2;
        assert!(layout(&empty).is_none());
    }
}
