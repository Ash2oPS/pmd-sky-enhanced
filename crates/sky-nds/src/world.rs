//! Read-only, per-frame scene views. No addresses cross the presentation boundary.
pub(crate) mod dialogue_faces;
pub(crate) mod dungeon;
mod ground;
pub(crate) mod letters;
pub(crate) mod portrait;
pub(crate) mod role;
pub(crate) mod secondary;
pub(crate) mod windows;

use dungeon::Dungeon;
pub(crate) use dungeon::moves;
pub(crate) use ground::Ground;
pub(crate) use ground::Pulse;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum MapKey {
    Ground(u64),
    Dungeon(u64),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Part {
    pub key: u64,
    pub attrs: [u16; 3],
    pub x: i32,
    pub y: i32,
}

#[allow(clippy::large_enum_variant)] // Borrowed and stack-local, never queued or boxed per frame.
pub(crate) enum Scene<'a> {
    Ground(Ground<'a>),
    Dungeon(Dungeon<'a>),
}

impl<'a> Scene<'a> {
    pub fn read(
        ram: &'a [u8],
        io: &[u8],
        mut bg: impl FnMut(usize) -> u16,
        previous: Option<(u64, (i32, i32))>,
    ) -> Option<Self> {
        if let Some(map) = Ground::scanout(ram, io, &mut bg, previous) {
            return Some(Self::Ground(map));
        }
        let d = Dungeon::probe(ram, io, bg)?;
        let (x, y) = d.camera();
        d.extension(x + 128, y + 96)?;
        d.entry(x + 128, y + 96)?;
        Some(Self::Dungeon(d))
    }
    pub fn key(&self) -> MapKey {
        match self {
            Self::Ground(g) => MapKey::Ground(g.identity()),
            Self::Dungeon(g) => MapKey::Dungeon(g.identity()),
        }
    }
    pub fn camera(&self) -> (i32, i32) {
        match self {
            Self::Ground(g) => g.camera(),
            Self::Dungeon(g) => g.camera(),
        }
    }
    pub fn size(&self) -> (i32, i32) {
        match self {
            Self::Ground(g) => g.bounds(),
            Self::Dungeon(g) => g.bounds(),
        }
    }
    pub fn has_near(&self) -> bool {
        matches!(self, Self::Ground(g) if g.layers().contains(&2))
    }
    pub fn entry(&self, layer: usize, x: i32, y: i32) -> Option<(u16, bool)> {
        match self {
            Self::Ground(g) => g.entry(layer, x, y).map(|p| (p, false)),
            Self::Dungeon(g) if layer == 3 => g.extension(x, y),
            _ => None,
        }
    }
    pub fn actors(&self) -> usize {
        match self {
            Self::Ground(g) => g.actors().count(),
            Self::Dungeon(d) => d.actors().count(),
        }
    }
    pub fn parts(&self, mut add: impl FnMut(Part)) {
        macro_rules! visit {
            ($map:expr) => {
                for p in $map.fragments() {
                    add(Part {
                        key: p.identity,
                        attrs: p.attributes,
                        x: p.x,
                        y: p.y,
                    });
                }
            };
        }
        match self {
            Self::Ground(g) => {
                visit!(g);
                for p in g.shadows() {
                    add(Part {
                        key: p.identity,
                        attrs: p.attributes,
                        x: p.x,
                        y: p.y,
                    });
                }
            }
            Self::Dungeon(g) => {
                visit!(g);
            }
        }
    }
}
