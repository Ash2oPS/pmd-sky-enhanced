use super::*;
use std::{cell::Cell, path::Path};

mod images;
use images::rgba;

#[derive(Default)]
struct Inputs {
    files: BTreeMap<String, Vec<u8>>,
    cancel_at: Cell<Option<usize>>,
}

impl Source for Inputs {
    fn read(&mut self, path: &str, limit: usize) -> Result<Vec<u8>> {
        let b = self.files.get(path).ok_or(Error::Invalid)?;
        require(!b.is_empty() && b.len() <= limit)?;
        Ok(b.clone())
    }

    fn has(&self, path: &str) -> bool {
        self.files.contains_key(path)
    }

    fn names(&self, dir: &str) -> Vec<&str> {
        self.files
            .keys()
            .filter_map(|path| {
                let (folder, name) = path.rsplit_once('/')?;
                (folder == dir).then_some(name)
            })
            .collect()
    }

    fn check(&self) -> Result<()> {
        if let Some(n) = self.cancel_at.get() {
            self.cancel_at
                .set(Some(n.checked_sub(1).ok_or(Error::Cancelled)?));
        }
        Ok(())
    }
}

fn row(folder: &str, rank: u8) -> Row {
    Row {
        folder: folder.into(),
        rank,
    }
}

const FORM: Form = Form(39, 0);

#[test]
fn expressions_select_independently_and_ties_keep_catalog_order() {
    let rows = [
        row("0039", 1),
        row("0039/0005", 3),
        row("0039/0001", 3),
        row("0039/0002", 2),
    ];
    let mut src = Inputs::default();
    assert!(faces(&mut src, FORM, &rows).unwrap().is_empty());
    for (i, names) in [
        &["Normal", "Sad", "Teary-Eyed^"][..],
        &["Normal", "Pain"],
        &["Normal", "Happy"],
        &["Normal", "Normal^", "Happy", "Teary-Eyed^"],
    ]
    .into_iter()
    .enumerate()
    {
        let png = rgba(40, 40, |x, y| [1, 2, i as u8, if x == y { 255 } else { 0 }]);
        for name in names {
            src.files.insert(
                format!("portrait/{}/{name}.png", rows[i].folder),
                png.clone(),
            );
        }
    }
    let entries = faces(&mut src, FORM, &rows).unwrap();
    let expected = [
        (0, 1, "Normal"),
        (1, 2, "Happy"),
        (2, 1, "Pain"),
        (5, 0, "Sad"),
        (20, 3, "Normal^"),
        (28, 3, "Teary-Eyed^"),
    ];
    assert_eq!(entries.len(), expected.len());
    for (entry, (key, variant, name)) in entries.iter().zip(expected) {
        assert_eq!((entry.key, entry.variant), (key, variant));
        assert_eq!(entry.names, [name]);
        assert_eq!(entry.bytes.len(), 6408);
        assert_eq!(
            entry.bytes[..8],
            [39, 0, 0, 0, key, rows[variant].rank, 0, 0]
        );
        assert_eq!(entry.bytes[8..16], [variant as u8, 2, 1, 255, 0, 0, 0, 0]);
    }
    // A lower ranked candidate is still part of the selected import.
    src.files.insert("portrait/0039/Normal.png".into(), vec![1]);
    assert!(faces(&mut src, FORM, &rows).is_err());
}

#[test]
fn rejects_unknown_names_invisible_portraits_and_invalid_folders() {
    let mut src = Inputs::default();
    for i in 0..40 {
        let name = format!(
            "{}{}.png",
            EXPRESSIONS[i % 20],
            if i < 20 { "" } else { "^" }
        );
        assert_eq!(portrait(&name).unwrap().0 as usize, i);
    }
    for typo in ["Normal^.PNG", "normal.png", "Normal^^.png", "Other.png"] {
        assert!(portrait(typo).is_err());
    }
    for folder in [
        "",
        "0039/",
        "0039/..",
        "0039/0001/../../",
        "0040",
        "é039",
        "0039\\0001",
    ] {
        assert!(faces(&mut src, FORM, &[row(folder, 1)]).is_err());
    }
    for bad in [
        vec![0; 65537],
        rgba(40, 40, |_, _| [0; 4]),
        rgba(41, 40, |_, _| [255; 4]),
    ] {
        src.files.insert("portrait/0039/Normal.png".into(), bad);
        assert!(faces(&mut src, FORM, &[row("0039", 1)]).is_err());
    }
}

const WALK: &str = "<Anim><Name>Walk</Name><Index>0</Index><FrameWidth>4</FrameWidth>\
    <FrameHeight>4</FrameHeight><HitFrame>1</HitFrame><Durations>\
    <Duration>1</Duration><Duration>3</Duration></Durations></Anim>";
const COPY: &str = "<Anim><Name>Idle</Name><Index>7</Index><CopyOf>Walk</CopyOf></Anim>";

fn doc(body: &str) -> Vec<u8> {
    format!(
        "\u{feff}<?xml version='1.0' encoding='UTF-8'?><AnimData>\n\
        <ShadowSize>2</ShadowSize><Anims><!--test-->{body}</Anims></AnimData>"
    )
    .into_bytes()
}

fn sheets(src: &mut Inputs, folder: &str, name: &str, directions: usize) {
    let h = directions * 4;
    let colors = rgba(8, h, |x, y| match (x % 4, y % 4) {
        (1, 1) => [31, (y / 4) as u8, (x / 4) as u8, 255],
        (3, 2) => [11, 12, 13, 255],
        _ => [1, 2, 3, 0],
    });
    let offsets = rgba(8, h, |x, y| match (x % 4, y % 4) {
        (0, 0) => [0, 0, 0, 255],
        (1, 1) => [255; 4],
        _ => [0; 4],
    });
    let anchor = rgba(8, h, |x, y| {
        if x % 4 == 0 && y % 4 == 3 {
            [255; 4]
        } else {
            [0; 4]
        }
    });
    for (suffix, png) in [("Anim", colors), ("Offsets", offsets), ("Shadow", anchor)] {
        src.files
            .insert(format!("sprite/{folder}/{name}-{suffix}.png"), png);
    }
}

#[test]
fn motion_variants_aliases_cropping_signed_offsets_and_timing() {
    let mut src = Inputs::default();
    let rows = [row("0039", 1), row("0039/0001", 3), row("0039/0002", 2)];
    assert!(motions(&mut src, FORM, &rows).unwrap().is_empty());
    src.files.insert(
        "sprite/0039/AnimData.xml".into(),
        doc(&format!("{COPY}{WALK}")),
    );
    sheets(&mut src, "0039", "Walk", 8);
    // The highest rank has metadata but no images. The second rank wins
    // index zero. Index seven retains its own original eight-way triplet.
    for folder in ["0039/0001", "0039/0002"] {
        src.files
            .insert(format!("sprite/{folder}/AnimData.xml"), doc(WALK));
    }
    sheets(&mut src, "0039/0002", "Walk", 1);
    let records = motions(&mut src, FORM, &rows).unwrap();
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].names, ["Walk"]);
    assert_eq!(records[1].names, ["Idle", "Walk"]);
    for (record, (key, variant, rank, directions)) in
        records.iter().zip([(0, 2, 2, 1), (7, 0, 1, 8)])
    {
        assert_eq!((record.key, record.variant), (key, variant));
        assert_eq!(
            record.bytes[..12],
            [39, 0, 0, 0, key, rank, directions, 2, 1, 0, 4, 0]
        );
        assert_eq!(record.bytes.len(), 12 + usize::from(directions) * 2 * 28);
        for (i, pose) in record.bytes[12..].as_chunks::<28>().0.iter().enumerate() {
            assert_eq!(pose[..4], [3, 2, 255, 2]);
            assert_eq!(pose[4..8], [i as u8 % 2, i as u8 / 2, 31, 255]);
            assert_eq!(pose[8..24], [0; 16]);
            assert_eq!(pose[24..], [13, 12, 11, 255]);
        }
    }
    src.cancel_at.set(Some(4));
    assert_eq!(motions(&mut src, FORM, &rows).err(), Some(Error::Cancelled));
    src.cancel_at.set(Some(0));
    assert_eq!(faces(&mut src, FORM, &rows).err(), Some(Error::Cancelled));
}

#[test]
fn missing_partial_or_ambiguous_motions_are_never_combined() {
    let rows = [row("0039", 1)];
    let mut src = Inputs::default();
    sheets(&mut src, "0039", "Walk", 1);
    assert!(motions(&mut src, FORM, &rows).is_err());
    src.files.insert(
        "sprite/0039/AnimData.xml".into(),
        doc(&format!("{COPY}{WALK}")),
    );
    for suffix in ["Anim", "Offsets", "Shadow"] {
        let key = format!("sprite/0039/Walk-{suffix}.png");
        let original = src.files.remove(&key).unwrap();
        assert!(motions(&mut src, FORM, &rows).is_err());
        for bad in [
            rgba(8, 4, |_, _| [0; 4]),
            rgba(8, 5, |_, _| [255; 4]),
            vec![1],
        ] {
            src.files.insert(key.clone(), bad);
            assert!(motions(&mut src, FORM, &rows).is_err());
        }
        src.files.insert(key, original);
    }
    for key in ["Offsets", "Shadow"] {
        let name = format!("sprite/0039/Walk-{key}.png");
        let original = src
            .files
            .insert(name.clone(), rgba(8, 4, |_, _| [255; 4]))
            .unwrap();
        assert!(motions(&mut src, FORM, &rows).is_err());
        src.files.insert(name, original);
    }
    src.files.insert(
        "sprite/0039/AnimData.xml".into(),
        doc(&format!("{COPY}{}", WALK.replace("<Index>0</Index>", ""))),
    );
    let actions = motions(&mut src, FORM, &rows).unwrap();
    assert_eq!(actions.len(), 2);
    assert_eq!(actions[0].key, 0);
    assert_eq!(actions[1].key, 7);
    sheets(&mut src, "0039", "Idle", 1);
    assert!(motions(&mut src, FORM, &rows).is_err());
}

#[test]
fn omitted_indices_use_only_unclaimed_fixed_actions_and_allow_empty_optional_timing() {
    let rows = [row("0039", 1)];
    let mut src = Inputs::default();
    let sheet = WALK
        .replace("Walk", "Template")
        .replace("<Index>0</Index>", "")
        .replace(
            "<HitFrame>1</HitFrame>",
            "<RushFrame/><HitFrame> </HitFrame><ReturnFrame/>",
        );
    let mut actions = sheet.clone();
    for action in ["Walk", "Attack", "Hurt", "Idle", "Twirl", "EventSleep"] {
        actions.push_str(&format!(
            "<Anim><Name>{action}</Name><CopyOf>Template</CopyOf></Anim>"
        ));
    }
    let path = "sprite/0039/AnimData.xml";
    src.files.insert(path.into(), doc(&actions));
    sheets(&mut src, "0039", "Template", 1);
    let records = motions(&mut src, FORM, &rows).unwrap();
    assert_eq!(
        records.iter().map(|r| r.key).collect::<Vec<_>>(),
        [0, 1, 6, 7]
    );
    assert_eq!(records[0].names, ["Walk", "Template"]);
    // An explicit declaration claims slot 0 even after an unindexed Walk.
    actions.push_str("<Anim><Name>Move</Name><Index>0</Index><CopyOf>Template</CopyOf></Anim>");
    src.files.insert(path.into(), doc(&actions));
    let records = motions(&mut src, FORM, &rows).unwrap();
    assert_eq!(records[0].names, ["Move", "Template"]);
    let custom = sheet.replace("Template", "walk");
    assert!(xml::parse(&doc(&custom)).unwrap()[0].index.is_none());
    assert!(xml::parse(&doc(&sheet.replace("<HitFrame> ", "<HitFrame><X/>"))).is_err());
}

#[test]
fn extra_padding_is_allowed_only_if_anchor_and_drawn_pixels_still_fit() {
    let mut src = Inputs::default();
    let rows = [row("0039", 1)];
    let large = WALK
        .replace(">4</FrameWidth>", ">150</FrameWidth>")
        .replace(">4</FrameHeight>", ">130</FrameHeight>");
    src.files
        .insert("sprite/0039/AnimData.xml".into(), doc(&large));
    let plane = |px, py| {
        rgba(300, 1040, |x, y| {
            if (x % 150, y % 130) == (px, py) {
                [255; 4]
            } else {
                [0; 4]
            }
        })
    };
    for suffix in ["Anim", "Offsets", "Shadow"] {
        src.files
            .insert(format!("sprite/0039/Walk-{suffix}.png"), plane(148, 129));
    }
    let key = "sprite/0039/Walk-Shadow.png";
    src.files.insert(key.into(), plane(21, 2));
    let records = motions(&mut src, FORM, &rows).unwrap();
    assert_eq!(records[0].bytes.len(), 12 + 8 * 2 * 8);
    assert_eq!(records[0].bytes[12..16], [1, 1, 129, 129]);
    for anchor in [(20, 2), (21, 1)] {
        src.files.insert(key.into(), plane(anchor.0, anchor.1));
        assert!(motions(&mut src, FORM, &rows).is_err());
    }
}

#[test]
fn largest_supported_cells_and_timing_keep_exact_values() {
    let rows = [row("0039", 1)];
    let mut src = Inputs::default();
    let single = "<Anim><Name>Walk</Name><Index>0</Index><FrameWidth>128</FrameWidth>\
        <FrameHeight>128</FrameHeight><Durations><Duration>65535</Duration></Durations></Anim>";
    src.files
        .insert("sprite/0039/AnimData.xml".into(), doc(single));
    for (suffix, point) in [
        ("Anim", (127, 0)),
        ("Offsets", (127, 0)),
        ("Shadow", (0, 127)),
    ] {
        let png = rgba(
            128,
            128,
            |x, y| if (x, y) == point { [255; 4] } else { [0; 4] },
        );
        src.files
            .insert(format!("sprite/0039/Walk-{suffix}.png"), png);
    }
    let first = motions(&mut src, FORM, &rows).unwrap();
    assert_eq!(
        first[0].bytes[8..],
        [255, 255, 1, 1, 129, 127, 255, 255, 255, 255]
    );
    let wide = single
        .replace(">128</FrameWidth>", ">64</FrameWidth>")
        .replace(">128</FrameHeight>", ">2</FrameHeight>")
        .replace(
            "<Duration>65535</Duration>",
            &format!(
                "<Duration>65472</Duration>{}",
                "<Duration>1</Duration>".repeat(63)
            ),
        );
    src.files
        .insert("sprite/0039/AnimData.xml".into(), doc(&wide));
    let line = rgba(4096, 2, |x, y| {
        if x % 64 == 0 && y == 0 {
            [255; 4]
        } else {
            [0; 4]
        }
    });
    for suffix in ["Anim", "Offsets", "Shadow"] {
        src.files
            .insert(format!("sprite/0039/Walk-{suffix}.png"), line.clone());
    }
    let second = motions(&mut src, FORM, &rows).unwrap();
    assert_eq!(&second[0].bytes[6..10], &[1, 64, 192, 255]);
    assert_eq!(&second[0].bytes[134..136], &[255, 255]);
    assert_eq!(second[0].bytes.len(), 136 + 64 * 8);
    for invalid in [
        wide.replace(">64</FrameWidth>", ">66</FrameWidth>"),
        wide.replace(">65472<", ">65473<"),
        wide.replace(">65472<", ">1</Duration><Duration>1<"),
    ] {
        src.files
            .insert("sprite/0039/AnimData.xml".into(), doc(&invalid));
        assert!(motions(&mut src, FORM, &rows).is_err());
    }
}

#[test]
#[ignore = "exercise a complete 1-megapixel, 64-pose synthetic sheet"]
fn full_sheet_size_bound() {
    let mut src = Inputs::default();
    let action = format!(
        "<Anim><Name>Walk</Name><Index>0</Index><FrameWidth>128</FrameWidth>\
        <FrameHeight>128</FrameHeight><Durations>{}</Durations></Anim>",
        "<Duration>1</Duration>".repeat(8)
    );
    src.files
        .insert("sprite/0039/AnimData.xml".into(), doc(&action));
    let colors = rgba(1024, 1024, |_, _| [20, 80, 120, 255]);
    let dots = rgba(1024, 1024, |x, y| {
        if x % 128 == 0 && y % 128 == 0 {
            [255; 4]
        } else {
            [0; 4]
        }
    });
    for (suffix, plane) in [
        ("Anim", colors),
        ("Shadow", dots.clone()),
        ("Offsets", dots),
    ] {
        src.files
            .insert(format!("sprite/0039/Walk-{suffix}.png"), plane);
    }
    let records = motions(&mut src, FORM, &[row("0039", 1)]).unwrap();
    assert_eq!(records.len(), 1);
    let bytes = &records[0].bytes;
    assert_eq!(bytes.len(), 24 + 64 * 4 + 4 * 1_048_576);
    for pose in bytes[24..].as_chunks::<{ 4 + 128 * 128 * 4 }>().0 {
        assert_eq!(pose[..8], [128, 128, 0, 0, 120, 80, 20, 255]);
    }
}

#[test]
fn strict_xml_bounds_and_reference_validation() {
    let valid = String::from_utf8(doc(WALK)).unwrap();
    for invalid in [
        valid.replace("UTF-8", "UTF-16"),
        valid.replace("<AnimData>", "<!DOCTYPE AnimData><AnimData>"),
        valid.replace(
            "<AnimData>",
            "<!DOCTYPE AnimData [<!ENTITY x SYSTEM 'urn:test'>]><AnimData>",
        ),
        valid.replace("<AnimData>", "<AnimData xmlns='urn:test'>"),
        valid.replace("<Anims>", "<Anims id='x'>"),
        valid.replace("<Anims>", "<?bad?><Anims>"),
        valid.replace("Walk", "<![CDATA[Walk]]>"),
        valid.replace("Walk", "../Walk"),
        valid.replace("Walk", "<a>Walk</a>"),
        valid.replace("Walk", "1234"),
        valid.replace("<Index>0", "<Index>0</Index><Index>0"),
        valid.replace("<Index>0", "<Index>44"),
        valid.replace("<HitFrame>1", "<HitFrame>2"),
        valid.replace("<FrameHeight>4", "<FrameHeight>3"),
        valid.replace("<Duration>3", "<Duration>0"),
        valid.replace("<Duration>3", "<Duration>65535"),
        valid.replace("<Duration>3", "<SomeTag>3"),
    ] {
        assert!(xml::parse(invalid.as_bytes()).is_err());
    }
    for invalid in [
        COPY.to_owned(),
        format!("{WALK}{}", WALK.replace("Walk", "Other")),
        format!("{WALK}{}", COPY.replace("Idle", "walk")),
        format!(
            "{WALK}{COPY}{}",
            COPY.replace("Idle", "Third")
                .replace("Walk", "Idle")
                .replace('7', "4")
        ),
        format!(
            "{WALK}{}",
            COPY.replace("<CopyOf>", "<HitFrame>0</HitFrame><CopyOf>")
        ),
        format!("{WALK}{}", COPY.replace("Walk", "Idle")),
    ] {
        assert!(xml::parse(&doc(&invalid)).is_err());
    }
    assert!(xml::parse(&[0xC2, 0x20]).is_err());
    assert!(xml::parse(&vec![b' '; xml::LIMIT + 1]).is_err());
}

// All inputs are interlaced geometric test patterns from PackMotionsCheck.
// The expected files are made by PackFaces and PackMotions with the same
// four explicit rows. No ZIP, game, profile, or online resource is used.
#[test]
#[ignore = "requires the local synthetic target/team-fixture"]
fn java_fixture_matches_both_banks_byte_for_byte() {
    use sha2::{Digest, Sha256};
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/team-fixture");
    let mut src = Inputs::default();
    let mut portraits = b"SKYFACE1\x04\x00\x00\x00".to_vec();
    let mut animations = b"SKYMOTN1\x14\x00\x00\x00".to_vec();
    for (form, folder) in [
        (Form(656, 543), "0656"),
        (Form(745, 547), "0745"),
        (Form(745, 548), "0745/0002"),
        (Form(745, 549), "0745/0003"),
    ] {
        for category in ["portrait", "sprite"] {
            let dir = format!("{category}/{folder}");
            for entry in std::fs::read_dir(root.join(&dir)).unwrap() {
                let entry = entry.unwrap();
                if entry.file_type().unwrap().is_file() {
                    let name = entry.file_name().into_string().unwrap();
                    src.files.insert(
                        format!("{dir}/{name}"),
                        std::fs::read(entry.path()).unwrap(),
                    );
                }
            }
        }
        let rows = [row(folder, 1)];
        let faces = faces(&mut src, form, &rows).unwrap();
        let motions = motions(&mut src, form, &rows).unwrap();
        assert_eq!((faces.len(), motions.len()), (1, 5));
        portraits.extend(&faces[0].bytes);
        for record in motions {
            animations.extend(record.bytes);
        }
    }
    assert_eq!((portraits.len(), animations.len()), (25644, 9212));
    assert_eq!(
        format!("{:x}", Sha256::digest(portraits)),
        "8a942693480fed9cac79ad404dca4dbb757d1c5c93f14019c27c0db47704f9ea"
    );
    assert_eq!(
        format!("{:x}", Sha256::digest(animations)),
        "adcd1a7a0849664ad342091f1c16e7ba8cc29e6839d5aca2bf1927e65aebcddb"
    );
}
