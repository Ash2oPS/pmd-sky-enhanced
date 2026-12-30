//! Additional actions occupy unused C2SP move records, never an equipped
//! move or a special service. The action id is preserved through save/load.
use crate::boot::{half, invalid};
use std::io;

mod battle;
pub(super) use battle::{Actions, boundary};

pub(super) const FIRST: u16 = 413;
pub(super) const LAST: u16 = 417;

pub(super) fn for_form(primary: u16) -> Option<u16> {
    Some(match primary {
        539 => 413,
        542 => 414,
        545 => 415,
        547 | 549 => 416,
        551 => 417,
        _ => return None,
    })
}

pub(super) struct Move {
    pub name: &'static str,
    pub description: &'static str,
    pub reference: u16,
    pub kind: u8,
    pub special: bool,
    pub power: u8,
    pub pp: u8,
    pub hits: u8,
}

// The reference supplies targeting, presentation and accuracy metadata,
// never a second move or another PP debit.
pub(super) const MOVES: [Move; 5] = [
    Move {
        name: "Tisse Ombre",
        description: "Tire à 4 cases en ligne droite.\nLa cible ne peut plus se déplacer\npendant un tour, mais peut attaquer.",
        reference: 127,
        kind: 14,
        special: false,
        power: 8,
        pp: 9,
        hits: 1,
    },
    Move {
        name: "Feu Ensorcelé",
        description: "Touche un ennemi à 2 cases ou moins\net baisse son Attaque Spéciale\nd'un niveau.",
        reference: 190,
        kind: 2,
        special: true,
        power: 7,
        pp: 10,
        hits: 1,
    },
    Move {
        name: "Sheauriken",
        description: "Lance deux jets d'eau sur la même\ncible, à 4 cases en ligne droite.\nChaque jet peut manquer son but.",
        reference: 310,
        kind: 3,
        special: true,
        power: 2,
        pp: 8,
        hits: 2,
    },
    Move {
        name: "Vif Roc",
        description: "Frappe un ennemi à une ou deux\ncases devant le lanceur.",
        reference: 190,
        kind: 13,
        special: false,
        power: 4,
        pp: 11,
        hits: 1,
    },
    Move {
        name: "Explonuit",
        description: "Frappe tous les ennemis autour\ndu lanceur. Peut aussi baisser\nleur Précision d'un niveau.",
        reference: 436,
        kind: 16,
        special: true,
        power: 8,
        pp: 7,
        hits: 1,
    },
];

pub(super) fn apply(table: &mut [u8]) -> io::Result<()> {
    if table.len() != 559 * 26 {
        return Err(invalid("wrong move count"));
    }
    let rows = table.as_chunks_mut::<26>().0;
    for (spec, id) in MOVES.iter().zip(FIRST..=LAST) {
        let reference = &rows[usize::from(spec.reference)];
        let row = &rows[usize::from(id)];
        if half(row, 22) != id
            || row[2..6] != [0, 2, 115, 0]
            || half(reference, 22) != spec.reference
            || reference[4] != [0x52, 0x40, 0x52, 0x40, 0x20][usize::from(id - FIRST)]
        {
            return Err(invalid("unexpected signature slot"));
        }
    }
    for (spec, id) in MOVES.iter().zip(FIRST..=LAST) {
        let reference = rows[usize::from(spec.reference)];
        let row = &mut rows[usize::from(id)];
        *row = reference;
        row[..4].copy_from_slice(&[spec.power, 0, spec.kind, u8::from(spec.special)]);
        row[8] = spec.pp;
        row[13] = spec.hits;
        row[22..24].copy_from_slice(&id.to_le_bytes());
    }
    Ok(())
}
