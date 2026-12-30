//! Keep exact attribution blocks locally, and a distinct, filtered public
//! name index for the player. Never show contact columns or account IDs.
use super::{Record, Row, Source};
use crate::{
    package::{Error, Result},
    render::Form,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use unicode_normalization::UnicodeNormalization;

#[derive(Default)]
pub(super) struct Directory(BTreeMap<String, String>);

fn text(raw: &[u8]) -> Result<&str> {
    let value = std::str::from_utf8(raw).map_err(|_| Error::Invalid)?;
    if value.contains('\0') {
        return Err(Error::Invalid);
    }
    Ok(value.trim_start_matches('\u{feff}'))
}
fn key(value: &str) -> String {
    let id = value
        .strip_prefix("<@")
        .and_then(|v| v.strip_suffix('>'))
        .or_else(|| value.strip_prefix('@'))
        .unwrap_or(value)
        .trim_start_matches('!');
    if (1..=22).contains(&id.len()) && id.bytes().all(|c| c.is_ascii_digit()) {
        format!("@{id}")
    } else {
        value.nfc().collect::<String>().to_lowercase()
    }
}
fn date(name: &str) -> bool {
    name.as_bytes().get(..10).is_some_and(|s| {
        s.iter().enumerate().all(|(i, &b)| {
            if matches!(i, 4 | 7) {
                b == b'-'
            } else {
                b.is_ascii_digit()
            }
        })
    })
}
fn safe(value: &str, registered: bool) -> String {
    let clean = value.trim().replace("\\_", "_");
    let clean = clean
        .rsplit_once('#')
        .filter(|(_, tag)| tag.len() == 4 && tag.bytes().all(|b| b.is_ascii_digit()))
        .map_or(clean.as_str(), |(n, _)| n);
    let clean = clean
        .strip_prefix('<')
        .and_then(|s| s.strip_suffix('>'))
        .or_else(|| clean.strip_prefix('"').and_then(|s| s.strip_suffix('"')))
        .unwrap_or(clean)
        .trim();
    if clean.is_empty() || clean.len()>256 || key(clean).starts_with('@') || date(clean)
        || clean.contains(['@','<','>','\\']) || clean.contains("://")
        || clean.chars().any(|c| c.is_control() || matches!(c,'\u{200b}'..='\u{200f}'|'\u{2028}'..='\u{202e}'|'\u{2060}'..='\u{206f}'|'\u{feff}'))
        || clean.as_bytes().windows(15).any(|s|s.iter().all(u8::is_ascii_digit))
        || ["artist index v1","end artist index","www.","mailto:"].iter().any(|s|clean.to_ascii_lowercase().contains(s))
        {return String::new()}
    if clean.contains('/') {
        if !registered
            || clean.split('/').count() != 2
            || !clean.split('/').all(|v| {
                !v.is_empty()
                    && v.chars()
                        .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-'))
            })
        {
            return String::new();
        }
        return clean.replace('/', " · ").nfc().collect();
    }
    clean.nfc().collect()
}
impl Directory {
    pub(super) fn read(src: &mut impl Source) -> Result<Self> {
        let mut map = Self::default();
        if !src.has("credit_names.txt") {
            return Ok(map);
        }
        let raw = src.read("credit_names.txt", 2 << 20)?;
        let mut reverse = false;
        for line in text(&raw)?.lines() {
            let mut fields = line.split('\t').map(str::trim);
            let Some((a, b)) = fields.next().zip(fields.next()) else {
                continue;
            };
            let header =
                |s: &str| matches!(s.to_ascii_lowercase().as_str(), "alias" | "id" | "discord");
            if a.eq_ignore_ascii_case("name") && header(b) {
                reverse = false;
                continue;
            }
            if b.eq_ignore_ascii_case("name") && header(a) {
                reverse = true;
                continue;
            }
            if a.len() > 256 || b.len() > 256 {
                continue;
            }
            let (id, display) = if reverse || (key(a).starts_with('@') && !key(b).starts_with('@'))
            {
                (a, b)
            } else {
                (b, a)
            };
            if id.is_empty() {
                continue;
            }
            let cell = map.0.entry(key(id)).or_default();
            if cell.is_empty() {
                *cell = safe(display, true)
            }
            if map.0.len() > 20_000 {
                return Err(Error::Invalid);
            }
        }
        Ok(map)
    }
}

pub(super) struct Credits<'a> {
    directory: &'a Directory,
    raw: String,
    names: BTreeMap<String, String>,
    missing: BTreeSet<String>,
    cap: usize,
}
fn applies(scope: &str, names: &BTreeSet<String>) -> bool {
    scope.trim().is_empty()
        || scope.split(',').any(|entry| {
            let entry = entry.trim().to_ascii_lowercase();
            let base = entry.strip_suffix(".png").unwrap_or(&entry);
            let base = ["-anim", "-offsets", "-shadow"]
                .into_iter()
                .find_map(|s| base.strip_suffix(s))
                .unwrap_or(base);
            matches!(base, "*" | "all" | "unspecified") || names.contains(base)
        })
}
impl<'a> Credits<'a> {
    pub(super) fn new(directory: &'a Directory, magic: &str, cap: usize) -> Self {
        let raw = format!(
            "{magic} local SpriteCollab credits\nPMDCollab SpriteCollab https://github.com/PMDCollab/SpriteCollab\nContributions under CC BY-NC 4.0 https://creativecommons.org/licenses/by-nc/4.0/\nOther rights in original characters and artwork remain with their respective owners.\nSelected supported variants and expressions, converted PNG to straight ARGB and cropped transparent sprite borders. No recoloring.\n"
        );
        Self {
            directory,
            raw,
            names: BTreeMap::new(),
            missing: BTreeSet::new(),
            cap,
        }
    }
    fn credit(&mut self, field: &str, current: bool) -> Result<()> {
        if field.len() > 1024 {
            return Ok(());
        }
        let field = field.trim();
        if current && field.is_empty() {
            self.missing.insert(String::new());
        }
        let list = if self.directory.0.contains_key(&key(field)) {
            field.to_owned()
        } else {
            field
                .replace(" & ", ",")
                .replace("><@", ">,<@")
                .replace("> <@", ">,<@")
        };
        let tokens: Vec<_> = if self.directory.0.contains_key(&key(field)) {
            vec![field]
        } else {
            list.split([',', ';']).collect()
        };
        for raw in tokens
            .into_iter()
            .map(str::trim)
            .filter(|s| !s.is_empty() && s.len() <= 256)
        {
            let id = key(raw);
            let known = self.directory.0.get(&id);
            let display = known.cloned().unwrap_or_else(|| safe(raw, false));
            if !display.is_empty() {
                self.names.entry(display.to_lowercase()).or_insert(display);
            } else if current || known.is_some() || raw.starts_with("<@") {
                self.missing.insert(id);
            }
        }
        if self.names.len() + self.missing.len() > 20_000 {
            return Err(Error::Invalid);
        }
        Ok(())
    }
    fn collect(&mut self, raw: &str, names: &BTreeSet<String>) -> Result<()> {
        for line in raw.lines().filter(|s| !s.trim().is_empty()) {
            let mut parts = line.splitn(6, '\t');
            let a = parts.next().unwrap_or_default().trim();
            let b = parts.next();
            if let Some(flag) = parts.next() {
                let scope = parts.nth(1).unwrap_or_default();
                if flag.trim().eq_ignore_ascii_case("CUR") && applies(scope, names) {
                    self.credit(b.unwrap_or_default(), true)?
                }
            } else if date(a) {
                if let Some(author) = b {
                    self.credit(author, true)?
                }
            } else if !matches!(a, "Artist" | "Unnamed") {
                let author = a
                    .split_once([':', '='])
                    .filter(|(k, _)| {
                        matches!(
                            k.trim().to_lowercase().as_str(),
                            "artist"
                                | "artists"
                                | "artiste"
                                | "artistes"
                                | "author"
                                | "authors"
                                | "auteur"
                                | "auteurs"
                                | "credit"
                                | "credits"
                                | "crédit"
                                | "crédits"
                                | "by"
                        )
                    })
                    .map_or(a, |(_, name)| name);
                self.credit(author, false)?;
            }
        }
        Ok(())
    }
    pub(super) fn record(
        &mut self,
        src: &mut impl Source,
        section: &str,
        form: Form,
        rows: &[Row],
        entries: &[Record],
    ) -> Result<()> {
        let mut kept = BTreeMap::<usize, BTreeSet<String>>::new();
        for entry in entries {
            for name in &entry.names {
                kept.entry(entry.variant)
                    .or_default()
                    .insert(name.to_ascii_lowercase());
            }
        }
        for (index, mut names) in kept {
            let row = rows.get(index).ok_or(Error::Invalid)?;
            let dir = format!("{section}/{}", row.folder);
            let bytes = src.read(&format!("{dir}/credits.txt"), 256 << 10)?;
            let credits = text(&bytes)?;
            if credits.trim().is_empty() {
                return Err(Error::Invalid);
            }
            if section == "sprite" {
                names.insert("animdata.xml".into());
            }
            self.collect(credits, &names)?;
            let _ = writeln!(
                self.raw,
                "\nSource {dir}/. National {}, primary {}, rank {}.",
                form.0, form.1, row.rank
            );
            for e in entries.iter().filter(|e| e.variant == index) {
                let _ = writeln!(self.raw, "Index {} ({})", e.key, e.names.join(", "));
            }
            let _ = writeln!(self.raw, "Original credits.txt ({} bytes)", bytes.len());
            self.raw
                .push_str(std::str::from_utf8(&bytes).map_err(|_| Error::Invalid)?);
            self.raw.push('\n');
            if self.raw.len() > self.cap {
                return Err(Error::Invalid);
            }
        }
        Ok(())
    }
    pub(super) fn finish(mut self) -> Result<Vec<u8>> {
        self.raw.push_str("\nArtist index v1\n");
        for name in self.names.values() {
            let _ = writeln!(self.raw, "Artist\t{name}");
        }
        if !self.missing.is_empty() {
            let _ = writeln!(self.raw, "Unnamed\t{}", self.missing.len());
        }
        self.raw.push_str("End artist index\n");
        if self.raw.len() > self.cap {
            return Err(Error::Invalid);
        }
        Ok(self.raw.into_bytes())
    }
}
