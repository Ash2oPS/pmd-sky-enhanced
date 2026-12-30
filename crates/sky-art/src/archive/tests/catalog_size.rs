//! Large but entirely synthetic profile. Exercise all supported branches,
//! more than 128 MiB of normalized animation data and a second cold load.
use super::samples::{Archive, marker, selected};
use super::{File, Manager, Phase, fs, wait};
use crate::render::Forms;
use sky_nds::{boot::Cartridge, machine::Machine};
use std::time::Instant;

fn plane(value: u8) -> Vec<u8> {
    let (width, height) = (96, 192);
    let mut pixels = vec![0; width * height * 4];
    for y in 0..height {
        for x in 0..width {
            let at = 4 * (y * width + x);
            let sample = if value == 0 {
                [15, 30, 45, 255]
            } else if x % 24 == 12 && y % 24 == 18 {
                if value == 1 {
                    [0, 255, 0, 255]
                } else {
                    [255; 4]
                }
            } else {
                [0; 4]
            };
            pixels[at..at + 4].copy_from_slice(&sample);
        }
    }
    let mut data = vec![];
    let mut writer = png::Encoder::new(&mut data, width as u32, height as u32);
    writer.set_color(png::ColorType::Rgba);
    writer
        .write_header()
        .unwrap()
        .write_image_data(&pixels)
        .unwrap();
    data
}
fn action(i: u8) -> String {
    format!(
        "<Anim><Name>Sample{i}</Name><Index>{i}</Index><FrameWidth>24</FrameWidth><FrameHeight>24</FrameHeight><Durations>{}</Durations></Anim>",
        "<Duration>4</Duration>".repeat(4)
    )
}
#[test]
#[ignore = "large synthetic motion bank with the verified game roster"]
fn private_all_roster_and_large_motion_bank() {
    let root = std::path::PathBuf::from(std::env::var_os("SKY_FAMILIES_SOURCE").unwrap());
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
    let mut package = Archive::default();
    package.compressed = false;
    let mut species = serde_json::Map::new();
    let mut folders = Vec::new();
    for n in (1..=492).chain([
        570, 571, 653, 654, 655, 656, 657, 658, 722, 723, 724, 744, 745,
    ]) {
        let id = format!("{n:04}");
        folders.push(id.clone());
        species.insert(id, serde_json::json!({"subgroups":{}}));
    }
    species.insert(
        "0745".into(),
        serde_json::json!({"subgroups":{"0002":{"name":"Midnight"},"0003":{"name":"Dusk"}}}),
    );
    folders.push("0745/0002".into());
    folders.push("0745/0003".into());
    let base = "SpriteCollab-master/";
    package.add(
        &format!("{base}tracker.json"),
        &serde_json::to_vec(&species).unwrap(),
    );
    let keys = [0, 1, 4, 6, 7];
    let xml = format!(
        "<AnimData><ShadowSize>0</ShadowSize><Anims>{}</Anims></AnimData>",
        keys.map(action).join("")
    );
    let face = marker();
    let planes = [plane(0), plane(1), plane(2)];
    for id in &folders {
        let p = format!("{base}portrait/{id}");
        let s = format!("{base}sprite/{id}");
        package.add(&format!("{p}/Normal.png"), &face);
        package.add(&format!("{p}/credits.txt"), b"Marker");
        package.add(&format!("{s}/AnimData.xml"), xml.as_bytes());
        package.add(&format!("{s}/credits.txt"), b"Sample");
        for key in keys {
            for (file, bytes) in ["Anim", "Offsets", "Shadow"].into_iter().zip(&planes) {
                package.add(&format!("{s}/Sample{key}-{file}.png"), bytes);
            }
        }
    }
    let scratch = tempfile::tempdir().unwrap();
    let m = Manager::new(scratch.path(), forms.clone());
    let file = selected(&package.bytes());
    let start = Instant::now();
    m.install_zip(file);
    let request = start.elapsed();
    wait(&m, Phase::Imported);
    let snapshot = m.snapshot();
    assert!(snapshot.has_faces && snapshot.has_motions && snapshot.sprites && snapshot.faces == 2);
    let bank = scratch
        .path()
        .join("visuals")
        .join(m.0.lock().installed.as_ref().unwrap().id.clone())
        .join("art");
    let header = |name: &str| {
        use std::io::Read;
        let mut b = [0; 12];
        File::open(bank.join(name))
            .unwrap()
            .read_exact(&mut b)
            .unwrap();
        u32::from_le_bytes(b[8..].try_into().unwrap()) as usize
    };
    assert_eq!(header("faces.sky"), folders.len());
    assert_eq!(header("motions.sky"), folders.len() * keys.len());
    let bytes = fs::metadata(bank.join("motions.sky")).unwrap().len();
    assert!(bytes > 128 << 20);
    let import = start.elapsed();
    drop(m);
    let start = Instant::now();
    let m = Manager::new(scratch.path(), forms);
    wait(&m, Phase::Idle);
    let state = m.snapshot();
    assert_eq!(
        (state.faces, state.sprites, state.credit_lines),
        (2, true, snapshot.credit_lines)
    );
    println!(
        "forms={} motion bytes={bytes} request={request:?} import={import:?} cold={:?}",
        folders.len(),
        start.elapsed()
    );
}
