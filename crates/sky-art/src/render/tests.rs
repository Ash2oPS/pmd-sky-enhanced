use super::*;
use std::fs;

fn face() -> Vec<u8> {
    let mut bytes = b"SKYFACE1".to_vec();
    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.extend_from_slice(&[39, 0, 39, 0, 0, 3, 0, 0]);
    bytes.extend_from_slice(&[0x11, 0x22, 0x33, 255]);
    bytes.resize(12 + 8 + 4 * FACE, 0);
    bytes
}

fn motion() -> Vec<u8> {
    let mut bytes = b"SKYMOTN1".to_vec();
    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.extend_from_slice(&[39, 0, 39, 0, 0, 2, 8, 1, 2, 0]);
    for d in 0..8 {
        bytes.extend_from_slice(&[1, 1, 0, 0, 11, 12, d, 255]);
    }
    bytes
}

#[test]
fn categories_validate_independently_but_a_broken_update_is_never_partial() {
    let root = tempfile::tempdir().unwrap();
    let forms = test_forms();
    let open = || Bundle::open(root.path(), &forms);
    let dir = root.path().join("art");
    fs::create_dir(&dir).unwrap();
    assert!(open().is_none());
    fs::write(dir.join("faces.sky"), face()).unwrap();
    let portraits = open().unwrap();
    assert!(portraits.has_faces() && !portraits.has_motions());
    fs::write(dir.join("motions.sky"), [0]).unwrap();
    assert!(open().is_none());
    fs::write(dir.join("motions.sky"), motion()).unwrap();
    let valid = open().unwrap();
    let clone = valid.clone();
    assert!(Arc::ptr_eq(
        valid.faces.as_ref().unwrap(),
        clone.faces.as_ref().unwrap()
    ));
    assert!(Arc::ptr_eq(
        valid.motions.as_ref().unwrap(),
        clone.motions.as_ref().unwrap()
    ));
    fs::write(dir.join("team.tsv"), b"1\t493\t537\n").unwrap();
    assert!(open().is_none());
    fs::write(dir.join("team.tsv"), b"x").unwrap();
    assert!(open().is_none());
    fs::remove_file(dir.join("team.tsv")).unwrap();
    fs::remove_file(dir.join("faces.sky")).unwrap();
    let motions = open().unwrap();
    assert!(motions.has_motions() && !motions.has_faces());
    fs::create_dir(dir.join("faces.sky")).unwrap();
    assert!(open().is_none());
    let mut stage = DisplayList::new();
    for (f, s) in [(0, false), (1, false), (2, true), (0, true), (3, false)] {
        let view = Bundle::apply(Some(&valid), &forms, f, s, &mut stage);
        assert_eq!(view.has_faces(), f == 1 || f == 2);
        assert_eq!(view.native.is_some(), view.has_faces() || s);
    }
    let original = Bundle::apply(None, &forms, 2, true, &mut stage);
    assert!(original.native.is_none());
}
