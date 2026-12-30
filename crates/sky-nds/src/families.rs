//! Prepare the supplied C2SP data for both players. No disk writes.
//! Complete the entire mount before a machine or a save context can use it.
use crate::{
    boot::{Cartridge, MAIN, RAM, half, invalid, word},
    memory::Memory,
};
use roster::{Form, roster};
use std::io;

pub(crate) mod abilities;
mod encounters;
mod faces;
mod growth;
mod learnsets;
mod messages;
mod mount;
mod quiz;
mod roster;
mod signatures;
mod species;

#[cfg(test)]
pub(crate) use crate::machine::family_tests as tests;

impl Cartridge {
    /// Both players use this after cartridge verification. The game keeps
    /// the original EEPROM layout and every existing species and move ID.
    /// Keep the source fingerprint used by existing slots, trials and autos.
    /// A failed mount cannot be handed to the slot selector.
    pub fn for_player(mut self) -> io::Result<Self> {
        if self.families
            || self.arm9.target.start != MAIN
            || self.arm9.source.len() != 752952
            || self.overlays.len() != 36
            || self.arm9.source.end > self.bytes.len()
        {
            return Err(invalid("unsupported player data"));
        }
        let forms = roster()?;
        quiz::verify(&self)?;
        encounters::indices::verify(&self)?;
        let arm = &mut self.bytes[self.arm9.source.clone()];
        for (offset, marker) in [
            (0x14f0c, 0xe3500000),
            (0x50c54, 0xe2811e5e),
            (0x50c74, 0xe2800f97),
            (0x5a1cc, 0xe1dd02ba),
            (0x50504, 0xe59f306c),
            (0x50578, 493),
        ] {
            if word(arm, offset) != marker {
                return Err(invalid("player requires C2SP revision zero"));
            }
        }
        // The adventure log already stores two 1,184-bit sets indexed by
        // national number. Only its final counting loop stopped at 492.
        // Keep a single flag for all forms and genders of the same species.
        let last = forms
            .iter()
            .map(|form| u32::from(form.dex))
            .max()
            .unwrap_or(492);
        if last >= 1184 {
            return Err(invalid("adventure log capacity"));
        }
        arm[0x50578..0x5057c].copy_from_slice(&(last + 1).to_le_bytes());
        species::sprite_sizes(arm, &forms)?;
        species::apply(mount::table(&mut self, b"BALANCE", b"monster.md")?, &forms)?;
        species::talks(
            mount::table(&mut self, b"MESSAGE", b"tbl_talk.tlk")?,
            &forms,
        )?;
        for file in [b"waza_p.bin".as_slice(), b"waza_p2.bin"] {
            let data = mount::table(&mut self, b"BALANCE", file)?;
            signatures::apply(learnsets::definitions(data)?)?;
            learnsets::apply(data, &forms)?;
        }
        mount::rebuild(&mut self, b"BALANCE", b"m_level.bin", |data| {
            growth::apply(data, &forms)
        })?;
        mount::rebuild(&mut self, b"BALANCE", b"mappa_s.bin", encounters::apply)?;
        messages::install(&mut self, &forms)?;
        mount::rebuild(&mut self, b"FONT", b"kaomado.kao", |data| {
            faces::apply(data, &forms)
        })?;
        self.families = true;
        Ok(self)
    }

    pub fn has_families(&self) -> bool {
        self.families
    }
}

const IS_REAL_MOVE: u32 = 0x0201_4f0c;
const SPRING_CANDIDATE: u32 = 0x0205_a1cc;
const ABILITY_NAME: u32 = 0x0205_0c54;
const ABILITY_INFO: u32 = 0x0205_0c74;
const CLAWS_NAME: u32 = 16788;
const CLAWS_INFO: u32 = 16789;

#[inline]
pub(crate) fn boundary(pc: u32) -> bool {
    matches!(
        pc,
        IS_REAL_MOVE
            | SPRING_CANDIDATE
            | ABILITY_NAME
            | ABILITY_INFO
            | encounters::indices::READ
            | encounters::indices::READY
    ) || quiz::boundary(pc)
        || signatures::boundary(pc)
        || abilities::boundary(pc)
}

fn main_ram(addr: u32, length: usize) -> Option<usize> {
    let i = addr.checked_sub(MAIN)? as usize;
    (i.checked_add(length)? <= RAM).then_some(i)
}

fn spring(mem: &mut Memory, r: &[u32; 16]) -> Option<()> {
    let candidate = u16::try_from(r[10]).ok()?;
    let subject = main_ram(r[9], 68)?;
    let ptr = r[13].checked_add(40)?;
    let params = mem.offset::<true>(ptr, false, false)?;
    if mem.offset::<true>(ptr.checked_add(7)?, false, false)? != params + 7 {
        return None;
    }
    let [method, threshold] = species::dusk_gate(
        half(&mem.bytes, subject + 4),
        candidate,
        mem.bytes[subject + 1],
        mem.bytes.get(params..params + 8)?,
    )?;
    mem.store::<2>(params + 2, method.into());
    mem.store::<2>(params + 4, threshold.into());
    Some(())
}

// Only rule-specific facts missing from a native interruption. The adjunct
// is bound to the exact save generation. Never persist pointers or serials.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Effects {
    pub available: u8,
    pub reductions: [u8; 20],
}

#[derive(Default)]
pub(crate) struct Session {
    quiz: quiz::Quiz,
    abilities: abilities::Abilities,
    actions: signatures::Actions,
    pub(crate) pending: Option<(u16, Effects)>,
    // The historical floor probes use the original fixed-length prologue.
    #[cfg(test)]
    pub(crate) native_quiz: bool,
}

impl Session {
    pub(crate) fn effects(&self, mem: &Memory) -> Option<Effects> {
        let scene = abilities::scene::Dungeon::snapshot(mem)?;
        if let Some((floor, stored)) = self.pending
            && floor == scene.key().1
        {
            return Some(stored);
        }
        Some(Effects {
            available: self.abilities.available(&scene),
            reductions: self.actions.reductions(&scene),
        })
    }

    pub(crate) fn dispatch(&mut self, mem: &mut Memory, r: &mut [u32; 16]) {
        match r[15] {
            // Still use the native range check and return sequence.
            IS_REAL_MOVE
                if (u32::from(signatures::FIRST)..=u32::from(signatures::LAST)).contains(&r[0]) =>
            {
                r[15] = 0x0201_4f80
            }
            encounters::indices::READ | encounters::indices::READY => {
                encounters::indices::dispatch(mem, r);
            }
            SPRING_CANDIDATE => {
                spring(mem, r);
            }
            // The first extra ability has its own unused entry. The second
            // would overlap the description of entry zero if left linear.
            ABILITY_NAME if r[1] == u32::from(roster::CLAWS) => r[1] = CLAWS_NAME - 13791,
            ABILITY_INFO if r[0] == u32::from(roster::CLAWS) => r[0] = CLAWS_INFO - 13915,
            pc if quiz::boundary(pc) => {
                #[cfg(test)]
                if self.native_quiz {
                    return;
                }
                self.quiz.dispatch(mem, r);
            }
            _ => {
                let resume = r[15] == abilities::BEGIN_ACTION && self.abilities.restoring;
                self.abilities.dispatch(mem, r);
                self.actions.dispatch(mem, r);
                // Bind to the newly loaded actors at the first valid turn.
                // Before this point the guest may still be rebuilding slots.
                if resume
                    && !self.abilities.restoring
                    && let Some((floor, effects)) = self.pending.take()
                    && let Some(scene) = abilities::scene::Dungeon::read(mem)
                    && scene.key().1 == floor
                {
                    self.abilities.restore_available(&scene, effects.available);
                    self.actions.restore_reductions(&scene, &effects.reductions);
                }
            }
        }
    }
}
