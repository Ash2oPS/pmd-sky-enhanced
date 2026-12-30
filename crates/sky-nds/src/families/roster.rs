//! Compile the editor's curves into the exact rows used by the game. This
//! schema is embedded at build time. It is not a loader for untrusted mods.
use crate::boot::invalid;
use serde::Deserialize;
use std::{collections::BTreeMap, io};

pub(super) const FIRST: u16 = 537;
pub(super) const LAST: u16 = 551;
pub(super) const ILLUSION: u8 = 116;
pub(super) const CLAWS: u8 = 124;
const ROSTER: &str = include_str!("../../../../tools/balance/families.json");

#[derive(Deserialize)]
struct Design {
    levels: Vec<u8>,
    experience: BTreeMap<u8, u32>,
    families: Vec<Family>,
}

#[derive(Deserialize)]
struct Family {
    iq: char,
    stats: Vec<[u8; 5]>,
    forms: Vec<Stage>,
}

#[derive(Deserialize)]
struct Stage {
    name: String,
    dex: u16,
    primary: u16,
    level: u8,
    types: String,
    native: u8,
    ability: String,
    item: Option<String>,
    moves: Vec<(u8, u16)>,
}

#[derive(Clone, Debug)]
pub(super) struct Form {
    pub name: String,
    pub primary: u16,
    pub dex: u16,
    pub root: u16,
    pub parent: u16,
    pub level: u8,
    pub item: u16,
    pub types: [u8; 2],
    pub ability: u8,
    pub iq: u8,
    pub donor: u16,
    pub stats: [u8; 5],
    pub growth: [[u8; 12]; 100],
    pub moves: Vec<(u8, u16)>,
    pub machines: Vec<u16>,
    pub eggs: Vec<u16>,
}

fn types(raw: &str) -> io::Result<[u8; 2]> {
    let mut ids = [0; 2];
    for (n, name) in raw.split('/').enumerate() {
        *ids.get_mut(n).ok_or_else(|| invalid("too many types"))? = match name {
            "Feu" => 2,
            "Eau" => 3,
            "Plante" => 4,
            "Vol" => 10,
            "Psy" => 11,
            "Roche" => 13,
            "Spectre" => 14,
            "Ténèbres" => 16,
            _ => return Err(invalid("unknown type")),
        }
    }
    Ok(ids)
}

fn growth(plan: &Design, family: &Family) -> io::Result<[[u8; 12]; 100]> {
    if plan.levels.first() != Some(&1)
        || plan.levels.last() != Some(&100)
        || !plan.levels.windows(2).all(|p| p[0] < p[1])
        || plan.levels.len() != family.stats.len()
        || plan.experience.get(&1) != Some(&0)
        || !plan.experience.contains_key(&2)
        || !plan.experience.contains_key(&100)
    {
        return Err(invalid("invalid growth anchors"));
    }
    let mut rows = [[0; 12]; 100];
    let mut previous = family.stats[0];
    let mut xp = 0;
    for level in 2u8..=100 {
        let (&start, &low) = plan.experience.range(..=level).next_back().unwrap();
        let (&end, &high) = plan.experience.range(level..).next().unwrap();
        let next = if start == end {
            low
        } else {
            let t = f64::from(level - start) / f64::from(end - start);
            (f64::from(low) * (f64::from(high) / f64::from(low)).powf(t)).round() as u32
        };
        if next <= xp || next >= (1 << 24) {
            return Err(invalid("invalid experience curve"));
        }
        xp = next;
        let row = &mut rows[usize::from(level) - 1];
        row[..4].copy_from_slice(&xp.to_le_bytes());
        let i = plan.levels.partition_point(|&v| v < level);
        let steps = u16::from(plan.levels[i] - plan.levels[i - 1]);
        let k = u16::from(level - plan.levels[i - 1]);
        for (j, value) in previous.iter_mut().enumerate() {
            let a = u16::from(family.stats[i - 1][j]);
            let b = u16::from(family.stats[i][j]);
            let at = ((a * (steps - k) + b * k + steps / 2) / steps) as u8;
            // HP occupies two bytes. Other gains are single bytes.
            row[[4, 6, 7, 8, 9][j]] = at
                .checked_sub(*value)
                .ok_or_else(|| invalid("negative gain"))?;
            *value = at;
        }
    }
    Ok(rows)
}

pub(super) fn roster() -> io::Result<Vec<Form>> {
    let design: Design =
        serde_json::from_str(ROSTER).map_err(|_| invalid("invalid family data"))?;
    let mut out: Vec<Form> = Vec::with_capacity(15);
    for family in &design.families {
        let growth = growth(&design, family)?;
        let root = family
            .forms
            .first()
            .ok_or_else(|| invalid("empty family"))?
            .primary;
        let tm = match root {
            537 => 179,
            540 => 127,
            543 => 345,
            546 => 8,
            550 => 214,
            _ => return Err(invalid("unexpected family root")),
        };
        if !matches!(family.iq, 'D'..='G') {
            return Err(invalid("unsupported IQ group"));
        }
        for (i, stage) in family.forms.iter().enumerate() {
            let p = stage.primary;
            if p != FIRST + out.len() as u16 || p > LAST {
                return Err(invalid("unordered family keys"));
            }
            let item = match stage.item.as_deref() {
                None => 0,
                Some("Ruban Soleil") => 55,
                Some("Ruban Lune") => 56,
                Some("Pierre Nuit") => 162,
                _ => return Err(invalid("unknown evolution item")),
            };
            let ability = match (stage.native, stage.ability.as_str()) {
                (0, "Illusion") => ILLUSION,
                (0, "Griffe Dure") => CLAWS,
                (id @ (16 | 26 | 30 | 70 | 73), _) => id,
                _ => return Err(invalid("unsupported family ability")),
            };
            let parent = if i == 0 {
                0
            } else if item != 0 {
                root
            } else {
                p - 1
            };
            let mut moves = if parent == 0 {
                Vec::new()
            } else {
                out.get(usize::from(parent - FIRST))
                    .ok_or_else(|| invalid("missing parent"))?
                    .moves
                    .clone()
            };
            moves.extend_from_slice(&stage.moves);
            if let Some(signature) = super::signatures::for_form(p) {
                moves.push((stage.level, signature));
            }
            moves.sort_by_key(|&(level, _)| level);
            // Existing ground animations from the supplied image cover the
            // prologue even without a separate presentation pack.
            let donor = [
                283, 164, 178, 37, 38, 310, 286, 495, 496, 438, 290, 490, 440, 133, 197,
            ][out.len()];
            out.push(Form {
                name: stage.name.clone(),
                primary: p,
                dex: stage.dex,
                root,
                parent,
                level: stage.level,
                item,
                types: types(&stage.types)?,
                ability,
                iq: family.iq as u8 - b'A',
                donor,
                stats: family.stats[0],
                growth,
                moves,
                machines: vec![tm],
                eggs: vec![],
            });
        }
    }
    if out.len() != 15 || design.families.len() != 5 {
        return Err(invalid("incomplete family roster"));
    }
    Ok(out)
}
