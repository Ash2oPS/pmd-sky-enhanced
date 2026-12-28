//! Both import preflight and session creation share this read-only admission.
//! Never construct a machine, load art, select a profile or open a slot here.
#![forbid(unsafe_code)]
use super::{BAD_ARGUMENT, Cartridge, ENGINE, STORAGE};
use std::fs;
use std::io::{ErrorKind, Read};
use std::path::Path;

fn absent(path: &Path) -> bool {
    fs::symlink_metadata(path).is_err_and(|e| e.kind() == ErrorKind::NotFound)
}

fn directory(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|info| info.is_dir())
}

pub(super) fn load(root: &Path, staged: bool) -> Result<Cartridge, i32> {
    if !root.is_absolute() || !directory(root) {
        return Err(BAD_ARGUMENT);
    }
    // A partial legacy pair is an error. Never silently switch cartridges.
    let child = if staged {
        root.join(".cartridge-pending")
    } else if absent(&root.join("game.nds")) && absent(&root.join("game.sha256")) {
        root.join("cartridge")
    } else {
        root.to_path_buf()
    };
    if !directory(&child) {
        return Err(STORAGE);
    }
    let image = child.join("game.nds");
    let tag = child.join("game.sha256");
    let size = sky_nds::boot::IMAGE_SIZE as u64;
    for (path, lengths) in [(&tag, 64..=66), (&image, size..=size)] {
        let info = fs::symlink_metadata(path).map_err(|_| STORAGE)?;
        if !info.is_file() || !lengths.contains(&info.len()) {
            return Err(BAD_ARGUMENT);
        }
    }
    let mut digest = String::new();
    fs::File::open(tag)
        .map_err(|_| STORAGE)?
        .take(67)
        .read_to_string(&mut digest)
        .map_err(|_| STORAGE)?;
    let hex = digest.trim();
    if digest.len() > 66 || hex.len() != 64 || !hex.bytes().all(|v| v.is_ascii_hexdigit()) {
        return Err(BAD_ARGUMENT);
    }
    Cartridge::open(&image, hex).map_err(|_| ENGINE)
}
