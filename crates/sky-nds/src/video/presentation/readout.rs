//! Read-only live values. Metadata is never reconstructed from undiscovered terrain.
use super::super::{
    compositor,
    memory::{BG, BG_EXT, Memory},
};
pub use crate::world::dungeon::conditions::Conditions;
pub use crate::world::dungeon::party::{Member, Party};
use crate::world::{Scene, secondary::party as secondary};
pub const MAP_WIDTH: usize = 224;
pub const MAP_HEIGHT: usize = 128;

pub struct Readout {
    party: Option<Party>,
    marker: Option<(usize, usize)>,
    colors: Box<[u32]>,
    map: bool,
    panel: Option<secondary::Panel>,
    conditions: [Option<Conditions>; 4],
}
impl Default for Readout {
    fn default() -> Self {
        Self {
            party: None,
            marker: None,
            colors: vec![0; MAP_WIDTH * MAP_HEIGHT].into_boxed_slice(),
            map: false,
            panel: None,
            conditions: [None; 4],
        }
    }
}
impl Readout {
    pub fn party(&self) -> Option<Party> {
        self.party
    }
    /// Alpha zero denotes a transparent pixel, even for an unexplored area.
    pub fn map(&self) -> Option<&[u32]> {
        self.map.then_some(&self.colors)
    }
    pub fn marker(&self) -> Option<(usize, usize)> {
        self.marker
    }

    /// Live B row to member slot. An empty row is -1. No names are copied.
    pub fn team_rows(&self) -> Option<[i32; 4]> {
        self.panel
            .map(|p| p.rows.map(|r| r.map_or(-1, |r| i32::from(r.slot))))
    }

    pub fn conditions(&self) -> [Option<Conditions>; 4] {
        self.conditions
    }

    pub fn secondary_map(&self) -> bool {
        self.panel.is_some_and(|p| p.map.is_some())
    }

    pub(super) fn clear(&mut self) {
        self.map = false;
        self.panel = None;
        self.conditions = [None; 4];
        self.party = None;
        self.marker = None;
    }
    pub(super) fn sample(&mut self, scene: &Scene<'_>, memory: &Memory, io: &[u8], ram: &[u8]) {
        let Scene::Dungeon(room) = scene else {
            return;
        };
        self.party = room.party();
        if let Some(party) = self.party.or_else(|| room.panel_party())
            && let Some(panel) = secondary::probe(
                ram,
                io,
                &memory.oam,
                |at| memory.half(BG[1], at),
                &party,
                room.pending_scroll(),
            )
        {
            self.panel = Some(panel);
            self.party = Some(party);
        }
        if let Some(party) = self.party {
            self.conditions = room.conditions(&party);
        }
        let Some(map) = room.minimap(io, |at| memory.half(BG[0], at)) else {
            return;
        };
        self.marker = map.leader(&memory.oam);
        self.map = true;
        const PALETTE: usize = 8192 + 512;
        for (y, row) in self
            .colors
            .as_chunks_mut::<MAP_WIDTH>()
            .0
            .iter_mut()
            .enumerate()
        {
            for (x, pixel) in row.iter_mut().enumerate() {
                *pixel = map.index(x, y).map_or(0, |i| {
                    compositor::output(memory.half(BG_EXT[0], PALETTE + 2 * usize::from(i)), 0)
                });
            }
        }
    }
}
