//! Host-only presentation on a new guest. The two-panel checkpoint files
//! are read-only and the native store is never opened.
use super::{CHECKS, Cartridge, Machine, capture, path, replay};
use crate::video::presentation::{DisplayList, Kind, ONE, Surface};

#[test]
#[ignore = "private EU prologue inputs and independent native reference images"]
fn adaptive_transitions() {
    let sha = std::env::var("SKY_STORY_SHA").unwrap();
    let mut machine = Machine::new(Cartridge::open(&path("IMAGE"), &sha).unwrap());
    machine.set_translation(true);
    let controls = replay(&path("FAST"), super::END);
    let folder = path("FAST_RUN").join("target/evidence/frames");
    let mut list = DisplayList::new();
    list.observe_windows(true);
    list.lower_map(true);
    list.dungeon_lighting(true, None);
    list.dungeon_atmosphere(true, true);
    let wide = Surface::new(2520, 1080).unwrap();
    let thor = Surface::new(1920, 1080).unwrap();
    let mut image = vec![0; wide.pixel_count()];
    let mut references = 0;
    let mut relief = 0;
    for (index, (keys, point)) in controls.into_iter().enumerate() {
        let frame = index + 1;
        let checkpoint = CHECKS.contains(&frame) || super::FAST.contains(&frame);
        let opening = matches!(frame, 12800..=12860 | 13431..=13442);
        let pan = (25915..=25927).contains(&frame);
        let fight = matches!(frame, 37919..=37945 | 38369 | 39369 | 40791);
        if !checkpoint && !opening && !pan && !fight && frame != 18360 {
            machine.frame(keys, point, false).unwrap();
            continue;
        }
        let target = if opening || pan { wide } else { thor };
        let depth = !matches!(frame, 13125 | 25916 | 25926 | 37944);
        list.observe_relief(depth);
        machine
            .frame_present(keys, point, &mut list, target)
            .unwrap();
        if checkpoint {
            let expected = capture(&folder.join(format!("{frame}.bmp")));
            let (top, bottom) = machine.screens();
            assert!(
                top.iter().chain(bottom).copied().eq(expected),
                "guest {frame}"
            );
            references += 1;
        }
        if frame == 18360 {
            // The horizon and the sea are two halves of one illustration.
            assert!(list.quads().is_empty() && list.relief().is_none());
            assert_eq!(list.role(), Kind::Original);
            continue;
        }
        if matches!(frame, 49225 | 63791 | 70050) {
            assert_eq!(list.role(), Kind::Ground, "cutaway {frame}");
            assert!(list.quads().is_empty() && list.relief().is_none());
        }
        if opening || pan || fight || frame == 13125 || frame == 42682 {
            assert_eq!(
                list.stats().kind,
                if fight { Kind::Dungeon } else { Kind::Ground },
                "scene {frame}"
            );
            assert_eq!(list.relief().is_some(), depth, "relief {frame}");
            relief += usize::from(depth);
            assert_eq!(list.stats().mismatches, 0, "backdrop {frame}");
            assert!(list.draw(target, ONE, &mut image[..target.pixel_count()]));
        }
        if frame == 12800 || frame == 13431 {
            assert!(image.iter().all(|&p| p == 0xff00_0000));
        }
        if matches!(frame, 37940 | 38369 | 39369 | 40791) {
            assert_eq!(list.stats().outlines, 2);
            assert_eq!(list.relief().unwrap()[12], 4);
        }
    }
    assert_eq!(machine.revision(), 367);
    println!("adaptive references={references} relief={relief}");
}
