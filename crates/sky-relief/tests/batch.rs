use sky_relief::{
    Error, NORTH, SIDE, SOUTH, Sample, Surface,
    batch::{
        Batch, CARDS, Camera, Card, HEIGHT, HUD, LEFT, Layer, MAX_WORDS, STRIDE, TINT, TOP, WIDTH,
    },
};

const START: usize = 16 + STRIDE * sky_relief::batch::ATLAS_ROWS;
const SIZE: usize = (WIDTH + 2 * SIDE) * (HEIGHT + NORTH + SOUTH);

fn actor() -> Card {
    Card {
        layer: Layer::Body,
        anchor: (128, 104),
        previous: (116, 128),
        bounds: [-10, -23, 12, 4],
        lift: -6,
    }
}

#[test]
fn the_camera_keeps_the_crop_even_at_the_far_lip_during_a_sprint() {
    let c = 5.0 / 6.0;
    let s = 11_f64.sqrt() / 6.0;
    for z in [-25., 24.] {
        for py in [-90., 90.] {
            let q = (py + (s - py * c * 0.00135) * z) / (c + py * s * 0.00135);
            let half = 160. * (1. - 0.00135 * (q * s + z * c));
            let x = (LEFT + 128) as f64;
            let y = (TOP + 92) as f64 + q;
            assert!(x - half - 26. > 0. && x + half + 26. < WIDTH as f64);
            assert!(y - 26. > 0. && y + 26. < HEIGHT as f64);
        }
    }
}

#[test]
fn cards_and_flat_map_never_overwrite_depth_or_each_other() {
    let mut batch = Batch::default();
    let samples = vec![Sample::from(Surface::Water); SIZE];
    batch.begin();
    assert!(batch.card(actor()).is_none());
    assert!(batch.map_pixel(224, 0, 0).is_none());
    assert!(batch.map_pixel(0, 128, 0).is_none());
    for (x, y) in [(0, 0), (223, 127)] {
        batch.map_pixel(x, y, 0xff55aa23).unwrap();
    }
    batch.atlas_mut()[HUD * STRIDE + 8] = 0xff001122;
    batch.atlas_mut()[HEIGHT * STRIDE] |= 0xff0000;
    batch
        .terrain(
            &samples,
            Camera {
                origin: (-12, 7),
                delta: (12, -24),
                step: 5,
            },
        )
        .unwrap();
    let mut occupied = vec![false; STRIDE * 672];
    for _ in 0..CARDS {
        let (u, v) = batch.card(actor()).unwrap();
        assert!(u >= 448 && u + 32 <= STRIDE && v + 32 <= 672);
        for y in v..v + 32 {
            for x in u..u + 32 {
                let i = y * STRIDE + x;
                assert!(!occupied[i]);
                occupied[i] = true;
            }
        }
    }
    assert!(batch.card(actor()).is_none());
    assert!(batch.seal());
    assert!(batch.card(actor()).is_none());
    let p = batch.packet().unwrap();
    assert_eq!(p.len(), START + 12 * (HEIGHT + CARDS));
    assert!(p.len() <= MAX_WORDS);
    assert_eq!(p[0], 0x524c4631);
    assert_eq!(
        &p[1..9],
        &[
            HEIGHT as u32,
            CARDS as u32,
            (-12i32) as u32,
            7,
            12,
            (-24i32) as u32,
            6,
            1
        ]
    );
    let a = &p[16..START];
    assert_eq!(a[0] >> 24, 23);
    assert_eq!(a[HUD * STRIDE + 8], 0xff001122);
    assert_eq!(a[HEIGHT * STRIDE], 0x23ff0200);
    for corner in [0, 127 * STRIDE + 223] {
        let at = corner + HEIGHT * STRIDE;
        let bytes = [0, 224, 128 * STRIDE, 128 * STRIDE + 224].map(|off| a[at + off] >> 24);
        assert_eq!(bytes, [0x23, 0xaa, 0x55, 0xff]);
    }
    let off = START + 12 * HEIGHT;
    let q = &p[off..off + 12];
    assert_eq!(
        q,
        [
            212., 184., -12., 24., -10., -23., 12., 4., 2., 448., 0., -1.
        ]
        .map(f32::to_bits)
    );
}

#[test]
fn windows_can_cover_the_entire_cast_without_replacing_the_mesh() {
    let samples = vec![Sample::from(Surface::Floor); SIZE];
    let mut batch = Batch::default();
    let mut plane = vec![0; 256 * 192];
    plane[17] = 0x79123456;
    for mode in [2, 1, 0, 2, 0] {
        batch.begin();
        batch.terrain(&samples, Camera::default()).unwrap();
        if mode == 1 {
            batch
                .card(Card {
                    layer: Layer::Effect,
                    ..actor()
                })
                .unwrap();
        }
        assert!(batch.finish((mode != 0).then_some((&plane, mode == 2))));
        let p = batch.packet().unwrap();
        let start = START + 12 * (p[1] + p[2]) as usize;
        assert_eq!(p[2], u32::from(mode == 1));
        assert_eq!(p[9], mode);
        assert_eq!(&p[start..], if mode == 0 { &[][..] } else { &plane[..] });
        if mode == 1 {
            assert_eq!(p[start - 4], 5.0f32.to_bits());
        }
        assert!(!batch.seal());
    }
}

#[test]
fn failed_publications_never_resurrect_a_previous_actor() {
    let mut batch = Batch::default();
    assert!(batch.packet().is_none());
    let mut samples = vec![Sample::from(Surface::Lava); SIZE];
    let mut saved = Vec::new();
    for frame in 0..3 {
        batch.begin();
        assert!(batch.packet().is_none());
        assert_eq!(batch.atlas_mut()[448], 0);
        batch.atlas_mut()[0] = 0xff000033 + frame;
        if frame == 2 {
            samples.fill(Surface::Floor.into());
        }
        batch.terrain(&samples, Camera::default()).unwrap();
        assert!(!batch.finish(Some((&[], true))));
        assert!(
            batch
                .card(Card {
                    previous: (i32::MIN, 0),
                    ..actor()
                })
                .is_none()
        );
        assert!(
            batch
                .card(Card {
                    bounds: [i32::MIN, 1, i32::MAX, 2],
                    ..actor()
                })
                .is_none()
        );
        assert!(
            batch
                .card(Card {
                    lift: -25,
                    ..actor()
                })
                .is_none()
        );
        batch.card(actor()).unwrap();
        batch.atlas_mut()[448] = 0xff774433;
        assert!(batch.seal());
        let p = batch.packet().unwrap();
        assert_eq!(p[16] & 255, 0x33 + frame);
        assert_eq!(p[16 + TINT * STRIDE + 1] != 0, frame != 2);
        let mesh = &p[START..START + 12 * HEIGHT];
        match frame {
            0 => saved.extend_from_slice(mesh),
            1 => assert_eq!(mesh, saved),
            _ => assert_ne!(mesh, saved),
        }
        batch.invalidate();
        assert!(!batch.seal());
        assert!(batch.packet().is_none());
    }
    for dx in [27, -27, i32::MIN, i32::MAX] {
        let cam = Camera {
            delta: (dx, 0),
            ..Camera::default()
        };
        assert_eq!(batch.terrain(&samples, cam), Err(Error::Incomplete));
    }
    assert_eq!(
        batch.terrain(&samples[1..], Camera::default()),
        Err(Error::Incomplete)
    );
    assert!(!batch.seal());
    assert!(batch.packet().is_none());
}

#[test]
fn extensions_are_bounded_per_card_and_expire_on_the_next_frame() {
    let mut batch = Batch::default();
    let samples = vec![Sample::from(Surface::Floor); SIZE];
    for extended in [true, false] {
        batch.begin();
        batch.terrain(&samples, Camera::default()).unwrap();
        let card = |x, y| Card {
            anchor: (x, y),
            previous: (x, y),
            ..actor()
        };
        assert!(batch.card(card(-33, 90)).is_none());
        for (x, y) in [(-85, 90), (340, 90), (0, -81), (0, 240), (i32::MAX, 0)] {
            assert!(batch.extended_card(card(x, y)).is_none());
        }
        for i in 0..CARDS {
            if extended && matches!(i, 0 | 31 | 32 | 41) {
                batch.extended_card(card(-33, 90)).unwrap();
            } else {
                batch.card(actor()).unwrap();
            }
        }
        assert!(batch.extended_card(actor()).is_none());
        assert!(batch.seal());
        assert_eq!(
            &batch.packet().unwrap()[10..12],
            if extended {
                &[0x80000001, 0x201]
            } else {
                &[0, 0]
            }
        );
    }
}
