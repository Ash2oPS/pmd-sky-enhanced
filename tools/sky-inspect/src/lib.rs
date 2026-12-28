//! Read-only NTR inventory and private resource lookup. Reports omit internal names and contents.
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Read, Seek, SeekFrom};

mod resources;
mod scripts;
pub use resources::Resources;
pub use scripts::LanguageTables;

type Counts = BTreeMap<String, usize>;
const HEADER: usize = 0x160;
const MAX_SIZE: u64 = 512 << 20;
const MAX_TABLE: usize = 8 << 20;
const MAX_FILES: usize = 1 << 16;
const FIRST_DIRECTORY: usize = 0xf000;

#[derive(Debug, Serialize)]
pub struct Inventory {
    pub sha256: String,
    pub game_code: String,
    pub revision: u8,
    pub bytes: u64,
    pub used_bytes: usize,
    pub arm9: Program,
    pub arm7: Program,
    pub fat_entries: usize,
    pub directories: usize,
    pub named_files: usize,
    pub extensions: Counts,
    pub eu_tables: Option<LanguageTables>,
}

#[derive(Debug, Serialize)]
pub struct Program {
    pub offset: usize,
    pub entry: u32,
    pub ram: u32,
    pub size: usize,
    pub overlays: usize,
    pub compressed_overlays: usize,
    pub overlay_bases: Counts,
}

fn invalid(reason: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason)
}

fn check(condition: bool, reason: &'static str) -> io::Result<()> {
    condition.then_some(()).ok_or_else(|| invalid(reason))
}

/// Open a user-selected regular file without permitting ordinary concurrent
/// writes on Windows. Unix shared locks require a cooperating writer.
pub fn open_read_only(path: impl AsRef<std::path::Path>) -> io::Result<std::fs::File> {
    // Reject devices and named pipes before a potentially blocking open. Keep
    // the descriptor check below in case the selected path has changed.
    let path = path.as_ref();
    check(
        std::fs::metadata(path)?.is_file(),
        "expected a regular file",
    )?;
    let mut options = std::fs::File::options();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_SHARE_READ denies normal write/delete handles until inspection ends.
        options.share_mode(1);
    }
    let source = options.open(path)?;
    check(source.metadata()?.is_file(), "expected a regular file")?;
    #[cfg(unix)]
    source.try_lock_shared().map_err(io::Error::other)?;
    Ok(source)
}

// Called only on fixed-width records checked at the table boundary.
fn half(b: &[u8], at: usize) -> usize {
    u16::from_le_bytes([b[at], b[at + 1]]) as usize
}

fn word(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn crc16(data: &[u8]) -> u16 {
    let mut crc = 0xffffu16;
    for &byte in data {
        crc ^= u16::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ if crc & 1 != 0 { 0xa001 } else { 0 };
        }
    }
    crc
}

fn range(start: usize, len: usize, used: usize) -> io::Result<()> {
    check(
        start >= HEADER && start.checked_add(len).is_some_and(|end| end <= used),
        "section outside cartridge",
    )
}

fn table(
    source: &mut (impl Read + Seek),
    h: &[u8],
    at: usize,
    used: usize,
    stride: usize,
    max_rows: usize,
) -> io::Result<Vec<u8>> {
    let pos = word(h, at) as usize;
    let size = word(h, at + 4) as usize;
    if size == 0 && pos == 0 {
        return Ok(Vec::new());
    }
    check(
        size <= MAX_TABLE && size.is_multiple_of(stride) && size / stride <= max_rows,
        "invalid table size",
    )?;
    range(pos, size, used)?;
    let mut bytes = vec![0; size];
    source.seek(SeekFrom::Start(pos as u64))?;
    source.read_exact(&mut bytes)?;
    Ok(bytes)
}

fn program(
    h: &[u8],
    at: usize,
    used: usize,
    overlays: &[u8],
    fat: &[u8],
    taken: &mut BTreeSet<usize>,
) -> io::Result<Program> {
    let mut p = Program {
        offset: word(h, at) as usize,
        entry: word(h, at + 4),
        ram: word(h, at + 8),
        size: word(h, at + 12) as usize,
        overlays: overlays.len() / 32,
        compressed_overlays: 0,
        overlay_bases: Counts::new(),
    };
    range(p.offset, p.size, used)?;
    check(
        p.size > 0 && p.ram.checked_add(p.size as u32).is_some(),
        "invalid program size",
    )?;
    let mut ids = BTreeSet::new();
    for row in overlays.as_chunks::<32>().0 {
        let file = word(row, 24) as usize;
        check(
            file < fat.len() / 8 && taken.insert(file) && ids.insert(word(row, 0)),
            "invalid overlay identity",
        )?;
        let base = word(row, 4);
        let size = word(row, 8);
        check(
            base.checked_add(size)
                .and_then(|n| n.checked_add(word(row, 12)))
                .is_some(),
            "overlay RAM overflow",
        )?;
        let bytes = word(fat, file * 8 + 4) - word(fat, file * 8);
        if row[31] & 1 != 0 {
            p.compressed_overlays += 1;
            let stored = word(row, 28) & 0x00ff_ffff;
            check(stored != 0 && stored <= bytes, "invalid compressed length")?;
        } else {
            check(bytes >= size, "short overlay file")?;
        }
        *p.overlay_bases.entry(format!("0x{base:08x}")).or_default() += 1;
    }
    Ok(p)
}

struct DirectoryIndex {
    count: usize,
    extensions: Counts,
    scripts: Vec<usize>,
}

#[cfg(test)]
fn names(fnt: &[u8], files: usize, taken: &mut BTreeSet<usize>) -> io::Result<DirectoryIndex> {
    walk(fnt, files, taken, |_, _, _| {})
}

fn walk(
    fnt: &[u8],
    files: usize,
    taken: &mut BTreeSet<usize>,
    mut visit: impl FnMut(usize, &[u8], usize),
) -> io::Result<DirectoryIndex> {
    check(fnt.len() >= 8, "missing FNT root")?;
    let count = half(fnt, 6);
    check(
        (1..=4096).contains(&count) && count * 8 <= fnt.len(),
        "invalid FNT directory count",
    )?;
    let mut visited = vec![false; count];
    visited[0] = true;
    let mut pending = vec![0usize];
    let mut extensions = Counts::new();
    let mut scripts = Vec::new();
    // Directory IDs need not follow disk order. Bound each list by the next
    // physical start so even a missing terminator cannot consume another list.
    let mut starts = BTreeSet::new();
    for dir in 0..count {
        let pos = word(fnt, dir * 8) as usize;
        check(
            (count * 8..fnt.len()).contains(&pos) && starts.insert(pos),
            "invalid FNT offset",
        )?;
    }
    while let Some(dir) = pending.pop() {
        let mut pos = word(fnt, dir * 8) as usize;
        let end = starts.range(pos + 1..).next().copied().unwrap_or(fnt.len());
        let mut file_id = half(fnt, dir * 8 + 4);
        check(file_id < FIRST_DIRECTORY, "invalid initial file id")?;
        let mut siblings = BTreeSet::new();
        loop {
            check(pos < end, "unterminated FNT")?;
            let code = fnt[pos];
            pos += 1;
            if code == 0 {
                break;
            }
            let len = (code & 0x7f) as usize;
            check(len > 0 && pos + len <= end, "invalid FNT name")?;
            let name = &fnt[pos..pos + len];
            check(
                siblings.insert(name)
                    && name != b".."
                    && name != b"."
                    && !name.iter().any(|b| matches!(b, b'/' | b'\\' | 0)),
                "unsafe or repeated name",
            )?;
            pos += len;
            if code & 0x80 != 0 {
                check(pos + 2 <= end, "missing FNT child")?;
                let child = half(fnt, pos);
                pos += 2;
                check(
                    (FIRST_DIRECTORY..FIRST_DIRECTORY + count).contains(&child),
                    "bad child id",
                )?;
                let child = child - FIRST_DIRECTORY;
                check(
                    !visited[child] && half(fnt, child * 8 + 6) == FIRST_DIRECTORY + dir,
                    "FNT cycle or wrong parent",
                )?;
                pending.push(child);
                visited[child] = true;
                visit(dir, name, FIRST_DIRECTORY + child);
            } else {
                check(
                    file_id < files.min(FIRST_DIRECTORY) && taken.insert(file_id),
                    "bad FNT file id",
                )?;
                visit(dir, name, file_id);
                file_id += 1;
                let ext = name.rsplitn(2, |b| *b == b'.').next().unwrap_or_default();
                let key = if ext.len() < name.len()
                    && (1..=8).contains(&ext.len())
                    && ext.iter().all(u8::is_ascii_alphanumeric)
                {
                    String::from_utf8_lossy(ext).to_ascii_lowercase()
                } else {
                    "(other)".to_owned()
                };
                if key == "ssb" {
                    scripts.push(file_id - 1);
                }
                *extensions.entry(key).or_default() += 1;
            }
        }
    }
    check(visited.into_iter().all(|v| v), "unreachable directory")?;
    Ok(DirectoryIndex {
        count,
        extensions,
        scripts,
    })
}

fn fingerprint(source: &mut (impl Read + Seek), bytes: u64) -> io::Result<[u8; 32]> {
    source.rewind()?;
    let mut hash = Sha256::new();
    let n = io::copy(&mut source.take(bytes + 1), &mut hash)?;
    check(n == bytes, "image length changed during read")?;
    Ok(hash.finalize().into())
}

/// Inventory a stable source. The CLI also denies concurrent writers on Windows.
/// Two equal readings are a guard against accidental changes, not a snapshot.
pub fn inspect(source: &mut (impl Read + Seek)) -> io::Result<Inventory> {
    inspect_with(source, |_, _, _| {})
}

fn inspect_with(
    source: &mut (impl Read + Seek),
    visit: impl FnMut(usize, &[u8], usize),
) -> io::Result<Inventory> {
    let bytes = source.seek(SeekFrom::End(0))?;
    check(
        (HEADER as u64..=MAX_SIZE).contains(&bytes),
        "image size outside supported range",
    )?;
    let before = fingerprint(source, bytes)?;
    source.rewind()?;
    let mut h = [0; HEADER];
    source.read_exact(&mut h)?;
    check(
        h[0x12] == 0 && h[12..16].iter().all(u8::is_ascii_alphanumeric),
        "expected an NTR header",
    )?;
    check(
        half(&h, 0x15e) == crc16(&h[..0x15e]) as usize,
        "header CRC mismatch",
    )?;
    let used = word(&h, 0x80) as usize;
    check(
        used as u64 <= bytes && (HEADER..=used).contains(&(word(&h, 0x84) as usize)),
        "invalid used size",
    )?;
    let fat = table(source, &h, 0x48, used, 8, MAX_FILES)?;
    check(!fat.is_empty(), "unsupported FAT length")?;
    let files = fat.len() / 8;
    for row in fat.as_chunks::<8>().0 {
        let start = word(row, 0) as usize;
        let end = word(row, 4) as usize;
        check(
            start <= end && end <= used && (start == end || start >= HEADER),
            "invalid FAT entry",
        )?;
    }
    let mut taken = BTreeSet::new();
    let arm9 = program(
        &h,
        0x20,
        used,
        &table(source, &h, 0x50, used, 32, files)?,
        &fat,
        &mut taken,
    )?;
    let arm7 = program(
        &h,
        0x30,
        used,
        &table(source, &h, 0x58, used, 32, files - taken.len())?,
        &fat,
        &mut taken,
    )?;
    let index = walk(
        &table(source, &h, 0x40, used, 1, MAX_TABLE)?,
        files,
        &mut taken,
        visit,
    )?;
    let eu_tables = if &h[12..16] == b"C2SP" {
        Some(scripts::scan(source, &fat, &index.scripts, used, &arm9)?)
    } else {
        None
    };
    check(
        fingerprint(source, bytes)? == before,
        "image changed during inventory",
    )?;
    Ok(Inventory {
        sha256: before.iter().map(|b| format!("{b:02x}")).collect(),
        game_code: String::from_utf8_lossy(&h[12..16]).into_owned(),
        revision: h[0x1e],
        bytes,
        used_bytes: used,
        arm9,
        arm7,
        fat_entries: fat.len() / 8,
        directories: index.count,
        named_files: index.extensions.values().sum(),
        extensions: index.extensions,
        eu_tables,
    })
}

#[cfg(test)]
mod tests;
