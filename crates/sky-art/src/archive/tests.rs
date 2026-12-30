mod catalog_size;
mod samples;
use super::super::{Manager, Phase};
use crate::render::Forms;
use std::{
    fs::{self, File},
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};

fn wait(m: &Manager, expected: Phase) {
    let start = Instant::now();
    loop {
        let state = m.snapshot();
        if state.phase == expected {
            return;
        }
        assert!(
            matches!(
                state.phase,
                Phase::Importing | Phase::Loading | Phase::Saving | Phase::Idle
            ) && start.elapsed() < Duration::from_secs(60),
            "{state:?} expected {expected:?}"
        );
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
#[ignore = "uses the verified cartridge and a local archive of four synthetic markers"]
fn private_zip_markers() {
    use sky_nds::{boot::Cartridge, machine::Machine};
    let root = PathBuf::from(std::env::var_os("SKY_FAMILIES_SOURCE").unwrap());
    assert!(root.is_absolute());
    let cart = Cartridge::open(
        &root.join("game.nds"),
        fs::read_to_string(root.join("game.sha256")).unwrap().trim(),
    )
    .unwrap()
    .for_player()
    .unwrap();
    let m = Machine::new(cart);
    let forms = Forms::from_machine(&m);
    drop(m);
    let zip = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/zip-qa/marker.zip");
    let dir = tempfile::tempdir().unwrap();
    let a = Manager::new(dir.path(), forms.clone());
    a.install_zip(File::open(&zip).unwrap());
    wait(&a, Phase::Imported);
    let s = a.snapshot();
    assert_eq!((s.faces, s.sprites, s.percent), (2, true, 100));
    assert!(s.credit_lines >= 6);
    let installed = dir
        .path()
        .join("visuals")
        .join(a.0.lock().installed.as_ref().unwrap().id.clone())
        .join("art");
    assert_eq!(
        fs::metadata(installed.join("faces.sky")).unwrap().len(),
        25644
    );
    assert_eq!(
        fs::metadata(installed.join("motions.sky")).unwrap().len(),
        9212
    );
    drop(a);
    let reloaded = Manager::new(dir.path(), forms);
    wait(&reloaded, Phase::Idle);
    let b = reloaded.snapshot();
    assert_eq!(
        (b.faces, b.sprites, b.credit_lines),
        (2, true, s.credit_lines)
    );
}
