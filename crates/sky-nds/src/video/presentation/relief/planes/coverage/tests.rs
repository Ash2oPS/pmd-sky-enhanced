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
            strips: [Some(3), None, None, None],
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
fn five_spell_fragments_share_the_body_but_keep_their_own_opaque_pixels() {
    let (mut list, mut planes, mut cast) = setup();
    for (slot, x) in [(6, 4), (7, 5)] {
        let mut part = Stamp::new(Layer::Body, (0, 12), slot as u64);
        part.add(x, 10);
        cast[slot] = Some(part);
        planes.scene[2560 + x as usize] = (((128 + slot) as u32) << 24) | 0x112233;
    }
    list.current[2] = Piece::example(
        1 << 63,
        [-2, 10, 6, 2],
        Some(Joined {
            base: 4,
            strips: [Some(3), Some(5), Some(6), Some(7)],
        }),
    );
    let mut selected = planes.extend(&list, &mut cast);
    let ink = selected[2].unwrap();
    assert!(cast[3..8].iter().all(Option::is_none));
    assert_eq!(ink.pixel(&planes, &list, 5, 10), 0xff112233);
    assert_eq!(ink.pixel(&planes, &list, 3, 10), 0xffabcdef);
    assert_eq!(ink.pixel(&planes, &list, 2, 10), 0);
    planes.scene[2560 + 3] = 0x88123456;
    assert_eq!(ink.pixel(&planes, &list, 3, 10), 0);
    selected[2].as_mut().unwrap().source.substitute = true;
    assert_eq!(selected[2].unwrap().pixel(&planes, &list, 3, 10), 0);
}

#[test]
fn a_replacement_can_cover_its_own_shadow_but_not_an_occluder() {
    let (mut list, planes, mut cast) = setup();
    let mut coverage = planes.extend(&list, &mut cast)[2].unwrap();
    coverage.source.substitute = true;
    list.pixels[4] = 0xff442211;
    assert_eq!(coverage.pixel(&planes, &list, 2, 10), 0xff442211);
    list.pixels[4] = 0xa656e5f4;
    assert_eq!(coverage.pixel(&planes, &list, 2, 10), 0xa656e5f4);
    assert_eq!(coverage.pixel(&planes, &list, 3, 10), 0);
    assert_eq!(coverage.pixel(&planes, &list, 1, 11), 0);
}

#[test]
fn a_wide_pose_and_its_rim_share_one_foot_and_light_across_card_boundaries() {
    let (mut list, mut planes, mut cast) = setup();
    list.current[2] = Piece::example(
        1 << 63,
        [-17, 7, 34, 1],
        Some(Joined {
            base: 4,
            strips: [None; 4],
        }),
    );
    list.pixels[..34].fill(0xff442211);
    list.pixels[0] = 0xa656e5f4;
    list.pixels[33] = 0xa656e5f4;
    for x in 0..16 {
        planes.scene[256 * 7 + x] = 0x82442211;
    }
    let ink = planes.extend(&list, &mut cast)[2].expect("32 pixels plus a two-sided rim");
    let stamp = cast[2].unwrap();
    assert_eq!(stamp.anchor, (0, 12));
    assert!(cast[4].is_none());
    let mut batch = Batch::default();
    batch.begin();
    let samples = vec![Surface::Floor.into(); (WIDTH + 2 * SIDE) * (HEIGHT + NORTH + SOUTH)];
    batch.terrain(&samples, Camera::default()).unwrap();
    ink.emit(
        &planes,
        &list,
        &mut batch,
        stamp,
        (-1, 12),
        Shadow::fixed((53, 29)),
    )
    .unwrap();
    assert!(batch.seal());
    let packet = batch.packet().unwrap();
    assert_eq!((packet[2], packet[10]), (2, 3));
    let mut x = -17;
    for words in packet[packet.len() - 24..].as_chunks::<12>().0 {
        let value = |n: usize| f32::from_bits(words[n]) as i32;
        assert_eq!((value(0), value(1)), (LEFT as i32, TOP as i32 + 12));
        assert_eq!((value(2), value(3)), (-1, 0));
        assert_eq!(value(4), x);
        let u = value(9) + value(10) * STRIDE as i32;
        for col in (x - 1).max(-17)..(value(6) + 1).min(17) {
            assert_eq!(
                packet[16 + (u + col - x) as usize],
                list.pixels[(col + 17) as usize]
            );
        }
        x = value(6);
    }
    assert_eq!(x, 17);
}

#[test]
fn a_large_pose_cannot_retire_the_native_parts_before_the_whole_sheet_fits() {
    let (mut list, planes, mut cast) = setup();
    list.current[2] = Piece::example(
        1 << 63,
        [-34, 0, 68, 34],
        Some(Joined {
            base: 4,
            strips: [Some(3), None, None, None],
        }),
    );
    list.pixels[0] = 0xffaa3322;
    list.pixels[33 * 512 + 67] = 0xa656e5f4;
    for (i, slot) in cast.iter_mut().enumerate().take(CARDS).skip(6) {
        let mut item = Stamp::new(Layer::Item, (1, 1), i as u64);
        item.add(1, 1);
        *slot = Some(item);
    }
    // Forty existing objects, three retired, six cards required.
    assert!(planes.extend(&list, &mut cast)[2].is_none());
    assert!(cast[2..6].iter().all(Option::is_some));
    cast[6] = None;
    assert!(planes.extend(&list, &mut cast)[2].is_some());
    assert!(cast[3].is_none() && cast[4].is_none());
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
            strips: [Some(3), None, None, None],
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
