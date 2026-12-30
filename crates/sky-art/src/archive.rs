//! Offline import of a local SpriteCollab archive explicitly selected by the player.
//! Member names are keys only. No path supplied by the ZIP is ever extracted.
use crate::{Shared, package::Result, store::Installed};
use std::fs::File;

mod catalog;
mod convert;
mod credits;
mod reader;
#[cfg(test)]
mod tests;

struct Row {
    folder: String,
    rank: u8,
}

struct Record {
    key: u8,
    variant: usize,
    bytes: Vec<u8>,
    names: Vec<String>,
}

trait Source {
    fn read(&mut self, path: &str, limit: usize) -> Result<Vec<u8>>;
    fn has(&self, path: &str) -> bool;
    fn names(&self, dir: &str) -> Vec<&str>;
    fn check(&self) -> Result<()>;
    fn damaged(&self) -> bool {
        false
    }
}

use crate::{
    Error,
    package::{self, LOCAL_LIMITS, Manifest, NAMES},
    store,
};
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::Path;

pub(super) fn install(work: &Shared, file: File) -> Result<Option<Installed>> {
    work.check()?;
    let stage = tempfile::Builder::new()
        .prefix(".import-")
        .tempdir_in(&work.dir)?;
    let art = stage.path().join("art");
    let mut partial = false;
    std::fs::create_dir(&art)?;
    {
        let mut src = reader::Zip::open(work, file)?;
        let forms = catalog::read(&mut src, &work.forms)?;
        let directory = credits::Directory::read(&mut src)?;
        for category in [0, 2] {
            partial |= convert_bank(&mut src, work, &forms, &directory, &art, category)?;
        }
    }
    work.lock().ui.percent = 91;
    let manifest = Manifest::local(package::describe(&art, &LOCAL_LIMITS, &|| work.check())?)?;
    work.lock().ui.percent = 94;
    let mut pack = store::publish_zip(work, stage.path(), &manifest)?;
    pack.partial = partial;
    Ok(Some(pack))
}

fn convert_bank(
    src: &mut impl Source,
    work: &Shared,
    catalog: &catalog::Catalog,
    directory: &credits::Directory,
    art: &Path,
    index: usize,
) -> Result<bool> {
    let (area, magic, initial, span) = if index == 0 {
        ("portrait", "SKYFACE1", 20, 23)
    } else {
        ("sprite", "SKYMOTN1", 43, 48)
    };
    let path = art.join(NAMES[index]);
    let mut file = BufWriter::with_capacity(package::CHUNK, File::create_new(&path)?);
    let mut credits = credits::Credits::new(directory, magic, LOCAL_LIMITS[index + 1] as usize);
    file.write_all(magic.as_bytes())?;
    file.write_all(&[0; 4])?;
    let mut count = 0u32;
    let mut skipped = false;
    let mut size = 12usize;
    for (i, (&form, rows)) in catalog.iter().enumerate() {
        work.check()?;
        work.lock().ui.percent = (initial + i * span / catalog.len()) as u8;
        // An unsupported image variant in a large collection must not
        // suppress unrelated forms. Never recover from a broken ZIP, an
        // allocation or I/O failure, cancellation, or failed integrity check.
        let mut winners = std::collections::BTreeMap::new();
        for (variant, row) in rows.iter().enumerate() {
            let one = std::slice::from_ref(row);
            let result = if index == 0 {
                convert::faces(src, form, one)
            } else {
                convert::motions(src, form, one)
            };
            let records = match result {
                Err(Error::Invalid) if !src.damaged() => {
                    skipped = true;
                    continue;
                }
                other => other?,
            };
            if records.is_empty() {
                if index == 2
                    && src.has(&format!("sprite/{}/AnimData.xml", row.folder))
                    && src
                        .names(&format!("sprite/{}", row.folder))
                        .iter()
                        .any(|name| name.ends_with("-Anim.png"))
                {
                    skipped = true;
                }
                continue;
            }
            if !src.has(&format!("{area}/{}/credits.txt", row.folder)) {
                skipped = true;
                continue;
            }
            for mut record in records {
                record.variant = variant;
                let replace = winners
                    .get(&record.key)
                    .is_none_or(|old: &Record| rows[old.variant].rank < row.rank);
                if replace {
                    winners.insert(record.key, record);
                }
            }
        }
        let entries: Vec<_> = winners.into_values().collect();
        if entries.is_empty() {
            continue;
        }
        credits.record(src, area, form, rows, &entries)?;
        for entry in entries {
            work.check()?;
            count += 1;
            size = size.checked_add(entry.bytes.len()).ok_or(Error::Invalid)?;
            if size > LOCAL_LIMITS[index] as usize {
                return Err(Error::Invalid);
            }
            file.write_all(&entry.bytes)?;
        }
    }
    if count == 0 {
        if skipped {
            return Err(Error::Invalid);
        }
        drop(file);
        std::fs::remove_file(path)?;
        return Ok(false);
    }
    file.seek(SeekFrom::Start(8))?;
    file.write_all(&count.to_le_bytes())?;
    file.flush()?;
    file.get_ref().sync_all()?;
    let mut output = File::create_new(art.join(NAMES[index + 1]))?;
    output.write_all(&credits.finish()?)?;
    output.sync_all()?;
    Ok(skipped)
}
