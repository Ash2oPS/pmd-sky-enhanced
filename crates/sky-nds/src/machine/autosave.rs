//! Native, independently reloadable checkpoints for the player.
use super::Machine;
use crate::{
    boot::{half, word},
    storage::NativeStore,
    summary::{self, SaveDetails},
};
pub(super) mod dungeon;
mod ground;
mod serializer;
use serializer::Serializer;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Point {
    Floor(u8, u8),
    Ground(u16),
}

/// One tracker per open playthrough, never attached to the replay tools.
/// A selection, a menu, a held key or an unfinished load is not an arrival.
pub(crate) struct Tracker {
    previous: Option<Point>,
    revision: u64,
    changed: Option<u64>,
    interrupting: Option<SaveDetails>,
}

impl Tracker {
    pub(crate) fn new(machine: &Machine, initial: Option<&SaveDetails>) -> Self {
        let bytes = machine.save();
        let previous = match summary::read_auto(bytes).interruption {
            summary::Interruption::Active => Some(Point::Floor(bytes[0x1ea2c], bytes[0x1ea2d])),
            summary::Interruption::Normal => Some(Point::Ground(
                initial
                    .and_then(|s| s.ground)
                    .map_or_else(|| half(bytes, 0x38 + 48), |g| g.0),
            )),
            _ => None,
        };
        Self {
            previous,
            revision: machine.revision(),
            changed: None,
            interrupting: None,
        }
    }

    pub(crate) fn observe(&mut self, machine: &Machine, store: &mut NativeStore) {
        let frame = machine.frames();
        let ram = &machine.hw.mem.bytes;
        if machine.hw.cart.overlays.len() != 36 || machine.failed.is_some() {
            return;
        }
        if self.revision != machine.revision() {
            self.revision = machine.revision();
            if self
                .changed
                .is_none_or(|last| frame.saturating_sub(last) > 8)
            {
                // The native interruption can pause for more than eight
                // frames between its floor record and the two normal records.
                // The scene is already gone by then. Keep the same team
                // throughout, until control returns to a playable room.
                let info = self
                    .interrupting
                    .clone()
                    .or_else(|| dungeon::details(machine))
                    .unwrap_or_else(|| SaveDetails {
                        party: summary::live_party(machine),
                        ..Default::default()
                    });
                store.set_manual_details(info);
            }
            self.changed = Some(frame);
            return;
        }
        if !machine.save_idle()
            || !store.autosave_enabled()
            || self
                .changed
                .is_some_and(|last| frame.saturating_sub(last) <= 8)
        {
            return;
        }
        match word(ram, 0xafad4) {
            14 => {
                let Some((id, n)) = dungeon::floor(machine) else {
                    return;
                };
                if dungeon::interrupting(machine) {
                    if self.interrupting.is_none() {
                        self.interrupting = dungeon::details(machine);
                    }
                    return;
                }
                if self.interrupting.is_some() && dungeon::ready(machine) {
                    self.interrupting = None
                }
                let here = Point::Floor(id, n);
                if self.previous == Some(here) || !dungeon::ready(machine) {
                    return;
                }
                if let Some((writer, details)) = dungeon::prepare(machine) {
                    self.previous = Some(here);
                    let _ = store.prepare_automatic(move || {
                        Some((dungeon::serialize(writer, &details)?, details))
                    });
                }
            }
            13 => {
                let Some((map, place)) = ground::arrival(machine) else {
                    return;
                };
                self.interrupting = None;
                let here = Point::Ground(map);
                if self.previous == Some(here) {
                    return;
                }
                let writer = Serializer::new(machine);
                let details = SaveDetails {
                    ground: Some((map, place)),
                    party: summary::live_party(machine),
                    ..Default::default()
                };
                self.previous = Some(here);
                let _ =
                    store.prepare_automatic(move || Some((ground::serialize(writer)?, details)));
            }
            _ => {}
        }
    }
}
