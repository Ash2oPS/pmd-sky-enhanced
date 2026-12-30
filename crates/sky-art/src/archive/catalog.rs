//! Resolve catalog entries against the forms present in the checked cartridge.
//! Only known named variants map to a second record. Nested shiny folders
//! are unrelated except for the one separate story record in C2SP.
use super::{Row, Source};
use crate::{
    package::{Error, Result},
    render::{Form, Forms},
};
use serde::Deserialize;
use std::collections::BTreeMap;

pub(super) type Catalog = BTreeMap<Form, Vec<Row>>;

#[derive(Deserialize)]
struct Subgroup {
    #[serde(default)]
    name: String,
    #[serde(default)]
    subgroups: BTreeMap<String, Label>,
}
#[derive(Deserialize)]
struct Label {
    name: String,
}
#[derive(Deserialize)]
struct Species {
    #[serde(default)]
    subgroups: BTreeMap<String, Subgroup>,
}

fn variant(n: u16, name: &str) -> Option<u16> {
    Some(match (n, name) {
        (201, "Exclamation") => 227,
        (201, "Question") => 228,
        (201, name) if name.len() == 1 && matches!(name.as_bytes()[0], b'B'..=b'Z') => {
            201 + u16::from(name.as_bytes()[0] - b'A')
        }
        (351, "Snowy") => 380,
        (351, "Sunny") => 381,
        (351, "Rainy") => 382,
        (352, "Purple") => 384,
        (386, "Attack") => 419,
        (386, "Defense") => 420,
        (386, "Speed") => 421,
        (412, "Sand") => 447,
        (412, "Trash") => 449,
        (413, "Sand") => 450,
        (413, "Trash") => 452,
        (421, "Sunshine") => 461,
        (422, "East") => 462,
        (423, "East") => 464,
        (483, "Primal") => 552,
        (487, "Origin") => 536,
        (492, "Sky") => 535,
        (745, "Midnight") => 548,
        (745, "Dusk") => 549,
        _ => return None,
    })
}

fn choice(n: u16, base: u16, label: &str) -> Option<(u16, u8)> {
    let (form, kind) = label.rsplit_once('_').unwrap_or(("", label));
    let rank = match kind.trim_end_matches(|c: char| c.is_ascii_digit()) {
        "Alternate" => 3,
        "AltColor" | "Altcolor" => 2,
        _ => return Some((variant(n, label)?, 1)),
    };
    Some((
        if form.is_empty() {
            base
        } else {
            variant(n, form)?
        },
        rank,
    ))
}

pub(super) fn read(src: &mut impl Source, forms: &Forms) -> Result<Catalog> {
    let bytes = src.read("tracker.json", 64 << 20)?;
    let names: BTreeMap<String, Species> =
        serde_json::from_slice(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes))
            .map_err(|_| Error::Invalid)?;
    if names.len() > 10_000 {
        return Err(Error::Invalid);
    }
    let mut defaults = BTreeMap::new();
    for p in 1..600 {
        if let Some(Form(n, _)) = forms.resolve(p) {
            let primary = match n {
                412 => 448,
                413 => 451,
                422 => 463,
                423 => 465,
                _ => p,
            };
            defaults.entry(n).or_insert(primary);
        }
    }
    let mut result = Catalog::new();
    let mut count = 0usize;
    for (n, base) in defaults {
        src.check()?;
        let id = format!("{n:04}");
        let Some(species) = names.get(&id) else {
            continue;
        };
        let mut add = |p, rank, folder| {
            if forms.valid(Form(n, p)) {
                result
                    .entry(Form(n, p))
                    .or_default()
                    .push(Row { folder, rank });
                count += 1;
            }
        };
        add(base, 1, id.clone());
        for (index, g) in &species.subgroups {
            if index.len() != 4 || !index.bytes().all(|c| c.is_ascii_digit()) {
                return Err(Error::Invalid);
            }
            if index == "0000" {
                if n == 251 && g.subgroups.get("0001").is_some_and(|v| v.name == "Shiny") {
                    add(279, 1, format!("{id}/0000/0001"));
                }
            } else if let Some((p, rank)) = choice(n, base, &g.name) {
                add(p, rank, format!("{id}/{index}"));
            }
        }
        if count > 20_000 {
            return Err(Error::Invalid);
        }
    }
    if result.is_empty() {
        return Err(Error::Invalid);
    }
    Ok(result)
}

#[test]
fn variant_names_and_ranks_never_select_an_unrelated_form() {
    assert_eq!(choice(745, 547, "Midnight"), Some((548, 1)));
    assert_eq!(choice(745, 547, "Dusk_AltColor1"), Some((549, 2)));
    assert_eq!(choice(745, 547, "Alternate2"), Some((547, 3)));
    assert_eq!(choice(745, 547, "Shiny"), None);
    assert_eq!(choice(745, 547, "Midnight_Other"), None);
    assert_eq!(choice(201, 201, "Z"), Some((226, 1)));
    assert_eq!(choice(201, 201, "Question_Alternate"), Some((228, 3)));
    assert_eq!(choice(39, 39, "Galar_Alternate"), None);
}
