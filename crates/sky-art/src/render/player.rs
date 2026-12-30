//! Reuse an installed pack in the existing save preview. A large catalogue
//! loads on the manager's worker. Only complete revisions are visible.
use super::{Action, Costumes, Drawing, DungeonArt, Faces, Forms};
use crate::Manager;
use sky_nds::{
    machine::Machine,
    selection::{Menu, PartyArt},
};
use std::{path::Path, sync::Arc};

pub fn player_menu(root: &Path, machine: &Machine) -> Menu {
    player_menu_with_art(root, root, machine)
}

/// Windows keeps saves in a subdirectory of the shared art and settings root.
pub fn player_menu_with_art(home: &Path, art_root: &Path, machine: &Machine) -> Menu {
    if !machine.has_families() {
        return Menu::new(home, machine);
    }
    let forms = Forms::from_machine(machine);
    let manager = Manager::new(art_root, forms.clone());
    Menu::new(home, machine).with_party_art(Box::new(Previews {
        manager,
        forms,
        seen: 0,
        portraits: None,
        costumes: None,
    }))
}

struct Previews {
    manager: Manager,
    forms: Forms,
    seen: u64,
    portraits: Option<Arc<Faces>>,
    costumes: Option<Costumes>,
}

impl PartyArt for Previews {
    fn refresh(&mut self) -> bool {
        let Some(active) = self.manager.active(&mut self.seen) else {
            return false;
        };
        let bundle = active.bundle;
        self.portraits = bundle
            .as_ref()
            .filter(|_| active.faces != 0)
            .and_then(|b| b.faces.clone());
        self.costumes = bundle
            .filter(|_| active.sprites)
            .and_then(|b| b.motions)
            .map(|motions| Costumes {
                forms: self.forms.clone(),
                motions,
            });
        true
    }

    fn portrait(&self, kind: u16, expression: u8, pixels: &mut [u32]) -> bool {
        self.portraits
            .as_ref()
            .zip(self.forms.resolve(kind))
            .is_some_and(|(faces, form)| faces.draw(form, expression, false, pixels))
    }
}

impl DungeonArt for Previews {
    fn drawing(&self, action: Action) -> Option<Drawing<'_>> {
        self.costumes.as_ref()?.drawing(action)
    }
}
