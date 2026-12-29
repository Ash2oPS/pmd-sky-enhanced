//! Private native menu checkpoints. Emit only aggregates and divergence coordinates.
use super::*;
mod scalar;
use std::io::Read;
use std::path::Path;

const PIXELS: usize = 256 * 192;
const STEPS: [u32; 3] = [1180, 1268, 1302];

pub(super) fn replay(path: &Path, frames: usize) -> Vec<(u16, Option<(u8, u8)>)> {
    assert!(frames <= 100_000);
    let mut inputs = vec![(0, None); frames];
    let file = sky_inspect::open_read_only(path).unwrap();
    assert!(file.metadata().unwrap().len() < 65536);
    let mut text = String::new();
    file.take(65536).read_to_string(&mut text).unwrap();
    for entry in text.split_ascii_whitespace() {
        let fields: Vec<_> = entry
            .split(',')
            .map(|x| x.parse::<usize>().unwrap())
            .collect();
        assert!(matches!(fields.len(), 3 | 5));
        let (start, end, keys) = (fields[0], fields[1], fields[2]);
        assert!(start > 0 && end >= start && keys <= 4095);
        let point = if fields.len() == 5 {
            assert!(fields[3] < 256 && fields[4] < 192);
            Some((fields[3] as u8, fields[4] as u8))
        } else {
            None
        };
        for (buttons, touch) in inputs.iter_mut().take(end).skip(start - 1) {
            *buttons |= keys as u16;
            *touch = point.or(*touch);
        }
    }
    inputs
}

pub(super) fn capture(path: &Path) -> Vec<u32> {
    let mut file = sky_inspect::open_read_only(path).unwrap();
    assert_eq!(file.metadata().unwrap().len() as usize, 54 + 8 * PIXELS);
    let mut header = [0; 54];
    file.read_exact(&mut header).unwrap();
    let value = |at: usize| i32::from_le_bytes(header[at..at + 4].try_into().unwrap());
    assert!(
        &header[..2] == b"BM"
            && value(10) == 54
            && value(14) == 40
            && value(18) == 256
            && value(22) == -384
            && value(26) == 0x200001
            && value(30) == 0
    );
    let mut data = vec![0; 8 * PIXELS];
    file.read_exact(&mut data).unwrap();
    data.as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b))
        .collect()
}

#[test]
fn busproof_menu_declines_unsupported_banks_sprites_and_effects() {
    let mut m = system(&[HALT], &[HALT], false);
    assert_eq!(scalar::predict(&m).err(), Some("unsupported VRAM mapping"));
    // Install the bank and output profile only. No private asset or command.
    for (offset, word) in [
        (0x240, 0x8384_8281),
        (0x244, 0x0385_8384),
        (0x248, 0x8282),
        (0, 0xc021_1f18),
        (0x1000, 0x40a1_1f10),
        (0x50, 0x41),
        (0x1050, 0x40),
        (0x60, 1),
        (0x354, 0x7fff),
    ] {
        m.hw.write::<true, 4>(0x0400_0000 + offset, word, false);
    }
    assert_eq!(scalar::predict(&m).err(), Some("unsupported menu sprite"));
    for i in 0..256 {
        m.hw.write::<true, 2>(0x0700_0000 + i * 8, 0x200, false);
    }
    let blank = scalar::predict(&m).unwrap();
    assert!(blank.owners.iter().all(|&id| id == 32));
    assert_eq!(blank.transparent, [4 * PIXELS; 2]);
    m.hw.write::<true, 2>(0x0400_106c, 0x8001, false);
    assert_eq!(
        scalar::predict(&m).err(),
        Some("unsupported menu composition")
    );
}

#[test]
#[ignore = "private EU image, input sequence and reference frames required"]
fn private_menu() {
    let path = std::env::var_os("SKY_MENU_IMAGE").unwrap();
    let sha = std::env::var("SKY_MENU_SHA").unwrap();
    let root = std::env::var_os("SKY_MENU_FRAMES").unwrap();
    let inputs = replay(
        Path::new(&std::env::var_os("SKY_MENU_INPUTS").unwrap()),
        *STEPS.last().unwrap() as usize,
    );
    let mut m = Machine::new(Cartridge::open(Path::new(&path), &sha).unwrap());
    for (index, (keys, touch)) in inputs.into_iter().enumerate() {
        let frame = index as u32 + 1;
        if !STEPS.contains(&frame) {
            assert!(m.frame(keys, touch, false).is_ok());
            continue;
        }
        let start = std::time::Instant::now();
        let predicted = scalar::predict(&m).unwrap();
        let prediction = start.elapsed();
        m.hw.video.watch_layers();
        let start = std::time::Instant::now();
        assert!(m.frame(keys, touch, true).is_ok());
        let elapsed = start.elapsed();
        let reference = capture(&Path::new(&root).join(format!("{frame}.bmp")));
        assert_eq!(m.at_main_menu(), frame != 1302, "root selection {frame}");
        let owners = m.hw.video.take_layer_owners();
        let (a, b) = m.screens();
        let native = a.iter().chain(b);
        assert_eq!(
            m.hw.video.first_geometry_difference(&predicted.geometry),
            None,
            "geometry frame {frame}"
        );
        assert_eq!((a.len(), b.len()), (PIXELS, PIXELS));
        assert!(
            !b.iter().chain(a).eq(reference.iter()),
            "panel order {frame}"
        );
        assert_eq!(predicted.objects > 0, frame != 1268);
        assert!(
            predicted.overlaps.iter().all(|n| *n > 0)
                && predicted.transparent.iter().all(|n| *n > 0)
        );
        let owner_error = owners
            .iter()
            .zip(&predicted.owners)
            .position(|(a, b)| a != b);
        let color_error = native
            .clone()
            .zip(&predicted.pixels)
            .position(|(a, b)| a != b);
        let capture_error = native.zip(&reference).position(|(a, b)| a != b);
        println!(
            "frame={frame} transparent={:?} overlaps={:?} cursor={} prediction_us={} native_step_us={}",
            predicted.transparent,
            predicted.overlaps,
            predicted.objects,
            prediction.as_micros(),
            elapsed.as_micros()
        );
        assert_eq!(
            (owner_error, color_error, capture_error),
            (None, None, None),
            "frame {frame}"
        );
    }
}
