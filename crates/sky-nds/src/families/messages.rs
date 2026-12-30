//! C2SP French text. Indices in this file are zero based. Guest string
//! requests are one based. Do not shift the ids used by existing scripts.
use super::{CLAWS_INFO, CLAWS_NAME, Form, mount, roster, signatures};
use crate::boot::{Cartridge, half, invalid, word};
use std::{collections::BTreeMap, io};

#[cfg(test)]
mod tests;

const COUNT: usize = 18482;
const TABLE: usize = (COUNT + 1) * 4;
const NAMES: usize = 8736;
const CATEGORY: usize = 9336;
const CATEGORIES: [&str; 15] = [
    "Plumefeuille",
    "Plum'acérée",
    "Plumeflèche",
    "Renard",
    "Renard",
    "Renard",
    "Crapobulle",
    "Crapobulle",
    "Ninja",
    "Chiot",
    "Loup",
    "Loup",
    "Loup",
    "Sombrenard",
    "Polymorfox",
];
const RANGES: [&str; 5] = [
    "Ligne, 4 cases",
    "Ennemi, 2 cases ou moins",
    "Ligne, 4 cases",
    "Ennemi, 2 cases ou moins",
    "Ennemis adjacents",
];
const KINDS: [&str; 5] = [
    "Spectre/Physique",
    "Feu/Spécial",
    "Eau/Spécial",
    "Roche/Physique",
    "Ténèbres/Spécial",
];

pub(super) fn encode(value: &str) -> io::Result<Vec<u8>> {
    value
        .chars()
        .map(|c| match c {
            '\n' | ' '..='~' | '\u{a0}'..='ÿ' => Ok(c as u8),
            'œ' => Ok(0x9c),
            'Œ' => Ok(0x8c),
            _ => Err(invalid("unsupported C2SP character")),
        })
        .collect()
}

fn message(data: &[u8], i: usize) -> io::Result<&[u8]> {
    if data.len() < TABLE
        || word(data, 0) as usize != TABLE
        || word(data, COUNT * 4) as usize != data.len()
        || i >= COUNT
    {
        return Err(invalid("incompatible French message index"));
    }
    let a = word(data, i * 4) as usize;
    let b = word(data, i * 4 + 4) as usize;
    let bytes = data
        .get(a..b)
        .and_then(|s| s.strip_suffix(&[0]))
        .ok_or_else(|| invalid("invalid French message bounds"))?;
    if a < TABLE || bytes.contains(&0) {
        return Err(invalid("invalid French message"));
    }
    Ok(bytes)
}

#[derive(Default)]
pub(super) struct Changes(BTreeMap<usize, Vec<u8>>);

impl Changes {
    fn set(&mut self, i: usize, value: &str) -> io::Result<()> {
        let bytes = encode(value)?;
        if bytes.is_empty() || bytes.len() > 1023 || i >= COUNT || self.0.insert(i, bytes).is_some()
        {
            return Err(invalid("duplicate or oversized family message"));
        }
        Ok(())
    }

    pub(super) fn unused(&mut self, data: &[u8], i: usize, value: &str) -> io::Result<()> {
        if message(data, i)? != b"[M:D1]Dummy" {
            return Err(invalid("occupied family message"));
        }
        self.set(i, value)
    }

    fn compile(self, data: &[u8]) -> io::Result<Vec<u8>> {
        let mut out = vec![0; TABLE];
        out.reserve(data.len() - TABLE + 8192);
        for i in 0..COUNT {
            let original = message(data, i)?;
            let next = self.0.get(&i).map_or(original, Vec::as_slice);
            let offset = out.len() as u32;
            out[4 * i..4 * i + 4].copy_from_slice(&offset.to_le_bytes());
            out.extend_from_slice(next);
            out.push(0);
        }
        let end = out.len() as u32;
        out[TABLE - 4..TABLE].copy_from_slice(&end.to_le_bytes());
        Ok(out)
    }
}

fn french(data: &[u8], forms: &[Form]) -> io::Result<Vec<u8>> {
    let mut changes = Changes::default();
    for (f, category) in forms.iter().zip(CATEGORIES) {
        let p = usize::from(f.primary);
        if message(data, NAMES + p)? != b"??????????"
            || message(data, CATEGORY + p)? != b"??????????"
        {
            return Err(invalid("occupied species label"));
        }
        let name = match f.primary {
            547 => "Lougaroc D",
            548 => "Lougaroc N",
            549 => "Lougaroc C",
            _ => &f.name,
        };
        if encode(name)?.len() > 10 {
            return Err(invalid("oversized name"));
        }
        changes.set(NAMES + p, name)?;
        changes.set(CATEGORY + p, category)?;
    }
    for (i, spec) in signatures::MOVES.iter().enumerate() {
        let id = usize::from(signatures::FIRST) + i;
        if message(data, 8175 + id)? != b"[M:D1]"
            || !message(data, 10147 + id)?.starts_with(b"[M:D1]")
        {
            return Err(invalid("occupied move text"));
        }
        changes.set(8175 + id, spec.name)?;
        let pad = "\n".repeat(7 - spec.description.lines().count());
        let info = format!(
            "Description sommaire[CS:E][BAR][CR]\n{}{pad}Description détaillée:[S:8][M:B20]\n[C]\nDescription détaillée[CS:E][BAR][CR]\nPortée:[CLUM_SET:36] {}\nType:[CLUM_SET:36] {}\nTaux de réussite:[CLUM_SET:96][move_hit_ratio]\nPuissance:[CLUM_SET:96][move_power]\n\n\n\nDescription sommaire:[S:8][M:B20]",
            spec.description, RANGES[i], KINDS[i]
        );
        changes.set(10147 + id, &info)?;
    }
    let illusion = usize::from(roster::ILLUSION);
    if message(data, 13791 + illusion)? != b"$$$" || message(data, 13915 + illusion)? != b"$$$" {
        return Err(invalid("occupied ability text"));
    }
    changes.set(13791 + illusion, "Illusion")?;
    changes.set(13915+illusion,"[CS:E]Illusion[CR] : avant votre première\nattaque, un leurre détourne un coup\nciblé par étage. Sans effet sur un boss.")?;
    changes.unused(data, CLAWS_NAME as usize, "Griffe Dure")?;
    changes.unused(data,CLAWS_INFO as usize,"[CS:E]Griffe Dure[CR] : renforce la première\nmorsure réussie de chaque tour\ncontre une cible adjacente.")?;
    super::quiz::messages(&mut changes, data, forms)?;
    changes.compile(data)
}

fn fold(b: u8) -> u8 {
    match b {
        0xc0..=0xc5 | 0xe0..=0xe5 => b'a',
        0xc7 | 0xe7 => b'c',
        0xc8..=0xcb | 0xe8..=0xeb => b'e',
        0xcc..=0xcf | 0xec..=0xef => b'i',
        0xd2..=0xd6 | 0xf2..=0xf6 => b'o',
        0xd9..=0xdc | 0xf9..=0xfc => b'u',
        _ => b.to_ascii_lowercase(),
    }
}

pub(super) fn install(cart: &mut Cartridge, forms: &[Form]) -> io::Result<()> {
    mount::rebuild(cart, b"MESSAGE", b"text_f.str", |data| french(data, forms))?;
    let text = mount::table(cart, b"MESSAGE", b"text_f.str")?;
    let mut labels = Vec::with_capacity(554);
    for i in 0..554 {
        labels.push(
            message(text, NAMES + i)?
                .iter()
                .copied()
                .map(fold)
                .collect::<Vec<_>>(),
        );
    }
    let n2m = mount::table(cart, b"BALANCE", b"st_n2m_f.bin")?;
    if n2m.len() != 1112 || n2m[1108..] != [0; 4] {
        return Err(invalid("invalid name order"));
    }
    let mut order = Vec::with_capacity(554);
    for i in 0..554 {
        let id = half(n2m, i * 2);
        if !(roster::FIRST..=roster::LAST).contains(&id) {
            order.push(id);
        }
    }
    if order.len() != 539 || order[0] != 0 || order.iter().any(|&x| x >= 554) {
        return Err(invalid("invalid name keys"));
    }
    // Keep ties between the original forms in the original order.
    for id in roster::FIRST..=roster::LAST {
        let pos = order
            .iter()
            .skip(1)
            .position(|&other| labels[usize::from(other)] > labels[usize::from(id)])
            .map_or(order.len(), |i| i + 1);
        order.insert(pos, id);
    }
    let mut inverse = [0u16; 554];
    for (i, &id) in order.iter().enumerate() {
        if i != 0 && (id == 0 || inverse[usize::from(id)] != 0) {
            return Err(invalid("duplicate name key"));
        }
        inverse[usize::from(id)] = i as u16;
        n2m[2 * i..2 * i + 2].copy_from_slice(&id.to_le_bytes());
    }
    let m2n = mount::table(cart, b"BALANCE", b"st_m2n_f.bin")?;
    if m2n.len() != 1112 || m2n[1108..] != [0; 4] {
        return Err(invalid("invalid species order"));
    }
    for (row, n) in m2n.as_chunks_mut::<2>().0.iter_mut().zip(inverse) {
        *row = n.to_le_bytes();
    }
    Ok(())
}
