//! A validated, immutable pack can be shared by the installer and both hosts.
//! Only the presentation knows about it. Neither the cartridge nor the native
//! machine's screens, guest time, animation sequence or save are ever changed.

mod library;
mod motions;
mod native;
mod player;
mod portraits;
pub use player::{player_menu, player_menu_with_art};
#[cfg(test)]
mod tests;

pub use library::{FACE, Faces, Form, Forms};
pub use portraits::Portraits;
use sky_nds::video::presentation::{Action, DisplayList, Drawing, DungeonArt};
use std::{io::ErrorKind, path::Path, sync::Arc};

#[cfg(test)]
pub(crate) use library::test_forms;

struct Costumes {
    forms: Forms,
    motions: Arc<motions::Motions>,
}

impl DungeonArt for Costumes {
    fn drawing(&self, a: Action) -> Option<Drawing<'_>> {
        let p = self.motions.pose(
            self.forms.actor(a.kind, a.member)?,
            motions::Request {
                animation: a.animation,
                direction: a.direction,
                frame: a.frame,
                frames: a.frames,
                elapsed: a.elapsed,
                duration: a.duration,
            },
        )?;
        Some(Drawing {
            width: p.width,
            height: p.height,
            anchor_x: p.anchor_x,
            anchor_y: p.anchor_y,
            pixels: p.pixels,
        })
    }
}

/// Open once per revision, never in the render loop. Cloning the handle
/// retains the allocations while an older frame or game still needs them.
#[derive(Clone)]
pub struct Bundle {
    faces: Option<Arc<Faces>>,
    motions: Option<Arc<motions::Motions>>,
    team: [Option<Form>; 4],
}

impl Bundle {
    /// An absent category is optional. A malformed category invalidates the
    /// entire revision, so the caller can keep the previously validated one.
    pub fn open(root: &Path, forms: &Forms) -> Option<Self> {
        let dir = root.join("art");
        if !dir.symlink_metadata().ok()?.is_dir() {
            return None;
        }
        let present = |name| match dir.join(name).symlink_metadata() {
            Ok(meta) => meta.is_file().then_some(true),
            Err(e) if e.kind() == ErrorKind::NotFound => Some(false),
            Err(_) => None,
        };
        let mut forms = forms.clone();
        forms.team = [None; 4];
        if present("team.tsv")? {
            forms.load_preview(root)?;
        }
        let faces = if present("faces.sky")? {
            Some(Arc::new(Faces::open(root, &forms)?))
        } else {
            None
        };
        let motions = if present("motions.sky")? {
            Some(Arc::new(motions::Motions::open(root, &forms)?))
        } else {
            None
        };
        // A laboratory selection is all-or-nothing. Its two consumers share
        // the same exact identities, even when only one is currently visible.
        if faces.is_none() && motions.is_none()
            || !forms.team.iter().flatten().all(|&id| {
                faces.as_ref().is_some_and(|f| f.has_neutral(id))
                    && motions.as_ref().is_some_and(|m| m.covers_team_form(id))
            })
        {
            return None;
        }
        Some(Self {
            faces,
            motions,
            team: forms.team,
        })
    }

    pub fn has_faces(&self) -> bool {
        self.faces.is_some()
    }

    pub fn has_motions(&self) -> bool {
        self.motions.is_some()
    }

    /// 0 keeps the cartridge's portraits, 1 supplies only missing expressions,
    /// 2 prefers the pack. An unrecognized choice safely reverts to 0.
    /// Rebinding invalidates both the party cache and stage history at once.
    pub fn apply(
        bundle: Option<&Self>,
        forms: &Forms,
        faces: u8,
        sprites: bool,
        stage: &mut DisplayList,
    ) -> Portraits {
        let mut lookup = forms.clone();
        lookup.team = bundle.map_or([None; 4], |b| b.team);
        let drawings = bundle
            .filter(|_| sprites)
            .and_then(|b| b.motions.as_ref())
            .map(|m| {
                Box::new(Costumes {
                    forms: lookup.clone(),
                    motions: Arc::clone(m),
                }) as Box<dyn DungeonArt>
            });
        let draw_sprites = drawings.is_some();
        stage.dungeon_lighting(true, drawings);
        // A neutral preview of a different species must not be used in
        // original mode or masquerade as a missing expression in fill mode.
        if faces != 2 {
            lookup.team = [None; 4];
        }
        let library = bundle
            .filter(|_| matches!(faces, 1 | 2))
            .and_then(|b| b.faces.clone());
        Portraits::new(lookup, library, faces == 1, draw_sprites)
    }
}

/// Compatibility entry point for the explicit local team preview.
pub fn dungeon_art(root: &Path, forms: Forms, stage: &mut DisplayList) -> Portraits {
    let bundle = Bundle::open(root, &forms);
    Bundle::apply(bundle.as_ref(), &forms, 2, true, stage)
}
