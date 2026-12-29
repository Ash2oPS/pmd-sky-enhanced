//! Offline replay with a transient sprite-table override in a new machine.
//! No fixture graphics, route, cartridge bytes or party data enter the tree.
use super::*;
use crate::{
    boot::{RAM, half, word},
    video::presentation::{DisplayList, Kind, Plane, Surface},
    world::portrait::combat_row,
};
use std::path::Path;

const CYAN: u32 = 0xa656_e5f4;
const GOLD: u32 = 0xa6ff_c442;

fn select_hovering_art(m: &mut Machine) -> u16 {
    // At this checkpoint the prologue has already selected the two
    // characters and the dungeon has not requested their sprites yet.
    let ram = &mut m.hw.mem.bytes[..RAM];
    let partner = french_start::script(ram).species[1];
    let from = combat_row(&m.hw.cart.bytes, partner).unwrap();
    let geodude = combat_row(&m.hw.cart.bytes, 74).unwrap();
    let sprite = half(geodude, 16);
    assert_eq!(half(geodude, 4), 74);
    assert_eq!(from[46], geodude[46]);
    assert_ne!(half(from, 16), sprite);
    let table = (word(ram, 0xb12d0) - MAIN) as usize;
    assert_eq!(&ram[table - 8..table - 4], b"MD\0\0");
    assert_eq!(word(ram, table - 4), 1155);
    for kind in [partner % 600, partner % 600 + 600] {
        let start = table + 68 * usize::from(kind);
        let row = &mut ram[start..start + 68];
        assert_eq!(half(row, 4), half(from, 4));
        assert_eq!(half(row, 16), half(from, 16));
        assert_eq!(row[46], geodude[46]);
        row[16..18].copy_from_slice(&sprite.to_le_bytes());
    }
    sprite
}

fn has_rim(list: &DisplayList, color: u32) -> bool {
    let (atlas, stride, _) = list.atlas();
    list.quads().iter().any(|q| {
        let [x, y, w, h, ..] = q.data;
        q.plane == Plane::Actor
            && (y..y + h).any(|line| {
                let at = line as usize * stride + x as usize;
                atlas[at..at + w as usize].contains(&color)
            })
    })
}

#[test]
#[ignore = "requires a verified local image and the French first dungeon route"]
fn hovering_partner() {
    let image = std::env::var_os("SKY_START_IMAGE").unwrap();
    let sha = std::env::var("SKY_START_SHA").unwrap();
    let replay_file = std::env::var_os("SKY_START_A").unwrap();
    let inputs = menu_video::replay(Path::new(&replay_file), 29600);
    let mut m = Machine::new(Cartridge::open(Path::new(&image), &sha).unwrap());
    assert!(m.save().iter().all(|&b| b == 255));
    m.set_translation(true);
    let mut d = DisplayList::new();
    d.dungeon_lighting(true, None);
    d.dungeon_atmosphere(true, true);
    d.observe_windows(true);
    d.lower_map(true);
    d.observe_relief(true);
    let t = Surface::new(1920, 1080).unwrap();
    let mut sprite = None;
    let mut misses = Vec::new();
    let mut count = 0;
    for (i, (k, p)) in inputs.into_iter().enumerate() {
        let frame = i + 1;
        if frame < 27200 {
            m.frame(k, p, false).unwrap();
            if frame == 26100 {
                sprite = Some(select_hovering_art(&mut m));
            }
            continue;
        }
        m.frame_present(k, p, &mut d, t).unwrap();
        if matches!(frame, 27434 | 27498 | 27564 | 27674 | 29557..=29559)
            && (!has_rim(&d, GOLD) || !d.relief().is_some_and(|packet| packet.contains(&GOLD)))
        {
            misses.push(frame);
        }
        // Exercise both introductory messages, bobbing, the reciprocal step,
        // and the independent ground displacement in the next encounter.
        if !matches!(frame, 27300 | 27426..=27427 | 27960..=28044 | 28480..=28496 | 28530..=28680 | 28820..=28885 | 29500 | 29556..=29557 | 29588..=29600)
        {
            continue;
        }
        let ram = &m.hw.mem.bytes[..RAM];
        let scene = (word(ram, 0x354138) - MAIN) as usize;
        let slot = half(ram, scene + 0x12dcc + 184 + 0x2c + 0x70);
        assert!(slot < 96);
        let files = (word(ram, 0xb0524) - MAIN) as usize;
        let active = files + 56 * usize::from(slot);
        assert_eq!(half(ram, active + 0x24), sprite.unwrap());
        assert_eq!(d.stats().kind, Kind::Dungeon);
        if !has_rim(&d, CYAN) || !d.relief().is_some_and(|packet| packet.contains(&CYAN)) {
            misses.push(frame);
        }
        count += 1;
    }
    assert_eq!(m.revision(), 0);
    assert!(m.save().iter().all(|&b| b == 255));
    println!("hovering poses={count}, missing outlines={}", misses.len());
    assert!(misses.is_empty(), "lost team rim at {misses:?}");
}
