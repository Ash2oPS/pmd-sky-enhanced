//! Smoke test the exact reports from the two offline converters together.
//! An opt-in local cartridge supplies the display font, never a player's saves.
#![cfg(windows)]
use sky_art::{Manager, render::Forms};
use sky_nds::{
    boot::Cartridge,
    machine::Machine,
    selection::options::{Page, Panel},
};
use std::{env, fs, io::Write, path::PathBuf};

fn path(key: &str) -> PathBuf {
    env::var_os(key).expect("explicit laboratory input").into()
}

#[test]
#[ignore = "verified EU cartridge and PackCreditsCheck --fixture output"]
fn installed_credit_names_reach_every_page() {
    let target = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target")
        .canonicalize()
        .unwrap();
    let fixture = path("SKY_CREDIT_FIXTURE").canonicalize().unwrap();
    assert!(fixture.starts_with(&target));
    let root = tempfile::tempdir_in(&target).unwrap();
    let art = root.path().join("art");
    fs::create_dir(&art).unwrap();
    for kind in ["faces", "motions"] {
        for suffix in [".sky", ".sky.credits.txt"] {
            let file = format!("{kind}{suffix}");
            fs::copy(fixture.join(kind).join(&file), art.join(&file)).unwrap();
        }
    }
    fs::write(art.join("team.tsv"), "1\t656\t543\n2\t745\t547\n").unwrap();
    let m = Machine::new(
        Cartridge::open(&path("SKY_MENU_IMAGE"), &env::var("SKY_MENU_SHA").unwrap()).unwrap(),
    );
    let owner = Manager::new(root.path(), Forms::from_machine(&m));
    let state = owner.snapshot();
    assert!(state.has_faces && state.has_motions);
    let lines: Vec<String> = (0..state.credit_lines)
        .map(|i| owner.credit_line(i).unwrap())
        .collect();
    let mut panel = Panel::new(&m).unwrap();
    let pages = lines.len().div_ceil(5);
    assert!(pages > 1);
    let mut found = std::collections::BTreeSet::new();
    let export = env::var_os("SKY_CREDIT_DRAW").map(PathBuf::from);
    if let Some(dir) = &export {
        assert!(
            dir.parent()
                .unwrap()
                .canonicalize()
                .unwrap()
                .starts_with(&target)
        );
        fs::create_dir(dir).unwrap();
    }
    for (page, rows) in lines.chunks(5).enumerate() {
        sky_desktop::painter::draw_options(
            &mut panel,
            0,
            Page::Credits {
                page,
                pages,
                lines: rows,
            },
        );
        for name in rows {
            assert!(!name.contains(['@', '\\', '\t']) && !name.contains("private-"));
            assert!(!matches!(
                name.as_str(),
                "Injected" | "Unused" | "Unselected" | "Archived"
            ));
            found.insert(name.as_str());
        }
        if let Some(dir) = &export {
            let mut out = fs::File::create_new(dir.join(format!("page-{page}.bgra"))).unwrap();
            let bytes = panel
                .pixels()
                .iter()
                .flat_map(|v| v.to_le_bytes())
                .collect::<Vec<_>>();
            out.write_all(&bytes).unwrap();
        }
    }
    for expected in [
        "Alice",
        "Bob",
        "Éclat",
        "Iris",
        "Mia",
        "月",
        "Sans nom publié (2)",
    ] {
        assert!(found.contains(expected), "missing synthetic credit");
    }
    assert!(owner.credit_line(state.credit_lines).is_none());
    assert_eq!(m.frames(), 0);
    assert_eq!(m.revision(), 0);
    println!(
        "both installed libraries, {} lines on {pages} pages",
        lines.len()
    );
}
