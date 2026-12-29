//! Exercise the public selector against real directories even on a host
//! with no local cartridge, fonts, graphics or player profiles.
use super::*;
use crate::{
    machine::Machine,
    selection::{
        Input::{self, *},
        Menu, Outcome,
    },
};

fn stay(menu: &mut Menu, m: &mut Machine, when: impl IntoIterator<Item = Input>) {
    for event in when {
        assert!(matches!(menu.handle(event, m), Outcome::Stay));
        assert_eq!((m.frames(), m.cycles(), m.revision()), (0, 0, 0));
    }
}

fn setup(count: u64) -> (tempfile::TempDir, Machine, Catalog) {
    let directory = tempfile::tempdir().unwrap();
    let m = machine(&[]);
    let catalog = Catalog::new(directory.path(), m.fingerprint());
    for i in 1..=count {
        slot(&catalog, &id(i)).commit(&normal(i as u32)).unwrap();
    }
    (directory, m, catalog)
}

#[test]
fn edit_keeps_its_identity_across_pages_and_rejects_bad_drafts() {
    let (dir, mut m, c) = setup(9);
    let mut menu = Menu::new(dir.path(), &m);
    stay(
        &mut menu,
        &mut m,
        [
            Right,
            Right,
            Down,
            Manage,
            Confirm,
            Rename("  ".into()),
            New,
        ],
    );
    assert!(menu.editing().is_some());
    stay(&mut menu, &mut m, [Rename("Nom / chemin".into())]);
    assert!(menu.editing().is_some());
    stay(&mut menu, &mut m, [Rename("Équipe n°8".into())]);
    assert!(menu.editing().is_some());
    stay(
        &mut menu,
        &mut m,
        [Rename("Les éclaireurs".into()), Manage, Down, Confirm],
    );
    assert_eq!(row(&c, 8).name, "Les éclaireurs");
    assert_eq!(row(&c, 10).parent, Some(8));
    stay(&mut menu, &mut m, [Left]);
    let Outcome::Play(store) = menu.handle(Confirm, &mut m) else {
        panic!("missing selected row")
    };
    assert_eq!(store.generation(), 1);
    assert_eq!(m.save(), normal(7).raw());
}

#[test]
fn exit_a_busy_notice_rereads_before_another_explicit_open() {
    let (dir, mut m, c) = setup(1);
    let writer = slot(&c, MAIN);
    let mut menu = Menu::new(dir.path(), &m);
    stay(&mut menu, &mut m, [Confirm]);
    drop(writer);
    stay(&mut menu, &mut m, [Back]);
    assert!(matches!(menu.handle(Confirm, &mut m), Outcome::Play(_)));
    assert_eq!(m.save(), normal(1).raw());
}

#[test]
fn an_old_confirmation_cannot_archive_a_changed_row() {
    let (dir, mut m, c) = setup(1);
    let mut menu = Menu::new(dir.path(), &m);
    stay(
        &mut menu,
        &mut m,
        [Manage, Down, Down, Down, Confirm, Right],
    );
    c.rename(&row(&c, 1), "Renommée ailleurs").unwrap();
    stay(&mut menu, &mut m, [Confirm, Back]);
    assert!(!row(&c, 1).archived);
    assert_eq!(row(&c, 1).name, "Renommée ailleurs");
    stay(
        &mut menu,
        &mut m,
        [Manage, Down, Down, Down, Confirm, Scroll(2), Confirm, Back],
    );
    assert!(!row(&c, 1).archived);
    stay(
        &mut menu,
        &mut m,
        [Manage, Down, Down, Down, Confirm, Right, Confirm],
    );
    assert!(row(&c, 1).archived);
    stay(&mut menu, &mut m, [Manage, Confirm]);
    assert!(!row(&c, 1).archived);
    assert_eq!(slot(&c, MAIN).latest().unwrap().raw(), normal(1).raw());
}

#[test]
fn a_new_game_never_clones_the_selected_slot_or_an_unplayed_start() {
    let (dir, mut m, c) = setup(2);
    let mut menu = Menu::new(dir.path(), &m);
    stay(&mut menu, &mut m, [Down]);
    let Outcome::Play(store) = menu.handle(New, &mut m) else {
        panic!("new game rejected")
    };
    assert_eq!(store.generation(), 0);
    assert!(m.save().iter().all(|&b| b == 255));
    drop(store);
    assert_eq!(c.list().unwrap().entries.len(), 2);
    assert_eq!(slot(&c, MAIN).latest().unwrap().raw(), normal(1).raw());
    assert_eq!(slot(&c, &id(2)).latest().unwrap().raw(), normal(2).raw());
}

#[test]
fn unavailable_profile_is_not_a_blank_save() {
    let (dir, mut m, _) = setup(0);
    let missing = dir.path().join("not-created");
    let mut menu = Menu::new(&missing, &m);
    stay(&mut menu, &mut m, [New, Confirm, Manage]);
    assert!(!missing.exists());
    assert!(matches!(menu.handle(Back, &mut m), Outcome::Quit));
}
