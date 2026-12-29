//! Check data-table relationships against the supplied, verified cartridge.
//! No fabricated save is ever installed in a machine.
use super::*;
use sky_inspect::Resources;

fn image() -> Cartridge {
    Cartridge::open(&input("SKY_MENU_IMAGE"), &env::var("SKY_MENU_SHA").unwrap()).unwrap()
}

fn scene<'a>(files: &Resources<'a>, path: &[u8]) -> &'a [u8] {
    let id = files.id(path).unwrap();
    files.read(id, 0, files.len_of(id).unwrap()).unwrap()
}

// Restrict the search to the script body, excluding the routine table,
// constants and all five language blocks. This is a structural witness,
// not evidence that a particular branch has run in a game session.
fn has_marker(files: &Resources<'_>, area: &str, script: &str, marker: &[u16]) -> bool {
    let path = format!("SCRIPT/{area}/{script}.ssb");
    let file = scene(files, path.as_bytes());
    let start = 22 + 6 * usize::from(half(file, 20));
    let end = 18 + 2 * usize::from(half(file, 18));
    file[start..end]
        .as_chunks::<2>()
        .0
        .windows(marker.len())
        .any(|words| {
            words
                .iter()
                .enumerate()
                .all(|(i, b)| u16::from_le_bytes(*b) == marker[i])
        })
}

fn story_boundaries(files: &Resources<'_>) {
    for (area, script, step, phase) in [
        ("G01P01B", "m02a0101", 3, 1),
        ("G01P04A", "m08a0301", 9, 1),
        ("D06P11A", "m08a0603", 9, 2),
        ("D07P11A", "m08a1001", 9, 4),
        ("D08P11A", "m09a0101", 10, 1),
        ("P04P01C", "m10a1213", 12, 0),
        ("G01P04A", "m11a0201", 12, 1),
        ("V16P02A", "m16a0702", 18, 0),
        ("D18P11A", "m17a0504", 18, 3),
        ("D19P11A", "m18a0101", 19, 1),
        ("D21P21A", "m18b0901", 19, 3),
        ("D22P11A", "m19a0301", 20, 2),
        ("V16P02A", "m19b1014", 21, 0),
        ("D01P11A", "m20a0101", 21, 1),
        ("D24P11A", "m20a0501", 21, 2),
        ("G01P01B", "m21a0101", 22, 1),
        ("H01P99A", "m22a0601", 23, 3),
        ("D27P11A", "m24a0401", 25, 2),
        ("D29P11A", "m25a0501", 26, 2),
        ("G01P04A", "s01p1101", 29, 5),
        ("D73P11A", "s31a0201", 29, 10),
        ("G01P04A", "s03p0501", 29, 44),
        ("D35P41A", "s03p1701", 29, 52),
        ("D38P12A", "s21p0601", 29, 81),
        ("D41P21A", "s22p0901", 29, 90),
        ("H02P99A", "s11p0101", 29, 98),
    ] {
        assert!(
            has_marker(files, area, script, &[0x80, 3, step, phase]),
            "unobserved story boundary {step}.{phase}"
        );
    }
    for (index, (area, script)) in [
        ("V03P12A", "m03a1314"),
        ("G01P04A", "m08a0301"),
        ("P04P01C", "m10a1213"),
        ("V16P02A", "m16a0702"),
        ("V16P02A", "m19b1014"),
        ("H02P99A", "s01p1103"),
        ("T01P01A", "m00p1401"),
    ]
    .into_iter()
    .enumerate()
    {
        assert!(has_marker(
            files,
            area,
            script,
            &[0x79, 19, index as u16 + 1]
        ));
    }
}

fn parallel_stories(files: &Resources<'_>) {
    // Independent changes to episode access, episode progression and
    // completion logs must not hide a regular main-game save.
    for (episode, (area, unlock, scenario, ending)) in [
        ("V03P12A", "m03a1314", 40, "n01a3103"),
        ("P04P01C", "m10a1213", 41, "n03a1704"),
        ("G01P04A", "m16a0105", 43, "n04a2606"),
        ("D01P11A", "m20a0101", 45, "n06a3909"),
        ("H02P99A", "s01p1103", 47, "n09a2212"),
    ]
    .into_iter()
    .enumerate()
    {
        assert!(has_marker(
            files,
            area,
            unlock,
            &[0x74, 75, episode as u16, 1]
        ));
        assert!(has_marker(
            files,
            "COMMON",
            "unionall",
            &[0x80, 4, scenario, 0]
        ));
        assert!(has_marker(
            files,
            "S04P01A",
            ending,
            &[0x7c, 1000 + episode as u16]
        ));
    }
    assert!(has_marker(
        files,
        "COMMON",
        "unionall",
        &[0x79, 52, 0, 0x79, 53, 2]
    ));
}

fn bed_count(files: &Resources<'_>, path: &[u8], id: u16) -> usize {
    let bytes = scene(files, path);
    let start = 2 * usize::from(half(bytes, 8));
    let end = 2 * usize::from(half(bytes, 10));
    let (objects, tail) = bytes[start..end].as_chunks::<20>();
    assert!(tail.is_empty());
    objects.iter().filter(|v| half(&v[..], 0) == id).count()
}

#[test]
#[ignore = "verified European image, local scenario descriptors and ground placements"]
fn private_shelter_indices_match_the_supplied_revision() {
    let cart = image();
    let data = &cart.bytes[cart.arm9.source.clone()];
    for (variable, offset, count) in [
        (2, 186, 2),
        (3, 188, 2),
        (4, 190, 2),
        (19, 176, 1),
        (31, 52, 1),
        (32, 54, 1),
        (39, 98, 1),
        (52, 240, 1),
        (53, 241, 1),
        (62, 134, 1),
        (63, 263, 10),
        (64, 136, 1),
        (65, 273, 10),
        (74, 182, 1),
        (75, 396, 8),
        (76, 397, 8),
        (77, 398, 8),
    ] {
        let desc = 0x9ddf4 + 16 * variable;
        assert_eq!(
            (half(data, desc + 4), half(data, desc + 8)),
            (offset, count)
        );
    }
    let files = Resources::open(&cart.bytes, &env::var("SKY_MENU_SHA").unwrap()).unwrap();
    story_boundaries(&files);
    parallel_stories(&files);
    let backgrounds = scene(&files, b"MAP_BG/bg_list.dat");
    assert_eq!(backgrounds.len(), 471 * 88);
    for (id, location) in [
        (11, 196),
        (12, 196),
        (23, 197),
        (24, 198),
        (25, 199),
        (26, 200),
        (27, 201),
        (45, 205),
        (46, 206),
        (47, 207),
        (48, 208),
        (50, 209),
        (51, 211),
        (52, 212),
        (59, 215),
        (60, 216),
        (67, 217),
        (68, 218),
        (97, 224),
        (98, 225),
        (102, 226),
        (156, 263),
        (158, 265),
        (167, 274),
        (211, 283),
        (212, 283),
        (222, 288),
        (223, 289),
    ] {
        let at = 0xa5bd8 + 12 * id;
        assert_eq!(half(data, at + 2), location);
        assert_eq!(usize::from(half(data, at + 4)), id);
        let name = word(data, at + 8).checked_sub(crate::boot::MAIN).unwrap() as usize;
        assert!(data[name..name + 7] == backgrounds[id * 88..id * 88 + 7]);
    }
    // The refuge and the later home share a backdrop but not the same
    // object list. Manaphy's bed is a separate overlay in the daytime.
    for (path, id, count) in [
        (b"SCRIPT/H02P99C/m20a0205.ssa".as_slice(), 115, 3),
        (b"SCRIPT/H02P99C/m20a0207.ssa", 115, 3),
        (b"SCRIPT/H02P99C/m20a0301.ssa", 115, 3),
        (b"SCRIPT/H02P99A/enter.sse", 112, 2),
        (b"SCRIPT/H02P99C/enter.sse", 115, 2),
        (b"SCRIPT/H02P99A/us03.sss", 112, 1),
        (b"SCRIPT/H02P99C/s03p0902.ssa", 115, 1),
    ] {
        assert_eq!(bed_count(&files, path, id), count);
    }
}

fn evolved_record(starter: u16, current: u16) -> Summary {
    let mut raw = record();
    raw[SCRIPT + 188..SCRIPT + 190].copy_from_slice(&[29, 98]);
    raw[SCRIPT + 176] = 7;
    raw[SCRIPT + 52..SCRIPT + 54].copy_from_slice(&222u16.to_le_bytes());
    raw[SCRIPT + 54..SCRIPT + 56].copy_from_slice(&288u16.to_le_bytes());
    for i in 0..2 {
        let off = SCRIPT + 134 + 2 * i;
        raw[off..off + 2].copy_from_slice(&starter.to_le_bytes());
        let at = ROSTER + 362 * i / 8;
        let shift = 362 * i % 8;
        let value = word(&raw, at) & !(0x7ffff << shift);
        put(
            &mut raw,
            at,
            value | ((201 + 256 * u32::from(current)) << shift),
        );
    }
    raw.copy_within(..0xb65c, 0xc800);
    read(&raw)
}

#[test]
#[ignore = "verified European image and synthetic pairs only"]
fn private_permanent_roster_can_follow_only_verified_evolution_branches() {
    let m = Machine::new(image());
    let md = m.menu_file(b"BALANCE", b"monster.md").unwrap();
    let id = |national| {
        (1u16..=536)
            .find(|&n| half(md, 8 + 68 * usize::from(n) + 4) == national)
            .unwrap()
    };
    // National numbers here are only independent test inputs. The reader
    // always uses form IDs and the verified MD ancestry, never this list.
    let mut checked = 0;
    for (starter, outcomes) in [
        (1, &[2u16, 3][..]),
        (4, &[5, 6]),
        (7, &[8, 9]),
        (25, &[26]),
        (37, &[38]),
        (52, &[53]),
        (54, &[55]),
        (66, &[67, 68]),
        (104, &[105]),
        (133, &[134, 135, 136, 196, 197, 470, 471]),
        (152, &[153, 154]),
        (155, &[156, 157]),
        (158, &[159, 160]),
        (174, &[39, 40]),
        (231, &[232]),
        (252, &[253, 254]),
        (255, &[256, 257]),
        (258, &[259, 260]),
        (300, &[301]),
        (387, &[388, 389]),
        (390, &[391, 392]),
        (393, &[394, 395]),
        (403, &[404, 405]),
        (446, &[143]),
        (447, &[448]),
    ] {
        for &national in outcomes {
            for alias in [0, 600] {
                let first = id(starter) + alias;
                let current = id(national) + alias;
                let summary = evolved_record(first, current);
                assert!(summary.members.iter().all(Option::is_none));
                assert_eq!(summary.rest, Some(Rest::Sharpedo));
                let snapshot = summary.clone();
                for member in members(&m, &summary) {
                    let row = member.unwrap_or_else(|| {
                        panic!("unresolved synthetic branch {first} -> {current}")
                    });
                    assert_eq!((row.kind, row.level), (current, 100));
                }
                assert!(snapshot == summary);
                let mismatched = evolved_record(first, id(national) + (600 - alias));
                assert!(members(&m, &mismatched).iter().all(Option::is_none));
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 92);
    for (origin, current) in [(25, 3), (133, 68), (155, 25), (447, 26)] {
        let unrelated = evolved_record(id(origin), id(current));
        assert!(members(&m, &unrelated).iter().all(Option::is_none));
    }
    assert_eq!((m.frames(), m.cycles(), m.revision()), (0, 0, 0));
}
