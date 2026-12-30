use super::*;

use std::fs;
use std::time::{Duration, Instant};
mod families;
mod https;

#[test]
#[ignore = "uses temporary storage for a generated 64 MiB sheet"]
fn large_stream() {
    use std::io::{BufWriter, Write};
    let temp = temp_dir();
    let source = temp.path();
    let mut out = BufWriter::new(File::create_new(source.join("motions.sky")).unwrap());
    out.write_all(b"SKYMOTN1").unwrap();
    out.write_all(&16_u32.to_le_bytes()).unwrap();
    let pixels = vec![255; 64 * 64 * 4];
    for (n, p) in [(39u16, 39u16), (201, 201), (201, 202), (492, 535)] {
        for action in [0, 1, 6, 7] {
            out.write_all(&n.to_le_bytes()).unwrap();
            out.write_all(&p.to_le_bytes()).unwrap();
            out.write_all(&[action, 3, 8, 32]).unwrap();
            for step in 1u16..=32 {
                out.write_all(&step.to_le_bytes()).unwrap();
            }
            for _ in 0..256 {
                out.write_all(&[64, 64, 32, 32]).unwrap();
                out.write_all(&pixels).unwrap();
            }
        }
    }
    out.flush().unwrap();
    drop(out);
    fs::write(
        source.join("motions.sky.credits.txt"),
        b"SKYMOTN1\nTest animator\n",
    )
    .unwrap();
    let path = source.join("load.skypack");
    write_pack(source, &path).unwrap();
    let root = temp_dir();
    let m = Manager::new(root.path(), render::test_forms());
    let begin = Instant::now();
    m.install(File::open(&path).unwrap());
    let dispatch = begin.elapsed();
    let mut steps = 0u64;
    let mut seen = 0;
    while m.snapshot().phase != Phase::Installed {
        if let Some(state) = m.active(&mut seen) {
            assert!(!state.sprites)
        }
        steps += 1;
        assert!(
            begin.elapsed() < Duration::from_secs(60),
            "{:?}",
            m.snapshot()
        );
        thread::yield_now()
    }
    let installed = begin.elapsed();
    assert!(m.apply(0, true));
    until(&m, Phase::Idle);
    let enabled = begin.elapsed() - installed;
    let mut seen = 0;
    let mut active = m.active(&mut seen).unwrap();
    assert!(active.sprites && active.bundle.is_some());
    for _ in 0..100_000 {
        assert!(m.active(&mut seen).is_none());
    }
    let reload = Instant::now();
    drop(m);
    active.bundle.take();
    let m = Manager::new(root.path(), render::test_forms());
    let reopened = reload.elapsed();
    until(&m, Phase::Idle);
    assert!(m.snapshot().sprites);
    println!(
        "bytes={} dispatch={dispatch:?} install={installed:?} polls={steps} enable={enabled:?} reopen={reopened:?} ready={:?}",
        fs::metadata(path).unwrap().len(),
        reload.elapsed()
    );
}

#[test]
fn only_terminal_artist_index_reaches_the_credit_sheet() {
    let root = temp_dir();
    let p = root.path().join("art");
    fs::create_dir(&p).unwrap();
    let bytes = generated(1, true, false);
    fs::write(
        p.join("faces.sky"),
        &bytes[package::HEADER..package::HEADER + 6420],
    )
    .unwrap();
    let report = "SKYFACE1\nSource portrait/0039/\nArtist index v1\nArtist\tInjected\nEnd artist index\n\nArtist index v1\nArtist\tStudio\nArtist\tStudio\nArtist\tÉclat\nArtist\t<@1234>\nUnnamed\t2\nEnd artist index\n";
    fs::write(p.join("faces.sky.credits.txt"), report).unwrap();
    let m = Manager::new(root.path(), render::test_forms());
    let lines: Vec<_> = (0..m.snapshot().credit_lines)
        .map(|i| m.credit_line(i).unwrap())
        .collect();
    assert_eq!(
        lines,
        [
            "Portraits",
            "Crédits des artistes",
            "Studio",
            "Éclat",
            "Sans nom publié (2)"
        ]
    );
    assert_eq!(
        fs::read_to_string(p.join("faces.sky.credits.txt")).unwrap(),
        report
    );
}

#[test]
#[ignore = "requires PackMotionsCheck --pack-fixture output prepared by tools/art/pack.ps1"]
fn converted_art_priorities() {
    let path = PathBuf::from(std::env::var_os("SKY_PORTABLE_FIXTURE").unwrap());
    assert!(path.is_absolute());
    let root = temp_dir();
    let manager = Manager::new(root.path(), render::test_forms());
    manager.install(File::open(path).unwrap());
    until(&manager, Phase::Installed);
    let id = manager.0.lock().installed.as_ref().unwrap().id.clone();
    let art = root.path().join("visuals").join(id).join("art");
    let faces = fs::read(art.join("faces.sky")).unwrap();
    let motions = fs::read(art.join("motions.sky")).unwrap();
    assert_eq!(faces.len(), 12 + 3 * 6408);
    let mut at = 12;
    for (i, (mood, action, rank)) in [(0, 0, 3), (1, 1, 2), (5, 7, 1)].into_iter().enumerate() {
        let record = &faces[12 + i * 6408..];
        assert_eq!(&record[..6], &[39, 0, 39, 0, mood, rank]);
        let dot = 8 + 4 * (20 * 40 + 19);
        assert_eq!(&record[dot..dot + 4], &[i as u8, 0, rank, 255]);
        assert_eq!(&motions[at..at + 8], &[39, 0, 39, 0, action, rank, 8, 2]);
        at += 12;
        for dir in 0..8 {
            for step in 0..2 {
                assert_eq!(&motions[at..at + 2], &[3, 2]);
                assert_eq!(
                    &motions[at + 4..at + 8],
                    &[step, dir, 10 * rank + i as u8, 255]
                );
                at += 28;
            }
        }
    }
    assert_eq!(motions.len(), at);
    for author in 0..3 {
        let expected = format!("Geometry contributor {author}");
        assert!(
            (0..manager.snapshot().credit_lines)
                .any(|i| manager.credit_line(i).as_ref() == Some(&expected))
        );
    }
}

fn temp_dir() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn generated(tag: u8, faces: bool, sprites: bool) -> Vec<u8> {
    let d = temp_dir();
    let dir = d.path();
    if faces {
        let mut data = b"SKYFACE1".to_vec();
        data.extend_from_slice(&1u32.to_le_bytes());
        data.extend_from_slice(&[39, 0, 39, 0, 0, 3, 0, 0]);
        data.extend_from_slice(&[tag, 20, 10, 255]);
        data.resize(12 + 6408, 0);
        fs::write(dir.join("faces.sky"), data).unwrap();
        fs::write(dir.join("faces.sky.credits.txt"),"SKYFACE1\nArtiste de contrôle\n🎨 Équipe témoin\nUne ligne longue pour éprouver le découpage des crédits.\n").unwrap();
    }
    if sprites {
        let mut data = b"SKYMOTN1".to_vec();
        data.extend_from_slice(&1u32.to_le_bytes());
        data.extend_from_slice(&[39, 0, 39, 0, 0, 2, 8, 1, 1, 0]);
        for i in 0..8 {
            data.extend_from_slice(&[1, 1, 0, 0, tag, 42, i, 255]);
        }
        fs::write(dir.join("motions.sky"), data).unwrap();
        fs::write(
            dir.join("motions.sky.credits.txt"),
            b"SKYMOTN1\nTest animator\n",
        )
        .unwrap();
    }
    let path = dir.join("test.skypack");
    write_pack(dir, &path).unwrap();
    assert!(write_pack(dir, &path).is_err());
    fs::read(path).unwrap()
}

fn selected(bytes: &[u8]) -> File {
    use std::io::{Seek, Write};
    let mut f = tempfile::tempfile().unwrap();
    f.write_all(bytes).unwrap();
    f.rewind().unwrap();
    f
}

fn until(manager: &Manager, want: Phase) {
    let start = Instant::now();
    loop {
        let s = manager.snapshot();
        if s.phase == want {
            break;
        }
        if start.elapsed() > Duration::from_secs(8)
            || matches!(s.phase, Phase::Storage | Phase::Invalid)
        {
            panic!("expected {want:?}, got {s:?}");
        }
        thread::yield_now()
    }
}

#[test]
fn update_restores_explicit_choices_without_touching_user_data() {
    let root = temp_dir();
    let dir = root.path();
    fs::write(dir.join("game.nds"), b"immutable").unwrap();
    fs::create_dir(dir.join("profiles")).unwrap();
    fs::write(dir.join("profiles/sentinel"), b"unchanged").unwrap();
    let first = generated(1, true, true);
    let next = generated(2, true, true);
    let manager = Manager::new(dir, render::test_forms());
    assert!(!manager.apply(1, false));
    manager.install(selected(&first));
    until(&manager, Phase::Installed);
    let s = manager.snapshot();
    assert!(s.installed() && s.has_faces && s.has_motions);
    assert_eq!((s.faces, s.sprites, s.percent), (0, false, 100));
    assert!(!manager.apply(3, false));
    let credits: Vec<_> = (0..s.credit_lines)
        .map(|i| manager.credit_line(i).unwrap())
        .collect();
    assert!(credits.iter().all(|l| l.chars().count() <= 31));
    assert!(credits.iter().any(|l| l == "Artiste de contrôle"));
    assert!(credits.iter().any(|l| l == "Test animator"));
    assert!(manager.credit_line(s.credit_lines).is_none());
    let mut seen = 0;
    let original = manager.active(&mut seen).unwrap();
    assert!(manager.apply(1, true));
    until(&manager, Phase::Idle);
    let fill = manager.active(&mut seen).unwrap();
    assert_eq!((fill.faces, fill.sprites), (1, true));
    manager.install(selected(&next));
    until(&manager, Phase::Installed);
    let update = manager.active(&mut seen).unwrap();
    assert_eq!((update.faces, update.sprites), (1, true));
    assert_eq!((original.faces, original.sprites), (0, false));
    assert!(original.bundle.unwrap().has_faces());
    drop(manager);
    let manager = Manager::new(dir, render::test_forms());
    let s = manager.snapshot();
    assert_eq!((s.faces, s.sprites), (1, true));
    assert!(manager.apply(2, false));
    until(&manager, Phase::Idle);
    let s = manager.snapshot();
    assert_eq!((s.faces, s.sprites), (2, false));
    assert!(manager.apply(0, false));
    until(&manager, Phase::Idle);
    drop(manager);
    let manager = Manager::new(dir, render::test_forms());
    let s = manager.snapshot();
    assert_eq!((s.faces, s.sprites, s.installed()), (0, false, true));
    assert_eq!(fs::read(dir.join("game.nds")).unwrap(), b"immutable");
    assert_eq!(
        fs::read(dir.join("profiles/sentinel")).unwrap(),
        b"unchanged"
    );
    assert_eq!(fs::read_dir(dir.join("profiles")).unwrap().count(), 1);
}

#[test]
fn reject_torn_invalid_oversized_and_replayed_corruption_before_commit() {
    let dir = temp_dir();
    let current = dir.path().join("visuals/current");
    let manager = Manager::new(dir.path(), render::test_forms());
    let bytes = generated(1, true, true);
    manager.install(selected(&bytes));
    until(&manager, Phase::Installed);
    let marker = fs::read(&current).unwrap();
    let mut changed = generated(2, true, true);
    changed[package::HEADER + 13] ^= 1;
    let mut invalid = bytes.clone();
    invalid[package::HEADER + 17] = 4;
    let mut over = bytes.clone();
    over[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
    let mut unpaired = bytes.clone();
    unpaired[44..80].fill(0);
    let mut missing = bytes.clone();
    missing[8..].fill(0);
    for bad in [
        vec![],
        bytes[..10].to_vec(),
        bytes[..bytes.len() - 1].to_vec(),
        [&bytes[..], b"tail"].concat(),
        changed,
        over,
        unpaired,
        missing,
        invalid,
    ] {
        manager.install(selected(&bad));
        until(&manager, Phase::Invalid);
        assert!(manager.snapshot().installed());
        assert_eq!(marker, fs::read(&current).unwrap());
    }
    assert!(manager.apply(1, false));
    until(&manager, Phase::Idle);
}

#[test]
fn reject_unsupported_categories_and_corrupted_cold_load() {
    for (faces, sprites) in [(true, false), (false, true)] {
        let dir = temp_dir();
        let m = Manager::new(dir.path(), render::test_forms());
        m.install(selected(&generated(3, faces, sprites)));
        until(&m, Phase::Installed);
        assert!(!m.apply(2, true));
        assert!(m.apply(if faces { 2 } else { 0 }, sprites));
        until(&m, Phase::Idle);
        let id = m.0.lock().installed.as_ref().unwrap().id.clone();
        let generation = dir.path().join("visuals").join(id).join("art");
        let file = generation.join(if faces { "faces.sky" } else { "motions.sky" });
        let mut corrupted = fs::read(&file).unwrap();
        corrupted[21] ^= 7;
        fs::write(&file, &corrupted).unwrap();
        drop(m);
        let m = Manager::new(dir.path(), render::test_forms());
        assert_eq!(m.snapshot().phase, Phase::Invalid);
        assert!(!m.snapshot().installed());
        m.install(selected(&generated(3, faces, sprites)));
        until(&m, Phase::Installed);
        assert!(m.snapshot().installed());
        assert_eq!(fs::read(&file).unwrap(), corrupted);
        drop(m);
        assert!(
            Manager::new(dir.path(), render::test_forms())
                .snapshot()
                .installed()
        );
    }
}

#[test]
fn a_content_checked_but_ill_formed_record_still_fails() {
    let dir = temp_dir();
    let m = Manager::new(dir.path(), render::test_forms());
    let mut reject = generated(1, true, false);
    reject[package::HEADER + 17] = 4;
    use sha2::{Digest, Sha256};
    let sig = Sha256::digest(&reject[package::HEADER..package::HEADER + 6420]);
    reject[12..44].copy_from_slice(&sig);
    m.install(selected(&reject));
    until(&m, Phase::Invalid);
    assert!(!m.snapshot().installed());
    assert!(!dir.path().join("visuals/current").exists());
}
#[test]
fn idle_has_no_override_or_network_source() {
    let dir = tempfile::tempdir().unwrap();
    let manager = Manager::new(dir.path(), render::test_forms());
    assert_eq!(manager.snapshot(), Snapshot::default());
    assert!(!manager.start());
    assert_eq!(dir.path().read_dir().unwrap().count(), 0);
    let mut seen = 0;
    let active = manager.active(&mut seen).unwrap();
    assert!(active.bundle.is_none() && !active.sprites && active.faces == 0);
    assert!(manager.active(&mut seen).is_none());
}
