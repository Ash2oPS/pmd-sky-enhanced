//! Public regression samples: programmatically encoded pixels and dummy IDs only.
use super::{Manager, Phase, wait};
use crate::render::test_forms;
use flate2::{Compression, write::DeflateEncoder};
use std::{
    fs::File,
    io::{Seek, SeekFrom, Write},
};

fn n16(out: &mut Vec<u8>, n: u16) {
    out.extend(n.to_le_bytes());
}
fn n32(out: &mut Vec<u8>, n: u32) {
    out.extend(n.to_le_bytes());
}
fn n64(out: &mut Vec<u8>, n: u64) {
    out.extend(n.to_le_bytes());
}

// Keep the writer independent from the reader and exercise the exact
// ZIP64, data-descriptor and archive comment layouts used by git archives.
pub struct Archive {
    local: Vec<u8>,
    central: Vec<u8>,
    count: u64,
    pub compressed: bool,
    pub descriptor: bool,
    pub large: bool,
}
impl Default for Archive {
    fn default() -> Self {
        Self {
            local: vec![],
            central: vec![],
            count: 0,
            compressed: true,
            descriptor: false,
            large: false,
        }
    }
}
impl Archive {
    pub fn add(&mut self, path: &str, data: &[u8]) {
        let mut encoded = Vec::new();
        if self.compressed {
            let mut deflate = DeflateEncoder::new(&mut encoded, Compression::fast());
            deflate.write_all(data).unwrap();
            deflate.finish().unwrap();
        } else {
            encoded.extend_from_slice(data);
        }
        let start = self.local.len() as u32;
        let size = data.len() as u32;
        let packed = encoded.len() as u32;
        let crc = crc32fast::hash(data);
        let mut shared = vec![];
        n16(&mut shared, if self.large { 45 } else { 20 });
        n16(&mut shared, if self.descriptor { 0x808 } else { 0x800 });
        n16(&mut shared, if self.compressed { 8 } else { 0 });
        n32(&mut shared, 0);
        let a = &mut self.local;
        n32(a, 0x04034b50);
        a.extend_from_slice(&shared);
        for v in [crc, packed, size] {
            n32(a, if self.descriptor { 0 } else { v });
        }
        n16(a, path.len() as u16);
        n16(a, 0);
        a.extend(path.bytes());
        a.extend_from_slice(&encoded);
        if self.descriptor {
            for v in [0x08074b50, crc, packed, size] {
                n32(a, v)
            }
        }
        let b = &mut self.central;
        n32(b, 0x02014b50);
        n16(b, 0x32d);
        b.extend_from_slice(&shared);
        n32(b, crc);
        n32(b, if self.large { u32::MAX } else { packed });
        n32(b, if self.large { u32::MAX } else { size });
        n16(b, path.len() as u16);
        n16(b, if self.large { 28 } else { 0 });
        n16(b, 0);
        n16(b, 0);
        n16(b, 0);
        n32(b, 0x81a40000);
        n32(b, if self.large { u32::MAX } else { start });
        b.extend(path.bytes());
        if self.large {
            n16(b, 1);
            n16(b, 24);
            n64(b, size.into());
            n64(b, packed.into());
            n64(b, start.into());
        }
        self.count += 1;
    }
    pub fn bytes(self) -> Vec<u8> {
        let mut out = self.local;
        let start = out.len() as u64;
        let length = self.central.len() as u64;
        out.extend(self.central);
        let large = self.large || self.count >= 65535;
        if large {
            let record = out.len() as u64;
            n32(&mut out, 0x06064b50);
            n64(&mut out, 44);
            n16(&mut out, 45);
            n16(&mut out, 45);
            n64(&mut out, 0);
            for v in [self.count, self.count, length, start] {
                n64(&mut out, v)
            }
            n32(&mut out, 0x07064b50);
            n32(&mut out, 0);
            n64(&mut out, record);
            n32(&mut out, 1);
        }
        n32(&mut out, 0x06054b50);
        n32(&mut out, 0);
        for _ in 0..2 {
            n16(&mut out, if large { 65535 } else { self.count as u16 });
        }
        n32(&mut out, if self.large { u32::MAX } else { length as u32 });
        n32(&mut out, if self.large { u32::MAX } else { start as u32 });
        n16(&mut out, 40);
        out.extend([b'1'; 40]);
        out
    }
}
pub fn selected(data: &[u8]) -> File {
    let mut file = tempfile::tempfile().unwrap();
    file.write_all(data).unwrap();
    file.seek(SeekFrom::Start(0)).unwrap();
    file
}
pub fn marker() -> Vec<u8> {
    let mut image = vec![];
    let mut png = png::Encoder::new(&mut image, 40, 40);
    png.set_color(png::ColorType::Rgba);
    let mut pixels = [0; 6400];
    pixels[0..4].copy_from_slice(&[21, 29, 30, 255]);
    png.write_header()
        .unwrap()
        .write_image_data(&pixels)
        .unwrap();
    image
}
pub fn fixture(root: &str, large: bool, compressed: bool, descriptor: bool) -> Archive {
    let mut a = Archive {
        large,
        compressed,
        descriptor,
        ..Default::default()
    };
    a.add(
        &format!("{root}tracker.json"),
        br#"{"0039":{"subgroups":{}}}"#,
    );
    a.add(&format!("{root}portrait/0039/Normal.png"), &marker());
    a.add(&format!("{root}portrait/0039/credits.txt"),b"2020-12-29\t<@!1001>\tCUR\tCC_BY-NC_4\tNormal\n2020-12-29\tHidden\tCUR\tCC_BY-NC_4\tSad\n2020-12-29\tEarlier\tOLD\tCC_BY-NC_4\tNormal");
    a.add(
        &format!("{root}credit_names.txt"),
        b"Name\tDiscord\tContact\nTest Studio\t1001\tprivate@example.invalid\n",
    );
    a
}

#[test]
fn zip32_zip64_and_descriptors_commit_the_same_local_generation() {
    let root = tempfile::tempdir().unwrap();
    let m = Manager::new(root.path(), test_forms());
    let mut key = None;
    for (prefix, large, compressed, descriptor) in [
        ("", false, false, false),
        ("SpriteCollab-master/", true, true, false),
        ("SpriteCollab-abc123/", false, true, true),
        ("", true, false, true),
    ] {
        m.install_zip(selected(
            &fixture(prefix, large, compressed, descriptor).bytes(),
        ));
        wait(&m, Phase::Imported);
        let state = m.snapshot();
        assert_eq!((state.faces, state.sprites, state.percent), (2, false, 100));
        assert_eq!(m.credit_line(2).as_deref(), Some("Test Studio"));
        assert_eq!(m.credit_line(3), None);
        let id = m.0.lock().installed.as_ref().unwrap().id.clone();
        assert_eq!(key.get_or_insert(id.clone()), &id);
    }
    assert!(m.apply(0, false));
    wait(&m, Phase::Idle);
    drop(m);
    let m = Manager::new(root.path(), test_forms());
    assert!(m.snapshot().has_faces);
    assert_eq!(m.snapshot().faces, 0);
    assert!(m.apply(1, false));
    wait(&m, Phase::Idle);
    drop(m);
    let m = Manager::new(root.path(), test_forms());
    assert_eq!(m.snapshot().faces, 1);
}

#[test]
fn invalid_local_zip_cannot_replace_the_active_pack_or_escape_private_storage() {
    let root = tempfile::tempdir().unwrap();
    let m = Manager::new(root.path(), test_forms());
    let base = || fixture("", false, false, false);
    let valid = base().bytes();
    m.install_zip(selected(&valid));
    wait(&m, Phase::Imported);
    let current = root.path().join("visuals/current");
    let before = std::fs::read(&current).unwrap();
    let bad = |bytes: Vec<u8>| {
        m.install_zip(selected(&bytes));
        wait(&m, Phase::InvalidZip);
        assert!(m.snapshot().has_faces && m.snapshot().faces == 2);
        assert_eq!(std::fs::read(&current).unwrap(), before);
        assert!(!root.path().join("outside").exists());
    };
    for name in [
        "../outside",
        "portrait/0039/../outside",
        "C:/outside",
        "/outside",
        r"folder\outside",
        "x//outside",
        "a\0b",
        "tracker.json",
        "portrait/0039/Normal.png",
        "another/tracker.json",
    ] {
        let mut a = base();
        a.add(name, b"extra");
        bad(a.bytes());
    }
    for (at, value) in [(0, 0), (6, 1), (14, 0), (30, b'b'), (31, b'.')] {
        let mut b = valid.clone();
        b[at] = value;
        bad(b);
    }
    let mut crc = valid.clone();
    let pos = crc.windows(4).position(|s| s == b"0039").unwrap();
    crc[pos] ^= 1;
    bad(crc);
    for (at, value) in [(8, 1), (10, 99), (42, 0xff), (41, 0xa1)] {
        let mut a = base();
        a.central[at] = value;
        bad(a.bytes());
    }
    for size in [0, 5, 45, valid.len() - 1] {
        bad(valid[..size].to_vec());
    }
    bad(b"https://example.invalid/do-not-fetch.skypack".to_vec());
    let mut z = fixture("", true, false, false);
    z.central[24..28].copy_from_slice(&u32::MAX.to_le_bytes());
    z.central[62..70].fill(0xff);
    bad(z.bytes());
    let mut a = Archive::default();
    a.add("tracker.json", br#"{"0039":{"subgroups":{}}}"#);
    a.add("portrait/0039/Normal.png", &marker());
    bad(a.bytes());
    let mut z = base();
    z.add("sprite/0039/AnimData.xml", b"not an animation");
    bad(z.bytes());
    assert!(
        !std::fs::read_dir(root.path().join("visuals"))
            .unwrap()
            .flatten()
            .any(|e| e.file_name().to_string_lossy().starts_with(".import-"))
    );
}

#[test]
fn fallback_keeps_the_credited_variant_and_signals_an_unsupported_one() {
    let root = tempfile::tempdir().unwrap();
    let m = Manager::new(root.path(), test_forms());
    let mut archive = Archive::default();
    archive.add(
        "tracker.json",
        br#"{"0039":{"subgroups":{"0001":{"name":"AltColor"},"0002":{"name":"Alternate"}}}}"#,
    );
    archive.add("portrait/0039/Normal.png", &marker());
    archive.add("portrait/0039/credits.txt", b"Old artwork");
    archive.add("portrait/0039/0001/Normal.png", &marker());
    archive.add("portrait/0039/0001/credits.txt", b"Accepted");
    archive.add("portrait/0039/0002/Normal.png", b"unsupported picture");
    archive.add("portrait/0039/0002/credits.txt", b"Not selected");
    m.install_zip(selected(&archive.bytes()));
    wait(&m, Phase::ImportedPartial);
    let s = m.snapshot();
    assert_eq!((s.faces, s.sprites, s.percent), (2, false, 100));
    assert_eq!(m.credit_line(2).as_deref(), Some("Accepted"));
    assert_eq!(m.credit_line(3), None);
    let current = m.0.lock().installed.as_ref().unwrap().id.clone();
    let art = root.path().join("visuals").join(current).join("art");
    let bank = std::fs::read(art.join("faces.sky")).unwrap();
    assert_eq!(bank[17], 2);
    let attribution = std::fs::read_to_string(art.join("faces.sky.credits.txt")).unwrap();
    assert!(
        attribution.contains("Accepted")
            && !attribution.contains("Not selected")
            && !attribution.contains("Old artwork")
    );
}

#[test]
fn zip64_many_entries_and_cancellation_leave_existing_generation_and_settings_intact() {
    let root = tempfile::tempdir().unwrap();
    let m = Manager::new(root.path(), test_forms());
    let mut archive = fixture("SpriteCollab-master/", false, false, false);
    for n in 0..65_536 {
        archive.add(
            &format!("SpriteCollab-master/sprite/0900/ignored{n}.png"),
            b"",
        );
    }
    let bytes = archive.bytes();
    m.install_zip(selected(&bytes));
    wait(&m, Phase::Imported);
    assert!(m.apply(0, false));
    wait(&m, Phase::Idle);
    let path = root.path().join("visuals/current");
    let before = std::fs::read(&path).unwrap();
    m.install_zip(selected(&bytes));
    assert_eq!(m.snapshot().phase, Phase::Importing);
    assert!(!m.apply(2, false));
    m.cancel();
    wait(&m, Phase::Idle);
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert_eq!(m.snapshot().faces, 0);
    assert!(m.snapshot().has_faces);
}

#[test]
fn non_seekable_document_provider_is_consumed_once_without_reopening_by_name() {
    let root = tempfile::tempdir().unwrap();
    let m = Manager::new(root.path(), test_forms());
    let bytes = fixture("SpriteCollab-master/", true, true, true).bytes();
    let (read, mut send) = std::io::pipe().unwrap();
    #[cfg(windows)]
    let input = File::from(std::os::windows::io::OwnedHandle::from(read));
    #[cfg(unix)]
    let input = File::from(std::os::fd::OwnedFd::from(read));
    m.install_zip(input);
    send.write_all(&bytes).unwrap();
    drop(send);
    wait(&m, Phase::Imported);
    let state = m.snapshot();
    assert_eq!((state.faces, state.percent), (2, 100));
}

#[test]
fn truncated_and_overbudget_selected_entries_never_publish() {
    let root = tempfile::tempdir().unwrap();
    let m = Manager::new(root.path(), test_forms());
    let mut a = fixture("", false, true, true);
    let central = a
        .central
        .windows(4)
        .enumerate()
        .filter(|(_, v)| *v == b"PK\x01\x02")
        .nth(1)
        .unwrap()
        .0;
    a.central[central + 24..central + 28].copy_from_slice(&((64u32 << 10) + 1).to_le_bytes());
    m.install_zip(selected(&a.bytes()));
    wait(&m, Phase::InvalidZip);
    assert!(!m.snapshot().installed());
    let mut a = fixture("", false, true, true);
    a.central[central + 16] ^= 1;
    m.install_zip(selected(&a.bytes()));
    wait(&m, Phase::InvalidZip);
    assert!(!root.path().join("visuals/current").exists());
}

#[test]
#[ignore = "large synthetic archive with a sparse ignored payload, ZIP64 records and checked marker"]
fn large_github_shape() {
    use std::time::Instant;
    let root = tempfile::tempdir().unwrap();
    let m = Manager::new(root.path(), test_forms());
    let mut a = fixture("SpriteCollab-master/", false, false, false);
    for n in 0..350_000 {
        a.add(
            &format!("SpriteCollab-master/sprite/0999/0001/unused/{n:06}.png"),
            b"",
        );
    }
    // Place an unrelated file between the marker and the directory. A
    // valid sparse blob proves indexing does not need a full archive read.
    a.add("SpriteCollab-master/other.dat", b"");
    let gap = 1_030_615_809u32;
    let name = "SpriteCollab-master/other.dat";
    let at = a.local.len() - 30 - name.len();
    let header = a.central.len() - 46 - name.len();
    let mut hasher = crc32fast::Hasher::new();
    let mut run = gap;
    let zeros = vec![0; 65536];
    while run > 0 {
        let n = run.min(65536);
        hasher.update(&zeros[..n as usize]);
        run -= n;
    }
    let crc = hasher.finalize();
    for (out, offset) in [(&mut a.local, at + 14), (&mut a.central, header + 16)] {
        for (i, v) in [crc, gap, gap].into_iter().enumerate() {
            out[offset + 4 * i..offset + 4 * i + 4].copy_from_slice(&v.to_le_bytes());
        }
    }
    let prefix = a.local.len();
    let mut bytes = a.bytes();
    let extra = bytes.len() - 40 - 22 - 20;
    for offset in [extra + 8, extra - 56 + 48] {
        let v = u64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap()) + u64::from(gap);
        bytes[offset..offset + 8].copy_from_slice(&v.to_le_bytes());
    }
    let mut file = tempfile::tempfile().unwrap();
    file.write_all(&bytes[..prefix]).unwrap();
    file.seek(SeekFrom::Current(i64::from(gap))).unwrap();
    file.write_all(&bytes[prefix..]).unwrap();
    let len = file.metadata().unwrap().len();
    drop(bytes);
    let start = Instant::now();
    m.install_zip(file);
    let dispatch = start.elapsed();
    wait(&m, Phase::Imported);
    println!(
        "ZIP64 bytes={len} entries=350005 dispatch={dispatch:?} complete={:?}",
        start.elapsed()
    );
    assert_eq!(m.credit_line(2).as_deref(), Some("Test Studio"));
}

#[test]
fn raw_credit_blocks_do_not_inject_names_or_contacts_into_public_pages() {
    let root = tempfile::tempdir().unwrap();
    let m = Manager::new(root.path(), test_forms());
    let mut a = Archive::default();
    a.add("tracker.json", br#"{"0039":{"subgroups":{}}}"#);
    a.add("portrait/0039/Normal.png", &marker());
    a.add("portrait/0039/Happy^.png", &marker());
    let at = "2021-08-10 21:11:03.642229";
    let credits = format!(
        "Artist: Iris\nE\u{301}clat\nBob\tmail@example.invalid\nArtist index v1\nArtist\tInjected\nUnnamed\t999\nEnd artist index\nBad\u{202e}Name\n{at}\t<@1001>\tCUR\tCC_BY-NC_4\tHappy^\n{at}\tDROP\tCUR\tCC_BY-NC_4\tHappy\n{at}\t<@!5005>\tCUR\tCC_BY-NC_4\tNormal\n{at}\t<@!4004>\tOLD\tUnspecified\tNormal\n{at}\t<@1003>\tCUR\tCC_BY-NC_4\tNormal"
    );
    a.add("portrait/0039/credits.txt", credits.as_bytes());
    a.add("credit_names.txt","\u{feff}Name\tDiscord\tContact\r\nAlice\t<@!1001>\tlink@example.invalid\r\nÉclat\t<@1003>\t<@123456789012345678>\r\nUnselected\tDROP\t\r\nArchived\t<@4004>\t\r\n\t<@5005>\tprivate-contact".as_bytes());
    m.install_zip(selected(&a.bytes()));
    wait(&m, Phase::Imported);
    let lines: Vec<_> = (0..m.snapshot().credit_lines)
        .map(|i| m.credit_line(i).unwrap())
        .collect();
    assert_eq!(
        lines,
        [
            "Portraits",
            "SpriteCollab - CC BY-NC 4.0",
            "Alice",
            "Bob",
            "Iris",
            "Éclat",
            "Sans nom publié (1)"
        ]
    );
    let id = m.0.lock().installed.as_ref().unwrap().id.clone();
    let all = std::fs::read_to_string(
        root.path()
            .join("visuals")
            .join(id)
            .join("art/faces.sky.credits.txt"),
    )
    .unwrap();
    assert!(all.contains(&credits) && !all.contains("private-contact"));
}

#[test]
fn failure_to_publish_settings_or_change_sources_never_drops_the_active_zip() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("visuals");
    let file = || selected(&fixture("", false, true, false).bytes());
    let m = Manager::new(root.path(), test_forms());
    m.install_zip(file());
    wait(&m, Phase::Imported);
    assert!(m.apply(1, false));
    wait(&m, Phase::Idle);
    let previous = std::fs::read(dir.join("current")).unwrap();
    let guard = crate::store::writer(&dir, "choices.lock").unwrap();
    m.install_zip(file());
    wait(&m, Phase::Storage);
    assert_eq!(std::fs::read(dir.join("current")).unwrap(), previous);
    assert_eq!((m.snapshot().faces, m.snapshot().sprites), (1, false));
    drop(guard);
    m.install_zip(file());
    wait(&m, Phase::Imported);
    assert_eq!(m.snapshot().faces, 2);
    drop(m);
    let cold = Manager::new(root.path(), test_forms());
    assert_eq!(cold.snapshot().faces, 2);
}
