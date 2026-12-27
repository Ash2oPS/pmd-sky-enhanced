//! Read-only live values. Metadata is never reconstructed from undiscovered terrain.
use super::super::{
    compositor,
    memory::{BG, BG_EXT, Memory},
};
pub use crate::world::dungeon::conditions::Conditions;
pub use crate::world::dungeon::party::{Member, Party};
use crate::world::{Scene, secondary::party as secondary};
pub const DECOR_LEN: usize = crate::world::dungeon::decor::DECOR_LEN;
pub const MAP_WIDTH: usize = 224;
pub const MAP_HEIGHT: usize = 128;

pub struct Readout {
    party: Option<Party>,
    prior_panel: Option<secondary::Witness>,
    marker: Option<(usize, usize)>,
    colors: Box<[u32]>,
    decor: Box<[u32]>,
    decor_live: bool,
    decor_key: Option<u64>,
    revision: u32,
    map: bool,
    panel: Option<secondary::Panel>,
    conditions: [Option<Conditions>; 4],
}
impl Default for Readout {
    fn default() -> Self {
        Self {
            party: None,
            prior_panel: None,
            marker: None,
            colors: vec![0; MAP_WIDTH * MAP_HEIGHT].into_boxed_slice(),
            map: false,
            decor: vec![0; DECOR_LEN].into_boxed_slice(),
            decor_live: false,
            decor_key: None,
            revision: 0,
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

    /// One structural revision per published room, independent of scrolling.
    pub fn decor(&self) -> Option<(u32, &[u32])> {
        self.decor_live.then_some((self.revision, &self.decor))
    }

    pub fn secondary_map(&self) -> bool {
        self.panel.is_some_and(|p| p.map.is_some())
    }

    pub(super) fn clear(&mut self) {
        if !self.decor_live {
            self.decor_key = None;
        }
        self.decor_live = false;
        self.map = false;
        self.prior_panel = self.panel.take().map(|p| p.witness);
        self.conditions = [None; 4];
        self.party = None;
        self.marker = None;
    }
    pub(super) fn sample(
        &mut self,
        scene: &Scene<'_>,
        memory: &Memory,
        io: &[u8],
        ram: &[u8],
        continuous: bool,
    ) {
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
                room.delayed_marker(),
                self.prior_panel.as_ref().filter(|_| continuous),
            )
        {
            self.panel = Some(panel);
            self.party = Some(party);
        }
        if let Some(party) = self.party {
            self.conditions = room.conditions(&party);
            if let Some(key) = room.decor_key(io) {
                if self.decor_key == Some(key) {
                    self.decor_live = true;
                } else if room.decor(
                    io,
                    |at| memory.tile_row(BG[0], at, false) as u32,
                    |i| memory.color(0, false, i),
                    &mut self.decor,
                ) {
                    self.decor_key = Some(key);
                    self.revision = self.revision.wrapping_add(1).max(1);
                    self.decor_live = true;
                }
            }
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
