//! Each scanout shown both with and without the host's attack cues.
use super::{menu_video::replay, *};
use crate::{
    boot::{RAM, half, word},
    video::{
        Warning,
        presentation::{DisplayList, Kind, ONE, Surface},
    },
};
use std::path::PathBuf;

fn path(k: &str) -> PathBuf {
    std::env::var_os(k)
        .expect("missing local check input")
        .into()
}

fn list() -> DisplayList {
    let mut list = DisplayList::new();
    list.dungeon_lighting(true, None);
    list.dungeon_atmosphere(true, true);
    list.observe_windows(true);
    list.lower_map(true);
    list.observe_relief(true);
    list
}

#[test]
#[ignore = "local C2SP image, digest and native opening inputs"]
fn live_beach_warning() {
    use crate::machine::shortcuts::{Gesture, Shortcuts};
    let rom = Cartridge::open(
        &path("SKY_QOL_IMAGE"),
        &std::env::var("SKY_QOL_SHA").unwrap(),
    )
    .unwrap();
    let mut m = Machine::new(rom);
    for (keys, touch) in replay(&path("SKY_QOL_INPUT"), 38380) {
        m.frame(keys, touch, false).unwrap();
    }
    let mut c = Shortcuts::new(&m);
    c.set_realtime(true);
    let mut stage = list();
    let target = Surface::new(1920, 1080).unwrap();
    let mut output = vec![0; target.pixel_count()];
    let mut drawn = 0;
    let mut offered = 0;
    let mut peak = 0;
    for _ in 0..2100 {
        let showing = c.charge().is_some();
        c.frame(&mut m, 0, None, Gesture::default(), |m, k, t| {
            if showing {
                m.frame_present(k, t, &mut stage, target)
            } else {
                m.frame(k, t, false)
            }
        })
        .unwrap();
        if !c.in_dungeon(&m) {
            break;
        }
        if showing {
            offered += 1;
            let warm = m.screens().1.to_vec();
            m.preview_warnings(&[]);
            let diff = changes(&warm, m.screens().1);
            if diff > 0 {
                drawn += 1;
                peak = peak.max(diff);
                assert!(stage.draw(target, ONE, &mut output));
            }
            if c.charge().is_none() {
                break;
            }
        }
    }
    println!("boss reaction frames={offered} visible={drawn} peak={peak}");
    assert_eq!((offered, drawn), (33, 33));
    assert!(peak > 20);
    assert_eq!(m.revision(), 0);
}

fn changes(left: &[u32], right: &[u32]) -> usize {
    assert_eq!(left.len(), right.len());
    left.iter().zip(right).filter(|(a, b)| a != b).count()
}

#[test]
#[ignore = "local C2SP image, digest and native opening inputs"]
fn beach_warning() {
    let rom = Cartridge::open(
        &path("SKY_QOL_IMAGE"),
        &std::env::var("SKY_QOL_SHA").unwrap(),
    )
    .unwrap();
    let mut m = Machine::new(rom);
    for (keys, touch) in replay(&path("SKY_QOL_INPUT"), 38380) {
        m.frame(keys, touch, false).unwrap();
    }
    let mut lit = list();
    let mut plain = list();
    let target = Surface::new(1920, 1080).unwrap();
    let mut a = vec![0; target.pixel_count()];
    let mut b = a.clone();
    let mut total = 0;
    let mut pixels = 0;
    let mut depth_pixels = 0;
    for frame in 38381..=38428 {
        let hw = &mut m.hw;
        let ram = &hw.mem.bytes[..RAM];
        let d = &ram[(word(ram, 0x354138) - MAIN) as usize..];
        let actor = |slot: usize| 0x12dcc + slot * 184;
        let pos = word(d, actor(0) + 4);
        let enemies = [pos - 0x10000, pos - 0x10001].map(|tile| {
            (4..20)
                .find(|&n| word(d, actor(n)) == 1 && word(d, actor(n) + 4) == tile)
                .unwrap()
        });
        let signals = enemies.map(|enemy| Warning {
            id: half(d, actor(enemy) + 0x26),
            intensity: 255,
        });
        let oam = hw.video.scanout_storage().2;
        let owners = enemies.map(|enemy| {
            let tile = half(d, actor(enemy) + 0x2c + 0x32);
            let mut found = (0..128).filter(|n| {
                half(oam, n * 8) & 0x300 != 0x200 && half(oam, n * 8 + 4) & 1023 == tile
            });
            let tag = found.next().unwrap();
            assert!(found.next().is_none());
            tag as u8 + 128
        });
        let expected = match frame {
            38382..=38401 => 0..1,
            38402..=38421 => 1..2,
            38422 => 0..2,
            _ => 0..0,
        };
        if frame == 38423 {
            // Hide both actors from a disposable observer, never the running
            // machine. The same submitted OAM is insufficient to draw them.
            let mut hidden = ram.to_vec();
            for enemy in enemies {
                hidden[(word(ram, 0x354138) - MAIN) as usize + actor(enemy) + 0x20] = 0;
            }
            hw.video.set_warnings(&signals, &hidden, &hw.io[0]);
        } else {
            let other = match frame {
                38424 => Warning {
                    id: u16::MAX,
                    intensity: 255,
                },
                38425 => Warning {
                    intensity: 0,
                    ..signals[0]
                },
                _ => Warning {
                    id: half(d, actor(0) + 0x26),
                    intensity: 255,
                },
            };
            m.preview_warnings(if expected.is_empty() {
                std::slice::from_ref(&other)
            } else {
                &signals[expected.clone()]
            });
        }
        let hw = &mut m.hw;
        let ram = &hw.mem.bytes[..RAM];
        plain.prepare(&mut hw.video, ram, &hw.io[0], hw.frame, target);
        m.frame_present(0, None, &mut lit, target).unwrap();
        let upper = m.screens().0.to_vec();
        let native = m.screens().1.to_vec();
        m.hw.video.set_warnings(&[], &[], &[]);
        plain.finish(&mut m.hw.video);
        assert!(m.screens().0 == upper);
        let tags = m.hw.video.take_layer_owners();
        let eligible = &owners[expected];
        for (i, &tag) in tags.iter().enumerate() {
            assert_eq!(
                native[i] != m.screens().1[i],
                eligible.contains(&tag),
                "body ownership at {frame} pixel {i}"
            );
        }
        let changed = changes(&native, m.screens().1);
        assert_eq!(lit.stats().kind, Kind::Dungeon);
        assert!(lit.draw(target, ONE, &mut a));
        assert!(plain.draw(target, ONE, &mut b));
        let wide = changes(&a, &b);
        let depth = changes(lit.relief().unwrap(), plain.relief().unwrap());
        assert_eq!(wide, changed * 25, "wide at {frame}");
        if !eligible.is_empty() {
            assert!(
                changed > 0 && depth > 0 && depth <= changed,
                "relief at {frame}: {depth} / {changed}"
            );
            total += 1;
            pixels += changed;
            depth_pixels += depth;
        } else {
            assert_eq!((changed, wide, depth), (0, 0, 0));
        }
    }
    println!(
        "warnings={total} native={pixels} wide={} relief={depth_pixels}",
        pixels * 25
    );
    assert_eq!(total, 41);
    assert_eq!(m.revision(), 0);
}
