//! Convert one form at a time. Only the source index and virtual file names
//! are used here. No decoder sees a filesystem path or a network location.
use super::{Record, Row, Source};
use crate::{
    package::{Error, Result},
    render::Form,
};
use std::collections::BTreeMap;

mod image;
mod motion;
#[cfg(test)]
mod tests;
mod xml;

const EXPRESSIONS: [&str; 20] = [
    "Normal",
    "Happy",
    "Pain",
    "Angry",
    "Worried",
    "Sad",
    "Crying",
    "Shouting",
    "Teary-Eyed",
    "Determined",
    "Joyous",
    "Inspired",
    "Surprised",
    "Dizzy",
    "Special0",
    "Special1",
    "Sigh",
    "Stunned",
    "Special2",
    "Special3",
];

fn require(valid: bool) -> Result<()> {
    valid.then_some(()).ok_or(Error::Invalid)
}

fn variants(form: Form, rows: &[Row]) -> Result<Vec<(usize, &Row)>> {
    require(
        rows.len() <= 20_000
            && form.1 < 600
            && (1..=1025).contains(&form.0)
            && (form.0 <= 492 || (537..=551).contains(&form.1)),
    )?;
    for row in rows {
        require(
            (1..=3).contains(&row.rank)
                && row.folder.len() <= 39
                && row
                    .folder
                    .split('/')
                    .all(|s| s.len() == 4 && s.bytes().all(|b| b.is_ascii_digit()))
                && row.folder.get(..4).and_then(|s| s.parse().ok()) == Some(form.0),
        )?;
    }
    let mut order: Vec<_> = rows.iter().enumerate().collect();
    // Keep the original index for credits. Equal ranks retain catalog order.
    order.sort_by_key(|(_, row)| std::cmp::Reverse(row.rank));
    Ok(order)
}

fn files(src: &impl Source, dir: &str) -> Result<BTreeMap<String, String>> {
    let entries = src.names(dir);
    require(entries.len() <= 2048)?;
    let mut names = BTreeMap::new();
    for filename in entries {
        require(
            names
                .insert(filename.to_ascii_lowercase(), filename.to_owned())
                .is_none(),
        )?;
    }
    Ok(names)
}

fn is_png(name: &str) -> bool {
    name.as_bytes()
        .last_chunk::<4>()
        .is_some_and(|s| s.eq_ignore_ascii_case(b".png"))
}

fn header(form: Form, key: u8, rank: u8, directions: u8, frames: u8) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(8);
    bytes.extend_from_slice(&form.0.to_le_bytes());
    bytes.extend_from_slice(&form.1.to_le_bytes());
    bytes.extend_from_slice(&[key, rank, directions, frames]);
    bytes
}

fn portrait(name: &str) -> Result<(u8, String)> {
    let stem = name.strip_suffix(".png").ok_or(Error::Invalid)?;
    let (front, offset) = stem.strip_suffix('^').map_or((stem, 0), |s| (s, 20));
    let index = EXPRESSIONS
        .iter()
        .position(|&s| s == front)
        .ok_or(Error::Invalid)?;
    Ok((index as u8 + offset, stem.to_owned()))
}

pub(super) fn faces(src: &mut impl Source, form: Form, rows: &[Row]) -> Result<Vec<Record>> {
    let mut selected = BTreeMap::new();
    for (variant, row) in variants(form, rows)? {
        src.check()?;
        let dir = format!("portrait/{}", row.folder);
        for filename in files(src, &dir)?.values().filter(|s| is_png(s)) {
            let (key, name) = portrait(filename)?;
            src.check()?;
            let png = src.read(&format!("{dir}/{filename}"), 64 << 10)?;
            let pixels = image::decode(png, 40, 40)?;
            require(pixels.iter().any(|p| p[3] != 0))?;
            selected.entry(key).or_insert_with(|| {
                let mut bytes = header(form, key, row.rank, 0, 0);
                bytes.extend_from_slice(pixels.as_flattened());
                Record {
                    key,
                    variant,
                    names: vec![name],
                    bytes,
                }
            });
        }
    }
    Ok(selected.into_values().collect())
}

pub(super) fn motions(src: &mut impl Source, form: Form, rows: &[Row]) -> Result<Vec<Record>> {
    let mut selected = BTreeMap::new();
    for (variant, row) in variants(form, rows)? {
        src.check()?;
        let dir = format!("sprite/{}", row.folder);
        let files = files(src, &dir)?;
        let path = format!("{dir}/AnimData.xml");
        if !src.has(&path) {
            require(!files.contains_key("animdata.xml") && !files.keys().any(|s| is_png(s)))?;
            continue;
        }
        let metadata = src.read(&path, xml::LIMIT)?;
        let sheets = xml::parse(&metadata)?;
        for action in &sheets {
            let Some(key @ (0 | 1 | 4 | 6 | 7)) = action.index else {
                continue;
            };
            let (source, sheet) = action.resolve(&sheets)?;
            let mut names = vec![action.name.clone()];
            if source != action.name {
                require(!motion::present(&files, &action.name)?)?;
                names.push(source.to_owned());
            }
            if !motion::present(&files, source)? {
                continue;
            }
            // Validate every complete candidate, even if a preferred variant
            // already won. Never combine directions or timings across folders.
            let mut bytes = header(form, key, row.rank, 0, 0);
            motion::encode(src, &dir, source, sheet, &mut bytes)?;
            selected.entry(key).or_insert(Record {
                key,
                variant,
                names,
                bytes,
            });
        }
    }
    Ok(selected.into_values().collect())
}
