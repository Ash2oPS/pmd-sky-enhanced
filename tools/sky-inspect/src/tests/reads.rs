use super::*;
use std::io::Read;

fn fixture() -> Vec<u8> {
    let mut image = synthetic();
    // Child list first on disk. Two files share a basename, one is empty.
    for (at, value) in [
        (0x40, 640),
        (0x44, 32),
        (0x48, 704),
        (0x4c, 40),
        (640, 21),
        (644, 0x0002_0003),
        (648, 16),
        (652, 0xf000_0001),
        (704, 600),
        (708, 608),
        (712, 900),
        (716, 920),
        (720, 850),
        (724, 850),
        (728, 800),
        (732, 820),
        (736, 920),
        (740, 924),
    ] {
        put(&mut image, at, value);
    }
    image[656..669].copy_from_slice(b"\x01f\x01e\0\x81d\x01\xf0\x01f\0\0");
    for (i, b) in image[800..924].iter_mut().enumerate() {
        *b = i as u8;
    }
    seal(&mut image);
    image
}

fn open(image: &[u8]) -> io::Result<Resources<'_>> {
    Resources::open(image, &format!("{:x}", Sha256::digest(image)))
}

#[test]
fn nested_lookups_match_independent_reads_in_request_order() {
    let image = fixture();
    let index = open(&image).unwrap();
    let mut other = Cursor::new(&image);
    assert_eq!(index.inventory().named_files, 3);
    let mut requests = Vec::new();
    for (path, id, start) in [(b"f".as_slice(), 3, 800), (b"d/f", 1, 900), (b"f", 3, 800)] {
        assert_eq!(index.id(path), Some(id));
        assert_eq!(index.len_of(id), Some(20));
        for offset in [0, 16] {
            let mut reference = [0; 4];
            other
                .seek(SeekFrom::Start((start + offset) as u64))
                .unwrap();
            other.read_exact(&mut reference).unwrap();
            let bytes = index.read(id, offset, 4).unwrap();
            assert_eq!(bytes, reference);
            assert_eq!(bytes.as_ptr(), image[start + offset..].as_ptr());
            requests.push((id, bytes[0]));
        }
    }
    assert_eq!(
        requests,
        [(3, 0), (3, 16), (1, 100), (1, 116), (3, 0), (3, 16)]
    );
    assert_eq!(index.id(b"d/e"), Some(2));
    assert_eq!(index.read(2, 0, 0), Some([].as_slice()));
    assert_eq!(index.read(2, 0, 1), None);
}

#[test]
fn no_escape_to_adjacent_file_directory_or_overlay() {
    let image = fixture();
    let index = open(&image).unwrap();
    for id in [0, 4, 5, 0xf000, 0xffff] {
        assert!(index.len_of(id).is_none());
        assert!(index.read(id, 0, 0).is_none());
    }
    for path in [
        b"".as_slice(),
        b"d",
        b"/f",
        b"f/",
        b"f/e",
        b"d/F",
        b"d//e",
        b"d/../f",
        b"d\\f",
        b"f\0",
        b"./f",
    ] {
        assert_eq!(index.id(path), None);
    }
    for (start, n) in [(20, 1), (21, 0), (19, 2), (usize::MAX, 1), (1, usize::MAX)] {
        assert_eq!(index.read(1, start, n), None);
    }
    assert_eq!(index.read(1, 20, 0), Some([].as_slice()));
}

#[test]
fn no_partial_index_on_alias_or_identity_error() {
    let mut image = fixture();
    let original = format!("{:x}", Sha256::digest(&image));
    image[901] ^= 1;
    assert!(Resources::open(&image, &original).is_err());
    assert!(Resources::open(&image, "").is_err());
    for alias in [16, 512, 560, 600, 640, 704, 799, 815, 920] {
        put(&mut image, 712, alias);
        put(&mut image, 716, alias + 20);
        assert!(open(&image).is_err());
    }
}
