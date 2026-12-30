//! SKYPACK1 is a fixed table followed by four contiguous byte streams.
//! No path, archive extractor, executable or compression method comes from it.
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::Path;

pub(crate) const MAGIC: &[u8; 8] = b"SKYPACK1";
pub(crate) const HEADER: usize = MAGIC.len() + 4 * (4 + 32);
pub(crate) const CHUNK: usize = 64 * 1024;
pub(crate) const NAMES: [&str; 4] = [
    "faces.sky",
    "faces.sky.credits.txt",
    "motions.sky",
    "motions.sky.credits.txt",
];
pub(crate) const LIMITS: [u32; 4] = [12 + 20_000 * 6408, 16 << 20, 128 << 20, 64 << 20];

// Full source archives contain up to forty expressions per form. Locally
// converted motion sheets may exceed the smaller network pack budget.
pub(crate) const LOCAL_FACES: usize = 552 * 40;
pub(crate) const LOCAL_MOTIONS: usize = 512 << 20;
pub(crate) const LOCAL_LIMITS: [u32; 4] = [
    12 + LOCAL_FACES as u32 * 6408,
    LIMITS[1],
    LOCAL_MOTIONS as u32,
    LIMITS[3],
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Invalid,
    Storage,
    Cancelled,
    Offline,
    Stopped,
}

impl From<io::Error> for Error {
    fn from(_: io::Error) -> Self {
        Self::Storage
    }
}
pub(crate) type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Copy)]
pub(crate) struct Manifest(pub [u8; HEADER]);

impl Manifest {
    pub fn parse(b: [u8; HEADER]) -> Result<Self> {
        Self::bounded(b, &LIMITS)
    }
    pub fn local(b: [u8; HEADER]) -> Result<Self> {
        Self::bounded(b, &LOCAL_LIMITS)
    }
    fn bounded(b: [u8; HEADER], limits: &[u32; 4]) -> Result<Self> {
        let header = Self(b);
        if !b.starts_with(MAGIC)
            || (header.size(0) == 0 && header.size(2) == 0)
            || (header.size(0) == 0) != (header.size(1) == 0)
            || (header.size(2) == 0) != (header.size(3) == 0)
        {
            return Err(Error::Invalid);
        }
        for (i, &max) in limits.iter().enumerate() {
            let n = header.size(i);
            if n > max
                || (n == 0 && header.digest(i) != [0; 32])
                || (n != 0 && n < if i.is_multiple_of(2) { 13 } else { 8 })
            {
                return Err(Error::Invalid);
            }
        }
        Ok(header)
    }
    pub fn size(&self, i: usize) -> u32 {
        let j = 8 + i * 36;
        u32::from_le_bytes([self.0[j], self.0[j + 1], self.0[j + 2], self.0[j + 3]])
    }
    fn digest(&self, i: usize) -> &[u8] {
        let j = 12 + i * 36;
        &self.0[j..j + 32]
    }
    pub fn total(&self) -> u64 {
        HEADER as u64 + (0..4).map(|i| u64::from(self.size(i))).sum::<u64>()
    }
    pub fn id(&self) -> String {
        format!("{:x}", Sha256::digest(self.0))
    }

    fn checked_part(
        &self,
        i: usize,
        input: &mut File,
        out: &mut impl Write,
        check: &dyn Fn() -> Result<()>,
    ) -> Result<()> {
        let mut part = input.take(self.size(i).into());
        let actual = copy(&mut part, out, check)?;
        if part.limit() != 0 || self.digest(i) != actual {
            return Err(Error::Invalid);
        }
        Ok(())
    }

    /// A duplicate manifest does not prove that the *incoming* bytes are
    /// intact. Reusing an installed directory still checks the selected file.
    pub fn check_duplicate(&self, input: &mut File, check: &dyn Fn() -> Result<()>) -> Result<()> {
        for i in 0..4 {
            if self.size(i) != 0 {
                self.checked_part(i, input, &mut io::sink(), check)?;
            }
        }
        Ok(())
    }

    /// The caller creates a private directory on the destination volume.
    pub fn extract(
        &self,
        input: &mut File,
        root: &Path,
        check: &dyn Fn() -> Result<()>,
    ) -> Result<()> {
        let dir = root.join("art");
        fs::create_dir(&dir)?;
        for (i, name) in NAMES.iter().enumerate() {
            if self.size(i) == 0 {
                continue;
            }
            let mut out = File::create_new(dir.join(name))?;
            self.checked_part(i, input, &mut out, check)?;
            out.sync_all()?;
        }
        let mut file = File::create_new(root.join("manifest"))?;
        file.write_all(&self.0)?;
        file.sync_all()?;
        Ok(())
    }

    /// Revalidate the installed generation on cold launch. A file added to an
    /// absent category (or a laboratory team mapping) cannot opt itself in.
    pub fn verify(&self, root: &Path) -> Result<()> {
        let dir = root.join("art");
        if !dir.symlink_metadata()?.is_dir() || dir.join("team.tsv").try_exists()? {
            return Err(Error::Invalid);
        }
        for (i, name) in NAMES.iter().enumerate() {
            let path = dir.join(name);
            if self.size(i) == 0 {
                if path.try_exists()? {
                    return Err(Error::Invalid);
                }
                continue;
            }
            let meta = path.symlink_metadata()?;
            if !meta.is_file()
                || meta.len() != u64::from(self.size(i))
                || copy(
                    &mut File::open(path)?.take(meta.len() + 1),
                    &mut io::sink(),
                    &|| Ok(()),
                )? != self.digest(i)
            {
                return Err(Error::Invalid);
            }
        }
        Ok(())
    }
}

fn copy(
    src: &mut impl Read,
    dst: &mut impl Write,
    check: &dyn Fn() -> Result<()>,
) -> Result<[u8; 32]> {
    let mut buffer = vec![0; CHUNK];
    let mut hash = Sha256::new();
    loop {
        check()?;
        let n = src.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
        dst.write_all(&buffer[..n])?;
    }
    Ok(hash.finalize().into())
}

/// Build a portable pack from the two offline converters. At least one pair
/// (data + credits) is required. Never overwrite an existing destination.
pub fn write_pack(art: &Path, destination: &Path) -> Result<()> {
    let manifest = Manifest::parse(describe(art, &LIMITS, &|| Ok(()))?)?;
    write(art, destination, manifest)
}

pub(crate) fn describe(
    art: &Path,
    limits: &[u32; 4],
    check: &dyn Fn() -> Result<()>,
) -> Result<[u8; HEADER]> {
    if !art.symlink_metadata()?.is_dir() || art.join("team.tsv").try_exists()? {
        return Err(Error::Invalid);
    }
    let mut bytes = [0; HEADER];
    bytes[..8].copy_from_slice(MAGIC);
    for (i, name) in NAMES.iter().enumerate() {
        let path = art.join(name);
        let meta = match path.symlink_metadata() {
            Ok(m) => m,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e.into()),
        };
        if !meta.is_file() || meta.len() > u64::from(limits[i]) || meta.len() < 8 {
            return Err(Error::Invalid);
        }
        let expected = if i < 2 { b"SKYFACE1" } else { b"SKYMOTN1" };
        let mut prefix = [0; 8];
        File::open(&path)?.read_exact(&mut prefix)?;
        if &prefix != expected {
            return Err(Error::Invalid);
        }
        let digest = copy(
            &mut File::open(path)?.take(meta.len() + 1),
            &mut io::sink(),
            check,
        )?;
        let j = 8 + i * 36;
        bytes[j..j + 4].copy_from_slice(&(meta.len() as u32).to_le_bytes());
        bytes[j + 4..j + 36].copy_from_slice(&digest);
    }
    Ok(bytes)
}

fn write(art: &Path, destination: &Path, manifest: Manifest) -> Result<()> {
    let bytes = manifest.0;
    let mut out = File::create_new(destination)?;
    let result = (|| {
        out.write_all(&bytes)?;
        for (i, name) in NAMES.iter().enumerate() {
            if manifest.size(i) == 0 {
                continue;
            }
            let mut input = File::open(art.join(name))?.take(u64::from(manifest.size(i)) + 1);
            if copy(&mut input, &mut out, &|| Ok(()))? != manifest.digest(i) || input.limit() != 1 {
                return Err(Error::Invalid);
            }
        }
        out.sync_all()?;
        Ok(())
    })();
    drop(out);
    if result.is_err() {
        let _ = fs::remove_file(destination);
    }
    result
}
