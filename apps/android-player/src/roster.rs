//! Select the optional data mount only for a newly opened, verified game.
//! The empty opt-in marker never contains a path, data or commands.
use super::{Cartridge, ENGINE, STORAGE};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub(super) fn select(root: &Path, game: Cartridge) -> Result<(Cartridge, PathBuf), i32> {
    let marker = root.join("use-families");
    match marker.symlink_metadata() {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok((game, root.to_owned())),
        Ok(meta) if meta.is_dir() => {}
        _ => return Err(STORAGE),
    }
    let game = game.with_families().map_err(|_| ENGINE)?;
    let home = root.join("families");
    if let Err(e) = fs::create_dir(&home)
        && e.kind() != ErrorKind::AlreadyExists
    {
        return Err(STORAGE);
    }
    if !home.symlink_metadata().is_ok_and(|info| info.is_dir()) {
        return Err(STORAGE);
    }
    Ok((game, home))
}

#[test]
#[ignore = "requires verified private cartridge and a fresh scratch directory"]
fn original_and_families_remain_separate_when_toggled() {
    let path = |key| PathBuf::from(std::env::var_os(key).expect("missing local test input"));
    let root = path("SKY_FAMILIES_SCRATCH");
    let source = path("SKY_FAMILIES_SOURCE");
    assert!(root.is_absolute() && source.is_absolute());
    fs::create_dir(&root).unwrap();
    let load = || super::cartridge::load(&source, false).unwrap();
    let (base, home) = select(&root, load()).unwrap();
    let id = base.fingerprint;
    assert_eq!(home, root);
    assert!(!base.has_families());
    drop(base);
    let marker = root.join("use-families");
    fs::write(root.join("test"), b"original").unwrap();
    fs::create_dir(&marker).unwrap();
    let (extra, home) = select(&root, load()).unwrap();
    assert!(extra.has_families() && id != extra.fingerprint);
    assert_eq!(home, root.join("families"));
    fs::write(home.join("test"), b"extra").unwrap();
    drop(extra);
    fs::remove_dir(&marker).unwrap();
    assert_eq!(select(&root, load()).unwrap().0.fingerprint, id);
    fs::create_dir(&marker).unwrap();
    assert!(select(&root, load()).unwrap().0.has_families());
    assert_eq!(fs::read(root.join("test")).unwrap(), b"original");
    assert_eq!(fs::read(home.join("test")).unwrap(), b"extra");
    fs::remove_dir(&marker).unwrap();
    fs::write(&marker, b"not a marker").unwrap();
    assert!(matches!(select(&root, load()), Err(STORAGE)));
}
