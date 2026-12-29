use super::*;
use crate::video::presentation::sprites::{Piece, ink::Joined};
use sky_relief::{NORTH, SIDE, SOUTH, Surface, batch::Camera};

fn setup() -> (DisplayList, Planes, Cast) {
    let mut list = DisplayList::new();
    list.width = 512;
    list.height = 80;
    let mut planes = Planes::default();
    let mut cast = [None; 128];
    list.current[2] = Piece::example(
        1 << 63,
        [-2, 10, 6, 2],
        Some(Joined {
            base: 4,
            strip: Some(3),
        }),
    );
    list.current[4] = Piece::example(3 << 62, [-4, 8, 8, 8], None);
    for (i, x, color) in [
        (2, 0, 0x446688),
        (3, 1, 0x345678),
        (4, 2, 0xffcf00),
        (5, 3, 0xabcdef),
    ] {
        let kind = if i == 4 { Layer::Shadow } else { Layer::Body };
        let mut s = Stamp::new(kind, (0, 12), i as u64);
        s.add(x as i32, 10);
        cast[i] = Some(s);
        planes.scene[2560 + x] = (((i + 128) as u32) << 24) | color;
    }
    // A verified exterior pixel and its rim, then some forbidden paint
    // under a native occluder. Only actual owners may fill the interior.
    list.pixels[..6].copy_from_slice(&[
        0xa6ff3300, 0xffaabbcc, 0xff000001, 0xff000002, 0, 0xff000003,
    ]);
    list.pixels[512 + 2] = 0xa6ff3300;
    list.pixels[512 + 3] = 0xa6ff3300;
    planes.scene[11 * 256 + 1] = 1;
    (list, planes, cast)
}

#[test]
fn a_dimmed_body_needs_the_native_owner_and_composite_even_with_a_replacement() {
    let (list, mut planes, mut cast) = setup();
    planes.qualify(&list, &cast);
    let under = 0xffeff7ff;
    let shown = crate::video::presentation::layers::dimmed(under);
    let i = 2560;
    assert!(!planes.through_veil(i, 0x8000, (132, under), shown));
    assert!(!planes.through_veil(i, 0x8000, (8, under), shown));
    assert!(!planes.through_veil(i, 0x8000, (130, under), shown ^ 1));
    assert!(!planes.through_veil(i, 0x8001, (130, under), shown));
    assert!(!planes.shaded(i));
    for (x, owner) in [(0, 130), (1, 131)] {
        assert!(planes.through_veil(i + x, 0x8000, (owner, under), shown));
        planes.scene[i + x] = (u32::from(owner) << 24) | (shown & super::super::RGB);
    }
    let mut ink = planes.extend(&list, &mut cast)[2].unwrap();
    ink.source.substitute = true;
    for x in 0..2 {
        assert_eq!(ink.pixel(&planes, &list, x, 10), shown & 0xfeff_ffff);
    }
    planes.windows(&super::super::Transcript::new());
    assert!(!planes.shaded(i));
}

#[test]
fn a_joined_card_preserves_both_owners_and_the_rim_but_never_copies_the_disk_or_a_veil() {
    let (list, planes, mut cast) = setup();
    let selected = planes.extend(&list, &mut cast);
    let coverage = selected[2].unwrap();
    let s = cast[2].unwrap();
    assert_eq!(s.bounds, [-2, 10, 2, 12]);
    assert_eq!(s.anchor, (0, 12));
    assert!(cast[3].is_none() && cast[4].is_none() && cast[5].is_some());
    assert_eq!(coverage.pixel(&planes, &list, 2, 10), 0);
    assert_eq!(coverage.pixel(&planes, &list, 3, 10), 0);
    let mut batch = Batch::default();
    batch.begin();
    let samples = vec![Surface::Floor.into(); (WIDTH + 2 * SIDE) * (HEIGHT + NORTH + SOUTH)];
    batch.terrain(&samples, Camera::default()).unwrap();
    coverage
        .emit(
            &planes,
            &list,
            &mut batch,
            s,
            s.anchor,
            super::Shadow::fixed((53, 29)),
        )
        .unwrap();
    assert!(batch.seal());
    let packet = batch.packet().unwrap();
    assert_eq!((packet[2], packet[10]), (1, 1));
    let start = 16 + 448;
    assert_eq!(
        &packet[start..start + 4],
        &[0xa6ff3300, 0xffaabbcc, 0xff446688, 0xff345678]
    );
    assert_eq!(
        &packet[start + STRIDE..start + STRIDE + 4],
        &[0, 0, 0xa6ff3300, 0]
    );
}

#[test]
fn a_failed_reservation_keeps_every_native_part() {
    let (mut list, planes, mut cast) = setup();
    list.current[4] = Piece::default();
    // An unsupported replacement must never drop the ground or the strip.
    list.current[2] = Piece::example(
        1 << 63,
        [-40, 10, 42, 1],
        Some(Joined {
            base: 4,
            strip: Some(3),
        }),
    );
    assert!(planes.extend(&list, &mut cast)[2].is_none());
    assert!(cast[2..6].iter().all(Option::is_some));
    for (i, slot) in cast.iter_mut().enumerate().take(CARDS + 1) {
        let mut s = Stamp::new(Layer::Item, (1, 1), i as u64);
        s.add(1, 1);
        *slot = Some(s);
    }
    assert!(planes.extend(&list, &mut cast).iter().all(Option::is_none));
    assert_eq!(cast.iter().flatten().count(), CARDS + 1);
}

#[test]
fn wholly_exterior_cards_keep_signed_bounds_including_a_right_edge_of_zero() {
    let mut list = DisplayList::new();
    list.width = 512;
    list.pixels[0] = 0xff778899;
    let planes = Planes::default();
    for (x, y) in [(-1, 37), (-48, 33), (282, -19), (311, 215)] {
        list.current[120] = Piece::example(1 << 62, [x, y, 1, 1], None);
        let mut cast = [None; 128];
        assert!(planes.extend(&list, &mut cast)[120].is_some());
        let s = cast[120].unwrap();
        assert!(s.visible());
        assert_eq!(s.bounds, [x, y, x + 1, y + 1]);
    }
}
