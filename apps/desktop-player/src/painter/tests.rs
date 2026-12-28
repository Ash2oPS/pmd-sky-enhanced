use super::*;
use sky_core::input::Arrangement;
use std::{
    io::{Read, Write},
    path::Path,
};

#[test]
fn rejected_frames_keep_the_last_valid_pixels_and_the_footer() {
    assert!(Painter::new(0, 0).is_err());
    assert!(Painter::new(u16::MAX, u16::MAX).is_err());
    let mut p = Painter::new(512, 412).unwrap();
    let source = vec![0xff45_6789; WIDTH * HEIGHT];
    let views = Layout::fit(512, 384, Arrangement::Stacked, Role::Main).unwrap();
    p.draw(views, (&source, &source)).unwrap();
    let saved = p.pixels().to_vec();
    let too_large = Layout::fit(1024, 384, Arrangement::SideBySide, Role::Main).unwrap();
    assert!(p.draw(too_large, (&source, &source)).is_err());
    assert!(p.draw(views, (&source, &[])).is_err());
    assert_eq!(saved, p.pixels());
    let other = Layout::fit(512, 384, Arrangement::SideBySide, Role::Info).unwrap();
    p.draw(other, (&source, &source)).unwrap();
    assert_eq!(p.pixels()[128], BACKGROUND);
    assert_eq!(p.pixels()[96 * 512], source[0]);
    assert_eq!(&p.pixels()[p.canvas..], &saved[p.canvas..]);
    assert!(saved[p.canvas..].iter().any(|&v| v != BACKGROUND));
}

#[test]
fn every_client_pixel_matches_hit_testing() {
    let panels = [0, 1].map(|id| {
        (0..WIDTH * HEIGHT)
            .map(|p| 0xff00_0000 | id << 16 | p as u32)
            .collect::<Vec<_>>()
    });
    for (width, height) in [(256, 412), (513, 223), (1024, 412), (1027, 801)] {
        let mut p = Painter::new(width, height).unwrap();
        let address = p.pixels().as_ptr();
        for mode in [
            Arrangement::Stacked,
            Arrangement::SideBySide,
            Arrangement::Single,
        ] {
            for first in [Role::Main, Role::Info] {
                let Some(layout) = Layout::fit(width, height - FOOTER_HEIGHT, mode, first) else {
                    continue;
                };
                p.draw(layout, (&panels[0], &panels[1])).unwrap();
                assert_eq!(address, p.pixels().as_ptr());
                for (i, pixel) in p.pixels()[..p.canvas].iter().enumerate() {
                    let hit = layout.hit(((i % p.stride) as i32, (i / p.stride) as i32));
                    let expected = hit.map_or(BACKGROUND, |(role, (x, y))| {
                        panels[role as usize][usize::from(y) * WIDTH + usize::from(x)]
                    });
                    assert_eq!(*pixel, expected, "client index {i}");
                }
            }
        }
    }
}

#[test]
#[ignore = "explicit private pilot captures and a new private output path"]
fn private_paint() -> io::Result<()> {
    let input = std::env::var_os("SKY_PAINT_FRAMES").unwrap();
    let output = std::env::var_os("SKY_PAINT_DIR").unwrap();
    for (name, step, w, h, mode, first) in [
        (
            "paysage",
            1180,
            1024,
            412,
            Arrangement::SideBySide,
            Role::Main,
        ),
        ("vertical", 1302, 256, 412, Arrangement::Stacked, Role::Main),
        (
            "inverse",
            1268,
            512,
            220,
            Arrangement::SideBySide,
            Role::Info,
        ),
    ] {
        let mut file = std::fs::File::open(Path::new(&input).join(format!("{step}.bmp")))?;
        let mut header = [0; 54];
        file.read_exact(&mut header)?;
        assert_eq!(&header[..2], b"BM");
        let mut bytes = vec![0; WIDTH * HEIGHT * 8];
        file.read_exact(&mut bytes)?;
        let pixels: Vec<_> = bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| u32::from_le_bytes(*b))
            .collect();
        let layout = Layout::fit(w, h - FOOTER_HEIGHT, mode, first).unwrap();
        let mut painter = Painter::new(w, h)?;
        let start = std::time::Instant::now();
        for _ in 0..120 {
            painter.draw(layout, pixels.split_at(WIDTH * HEIGHT))?;
            std::hint::black_box(painter.pixels());
        }
        println!(
            "size={w}x{h} ns_per_frame={}",
            start.elapsed().as_nanos() / 120
        );
        let length = (painter.pixels().len() * 4) as i32;
        for (at, value) in [
            (2, 54 + length),
            (18, i32::from(w)),
            (22, -i32::from(h)),
            (34, length),
        ] {
            header[at..at + 4].copy_from_slice(&value.to_le_bytes());
        }
        let mut file = io::BufWriter::new(std::fs::File::create_new(
            Path::new(&output).join(format!("{name}.bmp")),
        )?);
        file.write_all(&header)?;
        for pixel in painter.pixels() {
            file.write_all(&pixel.to_le_bytes())?;
        }
        file.flush()?;
    }
    Ok(())
}
