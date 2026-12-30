//! Only fixed names and locally computed content IDs are used below visuals/.
//! Current and preferences are independent commits, never part of a game slot.
use crate::network::Address;
use crate::package::{Error, HEADER, LIMITS, Manifest, NAMES, Result};
use crate::render::{Bundle, Forms};
use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

pub struct Installed {
    pub id: String,
    pub address: Option<Address>,
    pub bundle: Bundle,
    pub credits: Credits,
    pub activation: Option<(u8, bool)>,
    pub partial: bool,
}

impl Installed {
    pub fn legacy(&self) -> bool {
        self.id.is_empty()
    }
}

#[derive(Default)]
pub struct Credits {
    text: String,
    starts: Vec<u32>,
}

impl Credits {
    pub fn len(&self) -> usize {
        self.starts.len()
    }
    pub fn line(&self, i: usize) -> Option<String> {
        let start = *self.starts.get(i)? as usize;
        let end = self
            .starts
            .get(i + 1)
            .map_or(self.text.len(), |&n| n as usize);
        Some(self.text[start..end].to_owned())
    }
    fn push(&mut self, line: &str) {
        for (len, c) in line.trim().chars().enumerate() {
            if len.is_multiple_of(31) {
                self.starts.push(self.text.len() as u32);
            }
            self.text.push(if c.is_control() { ' ' } else { c });
        }
    }

    // Keep source reports intact on disk. In the pause sheet show the names
    // of the artists rather than local paths, contact columns or file lists.
    fn authors(&mut self, raw: &str) -> Result<()> {
        let mut names = BTreeSet::new();
        let mut anonymous = 0;
        if let Some((_, tail)) = raw.rsplit_once("\nArtist index v1\n")
            && let Some(index) = tail.strip_suffix("End artist index\n")
        {
            for entry in index.lines() {
                if let Some(name) = entry.strip_prefix("Artist\t") {
                    collect(&mut names, name)?;
                } else if let Some(count) = entry.strip_prefix("Unnamed\t") {
                    anonymous = count.parse::<u32>().map_err(|_| Error::Invalid)?;
                } else {
                    return Err(Error::Invalid);
                }
            }
        } else if raw.contains("\nOriginal credits.txt (") {
            // Legacy converter records delimit the original UTF-8 by byte
            // count. A source text cannot turn a path into another record.
            let mut rest = raw;
            while let Some((_, section)) = rest.split_once("\nOriginal credits.txt (") {
                let (size, after) = section.split_once(" bytes)\n").ok_or(Error::Invalid)?;
                let size = size.parse::<usize>().map_err(|_| Error::Invalid)?;
                let (part, next) = after.split_at_checked(size).ok_or(Error::Invalid)?;
                for line in part.lines() {
                    let mut fields = line.split('\t');
                    let first = fields.next().unwrap_or("");
                    let second = fields.next();
                    match fields.next() {
                        Some("CUR") => collect(&mut names, second.unwrap_or(""))?,
                        None => collect(&mut names, first)?,
                        _ => {}
                    }
                }
                rest = next;
            }
        } else {
            for line in raw.lines().skip(1) {
                collect(&mut names, line.split('\t').next().unwrap_or(""))?;
            }
        }
        if names.is_empty() && anonymous == 0 {
            self.push("Nom indisponible");
        }
        for name in names {
            self.push(name);
        }
        if anonymous != 0 {
            self.push(&format!("Sans nom publié ({anonymous})"));
        }
        Ok(())
    }

    fn read(path: &Path, strict: bool) -> Result<Self> {
        let mut book = Self::default();
        for (i, title) in [(1, "Portraits"), (3, "Sprites")] {
            let item = path.join("art").join(NAMES[i]);
            if !item.try_exists()? {
                continue;
            }
            let raw = read_small(&item, LIMITS[i] as usize)?;
            let raw = std::str::from_utf8(&raw).map_err(|_| Error::Invalid)?;
            if strict
                && (!raw.starts_with(if i == 1 { "SKYFACE1" } else { "SKYMOTN1" })
                    || raw.contains('\0'))
            {
                return Err(Error::Invalid);
            }
            book.push(title);
            book.push(if raw.contains("CC BY-NC 4.0") {
                "SpriteCollab - CC BY-NC 4.0"
            } else {
                "Crédits des artistes"
            });
            book.authors(raw)?;
        }
        Ok(book)
    }
}

fn collect<'a>(names: &mut BTreeSet<&'a str>, value: &'a str) -> Result<()> {
    let name = value.trim().trim_start_matches('\u{feff}');
    if name.is_empty()
        || name.len() > 1024
        || name.contains(['@', '/', '\\', '<', '>'])
        || name
            .chars()
            .any(|c| c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
        || name.bytes().all(|c| c.is_ascii_digit())
    {
        return Ok(());
    }
    names.insert(name);
    if names.len() > 20_000 {
        return Err(Error::Invalid);
    }
    Ok(())
}

pub fn read_small(path: &Path, limit: usize) -> Result<Vec<u8>> {
    let meta = path.symlink_metadata()?;
    if !meta.is_file() || meta.len() > limit as u64 {
        return Err(Error::Invalid);
    }
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(meta.len() as usize)
        .map_err(|_| Error::Storage)?;
    File::open(path)?
        .take(meta.len() + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 != meta.len() {
        return Err(Error::Invalid);
    }
    Ok(bytes)
}

fn directory(path: &Path) -> Result<bool> {
    match path.symlink_metadata() {
        Ok(meta) if meta.is_dir() => Ok(true),
        Ok(_) => Err(Error::Storage),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}

pub fn writer(dir: &Path, name: &str) -> Result<File> {
    if !directory(dir)? {
        fs::create_dir(dir)?;
    }
    let path = dir.join(name);
    if path.try_exists()? && !path.symlink_metadata()?.is_file() {
        return Err(Error::Storage);
    }
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path)?;
    file.try_lock().map_err(|_| Error::Storage)?;
    Ok(file)
}

pub fn atomic(dir: &Path, name: &str, bytes: &[u8]) -> Result<()> {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let id = SEQ.fetch_add(1, Ordering::Relaxed);
    let path = dir.join(format!(".{name}-{}-{id}", std::process::id()));
    let mut out = File::create_new(&path)?;
    let result = (|| {
        out.write_all(bytes)?;
        out.sync_all()?;
        drop(out);
        fs::rename(&path, dir.join(name))?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(path);
    }
    result
}

pub fn choices(dir: &Path, legacy: bool) -> (u8, bool) {
    match read_small(&dir.join("options"), 2).as_deref() {
        Ok([mode @ 0..=2, s @ 0..=1]) => (*mode, *s == 1),
        Err(_) if legacy && !dir.join("options").exists() => (2, true),
        _ => (0, false),
    }
}
pub fn save_choices(dir: &Path, faces: u8, sprites: bool) -> Result<()> {
    let _guard = writer(dir, "choices.lock")?;
    if let Some(active) = recorded(dir)?
        && active.activation.is_some()
    {
        return record_zip(dir, &active.id, faces, sprites);
    }
    atomic(dir, "options", &[faces, u8::from(sprites)])
}

pub fn pending(dir: &Path) -> Option<(Address, u8)> {
    if !directory(dir).ok()? {
        return None;
    }
    let bytes = read_small(&dir.join("pending"), 2048).ok()?;
    let address = Address::parse(&bytes).ok()?;
    let path = dir.join("incoming.part");
    let meta = path.symlink_metadata().ok()?;
    if !meta.is_file() {
        return None;
    }
    let mut b = [0; HEADER];
    File::open(path).ok()?.read_exact(&mut b).ok()?;
    let total = Manifest::parse(b).ok()?.total();
    (meta.len() <= total).then(|| (address, (meta.len() * 100 / total).min(99) as u8))
}

struct Current {
    id: String,
    address: Option<Address>,
    activation: Option<(u8, bool)>,
}

// The marker and both initial settings commit in the very same rename.
// A failed import cannot enable a different pack or reset its options.
fn record_zip(dir: &Path, id: &str, faces: u8, sprites: bool) -> Result<()> {
    atomic(
        dir,
        "current",
        format!("{id}\nzip:{faces}{}", u8::from(sprites)).as_bytes(),
    )
}

fn recorded(dir: &Path) -> Result<Option<Current>> {
    let path = dir.join("current");
    if !path.try_exists()? {
        return Ok(None);
    }
    let raw = read_small(&path, 2200)?;
    let (id, source) = std::str::from_utf8(&raw)
        .ok()
        .and_then(|s| s.split_once('\n'))
        .ok_or(Error::Invalid)?;
    if !matches!(id.len(), 64 | 66)
        || !id
            .bytes()
            .all(|c| c.is_ascii_digit() || matches!(c, b'a'..=b'f'))
    {
        return Err(Error::Invalid);
    }
    let (address, activation) = match source.as_bytes() {
        b"" => (None, None),
        [
            b'z',
            b'i',
            b'p',
            b':',
            mode @ b'0'..=b'2',
            sprites @ b'0'..=b'1',
        ] => (None, Some((mode - b'0', *sprites == b'1'))),
        raw => (Some(Address::parse(raw)?), None),
    };
    Ok(Some(Current {
        id: id.to_owned(),
        address,
        activation,
    }))
}

/// Only inspect metadata here. Reading and hashing a large installation can
/// otherwise hold up the handoff from the slot selector for several frames.
pub fn needs_worker(root: &Path, dir: &Path) -> bool {
    let path = match directory(dir) {
        Ok(true) => match recorded(dir) {
            Ok(Some(active)) => dir.join(active.id),
            Ok(None) => root.to_owned(),
            Err(_) => return false,
        },
        Ok(false) => root.to_owned(),
        Err(_) => return false,
    };
    let art = path.join("art");
    if directory(&path) != Ok(true) || directory(&art) != Ok(true) {
        return false;
    }
    let mut total = 0u64;
    for name in NAMES {
        if let Ok(meta) = art.join(name).symlink_metadata() {
            total = total.saturating_add(meta.len());
        }
    }
    total > 1024 * 1024
}

fn load(
    generation: &Path,
    id: String,
    address: Option<Address>,
    forms: &Forms,
) -> Result<Installed> {
    let credits = Credits::read(generation, true)?;
    let bundle = Bundle::open(generation, forms).ok_or(Error::Invalid)?;
    Ok(Installed {
        id,
        address,
        bundle,
        credits,
        activation: None,
        partial: false,
    })
}
pub fn open(root: &Path, dir: &Path, forms: &Forms) -> Result<Option<Installed>> {
    if directory(dir)?
        && let Some(Current {
            id,
            address,
            activation,
        }) = recorded(dir)?
    {
        let generation = dir.join(&id);
        if !directory(&generation)? {
            return Err(Error::Invalid);
        }
        let raw = read_small(&generation.join("manifest"), HEADER)?;
        let bytes = raw.try_into().map_err(|_| Error::Invalid)?;
        let header = if activation.is_some() {
            Manifest::local(bytes)?
        } else {
            Manifest::parse(bytes)?
        };
        if !id.starts_with(&header.id()) {
            return Err(Error::Invalid);
        }
        header.verify(&generation)?;
        let mut pack = load(&generation, id, address, forms)?;
        pack.activation = activation;
        return Ok(Some(pack));
    }
    // Preserve the explicit, pre-existing offline installation (including
    // lab team selection). Managed downloads can never contain team.tsv.
    Ok(Bundle::open(root, forms).map(|bundle| Installed {
        id: String::new(),
        address: None,
        bundle,
        credits: Credits::read(root, false).unwrap_or_default(),
        activation: None,
        partial: false,
    }))
}

pub fn record(dir: &Path, id: &str, address: Option<&Address>) -> Result<()> {
    let _guard = writer(dir, "choices.lock")?;
    if let Ok(Some(active)) = recorded(dir)
        && let Some((faces, sprites)) = active.activation
    {
        atomic(dir, "options", &[faces, u8::from(sprites)])?;
    }
    let url = address.map_or("", Address::as_str);
    atomic(dir, "current", format!("{id}\n{url}").as_bytes())
}

fn destination(dir: &Path, header: &Manifest) -> Result<(String, bool)> {
    let base = header.id();
    // Reinstalling a known-good pack can repair damaged private storage.
    // Never overwrite or remove a previous generation, even a damaged one.
    for suffix in 0..=255 {
        let id = if suffix == 0 {
            base.clone()
        } else {
            format!("{base}{suffix:02x}")
        };
        let dest = dir.join(&id);
        if !directory(&dest)? {
            return Ok((id, false));
        }
        if read_small(&dest.join("manifest"), HEADER).is_ok_and(|saved| saved == header.0)
            && header.verify(&dest).is_ok()
        {
            return Ok((id, true));
        }
    }
    Err(Error::Storage)
}

pub fn publish(
    dir: &Path,
    header: &Manifest,
    input: &mut File,
    forms: &Forms,
    address: Option<Address>,
    check: &dyn Fn() -> Result<()>,
) -> Result<Installed> {
    let (id, existing) = destination(dir, header)?;
    let dest = dir.join(&id);
    let pack = if existing {
        header.check_duplicate(input, check)?;
        load(&dest, id.clone(), address, forms)?
    } else {
        let stage = dir.join(format!(".prepare-{}-{}", std::process::id(), &id[..16]));
        fs::create_dir(&stage)?;
        let result = (|| {
            header.extract(input, &stage, check)?;
            let pack = load(&stage, id.clone(), address, forms)?;
            check()?;
            fs::rename(&stage, &dest)?;
            Ok::<_, Error>(pack)
        })();
        if result.is_err() && directory(&stage) == Ok(true) {
            let path = stage.join("art");
            if directory(&path) == Ok(true) {
                for name in NAMES {
                    let _ = fs::remove_file(path.join(name));
                }
                let _ = fs::remove_dir(path);
            }
            let _ = fs::remove_file(stage.join("manifest"));
            let _ = fs::remove_dir(&stage);
        }
        result?
    };
    check()?;
    record(dir, &id, pack.address.as_ref())?;
    Ok(pack)
}

/// A local archive already produced the same four fixed streams as a pack.
/// Verify them in place, avoiding a second unpacked copy on the device.
pub(super) fn publish_zip(
    work: &crate::Shared,
    stage: &Path,
    header: &Manifest,
) -> Result<Installed> {
    let dir = &work.dir;
    let (id, existing) = destination(dir, header)?;
    let dest = dir.join(&id);
    let at = if existing { dest.as_path() } else { stage };
    if !existing {
        let mut file = File::create_new(stage.join("manifest"))?;
        file.write_all(&header.0)?;
        file.sync_all()?;
    }
    work.check()?;
    work.lock().ui.percent = 96;
    let mut pack = load(at, id.clone(), None, &work.forms)?;
    let faces = if pack.bundle.has_faces() { 2 } else { 0 };
    let sprites = pack.bundle.has_motions();
    let _guard = writer(dir, "choices.lock")?;
    work.check()?;
    if !existing {
        fs::rename(stage, &dest)?;
    }
    work.lock().ui.percent = 99;
    work.check()?;
    record_zip(dir, &id, faces, sprites)?;
    pack.activation = Some((faces, sprites));
    Ok(pack)
}
