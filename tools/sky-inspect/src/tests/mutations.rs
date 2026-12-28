//! Synthetic two-directory corpus. Seal edits to get past the header CRC.
use super::*;

const FNT: usize = 672;
const SCRIPT: usize = 768;
const END: usize = SCRIPT + 22 + 5 * 8;

fn european() -> Vec<u8> {
    let mut image = synthetic();
    image[12..16].copy_from_slice(b"C2SP");
    put(&mut image, 0x20, 640);
    put(&mut image, 0x2c, 16);
    image[654..656].copy_from_slice(&0x64afu16.to_le_bytes());
    put(&mut image, 0x40, FNT as u32);
    put(&mut image, 0x44, 28);
    put(&mut image, FNT, 16);
    put(&mut image, FNT + 4, 2 << 16);
    put(&mut image, FNT + 8, 21);
    put(&mut image, FNT + 12, 0xf000_0001);
    image[FNT + 16..FNT + 28].copy_from_slice(b"\x81d\x01\xf0\0\x05a.ssb\0");
    put(&mut image, 552, SCRIPT as u32);
    put(&mut image, 556, END as u32);
    image[SCRIPT + 2] = 2;
    image[SCRIPT + 4] = 2;
    image[SCRIPT + 18] = 2;
    for language in 0..5 {
        image[SCRIPT + 8 + 2 * language] = 4;
        let at = SCRIPT + 22 + 8 * language;
        image[at..at + 8].copy_from_slice(b"\x04\0\x06\0x\0y\0");
    }
    seal(&mut image);
    image
}

fn classify(image: &[u8]) -> usize {
    let Ok(report) = inspect(&mut Cursor::new(image)) else {
        return 0;
    };
    assert!(report.named_files + report.arm9.overlays + report.arm7.overlays <= report.fat_entries);
    assert_eq!(
        report.extensions.values().sum::<usize>(),
        report.named_files
    );
    let language = report.eu_tables.unwrap();
    assert_eq!(
        language.consistent_scripts + language.inconsistent_scripts,
        report.extensions.get("ssb").copied().unwrap_or_default()
    );
    if language.inconsistent_scripts > 0 {
        1
    } else {
        2
    }
}

#[test]
fn nested_script_must_fit_the_declared_sections() {
    let image = european();
    let report = inspect(&mut Cursor::new(&image)).unwrap();
    let tables = report.eu_tables.unwrap();
    assert_eq!((report.directories, report.named_files), (2, 1));
    assert_eq!(
        (
            tables.consistent_scripts,
            tables.strings_per_language,
            tables.french_block_bytes
        ),
        (1, 2, 8)
    );
    for (field, length) in [(0x44, 28), (0x4c, 16), (0x54, 32)] {
        for len in 0..length {
            let mut cut = image.clone();
            put(&mut cut, field, len);
            seal(&mut cut);
            // An empty overlay table is legal for the structural reader.
            assert_eq!(
                classify(&cut),
                if field == 0x54 && len == 0 { 2 } else { 0 },
                "field={field:#x} len={len}"
            );
        }
    }
    for end in SCRIPT..END {
        let mut cut = image.clone();
        put(&mut cut, 556, end as u32);
        assert_eq!(classify(&cut), 1, "end={end}");
    }
    for language in 0..5 {
        for pos in [0, 1, 2, 3, 5, 7] {
            let mut bad = image.clone();
            bad[SCRIPT + 22 + language * 8 + pos] ^= 0xff;
            assert_eq!(classify(&bad), 1, "language={language} byte={pos}");
        }
    }
}

#[test]
fn seeded_section_mutations_have_reproducible_verdicts() {
    let sample = european();
    let regions = [0x20..0x60, 0x80..0x88, 544..592, FNT..FNT + 28, SCRIPT..END];
    let mut state = 0x0c25_3001u32;
    let mut draw = |bound: usize| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state as usize % bound
    };
    let mut counts = [0usize; 3];
    let mut image = sample.clone();
    for _ in 0..8192 {
        image.copy_from_slice(&sample);
        for _ in 0..=draw(4) {
            let region = &regions[draw(regions.len())];
            let at = region.start + draw(region.len());
            image[at] ^= 1 << draw(8);
        }
        seal(&mut image);
        counts[classify(&image)] += 1;
    }
    println!(
        "seed=0x0c253001 invalid_layout={} inconsistent_script={} accepted={}",
        counts[0], counts[1], counts[2]
    );
    assert_eq!(counts, [6481, 825, 886]);
}

#[test]
fn file_ids_cannot_run_into_directory_ids() {
    let mut table = *b"\x08\0\0\0\xff\xef\x01\0\x01a\x01b\0";
    assert!(names(&table, 65536, &mut BTreeSet::new()).is_err());
    table[4] -= 1;
    assert!(names(&table, 65536, &mut BTreeSet::new()).is_ok());
}

#[test]
fn two_directories_cannot_consume_the_same_terminator() {
    let mut table = *b"\x10\0\0\0\0\0\x02\0\x14\0\0\0\0\0\0\xf0\x81d\x01\xf0\0\0";
    assert!(names(&table, 1, &mut BTreeSet::new()).is_err());
    table[8] += 1;
    assert!(names(&table, 1, &mut BTreeSet::new()).is_ok());
}

#[test]
fn impossible_record_counts_are_rejected_before_table_io() {
    for (at, length) in [(0x4c, 65_537 * 8), (0x54, 3 * 32), (0x5c, 3 * 32)] {
        let mut image = synthetic();
        let offset = 1024;
        put(&mut image, at - 4, offset);
        put(&mut image, at, length);
        put(&mut image, 0x80, offset + length);
        image.resize((offset + length) as usize, 0);
        seal(&mut image);
        let mut reader = Cursor::new(&image);
        assert!(inspect(&mut reader).is_err());
        assert!(
            reader.position() <= u64::from(offset),
            "read section {at:#x}"
        );
    }
}
