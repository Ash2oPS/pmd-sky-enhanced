//! Read-only live values. Metadata is never reconstructed from undiscovered terrain.
use super::super::{
    compositor,
    memory::{BG, BG_EXT, Memory},
};
use crate::world::Scene;
pub use crate::world::dungeon::party::{Member, Party};
pub const MAP_WIDTH: usize = 224;
pub const MAP_HEIGHT: usize = 128;

pub struct Readout {
    party: Option<Party>,
    marker: Option<(usize, usize)>,
    colors: Box<[u32]>,
    map: bool,
}
impl Default for Readout {
    fn default() -> Self {
        Self {
            party: None,
            marker: None,
            colors: vec![0; MAP_WIDTH * MAP_HEIGHT].into_boxed_slice(),
            map: false,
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

    pub(super) fn clear(&mut self) {
        self.map = false;
        self.party = None;
        self.marker = None;
    }
    pub(super) fn sample(&mut self, scene: &Scene<'_>, memory: &Memory, io: &[u8]) {
        let Scene::Dungeon(room) = scene else {
            return;
        };
        self.party = room.party();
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
