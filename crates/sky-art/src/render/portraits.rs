//! Portraits follow confirmed guest frames. Interpolation and wall time never
//! extend or advance an expression. Missing slots clear their own state.
#![forbid(unsafe_code)]
use super::library::{FACE, Faces, Forms};
use sky_nds::machine::Machine;
use sky_nds::video::presentation::{Conditions as State, Member, Party, PortraitRequest, Readout};
use std::sync::Arc;

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mood {
    Idle,
    Hurt,
    Frail,
    Celebrate,
    Recover,
    Dizzy,
    Asleep,
    Stunned,
    Sad,
    Angry,
}

impl Mood {
    // Stay on the same monster and form. Never borrow another member's pose.
    fn options(self) -> &'static [u8] {
        match self {
            Self::Idle => &[0],
            Self::Hurt => &[2, 17, 12, 4, 0],
            Self::Frail => &[4, 5, 16, 2, 0],
            Self::Celebrate => &[10, 1, 11, 0],
            Self::Recover => &[1, 11, 0],
            Self::Dizzy => &[13, 17, 4, 5, 0],
            Self::Asleep => &[16, 13, 5, 0],
            Self::Stunned => &[17, 12, 4, 0],
            Self::Sad => &[5, 4, 16, 0],
            Self::Angry => &[3, 9, 4, 0],
        }
    }

    fn from_status(active: u32) -> Self {
        if active & (State::SLEEP | State::NIGHTMARE | State::YAWNING | State::NAPPING) != 0 {
            Self::Asleep
        } else if active
            & (State::CONFUSED
                | State::POISON
                | State::BADLY_POISONED
                | State::CROSS_EYED
                | State::BLINDED
                | State::WHIFFER
                | State::DROPEYE)
            != 0
        {
            Self::Dizzy
        } else if active
            & (State::PARALYSIS
                | State::FROZEN
                | State::WRAPPED
                | State::PETRIFIED
                | State::IMMOBILIZED
                | State::FLINCHED
                | State::PAUSED
                | State::CONSTRICTION)
            != 0
        {
            Self::Stunned
        } else if active & (State::TAUNTED | State::BURN) != 0 {
            Self::Angry
        } else if active != 0 {
            Self::Sad
        } else {
            Self::Idle
        }
    }
}

#[derive(Default)]
struct Reaction {
    prior: Option<Member>,
    hurt: u64,
    celebrate: u64,
    recover: u64,
    critical: bool,
}

impl Reaction {
    fn update(&mut self, now: u64, member: Member, status: u32) -> Mood {
        if let Some(old) = self.prior.filter(|p| {
            p.kind == member.kind
                && member.level >= p.level
                && member.level <= p.level.saturating_add(1)
        }) {
            if member.hp < old.hp {
                self.hurt = now.saturating_add(24);
                self.recover = 0;
            } else if member.hp.saturating_sub(old.hp) >= 4 && member.max_hp == old.max_hp {
                self.recover = now.saturating_add(32);
            }
            if member.level > old.level {
                self.celebrate = now.max(self.hurt).saturating_add(72);
            }
        } else {
            *self = Self::default();
        }
        self.prior = Some(member);
        // Hysteresis keeps a single point of passive regeneration from
        // oscillating between normal and worried near the 25% boundary.
        let hp = u32::from(member.hp);
        let max = u32::from(member.max_hp);
        self.critical = 4 * hp <= max || (self.critical && 10 * hp < 3 * max);
        if now < self.hurt {
            Mood::Hurt
        } else if now < self.celebrate {
            Mood::Celebrate
        } else if self.critical {
            Mood::Frail
        } else if status != 0 {
            Mood::from_status(status)
        } else if now < self.recover {
            Mood::Recover
        } else {
            Mood::Idle
        }
    }
}

#[derive(Default)]
struct Team {
    step: Option<u64>,
    floor: u16,
    members: [Reaction; 4],
}

impl Team {
    fn sample(
        &mut self,
        now: u64,
        party: Party,
        conditions: [Option<State>; 4],
    ) -> [Option<(u16, Mood)>; 4] {
        if self.step.and_then(|t| t.checked_add(1)) != Some(now) || self.floor != party.floor {
            self.members = Default::default();
        }
        self.step = Some(now);
        self.floor = party.floor;
        std::array::from_fn(|i| {
            let Some(member) = party.members[i] else {
                self.members[i] = Reaction::default();
                return None;
            };
            let flags = conditions[i].map_or(0, |s| s.active);
            Some((member.kind, self.members[i].update(now, member, flags)))
        })
    }
}

pub struct Portraits {
    pub(super) forms: Forms,
    faces: Option<Arc<Faces>>,
    complete_only: bool,
    pub(super) native: Option<super::native::Panels>,
    team: Team,
    cached: [Option<(u16, Mood)>; 4],
    expressions: [i32; 4],
    pixels: Box<[u32]>,
    scratch: Box<[u32]>,
}

impl Portraits {
    pub(super) fn has_faces(&self) -> bool {
        self.faces.is_some()
    }

    pub fn forms(&self) -> &Forms {
        &self.forms
    }
    pub(super) fn new(
        forms: Forms,
        faces: Option<Arc<Faces>>,
        complete_only: bool,
        sprites: bool,
    ) -> Self {
        Self {
            native: (faces.is_some() || sprites).then(|| super::native::Panels::new(sprites)),
            faces,
            forms,
            complete_only,
            team: Team::default(),
            cached: [None; 4],
            expressions: [0; 4],
            pixels: vec![0; 4 * FACE].into_boxed_slice(),
            scratch: vec![0; FACE].into_boxed_slice(),
        }
    }
    pub fn sample(&mut self, machine: &Machine, readout: &Readout) -> Option<([i32; 4], &[u32])> {
        let party = readout.party()?;
        let members = self
            .team
            .sample(machine.frames(), party, readout.conditions());
        for (i, key) in members.into_iter().enumerate() {
            if self.cached[i] == key {
                continue;
            }
            self.cached[i] = key;
            self.expressions[i] = 0;
            let out = &mut self.pixels[i * FACE..(i + 1) * FACE];
            out.fill(0);
            let Some((kind, mood)) = key else { continue };
            let form = self.forms.actor(kind, Some(i as u8));
            let preview = form.is_some() && self.forms.team[i] == form;
            let standin = machine.uses_portrait_standin(kind);
            let matching = standin
                && self
                    .faces
                    .as_ref()
                    .zip(form)
                    .is_some_and(|(lib, id)| lib.has_neutral(id));
            for &emotion in mood.options() {
                let native_first = self.complete_only && !preview && !standin;
                if native_first && machine.portrait(kind, emotion, out) {
                    self.expressions[i] = i32::from(emotion) + 1;
                    break;
                }
                let found = self
                    .faces
                    .as_ref()
                    .zip(form)
                    .is_some_and(|(lib, id)| lib.draw(id, emotion, false, out));
                if found
                    || (!preview
                        && !matching
                        && !native_first
                        && machine.portrait(kind, emotion, out))
                {
                    self.expressions[i] = i32::from(emotion) + 1;
                    break;
                }
            }
        }
        Some((self.expressions, &self.pixels))
    }

    /// Keep a genuine native expression ahead of an unrelated drawing.
    pub fn replacement(&mut self, machine: &Machine, request: PortraitRequest) -> Option<&[u32]> {
        let faces = self.faces.as_ref()?;
        let id = self.forms.resolve(request.kind)?;
        let standin = machine.uses_portrait_standin(request.kind);
        if self.complete_only
            && !standin
            && machine.portrait(request.kind, request.expression, &mut self.scratch)
        {
            return None;
        }
        if faces.draw(id, request.expression, request.mirrored, &mut self.scratch)
            // The quiz requests Happy with native fallback disabled. For
            // an extra species even that native expression belongs to a
            // different character. Keep the chosen identity throughout.
            || (request.expression != 0
                && (standin
                    || (!self.complete_only && request.allow_default
                        && !machine.portrait(request.kind, request.expression, &mut self.scratch)))
                && faces.draw(id, 0, request.mirrored, &mut self.scratch))
        {
            Some(&self.scratch)
        } else {
            None
        }
    }
}
