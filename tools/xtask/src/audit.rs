//! Local publication checks. Scan staged blobs separately from the worktree.
//! Required pages and Markdown links describe the working set, including untracked
//! non-ignored sources. Never follow link targets on disk or inspect Git history.
//! Diagnostics use fixed page names or one-based Git record positions. Never print
//! an arbitrary filename, destination, source line, object ID or child diagnostic.
mod markdown;
mod privacy;
#[cfg(test)]
mod tests;

use crate::Result;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const LIMIT: usize = 8 * 1024 * 1024;
const REQUIRED: &[(&str, &str)] = &[
    ("", "README AGENTS ROADMAP TODO CHANGELOG"),
    (
        "docs/",
        "PROJECT_VISION REQUIREMENTS NON_GOALS PROJECT_STATUS DEVELOPMENT BUILD TESTING ARCHITECTURE TECHNICAL_DECISIONS PERFORMANCE KNOWN_LIMITATIONS RISKS GLOSSARY",
    ),
    (
        "docs/research/",
        "ECOSYSTEM REFERENCES RUST_FEASIBILITY RUST_TOOLCHAIN RECOMPILATION DECOMPILATION ANDROID AYN_THOR RENDERING EXISTING_PROJECTS SKYTEMPLE MOD_COMPATIBILITY SAVE_FORMATS FAST_FORWARD OPTIMIZATION DEPENDENCIES LICENSES",
    ),
    (
        "docs/architecture/",
        "OVERVIEW GAME_EXECUTION SIMULATION TIME_MANAGEMENT MEMORY FFI RESOURCES VIRTUAL_FILESYSTEM RENDERER AUDIO INPUT UI DISPLAYS SAVES SAVE_SLOTS MODS ACHIEVEMENTS REPLAYS CONFIGURATION FEATURE_FLAGS PLATFORM THREADING",
    ),
    (
        "docs/features/",
        "VISUAL_ENHANCEMENTS QUALITY_OF_LIFE FAST_FORWARD INVENTORY INTERACTIVE_MAP ACHIEVEMENTS MODDING PROFILES",
    ),
    (
        "docs/performance/",
        "BUDGETS BENCHMARKS PROFILING REGRESSIONS",
    ),
    (
        "docs/planning/",
        "MILESTONES BACKLOG DEPENDENCIES ACCEPTANCE_CRITERIA",
    ),
];

fn required() -> BTreeSet<String> {
    REQUIRED
        .iter()
        .flat_map(|(dir, names)| {
            names
                .split_whitespace()
                .map(move |name| format!("{dir}{name}.md"))
        })
        .collect()
}

#[derive(Default)]
struct Report {
    failures: usize,
    details: Vec<String>,
}

impl Report {
    fn issue(&mut self, label: &str, reason: &str) {
        self.failures += 1;
        if self.details.len() < 60 {
            self.details.push(format!("{label} - {reason}"));
        }
    }

    fn content<'a>(&mut self, label: &str, bytes: &'a [u8]) -> Option<&'a str> {
        let issue = match privacy::inspect(bytes) {
            Ok(text) => return Some(text),
            Err(issue) => issue,
        };
        self.issue(label, &issue);
        None
    }
}

fn git() -> Command {
    let mut command = Command::new("git");
    command
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_NO_LAZY_FETCH", "1")
        .env("GIT_NO_REPLACE_OBJECTS", "1")
        .stderr(Stdio::null());
    command
}

fn listing(flags: &[&str]) -> Result<Vec<u8>> {
    let out = git()
        .args(["ls-files", "-z"])
        .args(flags)
        .output()
        .map_err(|_| "Cannot run git ls-files")?;
    if !out.status.success() || (!out.stdout.is_empty() && !out.stdout.ends_with(&[0])) {
        return Err("Cannot enumerate complete Git records".into());
    }
    Ok(out.stdout)
}

fn record(data: &[u8], tracked: bool) -> Option<(&str, Option<&str>)> {
    let data = std::str::from_utf8(data).ok()?;
    if !tracked {
        return Some((data, None));
    }
    let (meta, path) = data.split_once('\t')?;
    let mut fields = meta.split(' ');
    let mode = fields.next()?;
    let oid = fields.next()?;
    if !matches!(mode, "100644" | "100755")
        || !matches!(oid.len(), 40 | 64)
        || !oid.bytes().all(|b| b.is_ascii_hexdigit())
        || fields.next() != Some("0")
        || fields.next().is_some()
    {
        return None;
    }
    Some((path, Some(oid)))
}

// Check object size first. Only object IDs obtained from regular stage-zero
// records enter this protocol. No path, revision expression or filter is used.
fn blob(input: &mut impl Write, output: &mut impl BufRead, oid: &str) -> Result<Vec<u8>> {
    let mut size = 0;
    for command in ["info", "contents"] {
        writeln!(input, "{command} {oid}")?;
        input.flush()?;
        let mut line = String::new();
        output.read_line(&mut line)?;
        let mut fields = line.split_whitespace();
        if fields.next() != Some(oid) || fields.next() != Some("blob") {
            return Err("Missing staged blob".into());
        }
        let length: usize = fields.next().ok_or("Missing staged size")?.parse()?;
        if length > LIMIT || (command == "contents" && size != length) {
            return Err("Invalid staged size".into());
        }
        size = length;
    }
    let mut bytes = vec![0; size];
    output.read_exact(&mut bytes)?;
    let mut delimiter = [0];
    output.read_exact(&mut delimiter)?;
    if delimiter[0] != b'\n' {
        return Err("Invalid staged delimiter".into());
    }
    Ok(bytes)
}

fn check_staged(entries: &[(String, String)], report: &mut Report) -> Result {
    let mut child = git()
        .args(["cat-file", "--batch-command"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| "Cannot read Git index objects")?;
    let mut input = child.stdin.take().ok_or("Git stdin unavailable")?;
    let mut output = BufReader::new(child.stdout.take().ok_or("Git stdout unavailable")?);
    let mut failed = false;
    for (label, oid) in entries {
        let Ok(bytes) = blob(&mut input, &mut output, oid) else {
            report.issue(
                label,
                "cannot inspect staged blob (Git batch support or 8 MiB limit)",
            );
            failed = true;
            break;
        };
        report.content(&format!("index {label}"), &bytes);
    }
    drop(input);
    drop(output);
    if !child
        .wait()
        .map_err(|_| "Cannot finish Git index inspection")?
        .success()
        && !failed
    {
        return Err("Git index inspection failed".into());
    }
    Ok(())
}

// Incoming names have already passed the source policy. Refuse symlinks,
// Windows junctions and non-regular objects in a stable local checkout.
fn read_source(name: &str) -> Option<Vec<u8>> {
    let mut path = PathBuf::new();
    for component in Path::new(name).components() {
        path.push(component);
        let meta = fs::symlink_metadata(&path).ok()?;
        if meta.is_symlink() || (!meta.is_file() && !meta.is_dir()) {
            return None;
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if meta.file_attributes() & 0x400 != 0 {
                return None;
            }
        }
    }
    let mut bytes = Vec::new();
    let file = fs::File::open(path).ok()?;
    file.take(LIMIT as u64 + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() <= LIMIT).then_some(bytes)
}

pub(crate) fn check() -> Result {
    let mut report = Report::default();
    let required = required();
    let mut staged = Vec::new();
    let mut files = BTreeSet::new();
    let mut pages = BTreeMap::new();
    for tracked in [true, false] {
        let (kind, flags) = if tracked {
            ("tracked", ["--cached", "--stage"])
        } else {
            ("untracked", ["--others", "--exclude-standard"])
        };
        let records = listing(&flags)?;
        for (i, row) in records
            .split(|b| *b == 0)
            .filter(|r| !r.is_empty())
            .enumerate()
        {
            let mut label = format!("{kind} #{}", i + 1);
            let Some((name, oid)) = record(row, tracked) else {
                report.issue(&label, "unmerged, unsupported type or invalid Git record");
                continue;
            };
            if !privacy::source_name(name) {
                report.issue(&label, "private path, artifact or unsupported source type");
                continue;
            }
            if required.contains(name) {
                label = name.to_owned();
            }
            if let Some(oid) = oid {
                staged.push((label.clone(), oid.to_owned()));
            }
            let Some(bytes) = read_source(name) else {
                report.issue(&label, "missing, linked, inaccessible or over 8 MiB");
                continue;
            };
            let Some(text) = report.content(&label, &bytes) else {
                continue;
            };
            files.insert(name.to_owned());
            if name.to_ascii_lowercase().ends_with(".md") {
                pages.insert(name.to_owned(), markdown::parse(text, label));
            }
        }
    }
    check_staged(&staged, &mut report)?;
    let links = markdown::validate(&files, &pages, &required, &mut report);
    if report.failures > 0 {
        for detail in &report.details {
            eprintln!("docs {detail}");
        }
        eprintln!(
            "Locations are 1-based records from git ls-files -z --cached --stage or -z --others --exclude-standard. Review locally."
        );
        return Err(format!("{} documentation or source audit failures", report.failures).into());
    }
    println!(
        "docs ok - {} files, {} staged blobs, {} pages, {links} local links, {} required pages plus ADR/EXP",
        files.len(),
        staged.len(),
        pages.len(),
        required.len()
    );
    Ok(())
}
