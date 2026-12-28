//! Private, opt-in native copy check. No access to an existing slot API.
//! Keep paths, checksums, timestamps and provenance details out of diagnostics.
use serde::Deserialize;
use sha2::{Digest, Sha256};
use sky_saves::{
    ChecksumProfile, ChecksumReport, EEPROM_BYTES, Format, FormatError, RegionChecksum, SaveImage,
    Slot, StoreError,
};
use std::fs::{self, File, Metadata};
use std::io::{self, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Instant, SystemTime};

#[cfg(test)]
#[path = "native-copy/tests.rs"]
mod tests;

const SIZE: usize = EEPROM_BYTES;
const MAX_FILE: usize = 2 * SIZE + 122;
type Result<T> = std::result::Result<T, Refusal>;

#[derive(Debug, PartialEq, Eq)]
enum Refusal {
    Arguments,
    Provenance,
    Context,
    UnsafePath,
    Occupied,
    Length,
    Format(FormatError),
    NonNative(Format),
    SourceChanged,
    ReaderDisagreement,
    Sums(ChecksumReport),
    RecordsDisagree,
    ControlPage,
    Generation,
    RoundTrip,
    Io(io::ErrorKind),
}

impl From<io::Error> for Refusal {
    fn from(error: io::Error) -> Self {
        Self::Io(error.kind())
    }
}

impl From<StoreError> for Refusal {
    fn from(_: StoreError) -> Self {
        Self::Generation
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Origin {
    Player,
    Watermelon,
}

fn provenance(origin: &str, version: &str, method: &str, profile: &str) -> Result<Origin> {
    if profile != "C2SP-0-unmodified" {
        return Err(Refusal::Context);
    }
    if version.len() > 32
        || !version.bytes().any(|b| b.is_ascii_digit())
        || !version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-+".contains(&b))
    {
        return Err(Refusal::Provenance);
    }
    match (origin, method) {
        ("sky-player", "generation") => Ok(Origin::Player),
        ("watermelonds", "github-sav" | "github-srm" | "play-sav" | "play-srm") => {
            Ok(Origin::Watermelon)
        }
        _ => Err(Refusal::Provenance),
    }
}

fn identity(hex: &str) -> Result<[u8; 32]> {
    if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(Refusal::Context);
    }
    let mut result = [0; 32];
    for (i, dst) in result.iter_mut().enumerate() {
        *dst = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).map_err(|_| Refusal::Context)?;
    }
    if result == [0; 32] {
        return Err(Refusal::Context);
    }
    Ok(result)
}

fn regular(meta: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    !meta.is_symlink()
}

fn directory(path: &Path) -> Result<()> {
    let meta = path.symlink_metadata()?;
    if !regular(&meta) || !meta.is_dir() {
        return Err(Refusal::UnsafePath);
    }
    Ok(())
}

// Only descend below the designated private or generated root. Reject parent
// components and Windows streams rather than relying on suffixes or aliases.
fn source_path(root: &Path, path: &Path, origin: Origin) -> Result<PathBuf> {
    let base = match origin {
        Origin::Player => "target",
        Origin::Watermelon => "private",
    };
    let tail = path.strip_prefix(base).map_err(|_| Refusal::UnsafePath)?;
    let mut source = root.join(base);
    for part in tail.components() {
        let std::path::Component::Normal(name) = part else {
            return Err(Refusal::UnsafePath);
        };
        if name.to_string_lossy().contains(':') {
            return Err(Refusal::UnsafePath);
        }
        directory(&source)?;
        source.push(name);
    }
    Ok(source)
}

fn open_input(path: &Path) -> Result<File> {
    let meta = path.symlink_metadata()?;
    if !regular(&meta) || !meta.is_file() {
        return Err(Refusal::UnsafePath);
    }
    let mut options = File::options();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(1); // FILE_SHARE_READ only.
    }
    let file = options.open(path)?;
    if !file.metadata()?.is_file() {
        return Err(Refusal::UnsafePath);
    }
    Ok(file)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    schema: u32,
    profile: String,
    slot: String,
    context_sha256: [u8; 32],
    generation: u64,
    format: Format,
    sha256: String,
}

// Explicit private generation selected by the operator. Read only the
// accompanying declaration. Never lock, open or publish into its parent slot.
fn check_generation(path: &Path, expected: [u8; 32], bytes: &[u8]) -> Result<u64> {
    let mut buf = Vec::new();
    open_input(&path.with_file_name("metadata.json"))?
        .take(2049)
        .read_to_end(&mut buf)?;
    if buf.len() > 2048 {
        return Err(Refusal::Generation);
    }
    let m: Manifest = serde_json::from_slice(&buf).map_err(|_| Refusal::Generation)?;
    if m.context_sha256 != expected {
        return Err(Refusal::Context);
    }
    let mut names = path.iter().rev();
    let generation = format!("g{:020}", m.generation);
    let layout = [
        "save.sav",
        generation.as_str(),
        &m.slot,
        "saves",
        &m.profile,
        "profiles",
    ];
    if m.schema != 1
        || m.generation == 0
        || m.format != Format::Raw
        || !layout
            .iter()
            .all(|s| names.next().and_then(|v| v.to_str()) == Some(*s))
        || m.sha256 != format!("{:x}", Sha256::digest(bytes))
    {
        return Err(Refusal::Generation);
    }
    Ok(m.generation)
}

// Independent arithmetic: accumulate byte lanes in u64, combine only once.
// The longest region has 11670 data words, so the sum fits comfortably.
fn lanes(region: &[u8]) -> RegionChecksum {
    if matches!(region[0], 0 | 255) && region.iter().all(|&b| b == region[0]) {
        return RegionChecksum::Blank;
    }
    let mut totals = [0u64; 4];
    for (i, &byte) in region[4..].iter().enumerate() {
        totals[i % 4] += u64::from(byte);
    }
    let actual = totals[0] + (totals[1] << 8) + (totals[2] << 16) + (totals[3] << 24);
    if region[..4] == (actual as u32).to_le_bytes() {
        RegionChecksum::Matches
    } else {
        RegionChecksum::Differs
    }
}

fn cross_check(
    image: &SaveImage,
    profile: ChecksumProfile,
    second: &[u8],
) -> Result<RegionChecksum> {
    if second.len() != SIZE || image.format() != Format::Raw || image.raw() != second {
        return Err(Refusal::ReaderDisagreement);
    }
    let first = lanes(&second[..46684]);
    let other = lanes(&second[51200..97884]);
    let quicksave = lanes(&second[102400..124928]);
    let report = ChecksumReport::Compared {
        first,
        second: other,
        quicksave,
    };
    if image.compare_checksums(profile) != report {
        return Err(Refusal::ReaderDisagreement);
    }
    use RegionChecksum::{Differs, Matches};
    if first != Matches || other != Matches || quicksave == Differs {
        return Err(Refusal::Sums(report));
    }
    if second[..46684] != second[51200..97884] {
        return Err(Refusal::RecordsDisagree);
    }
    let page = &image.raw()[0x1ea00..0x1eb00];
    let (words, _) = page.as_chunks::<4>();
    let sum = words[1..]
        .iter()
        .copied()
        .map(u32::from_le_bytes)
        .fold(0, u32::wrapping_add);
    if !page.iter().any(|v| *v != 0)
        || u32::from_le_bytes(words[0]) != sum
        || lanes(&second[125440..125696]) != Matches
    {
        return Err(Refusal::ControlPage);
    }
    Ok(quicksave)
}

fn reread(path: &Path, time: SystemTime, expected: &[u8]) -> Result<Vec<u8>> {
    let mut file = open_input(path)?;
    if file.metadata()?.len() != SIZE as u64 || file.metadata()?.modified()? != time {
        return Err(Refusal::SourceChanged);
    }
    let mut bytes = vec![0; SIZE];
    for block in bytes.chunks_mut(4096) {
        file.read_exact(block)?;
    }
    if file.read(&mut [0])? != 0 || file.metadata()?.modified()? != time || bytes != expected {
        return Err(Refusal::SourceChanged);
    }
    Ok(bytes)
}

#[derive(Debug)]
struct Report {
    source_generation: Option<u64>,
    quick: RegionChecksum,
    commit_us: u128,
    export_us: u128,
}

fn round_trip(
    origin: Origin,
    context: [u8; 32],
    source: &Path,
    out: &Path,
    name: &str,
) -> Result<Report> {
    if name.is_empty()
        || name.len() > 48
        || !name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err(Refusal::Arguments);
    }
    directory(out)?;
    let dest = out.join(format!("copy-{name}.sav"));
    match dest.symlink_metadata() {
        Ok(_) => return Err(Refusal::Occupied),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.into()),
    }
    let mut input = open_input(source)?;
    let meta = input.metadata()?;
    let time = meta.modified()?;
    if meta.len() > MAX_FILE as u64 {
        return Err(Refusal::Length);
    }
    let mut bytes = Vec::with_capacity(meta.len() as usize);
    (&mut input)
        .take(MAX_FILE as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 != meta.len() {
        return Err(Refusal::SourceChanged);
    }
    let image = SaveImage::parse(&bytes).map_err(Refusal::Format)?;
    if image.format() != Format::Raw {
        return Err(Refusal::NonNative(image.format()));
    }
    let second = reread(source, time, &bytes)?;
    let generation = match origin {
        Origin::Player => Some(check_generation(source, context, &bytes)?),
        Origin::Watermelon => None,
    };
    let profile = ChecksumProfile::EuropeanBaseRev0 {
        context_sha256: context,
    };
    let quick = cross_check(&image, profile, &second)?;

    let scratch = tempfile::tempdir_in(out)?;
    let open = || Slot::open(scratch.path(), "lab", "roundtrip", context);
    let start = Instant::now();
    let mut slot = open()?;
    if slot.commit(&image)? != 1 {
        return Err(Refusal::Generation);
    }
    let commit_us = start.elapsed().as_micros();
    drop(slot);
    let slot = open()?;
    if slot.history()? != [1] {
        return Err(Refusal::Generation);
    }
    let copy = slot.load(1)?;
    if copy.original() != bytes
        || copy.raw() != second
        || cross_check(&copy, profile, &second)? != quick
    {
        return Err(Refusal::RoundTrip);
    }
    drop(slot);
    scratch.close()?;
    let start = Instant::now();
    let mut temporary = tempfile::NamedTempFile::new_in(out)?;
    temporary.write_all(copy.raw())?;
    temporary.as_file().sync_all()?;
    temporary.rewind()?;
    let mut check = Vec::with_capacity(SIZE);
    (&mut temporary)
        .take(SIZE as u64 + 1)
        .read_to_end(&mut check)?;
    if check != bytes {
        return Err(Refusal::RoundTrip);
    }
    reread(source, time, &check)?;
    let published = temporary
        .persist_noclobber(&dest)
        .map_err(|e| Refusal::from(e.error))?;
    drop(published);
    reread(&dest, dest.metadata()?.modified()?, &bytes)?;
    reread(source, time, &bytes)?;
    if input.metadata()?.modified()? != time {
        return Err(Refusal::SourceChanged);
    }
    Ok(Report {
        source_generation: generation,
        quick,
        commit_us,
        export_us: start.elapsed().as_micros(),
    })
}

fn run() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [kind, version, method, profile, source, name] = args.as_slice() else {
        return Err(Refusal::Arguments);
    };
    fn text(arg: &std::ffi::OsString) -> Result<&str> {
        arg.to_str().ok_or(Refusal::Arguments)
    }
    let origin = provenance(text(kind)?, text(version)?, text(method)?, text(profile)?)?;
    let context = identity(&std::env::var("SKY_COPY_CONTEXT").map_err(|_| Refusal::Context)?)?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    let source = source_path(&root, Path::new(source), origin)?;
    let target = root.join("target");
    directory(&target)?;
    let out = target.join("save-copy-check");
    match fs::create_dir(&out) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e.into()),
    }
    let report = round_trip(origin, context, &source, &out, text(name)?)?;
    println!(
        "origin={origin:?} source_generation={:?} format=raw bytes={SIZE} records=equal sums=ok quick={:?} control=ok history=[1] unchanged=true export_equal=true commit_us={} export_us={}",
        report.source_generation, report.quick, report.commit_us, report.export_us
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("native-copy refused: {reason:?}");
            ExitCode::FAILURE
        }
    }
}
