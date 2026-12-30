//! Extend the native quiz without replacing its questions, RNG, windows,
//! keyboard, aura, or partner confirmation. Only the family profile opts in.
use super::{Form, main_ram, messages::Changes};
use crate::{
    boot::{MAIN, half, invalid, word},
    memory::Memory,
};
use std::io;

mod questions;
use questions::BRANCHES;
#[cfg(test)]
mod tests;

struct Question {
    prompt: &'static str,
    options: [(&'static str, u8, usize); 3],
}

struct Branch {
    base: u16,
    partner: u16,
    kind: u8,
    questions: [Question; 2],
    result: &'static str,
}

// Keep the full set of original personalities for each gender. A follow-up
// is about the leading trait, never the species, a date or a random roll.
// Native order: hardy, docile, brave, jolly, impish, naive, timid, hasty,
// sassy, calm, relaxed, lonely, quirky, quiet, rash, bold.
const AFFINITY: [usize; 16] = [2, 1, 3, 4, 4, 3, 1, 2, 4, 0, 0, 0, 1, 0, 2, 3];
// Each block is a question followed by three choices. These refer only to
// unused, verified placeholder labels, not inserted offsets in the index.
const BLOCKS: [usize; 10] = [
    16790, 16794, 16798, 16802, 16806, 17047, 17051, 17055, 17189, 17193,
];
const RESULTS: usize = 2844;
const BEGIN: u32 = 0x0238_b3d0;
const PROMPT: u32 = 0x0238_b444;
const ANSWER: u32 = 0x0238_b4b0;
const SCORE: u32 = 0x0238_b6e4;
const ADVANCE: u32 = 0x0238_b7a0;
const RESULT: u32 = 0x0238_b80c;
const DESCRIPTION: u32 = 0x0238_b828;
const PORTRAIT: u32 = 0x0238_b880;
const REVEAL: u32 = 0x0238_b900;
const SAVE_HERO: u32 = 0x0238_bed8;
const HERO_TYPE: u32 = 0x0238_c3e0;
const PARTNERS: u32 = 0x0238_c4cc;
const VOICE: u32 = 0x0204_8c6c;
const POINTER: usize = 0x38_d9e0;
const SIZE: usize = 0x428;
const CHOICES: usize = 0x374;

pub(super) fn messages(changes: &mut Changes, data: &[u8], forms: &[Form]) -> io::Result<()> {
    for (i, branch) in BRANCHES.iter().enumerate() {
        let form = forms
            .iter()
            .find(|f| f.primary == branch.base && f.parent == 0 && f.types[0] == branch.kind)
            .ok_or_else(|| invalid("unknown quiz result"))?;
        for (j, question) in branch.questions.iter().enumerate() {
            let block = BLOCKS[i * 2 + j];
            changes.unused(data, block, question.prompt)?;
            for (k, (option, _, _)) in question.options.iter().enumerate() {
                changes.unused(data, block + 1 + k, option)?;
            }
        }
        changes.unused(data, RESULTS + 2 * i, branch.result)?;
        changes.unused(
            data,
            RESULTS + 2 * i + 1,
            &format!("[R][CN]... un [CS:K]{}[CR]![W:60]", form.name),
        )?;
    }
    Ok(())
}

const MARKERS: [(u32, u32); 12] = [
    (BEGIN, 0xebf20370),
    (PROMPT, 0xe5872014),
    (ANSWER, 0xe5940000),
    (SCORE, 0xe0821001),
    (ADVANCE, 0xe5832024),
    (RESULT, 0xe59f1824),
    (DESCRIPTION, 0xe3a01008),
    (PORTRAIT, 0xebf308a1),
    (REVEAL, 0xe3a03000),
    (SAVE_HERO, 0xe28d004c),
    (HERO_TYPE, 0xe1a00004),
    (PARTNERS, 0xe5922370),
];

pub(super) fn verify(cart: &crate::boot::Cartridge) -> io::Result<()> {
    let overlay = &cart.overlays[13];
    let code = cart
        .bytes
        .get(overlay.source.clone())
        .ok_or_else(|| invalid("missing quiz overlay"))?;
    if overlay.target.start != 0x0238_ac80
        || code.len() != 0x2e80
        || MARKERS
            .iter()
            .any(|&(addr, v)| word(code, (addr - overlay.target.start) as usize) != v)
        || word(
            &cart.bytes[cart.arm9.source.clone()],
            (VOICE - MAIN) as usize,
        ) != 0xe59f00b0
    {
        return Err(invalid("unexpected personality test layout"));
    }
    Ok(())
}

#[inline]
pub(super) fn boundary(pc: u32) -> bool {
    matches!(
        pc,
        BEGIN
            | PROMPT
            | ANSWER
            | SCORE
            | ADVANCE
            | RESULT
            | DESCRIPTION
            | PORTRAIT
            | REVEAL
            | SAVE_HERO
            | HERO_TYPE
            | PARTNERS
            | VOICE
    )
}

// State belongs to one boot and one allocation of overlay 13. Until the
// eight ordinary answers are complete the native scoring path is untouched.
#[derive(Default)]
pub(super) struct Quiz {
    origin: usize,
    branch: usize,
    phase: u8,
    affinity: u8,
    pronounced: bool,
    chosen: Option<u16>,
}

fn branch(points: &[u8], deck: &[u8]) -> usize {
    let high = points.iter().copied().max().unwrap_or_default();
    // Break equal scores in the order of the already-drawn traits.
    let mut order = deck.iter().map(|&q| usize::from(q / 4)).chain(0..16);
    let first = order
        .clone()
        .find(|&i| points.get(i) == Some(&high))
        .unwrap_or(0);
    // For a trusting personality, distinguish the way they react by
    // considering the strongest accompanying trait as well.
    if first == 5 {
        let next = points
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != 5)
            .map(|(_, &v)| v)
            .max()
            .unwrap_or(0);
        if next > 0
            && let Some(i) = order.find(|&i| i != 5 && points.get(i) == Some(&next))
        {
            return AFFINITY[i];
        }
    }
    AFFINITY[first]
}

fn outcome(
    candidate: usize,
    score: u8,
    pronounced: bool,
    personality: usize,
    gender: u8,
) -> Option<u16> {
    if gender > 1
        || personality >= 16
        || (score != 4 && !(score == 3 && pronounced && AFFINITY[personality] == candidate))
    {
        return None;
    }
    Some(BRANCHES.get(candidate)?.base + 600 * u16::from(gender))
}

fn partners(mem: &mut Memory, at: usize, mask: u32, rotation: usize) {
    // The verified layout leaves 32 halfwords between the count and portrait.
    // With one incompatible type, at most 25 of the 26 species can appear.
    let count = word(&mem.bytes, at + 0x370) as usize;
    if !(1..=21).contains(&count) || mask == 0 {
        return;
    }
    let start = at + CHOICES;
    let mut extras = [0u16; 5];
    let mut added = 0;
    for step in 0..BRANCHES.len() {
        let option = &BRANCHES[(rotation + step) % BRANCHES.len()];
        let types = if option.base == 537 {
            (1 << (4 - 1)) | (1 << (10 - 1))
        } else {
            1 << (option.kind - 1)
        };
        if mask & types == 0 {
            extras[added] = option.partner;
            added += 1;
        }
    }
    // Interleave with the existing deck, keeping its order and initial
    // cursor. Reuse its roll so this menu consumes no additional randomness.
    let n = count + added;
    let mut old = count;
    for dst in (0..n).rev() {
        let value = if added > 0 && dst == (2 * added - 1) * n / (2 * (n - count)) {
            added -= 1;
            extras[added]
        } else {
            old -= 1;
            half(&mem.bytes, start + 2 * old)
        };
        mem.store::<2>(start + 2 * dst, u32::from(value));
    }
    mem.store::<4>(at + 0x370, n as u32);
}

impl Quiz {
    pub(super) fn dispatch(&mut self, mem: &mut Memory, r: &mut [u32; 16]) {
        let pc = r[15];
        if pc == VOICE {
            // Choose an existing script voice without changing the saved
            // species. The engine's default is the middle voice.
            r[1] = match r[1] {
                1140 | 1150 => 733,
                543 | 546 => 7,
                other => other,
            };
            return;
        }
        let b = &mem.bytes;
        if word(b, 0x38c038) != MAIN + POINTER as u32 || word(b, 0x38b3d0) != 0xebf20370 {
            return;
        }
        let Some(at) = main_ram(word(b, POINTER), SIZE) else {
            return;
        };
        if pc == BEGIN {
            *self = Self {
                origin: at,
                ..Default::default()
            };
            return;
        }
        if at == 0 || at != self.origin {
            return;
        }
        let q = &b[at..at + SIZE];
        let step = word(q, 0x24);
        match pc {
            ADVANCE if step == 8 && r[2] == 9 && r[3] == MAIN + at as u32 => {
                if self.phase == 0 {
                    self.branch = branch(&q[0x34..0x44], &q[0x55..0x5d]);
                    self.pronounced = q[0x34..0x44].iter().any(|&v| v >= 8);
                }
                if self.phase < 2 {
                    self.phase += 1;
                    // Reuse the eighth question's window, not its contents.
                    r[2] = 8;
                } else {
                    self.phase = 3;
                }
            }
            PROMPT | ANSWER | SCORE if step == 8 && (1..=2).contains(&self.phase) => {
                let i = self.branch * 2 + usize::from(self.phase - 1);
                let text_id = BLOCKS[i] as u32 + 1;
                match pc {
                    PROMPT => {
                        r[5] = 3;
                        r[6] = text_id;
                    }
                    ANSWER if r[7] < 3 => r[9] = text_id + 1 + r[7],
                    SCORE if r[0] < 3 && r[2] == MAIN + at as u32 => {
                        let option = BRANCHES[self.branch].questions[i % 2].options[r[0] as usize];
                        self.affinity = self.affinity.saturating_add(option.1);
                        let stat = 0x34 + option.2;
                        let points = q[stat].saturating_add(1);
                        mem.store::<1>(at + stat, points.into());
                        r[15] = 0x0238_b738;
                    }
                    _ => {}
                }
            }
            RESULT if self.phase == 3 => {
                self.chosen = outcome(
                    self.branch,
                    self.affinity,
                    self.pronounced,
                    r[0] as usize,
                    q[0x5f],
                );
            }
            PARTNERS if r[2] == MAIN + at as u32 && r[6] < 21 => {
                partners(mem, at, r[9], r[6] as usize)
            }
            _ => {
                if let Some(id) = self.chosen {
                    let text = (RESULTS + 2 * self.branch + 1) as u32;
                    match pc {
                        DESCRIPTION => r[2] = text,
                        REVEAL => r[2] = text + 1,
                        PORTRAIT => r[1] = id.into(),
                        HERO_TYPE => r[4] = id.into(),
                        SAVE_HERO => r[3] = id.into(),
                        _ => {}
                    }
                }
            }
        }
    }
}
