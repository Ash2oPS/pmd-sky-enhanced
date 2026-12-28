use super::*;
use std::io::Cursor;

mod mutations;
mod reads;

#[test]
fn reject_directory_before_trying_to_open_it() {
    assert_eq!(
        open_read_only(".").unwrap_err().kind(),
        io::ErrorKind::InvalidData
    );
}

fn put(image: &mut [u8], at: usize, n: u32) {
    image[at..at + 4].copy_from_slice(&n.to_le_bytes());
}
fn seal(image: &mut [u8]) {
    let crc = crc16(&image[..0x15e]);
    image[0x15e..HEADER].copy_from_slice(&crc.to_le_bytes());
}
fn synthetic() -> Vec<u8> {
    let mut image = vec![0; 1024];
    image[12..16].copy_from_slice(b"TEST");
    for (at, n) in [
        (0x20, 512),
        (0x2c, 4),
        (0x30, 516),
        (0x3c, 4),
        (0x40, 528),
        (0x44, 15),
        (0x48, 544),
        (0x4c, 16),
        (0x50, 560),
        (0x54, 32),
        (0x80, 1024),
        (0x84, 512),
        (528, 8),
        (532, 0x10001),
        (544, 600),
        (548, 608),
        (552, 608),
        (556, 612),
        (568, 8),
    ] {
        put(&mut image, at, n);
    }
    image[536..543].copy_from_slice(b"\x05a.dat\0");
    seal(&mut image);
    image
}
#[test]
fn region_selects_the_layout_but_marker_is_checked_separately() {
    let mut image = synthetic();
    assert!(
        inspect(&mut Cursor::new(&image))
            .unwrap()
            .eu_tables
            .is_none()
    );
    image[12..16].copy_from_slice(b"C2SP");
    put(&mut image, 0x20, 640);
    put(&mut image, 0x2c, 16);
    seal(&mut image);
    for (marker, expected) in [(0u16, false), (0x64af, true)] {
        image[654..656].copy_from_slice(&marker.to_le_bytes());
        let report = inspect(&mut Cursor::new(&image))
            .unwrap()
            .eu_tables
            .unwrap();
        assert_eq!(report.known_cartridge_marker, expected);
        assert_eq!(report.consistent_scripts, 0);
    }
}

#[test]
fn same_length_source_change_is_not_a_valid_inventory() {
    struct Changing {
        data: Cursor<Vec<u8>>,
        rewinds: u8,
    }
    impl Read for Changing {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.data.read(buf)
        }
    }
    impl Seek for Changing {
        fn seek(&mut self, how: SeekFrom) -> io::Result<u64> {
            if how == SeekFrom::Start(0) {
                self.rewinds += 1;
                if self.rewinds == 2 {
                    self.data.get_mut()[999] ^= 1;
                }
            }
            self.data.seek(how)
        }
    }
    let mut source = Changing {
        data: Cursor::new(synthetic()),
        rewinds: 0,
    };
    assert!(inspect(&mut source).is_err());
}

#[test]
fn accepts_layout_and_reports_metadata_only() {
    assert_eq!(crc16(b"123456789"), 0x4b37);
    let sample = synthetic();
    let i = inspect(&mut Cursor::new(&sample)).unwrap();
    assert_eq!(i.named_files, 1);
    assert_eq!(i.extensions["dat"], 1);
    assert_eq!(i.arm9.overlays, 1);
    assert_eq!(i.arm7.overlays, 0);
    assert_eq!(i.fat_entries, 2);
    assert_eq!(i.sha256, format!("{:x}", Sha256::digest(sample)));
    assert!(!serde_json::to_string(&i).unwrap().contains("a.dat"));
}
#[test]
fn every_truncation_and_header_crc_error_fails() {
    let mut sample = synthetic();
    for n in 0..sample.len() {
        assert!(inspect(&mut Cursor::new(&sample[..n])).is_err());
    }
    sample[20] ^= 1;
    assert!(inspect(&mut Cursor::new(sample)).is_err());
}
#[test]
fn malformed_tables_and_overflow_are_rejected() {
    for (at, n) in [
        (0x20, u32::MAX),
        (0x44, u32::MAX),
        (0x4c, 15),
        (0x54, 1),
        (528, 1),
        (532, 0x10000),
        (544, 620),
        (548, 1025),
        (568, 9),
        (584, 99),
        (588, 1 << 24),
    ] {
        let mut sample = synthetic();
        put(&mut sample, at, n);
        seal(&mut sample);
        assert!(inspect(&mut Cursor::new(sample)).is_err(), "offset {at:#x}");
    }
}
#[test]
fn rejects_cycles_duplicates_and_path_traversal() {
    let mut bytes = vec![
        16, 0, 0, 0, 0, 0, 2, 0, 21, 0, 0, 0, 0, 0, 0, 0xf0, 0x81, b'd', 1, 0xf0, 0, 1, b'f', 0,
    ];
    assert!(names(&bytes, 1, &mut BTreeSet::new()).is_ok());
    bytes[18] = 0;
    assert!(names(&bytes, 1, &mut BTreeSet::new()).is_err());
    for tail in [
        &b"\x01f\x01f\0"[..],
        b"\x02..\0",
        b"\x01/\0",
        b"\x01f",
        b"\x80\0",
    ] {
        let mut table = vec![8, 0, 0, 0, 0, 0, 1, 0];
        table.extend_from_slice(tail);
        assert!(names(&table, 2, &mut BTreeSet::new()).is_err());
    }
}
#[test]
fn every_single_byte_mutation_is_bounded() {
    for at in 0..1024 {
        let mut image = synthetic();
        image[at] ^= 0xff;
        seal(&mut image);
        let _ = inspect(&mut Cursor::new(image));
    }
}
