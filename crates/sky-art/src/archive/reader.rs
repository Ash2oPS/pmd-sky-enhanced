//! ZIP and ZIP64 directory reader for GitHub archives. Only the files the
//! converter needs are indexed. Paths never become filesystem operations.
use super::Source;
use crate::{
    Shared,
    package::{CHUNK, Error, Result},
};
use flate2::bufread::DeflateDecoder;
use std::{
    collections::BTreeMap,
    fs::File,
    io::{BufReader, Read, Seek, SeekFrom, Write},
};

const MAX_INPUT: u64 = 4 << 30;
const MAX_ENTRIES: u64 = 2_000_000;
const MAX_DIRECTORY: u64 = 256 << 20;
const MAX_INDEX: usize = 400_000;
const MAX_PATH: usize = 512;
const DIRECTORY: u32 = 0x02014b50;
const LOCAL: u32 = 0x04034b50;
const END: u32 = 0x06054b50;

fn invalid<T>() -> Result<T> {
    Err(Error::Invalid)
}
fn half(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}
fn word(b: &[u8], at: usize) -> u32 {
    u32::from(half(b, at)) | u32::from(half(b, at + 2)) << 16
}
fn long(b: &[u8], at: usize) -> u64 {
    u64::from(word(b, at)) | u64::from(word(b, at + 4)) << 32
}
fn exact(input: &mut impl Read, b: &mut [u8]) -> Result<()> {
    input.read_exact(b).map_err(|_| Error::Invalid)
}

fn seekable(work: &Shared, mut file: File) -> Result<(File, u64)> {
    let len = file.metadata().map_or(0, |m| m.len());
    if len > MAX_INPUT {
        return invalid();
    }
    let mut prefix = [0; 1];
    let mut copied = 0;
    if len > 0 && file.seek(SeekFrom::Start(0)).is_ok() {
        // Windows named pipes can report their buffered length as a file
        // size and accept Seek(0) without advancing the read cursor.
        exact(&mut file, &mut prefix)?;
        if file.stream_position().ok() == Some(1) {
            return Ok((file, len));
        }
        copied = 1;
    }
    // A provider can give us a pipe. Copy in bounded chunks to a private
    // temporary file only in that case, never to shared storage.
    let mut private = tempfile::tempfile_in(&work.dir)?;
    let mut bytes = vec![0; CHUNK];
    private.write_all(&prefix[..copied])?;
    let mut done = copied as u64;
    loop {
        work.check()?;
        let n = file.read(&mut bytes)?;
        if n == 0 {
            break;
        }
        done += n as u64;
        if done > MAX_INPUT {
            return invalid();
        }
        private.write_all(&bytes[..n])?;
        work.progress(done, MAX_INPUT * 10);
    }
    Ok((private, done))
}

struct Directory {
    start: u64,
    bytes: u64,
    count: u64,
}
impl Directory {
    fn read(file: &mut File, size: u64) -> Result<Self> {
        if size < 22 {
            return invalid();
        }
        let mut tail = vec![0; size.min(65535 + 22) as usize];
        let base = size - tail.len() as u64;
        file.seek(SeekFrom::Start(base))?;
        exact(file, &mut tail)?;
        let at = (0..=tail.len() - 22)
            .rev()
            .find(|&at| {
                word(&tail, at) == END && at + 22 + usize::from(half(&tail, at + 20)) == tail.len()
            })
            .ok_or(Error::Invalid)?;
        let footer = &tail[at..];
        if word(footer, 4) != 0 || half(footer, 8) != half(footer, 10) {
            return invalid();
        }
        let mut end = base + at as u64;
        let mut count = u64::from(half(footer, 10));
        let mut start = u64::from(word(footer, 16));
        let mut bytes = u64::from(word(footer, 12));
        let mut locator = [0; 20];
        if end >= 20 {
            file.seek(SeekFrom::Start(end - 20))?;
            exact(file, &mut locator)?;
        }
        if word(&locator, 0) == 0x07064b50 {
            if word(&locator, 4) != 0 || word(&locator, 16) != 1 {
                return invalid();
            }
            let pos = long(&locator, 8);
            if pos > end.saturating_sub(76) {
                return invalid();
            }
            file.seek(SeekFrom::Start(pos))?;
            let mut large = [0; 56];
            exact(file, &mut large)?;
            if word(&large, 0) != 0x06064b50
                || long(&large, 4) < 44
                || long(&large, 4).checked_add(12 + pos) != Some(end - 20)
                || long(&large, 16) != 0
                || long(&large, 24) != long(&large, 32)
            {
                return invalid();
            }
            end = pos;
            count = long(&large, 32);
            bytes = long(&large, 40);
            start = long(&large, 48);
        }
        if !(1..=MAX_ENTRIES).contains(&count)
            || bytes > MAX_DIRECTORY
            || count * 46 > bytes
            || start.checked_add(bytes) != Some(end)
        {
            return invalid();
        }
        Ok(Self {
            start,
            bytes,
            count,
        })
    }
}

// GitHub may use a ZIP64 central directory due to the number of files,
// even when every individual offset and member length still fits in u32.
fn sizes(header: &[u8], extra: &[u8]) -> Result<(u64, u64, u64)> {
    let mut values = [word(header, 24), word(header, 20), word(header, 42)].map(u64::from);
    let mut fields = extra;
    let mut seen = false;
    while !fields.is_empty() {
        let (tag, rest) = fields.split_first_chunk::<4>().ok_or(Error::Invalid)?;
        let (data, tail) = rest
            .split_at_checked(usize::from(half(tag, 2)))
            .ok_or(Error::Invalid)?;
        fields = tail;
        if half(tag, 0) != 1 {
            continue;
        }
        if seen {
            return invalid();
        }
        seen = true;
        let mut sizes = data;
        for v in &mut values {
            if *v == u64::from(u32::MAX) {
                let (size, more) = sizes.split_first_chunk::<8>().ok_or(Error::Invalid)?;
                *v = long(size, 0);
                sizes = more;
            }
        }
    }
    if !seen && values.contains(&u64::from(u32::MAX)) {
        return invalid();
    }
    Ok((values[0], values[1], values[2]))
}

#[derive(Clone, Copy)]
struct Member {
    flags: u16,
    method: u16,
    crc: u32,
    compressed: u64,
    size: u64,
    local: u64,
}

fn path(bytes: &[u8]) -> Result<&str> {
    let s = std::str::from_utf8(bytes).map_err(|_| Error::Invalid)?;
    let plain = s.strip_suffix('/').unwrap_or(s);
    if s.contains(['\\', ':'])
        || s.chars().any(char::is_control)
        || plain.split('/').any(|p| matches!(p, "" | "." | ".."))
    {
        return invalid();
    }
    Ok(s)
}

fn key(name: &str) -> Option<(&str, &str)> {
    let supported = |n: &str| {
        matches!(n, "tracker.json" | "credit_names.txt")
            || n.starts_with("sprite/")
            || n.starts_with("portrait/")
    };
    if supported(name) {
        return Some(("", name));
    }
    let (parent, inner) = name.split_once('/')?;
    supported(inner).then_some((parent, inner))
}

pub(super) struct Zip<'a> {
    input: BufReader<File>,
    work: &'a Shared,
    directory: u64,
    prefix: String,
    index: BTreeMap<String, Member>,
    budget: u64,
    damaged: bool,
}

impl<'a> Zip<'a> {
    pub(super) fn open(work: &'a Shared, file: File) -> Result<Self> {
        let (mut file, len) = seekable(work, file)?;
        let directory = Directory::read(&mut file, len)?;
        let mut valid = [false; 1026];
        for i in 1..600 {
            if let Some(form) = work.forms.resolve(i)
                && let Some(flag) = valid.get_mut(usize::from(form.0))
            {
                *flag = true;
            }
        }
        let mut input = BufReader::with_capacity(CHUNK * 2, file);
        input.seek(SeekFrom::Start(directory.start))?;
        let mut prefix = None;
        let mut index = BTreeMap::new();
        let mut head = [0; 46];
        let mut name = [0; MAX_PATH];
        let mut extra = [0; 4096];
        let mut processed = 0;
        let mut retained_names = 0usize;
        for n in 0..directory.count {
            if n % 1024 == 0 {
                work.check()?;
                work.lock().ui.percent = (10 + 8 * n / directory.count) as u8;
            }
            exact(&mut input, &mut head)?;
            let flags = half(&head, 8);
            let method = half(&head, 10);
            let attr = word(&head, 38);
            let kind = (attr >> 16) & 0xf000;
            if word(&head, 0) != DIRECTORY
                || flags & !0x80e != 0
                || !matches!(method, 0 | 8)
                || !matches!(kind, 0 | 0x4000 | 0x8000)
                || half(&head, 34) != 0
            {
                return invalid();
            }
            let nl = usize::from(half(&head, 28));
            let el = usize::from(half(&head, 30));
            let cl = usize::from(half(&head, 32));
            processed += (46 + nl + el + cl) as u64;
            if processed > directory.bytes || nl > MAX_PATH || el > extra.len() {
                return invalid();
            }
            exact(&mut input, &mut name[..nl])?;
            exact(&mut input, &mut extra[..el])?;
            if cl != 0 {
                input.seek_relative(cl as i64)?;
            }
            let name = path(&name[..nl])?;
            let (size, compressed, local) = sizes(&head, &extra[..el])?;
            if local >= directory.start
                || compressed > directory.start - local
                || (method == 0 && size != compressed)
            {
                return invalid();
            }
            if name.ends_with('/') {
                continue;
            }
            let Some((parent, relative)) = key(name) else {
                continue;
            };
            if let Some((section, suffix)) = relative.split_once('/') {
                let Some((species, rest)) = suffix.split_once('/') else {
                    continue;
                };
                if species.len() != 4 || !species.bytes().all(|c| c.is_ascii_digit()) {
                    continue;
                }
                let Ok(number) = species.parse::<usize>() else {
                    continue;
                };
                if !valid.get(number).copied().unwrap_or(false) {
                    continue;
                }
                // The only third-level form in the game is shiny Celebi.
                if let Some((sub, leaf)) = rest.split_once('/') {
                    if sub == "0000" && !(number == 251 && leaf.starts_with("0001/")) {
                        continue;
                    }
                    if leaf.contains('/') && !(number == 251 && rest.starts_with("0000/0001/")) {
                        continue;
                    }
                }
                if !matches!(section, "sprite" | "portrait") {
                    continue;
                }
            }
            if prefix.get_or_insert_with(|| parent.to_owned()) != parent {
                return invalid();
            }
            let member = Member {
                flags,
                method,
                crc: word(&head, 16),
                compressed,
                size,
                local,
            };
            retained_names += relative.len();
            if index.len() >= MAX_INDEX
                || retained_names > 48 << 20
                || index.insert(relative.to_owned(), member).is_some()
            {
                return invalid();
            }
        }
        if processed != directory.bytes || !index.contains_key("tracker.json") {
            return invalid();
        }
        let mut prefix = prefix.unwrap_or_default();
        if !prefix.is_empty() {
            prefix.push('/')
        }
        work.lock().ui.percent = 18;
        Ok(Self {
            input,
            work,
            directory: directory.start,
            prefix,
            index,
            budget: 4 << 30,
            damaged: false,
        })
    }
}

impl Source for Zip<'_> {
    fn check(&self) -> Result<()> {
        self.work.check()
    }
    fn has(&self, path: &str) -> bool {
        self.index.contains_key(path)
    }
    fn names(&self, dir: &str) -> Vec<&str> {
        let prefix = format!("{dir}/");
        self.index
            .range(prefix.clone()..)
            .map(|(key, _)| key.as_str())
            .take_while(|key| key.starts_with(&prefix))
            .filter_map(|key| key.strip_prefix(&prefix).filter(|s| !s.contains('/')))
            .collect()
    }
    fn damaged(&self) -> bool {
        self.damaged
    }

    fn read(&mut self, path: &str, limit: usize) -> Result<Vec<u8>> {
        let result = self.read_member(path, limit);
        self.damaged |= result.is_err();
        result
    }
}
impl Zip<'_> {
    fn read_member(&mut self, path: &str, limit: usize) -> Result<Vec<u8>> {
        self.check()?;
        let entry = *self.index.get(path).ok_or(Error::Invalid)?;
        if entry.size > limit as u64 || entry.compressed > limit as u64 + CHUNK as u64 {
            return invalid();
        }
        self.budget = self.budget.checked_sub(entry.size).ok_or(Error::Invalid)?;
        let r = &mut self.input;
        // Neighbouring small PNGs frequently share one buffer. A full
        // seek per image would discard it and reread the same 128 KiB.
        let position = r.stream_position()?;
        r.seek_relative(entry.local as i64 - position as i64)?;
        let mut h = [0; 30];
        exact(r, &mut h)?;
        let nl = usize::from(half(&h, 26));
        let el = u64::from(half(&h, 28));
        if word(&h, 0) != LOCAL
            || half(&h, 6) != entry.flags
            || half(&h, 8) != entry.method
            || nl != self.prefix.len() + path.len()
            || nl > MAX_PATH
            || entry.local + 30 + nl as u64 + el + entry.compressed > self.directory
            || (entry.flags & 8 == 0
                && (word(&h, 14) != entry.crc
                    || !matches_size(word(&h, 18), entry.compressed)
                    || !matches_size(word(&h, 22), entry.size)))
        {
            return invalid();
        }
        let mut raw = [0; MAX_PATH];
        exact(r, &mut raw[..nl])?;
        if !raw[..nl].starts_with(self.prefix.as_bytes())
            || raw[self.prefix.len()..nl] != *path.as_bytes()
        {
            return invalid();
        }
        r.seek_relative(el as i64)?;
        let mut output = Vec::new();
        output
            .try_reserve_exact(entry.size as usize)
            .map_err(|_| Error::Storage)?;
        output.resize(entry.size as usize, 0);
        let mut read = |input: &mut dyn Read| -> Result<()> {
            for block in output.chunks_mut(CHUNK) {
                self.work.check()?;
                input.read_exact(block).map_err(|_| Error::Invalid)?;
            }
            if input.read(&mut [0]).map_err(|_| Error::Invalid)? != 0 {
                return invalid();
            }
            Ok(())
        };
        let mut data = r.take(entry.compressed);
        if entry.method == 8 {
            let mut decoder = DeflateDecoder::new(&mut data);
            read(&mut decoder)?;
            if decoder.total_in() != entry.compressed {
                return invalid();
            }
        } else {
            read(&mut data)?;
        }
        if crc32fast::hash(&output) != entry.crc {
            return invalid();
        }
        Ok(output)
    }
}
fn matches_size(stored: u32, actual: u64) -> bool {
    stored == u32::MAX || u64::from(stored) == actual
}
