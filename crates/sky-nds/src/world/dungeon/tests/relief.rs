use super::*;
use sky_relief::Surface;

#[test]
fn stairs_require_visible_ink_in_the_current_light_and_accessory_slot() {
    use sky_relief::batch::{Direction, Stairs};
    for (graphic, direction) in [(27, Direction::Down), (28, Direction::Up)] {
        let (mut f, _) = inputs();
        write16(&mut f.ram, tile(23, 12), 0x201);
        write16(&mut f.ram, START + GEN + 20, graphic);
        write32(&mut f.ram, START + GEN + 0x8c20, packed(23, 12));
        f.pattern(400 + usize::from(graphic), 0x9c60);
        for i in 0..9 {
            let k = Fixture::index(23 * 24 + 8 * (i % 3), 12 * 24 + 8 * (i / 3));
            f.map[k] = 0x9c60 + i as u16;
        }
        assert_eq!(
            f.terrain().stairs(),
            Some(Stairs {
                origin: (23 * 24, 12 * 24),
                direction
            })
        );

        for (x, flags) in [(24, 0), (30, 3)] {
            let (mut f, _) = inputs();
            write16(&mut f.ram, tile(x, 12), 0x201);
            write16(&mut f.ram, tile(x, 12) + 2, flags);
            write16(&mut f.ram, START + GEN + 20, graphic);
            write32(&mut f.ram, START + GEN + 0x8c20, packed(x, 12));
            f.pattern(400 + usize::from(graphic), 0x9c60);
            // Even the hidden tile can have all nine descriptors in VRAM.
            for i in 0..9 {
                let k = Fixture::index(x as i32 * 24 + 8 * (i % 3), 12 * 24 + 8 * (i / 3));
                f.map[k] = 0x9c60 + i as u16;
            }
            assert!(f.terrain().stairs().is_none());
        }
    }
}

fn inputs() -> (Fixture, [u8; 0x6e]) {
    let mut f = Fixture::new(23, 12);
    f.ram[START + CAMERA + 0x24] = 1;
    for class in 0..3 {
        let at = DMA_TABLE + class * 768;
        f.ram[at..at + 768].fill(1 + class as u8);
    }
    let mut io = [0; 0x6e];
    write32(&mut io, 0, 0xc0211f18);
    write16(&mut io, 14, 0x5e1b);
    (f, io)
}

#[test]
fn profiles_separate_fluids_and_abysses_without_reading_hidden_flags() {
    let (mut f, io) = inputs();
    let at = tile(29, 12);
    for (theme, wall) in [
        (3, Surface::Wall),
        (26, Surface::Void),
        (113, Surface::Shoal),
    ] {
        write16(&mut f.ram, START + GEN + 0x10, theme);
        for (secondary, pool) in [(0, Surface::Water), (1, Surface::Lava), (2, Surface::Void)] {
            f.ram[0xa206c + theme as usize] = secondary;
            for (flags, expected) in [
                (0, wall),
                (1, Surface::Floor),
                (2, pool),
                (3, Surface::Void),
            ] {
                write16(&mut f.ram, at, flags);
                for visible in [true, false] {
                    write16(&mut f.ram, at + 2, if visible { 3 } else { 0 });
                    let map = f.terrain();
                    let p = map.relief_profile(&io).unwrap();
                    assert_eq!(
                        map.relief_surface(&p, 29 * 24, 12 * 24),
                        Some(if visible { expected } else { wall })
                    );
                }
            }
        }
    }
}

#[test]
fn ambiguous_slots_and_unverified_layouts_are_not_geometry() {
    let (mut f, mut io) = inputs();
    write16(&mut f.ram, tile(29, 12) + 2, 0);
    f.ram[DMA_TABLE + 768] = 1;
    let map = f.terrain();
    let profile = map.relief_profile(&io).unwrap();
    assert!(map.relief_surface(&profile, 29 * 24, 12 * 24).is_none());
    assert!(map.relief_profile(&io[..32]).is_none());
    io[0x6c] = 1;
    assert!(map.relief_profile(&io).is_none());
    io[0x6c] = 0;
    f.ram[0xa206c] = 3;
    assert!(f.terrain().relief_profile(&io).is_none());
    f.ram[0xa206c] = 0;
    f.ram[DMA_TABLE + 765] = 0;
    assert!(f.terrain().relief_profile(&io).is_none());
    write16(&mut f.ram, START + GEN + 0x10, 199);
    assert!(f.terrain().relief_profile(&io).is_none());
}
