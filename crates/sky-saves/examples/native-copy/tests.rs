use super::*;
use std::time::Duration;

const ID: [u8; 32] = [0x41; 32];

fn synthetic() -> Vec<u8> {
    let mut bytes = vec![0; SIZE];
    for offset in [0, 0xc800, 0x1ea00] {
        // 0xffffffff + 8 = 7 modulo 2^32.
        bytes[offset..offset + 4].copy_from_slice(&7u32.to_le_bytes());
        bytes[offset + 4..offset + 8].fill(0xff);
        bytes[offset + 8] = 8;
    }
    bytes
}

fn sandbox() -> tempfile::TempDir {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/save-copy-check");
    match fs::create_dir(&root) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
        Err(_) => panic!("missing private test directory"),
    }
    directory(&root).unwrap();
    tempfile::tempdir_in(root).unwrap()
}

fn fixture(root: &Path) -> PathBuf {
    let mut slot = Slot::open(root, "local", "sample", ID).unwrap();
    slot.commit(&SaveImage::parse(&synthetic()).unwrap())
        .unwrap();
    root.join("profiles/local/saves/sample/g00000000000000000001/save.sav")
}

#[test]
fn export_preserves_source_and_never_replaces_a_destination() {
    let root = sandbox();
    let src = fixture(root.path());
    let date = src.metadata().unwrap().modified().unwrap();
    let inspect = |id| round_trip(Origin::Player, id, &src, root.path(), "a");
    assert_eq!(inspect([0x42; 32]).unwrap_err(), Refusal::Context);
    let result = inspect(ID).unwrap();
    assert_eq!(result.source_generation, Some(1));
    assert_eq!(result.quick, RegionChecksum::Blank);
    let dest = root.path().join("copy-a.sav");
    assert!(fs::read(&dest).unwrap() == synthetic());
    fs::write(&dest, [9]).unwrap();
    assert_eq!(inspect(ID).unwrap_err(), Refusal::Occupied);
    assert_eq!(fs::read(&dest).unwrap(), [9]);
    assert_eq!(date, src.metadata().unwrap().modified().unwrap());
    assert!(fs::read(&src).unwrap() == synthetic());
}

#[test]
fn refuse_different_date_bytes_generation_and_excess_input() {
    let root = sandbox();
    let src = fixture(root.path());
    let date = src.metadata().unwrap().modified().unwrap();
    assert_eq!(
        reread(&src, date + Duration::from_secs(2), &synthetic()).err(),
        Some(Refusal::SourceChanged)
    );
    let mut other = synthetic();
    other[SIZE - 1] = 1; // deliberately outside all checksum regions
    assert_eq!(
        reread(&src, date, &other).err(),
        Some(Refusal::SourceChanged)
    );
    let check = || round_trip(Origin::Player, ID, &src, root.path(), "changed").unwrap_err();
    fs::write(&src, &other).unwrap();
    assert_eq!(check(), Refusal::Generation);
    fs::write(&src, &other[..SIZE - 1]).unwrap();
    assert_eq!(check(), Refusal::Format(FormatError::UnsupportedLength));
    fs::write(&src, vec![0; MAX_FILE + 1]).unwrap();
    assert_eq!(check(), Refusal::Length);
    fs::write(&src, vec![0xff; SIZE]).unwrap();
    assert_eq!(check(), Refusal::Format(FormatError::Uninitialized));
    other[..4].copy_from_slice(b"MELN");
    fs::write(&src, other).unwrap();
    assert_eq!(check(), Refusal::Format(FormatError::UnsupportedContainer));
    assert!(!root.path().join("copy-changed.sav").exists());
}

#[test]
fn independent_reader_catches_end_words_and_different_valid_records() {
    let verify = |raw: &[u8]| {
        cross_check(
            &SaveImage::parse(raw).unwrap(),
            ChecksumProfile::EuropeanBaseRev0 { context_sha256: ID },
            raw,
        )
    };
    for end in [0xb65b, 0x17e5b, 0x1e7ff] {
        let mut bytes = synthetic();
        bytes[end] ^= 1;
        assert!(matches!(verify(&bytes), Err(Refusal::Sums(_))));
    }
    let mut bytes = synthetic();
    bytes[0x1eaff] ^= 1;
    assert_eq!(verify(&bytes), Err(Refusal::ControlPage));
    let mut bytes = synthetic();
    bytes[0xc800] += 1;
    bytes[0xc808] += 1;
    assert_eq!(verify(&bytes), Err(Refusal::RecordsDisagree));
    let mut bytes = synthetic();
    bytes[0x19000] = 1;
    bytes[0x19004] = 1;
    assert_eq!(verify(&bytes), Ok(RegionChecksum::Matches));
}

#[test]
fn refuse_unknown_provenance_and_paths_outside_the_private_tree() {
    assert_eq!(
        provenance("sky-player", "0.1.0", "generation", "C2SP-0-unmodified"),
        Ok(Origin::Player)
    );
    assert_eq!(
        provenance("unknown", "0.1.0", "generation", "C2SP-0-unmodified"),
        Err(Refusal::Provenance)
    );
    assert_eq!(
        provenance("sky-player", "", "generation", "C2SP-0-unmodified"),
        Err(Refusal::Provenance)
    );
    assert_eq!(
        provenance("sky-player", "0.1.0", "generation", "unknown"),
        Err(Refusal::Context)
    );
    assert_eq!(identity(&"0".repeat(64)), Err(Refusal::Context));
    let root = sandbox();
    for name in ["target/../p.sav", "private/save.sav", "/absolute"] {
        assert_eq!(
            source_path(root.path(), Path::new(name), Origin::Player),
            Err(Refusal::UnsafePath)
        );
    }
    let src = fixture(root.path());
    assert_eq!(
        round_trip(Origin::Player, ID, &src, root.path(), "../x").unwrap_err(),
        Refusal::Arguments
    );
    assert_eq!(open_input(root.path()).err(), Some(Refusal::UnsafePath));
}

#[test]
fn refuse_recognized_envelopes_instead_of_silently_stripping_the_tail() {
    let root = sandbox();
    let source = fixture(root.path());
    for (n, format) in [(SIZE, Format::DsvV0), (2 * SIZE, Format::DsvV0Padded)] {
        let mut bytes = synthetic();
        bytes.resize(n, 0xff);
        bytes.extend_from_slice(
            b"|<--Snip above here to create a raw sav by excluding this DeSmuME savedata footer:",
        );
        for value in [SIZE as u32, n as u32, 5, 3, n as u32, 0] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        bytes.extend_from_slice(b"|-DESMUME SAVE-|");
        fs::write(&source, bytes).unwrap();
        assert_eq!(
            round_trip(Origin::Player, ID, &source, root.path(), "wrapped").unwrap_err(),
            Refusal::NonNative(format)
        );
        assert!(!root.path().join("copy-wrapped.sav").exists());
    }
}
