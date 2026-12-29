use super::*;
use crate::batch::{Batch, Camera, TINT};

#[test]
fn the_receiving_floor_is_independent_of_the_original_foreground() {
    // At midday this index belongs to the sand. The first pixel has a
    // foreground, its neighbour is empty. Neither should be in the floor.
    let map = vec![[156, 37]; 792 * 384];
    let mut model = Model::default();
    model.build(11, (792, 384), &map).unwrap();
    let mut b = Batch::default();
    let at = (TOP + 12) * STRIDE + LEFT + 68;
    let above = at + HEIGHT * STRIDE;
    let view = Camera {
        origin: (68, 182),
        ..Camera::default()
    };
    let mut mesh = Vec::new();
    for palette in [0x00b8_4625, 0x0044_7246] {
        b.begin();
        let colors = std::array::from_fn(|i| 0xff00_0000 | palette ^ (i as u32));
        let atlas = b.atlas_mut();
        atlas[at] = colors[156];
        atlas[at + 1] = colors[156];
        atlas[above] = colors[37];
        model.project(atlas, view.origin, &colors).unwrap();
        assert_eq!(atlas[above], colors[37]);
        assert_eq!(atlas[above + 1], colors[156] & 0xffffff);
        assert_eq!(atlas[at] & 0xffffff, colors[156] & 0xffffff);
        assert_eq!(atlas[PALETTE + 37], colors[37]);
        assert_eq!(atlas[(HUD + 10) * STRIDE], colors[37]);
        b.objects(&model, view).unwrap();
        assert!(b.seal());
        let data = b.packet().unwrap();
        assert_eq!(&data[12..16], &[5, 1, 792, 384]);
        let faces = &data[16 + crate::batch::ATLAS_ROWS * STRIDE..];
        assert_eq!(faces.len(), data[1] as usize * 12);
        assert_eq!(faces[4] >> 24, 0);
        if mesh.is_empty() {
            mesh.extend_from_slice(faces)
        } else {
            assert_eq!(mesh, faces);
        }
    }
    assert!(
        mesh.as_chunks::<12>()
            .0
            .iter()
            .skip(1)
            .any(|p| p[4] >> 24 & 15 == 5)
    );
}

#[test]
fn a_rejected_room_and_an_invalid_crop_cannot_publish_stale_geometry() {
    let mut model = Model::default();
    let mut atlas = vec![0; 672 * STRIDE];
    let mut batch = Batch::default();
    let colors = [0xff32_70ac; 256];
    let indices = vec![[1, 0]; 552 * 504];
    model.build(325, (552, 504), &indices).unwrap();
    assert!(model.project(&mut atlas[..1024], (0, 0), &colors).is_err());
    assert!(model.project(&mut atlas, (297, 1), &colors).is_err());
    model.project(&mut atlas, (296, 312), &colors).unwrap();
    assert_eq!(atlas[TINT * STRIDE + 445], 512 | (3 << 24));
    batch.begin();
    batch.objects(&model, Camera::default()).unwrap();
    assert!(batch.seal());
    assert_eq!(
        model.build(324, (552, 504), &indices),
        Err(Error::Dimensions)
    );
    assert_eq!(model.size(), (0, 0));
    assert!(batch.objects(&model, Camera::default()).is_err());
    assert!(batch.packet().is_none());
    assert_eq!(
        model.build(325, (552, 504), &indices[2..]),
        Err(Error::Dimensions)
    );
    assert!(model.project(&mut atlas, (0, 0), &colors).is_err());
}

#[test]
fn each_scenery_family_has_one_receiver_at_every_edge_and_no_gaps_in_its_budget() {
    let mut model = Model::default();
    let mut buffer = Vec::new();
    for (id, w, h) in [
        (12, 792, 384),
        (324, 672, 504),
        (325, 552, 504),
        (195, 480, 408),
        (202, 696, 456),
        (203, 648, 432),
        (207, 408, 384),
        (211, 384, 312),
        (218, 504, 384),
        (223, 744, 384),
        (224, 432, 456),
        (225, 432, 432),
        (249, 456, 288),
        (271, 456, 456),
        (326, 504, 432),
    ] {
        let mut layers = vec![[39, 0]; w as usize * h as usize];
        for pair in layers.iter_mut().skip(w as usize * 12).step_by(7) {
            pair[1] = 31;
        }
        model.build(id, (w, h), &layers).unwrap();
        for x in [0, i32::from(w) - 256] {
            for y in [0, i32::from(h) - 192] {
                buffer.clear();
                let n = model.emit(&mut buffer, (x, y)).unwrap();
                assert!((1..=CAPACITY).contains(&n));
                assert_eq!(buffer.len(), 12 * n);
                let first = &buffer[..12];
                assert_eq!(first[4] >> 24, 0);
                assert!(number(first[0]) <= x as f32 - LEFT as f32);
                assert!(number(first[0] >> 16) <= y as f32 - TOP as f32);
                assert!(number(first[2]) >= x as f32 - LEFT as f32 + WIDTH as f32);
                for q in buffer.as_chunks::<12>().0 {
                    let brush = (q[4] >> 24) & 15;
                    assert!(brush <= 7);
                    for &p in &q[4..8] {
                        assert_eq!((p >> 24) & 15, brush);
                    }
                }
            }
        }
    }
}
