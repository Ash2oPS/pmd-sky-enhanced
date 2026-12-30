//! Optional replay through the player renderer. No storage, UI, or device.
use super::*;
use sky_art::render::{self as library, dungeon_art};
use std::{env, fs, path::PathBuf};

fn input(key: &str) -> PathBuf {
    let path = PathBuf::from(env::var_os(key).expect("missing explicit local input"));
    assert!(path.is_absolute());
    path
}

fn route() -> Vec<(u16, Option<(u8, u8)>)> {
    let path = input("SKY_TEAM_INPUT");
    assert!(
        path.symlink_metadata()
            .is_ok_and(|m| m.is_file() && m.len() < 65536)
    );
    let mut keys = vec![(0u16, None); 28900];
    for event in fs::read_to_string(path).unwrap().split_ascii_whitespace() {
        let fields: Vec<_> = event
            .split(',')
            .map(|s| s.parse::<usize>().unwrap())
            .collect();
        let [first, last, key, rest @ ..] = fields.as_slice() else {
            panic!("missing fields")
        };
        assert!(*first > 0 && last >= first && *key < 4096);
        let touch = match rest {
            [] => None,
            &[x, y] if x < 256 && y < 192 => Some((x as u8, y as u8)),
            _ => panic!("invalid touch"),
        };
        for (buttons, point) in keys.iter_mut().take(*last).skip(*first - 1) {
            *buttons |= *key as u16;
            *point = touch.or(*point);
        }
    }
    keys
}

#[test]
#[ignore = "requires a verified cartridge, a private route and a local team pack"]
fn first_dungeon() {
    let root = input("SKY_TEAM_ROOT");
    let source = input("SKY_TEAM_SOURCE");
    let new_machine = || {
        let mut machine = Machine::new(cartridge::load(&source, false).unwrap());
        machine.set_translation(true);
        machine
    };
    let keys = route();
    let mut trial = new_machine();
    let mut stage = DisplayList::new();
    let mut art = dungeon_art(&root, library::Forms::from_machine(&trial), &mut stage);
    let selected = art.forms().team;
    assert!(
        selected[0].is_some() && selected[1].is_some(),
        "expected two complete forms"
    );
    let faces = library::Faces::open(&root, art.forms()).unwrap();
    let mut control = new_machine();
    let mut baseline = DisplayList::new();
    baseline.dungeon_lighting(true, None);
    for list in [&mut stage, &mut baseline] {
        list.dungeon_atmosphere(true, true);
        list.observe_windows(true);
        list.lower_map(true);
        list.observe_relief(true);
    }
    let target = Surface::new(1920, 1080).unwrap();
    let mut packet = packet::Packet::default();
    let mut portraits = [0; 2];
    let mut replacements = 0;
    let mut pairs = 0;
    let mut changed = 0;
    let mut expected = [0; library::FACE];
    let (early, late) = keys.split_at(27199);
    std::thread::scope(|scope| {
        for machine in [&mut trial, &mut control] {
            scope.spawn(move || {
                for &(buttons, point) in early {
                    machine.frame(buttons, point, false).unwrap();
                }
            });
        }
    });
    for &(buttons, point) in late {
        control
            .frame_present(buttons, point, &mut baseline, target)
            .unwrap();
        trial
            .frame_present(buttons, point, &mut stage, target)
            .unwrap();
        assert!(control.screens() == trial.screens() && control.samples() == trial.samples());
        assert_eq!(baseline.stats().costumes, 0);
        let n = stage.stats().costumes;
        replacements += n;
        pairs += usize::from(n == 2);
        changed += usize::from(n != 0 && stage.atlas() != baseline.atlas());
        assert!(packet.encode(Some(&stage), 1, 0));
        packet.visuals(&trial, &stage, &mut art).unwrap();
        let info = packet.info();
        if info[53] == 0 {
            continue;
        }
        for i in 0..2 {
            if info[54 + i] == 0 {
                continue;
            }
            let start = info[53] as usize + i * library::FACE;
            assert!(faces.draw(
                selected[i].unwrap(),
                (info[54 + i] - 1) as u8,
                false,
                &mut expected
            ));
            assert!(
                info[start..start + library::FACE]
                    .iter()
                    .map(|&x| x as u32)
                    .eq(expected)
            );
            portraits[i] += 1;
        }
    }
    assert!(control.save() == trial.save());
    println!(
        "frames={} portraits={portraits:?} poses={replacements} pairs={pairs} atlas_changes={changed}",
        late.len()
    );
    assert!(pairs > 0 && changed > 0 && !portraits.contains(&0));
}

// A distinctive 1-pixel mark for each action and expression. No pixels are
// copied from the cartridge. Publishing into an existing source is forbidden.
fn markers(forms: &library::Forms) -> library::Bundle {
    let root = input("SKY_ART_MARKERS");
    fs::create_dir(&root).unwrap();
    let dir = root.join("art");
    fs::create_dir(&dir).unwrap();
    let mut ids = (1..=554)
        .filter_map(|kind| forms.resolve(kind))
        .collect::<Vec<_>>();
    ids.sort_unstable();
    let mut faces = b"SKYFACE1".to_vec();
    let mut motion = b"SKYMOTN1".to_vec();
    for data in [&mut faces, &mut motion] {
        data.extend_from_slice(&(ids.len() as u32 * 5).to_le_bytes());
    }
    for library::Form(national, primary) in ids {
        for expression in 0..5u8 {
            for data in [&mut faces, &mut motion] {
                data.extend_from_slice(&national.to_le_bytes());
                data.extend_from_slice(&primary.to_le_bytes());
            }
            faces.extend_from_slice(&[expression, 3, 0, 0, 1, 2, expression, 255]);
            faces.resize(faces.len() + (library::FACE - 1) * 4, 0);
            let action = [0, 1, 4, 6, 7][usize::from(expression)];
            motion.extend_from_slice(&[action, 2, 8, 1, 4, 0]);
            for d in 0..8 {
                motion.extend_from_slice(&[1, 1, 0, 5, d, 29, action, 255]);
            }
        }
    }
    fs::write(dir.join("faces.sky"), faces).unwrap();
    fs::write(dir.join("motions.sky"), motion).unwrap();
    library::Bundle::open(&root, forms).unwrap()
}

#[test]
#[ignore = "requires a verified cartridge, a private route and a fresh output directory"]
fn native_options() {
    use sky_nds::video::presentation::{Kind, ONE, PortraitRequest};
    let source = input("SKY_TEAM_SOURCE");
    let new_machine = || {
        let mut machine = Machine::new(cartridge::load(&source, false).unwrap());
        machine.set_translation(true);
        machine
    };
    let (mut control, mut trial) = (new_machine(), new_machine());
    let mut stage = DisplayList::new();
    stage.dungeon_atmosphere(true, true);
    let forms = library::Forms::from_machine(&trial);
    let pack = markers(&forms);
    let bind = |mode, sprites, stage: &mut DisplayList| {
        library::Bundle::apply(Some(&pack), &forms, mode, sprites, stage)
    };
    let mut fill = bind(1, false, &mut stage);
    let mut preferred = bind(2, false, &mut stage);
    let mut checks = [0; 2];
    let mut scratch = [0; library::FACE];
    for kind in (1..=554).filter(|k| forms.resolve(*k).is_some()) {
        for expression in 0..5 {
            let request = PortraitRequest {
                kind,
                expression,
                mirrored: true,
                allow_default: true,
            };
            let exists = trial.portrait(kind, expression, &mut scratch);
            let addition = fill.replacement(&trial, request);
            let wanted = preferred.replacement(&trial, request).unwrap();
            assert_eq!(addition, (!exists).then_some(wanted));
            assert_eq!(wanted[39], 0xff00_0201 | (u32::from(expression) << 16));
            checks[usize::from(exists)] += 1;
        }
    }
    assert!(!checks.contains(&0));
    let mut faces = 0;
    let mut poses = 0;
    let mut changed = 0;
    let mut restored = 0;
    let mut town = [0; 3];
    let mut canvas = vec![0; 1920 * 1080];
    let has_marker = |pixels: &[u32]| pixels.iter().any(|&p| p & 0xfff8_fff8 == 0xff00_1d00);
    let keys = route();
    let mut next = 0;
    for (first, last, mode, sprites) in [
        (5400, 5700, 2, false),
        (14000, 14500, 0, true),
        (20000, 21200, 0, true),
        (22000, 23999, 0, true),
        (24000, 25000, 2, false),
        (25001, 25300, 1, false),
        (25301, 25700, 0, false),
        (27200, 27600, 0, true),
        (27601, 28000, 0, false),
        (28001, 28700, 2, true),
        (28701, 28900, 0, false),
    ] {
        let skip = &keys[next..first - 1];
        std::thread::scope(|scope| {
            for machine in [&mut trial, &mut control] {
                scope.spawn(move || {
                    for &(buttons, point) in skip {
                        machine.frame(buttons, point, false).unwrap();
                    }
                });
            }
        });
        let mut art = bind(mode, sprites, &mut stage);
        let target = (first == 22000).then(|| Surface::new(1920, 1080).unwrap());
        stage.observe_windows(true);
        stage.observe_relief(target.is_some());
        assert!(art.screens(&trial) == trial.screens());
        for &(buttons, point) in &keys[first - 1..last] {
            control.frame(buttons, point, true).unwrap();
            art.frame(&mut trial, buttons, point, &mut stage, target)
                .unwrap();
            assert!(trial.screens() == control.screens() && trial.samples() == control.samples());
            let display = art.screens(&trial);
            if sprites {
                let stats = stage.stats();
                if let Some(target) = target {
                    assert!(display == trial.screens());
                    if stats.kind == Kind::Ground && stats.costumes != 0 {
                        assert!(stage.draw(target, ONE, &mut canvas));
                        town[1] += usize::from(has_marker(&canvas));
                        town[2] += usize::from(stage.relief().is_some_and(has_marker));
                    }
                    continue;
                }
                assert_eq!((stats.ambient, stats.shadows, stats.outlines), (0, 0, 0));
                poses += stats.costumes;
                if stats.costumes != 0 && display.1 != trial.screens().1 {
                    changed += 1;
                    assert!(has_marker(display.1));
                    town[0] += usize::from(stats.kind == Kind::Ground);
                }
            } else if mode == 2 && display != trial.screens() {
                assert_eq!(stage.stats().costumes, 0);
                faces += 1;
                let delta = display
                    .0
                    .iter()
                    .chain(display.1)
                    .zip(trial.screens().0.iter().chain(trial.screens().1))
                    .filter(|(a, b)| a != b)
                    .count();
                assert!(
                    delta
                        <= stage
                            .transcript()
                            .windows()
                            .iter()
                            .filter(|w| w.replaceable)
                            .count()
                );
            } else if mode == 0 {
                assert!(std::ptr::eq(display.0, trial.screens().0));
                assert!(std::ptr::eq(display.1, trial.screens().1));
                restored += 1;
            }
        }
        next = last;
    }
    assert!(control.save() == trial.save());
    println!(
        "expressions={checks:?} portrait_frames={faces} poses={poses} sprite_frames={changed} restored={restored} town={town:?}"
    );
    assert!(faces > 0 && poses > 0 && changed > 0 && restored > 0 && !town.contains(&0));
}
