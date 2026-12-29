//! Optional replay through the player renderer. No storage, UI, or device.
use super::*;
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
    let selected = art.forms.team;
    assert!(
        selected[0].is_some() && selected[1].is_some(),
        "expected two complete forms"
    );
    let faces = library::Faces::open(&root, &art.forms).unwrap();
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
