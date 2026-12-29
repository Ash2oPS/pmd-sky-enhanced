use super::*;
use crate::video::presentation::sprites::Piece;
use sky_relief::{
    batch::CARDS,
    ground::{Landscape, Patch},
};

fn frame() -> (Video, DisplayList, GroundCast) {
    let mut list = DisplayList::new();
    list.width = 512;
    list.height = 64;
    let mut video = Video::new();
    video.owners = Some(vec![8; PANEL].into_boxed_slice());
    (video, list, GroundCast::default())
}

fn terrain(camera: Camera) -> Batch {
    let mut b = Batch::default();
    let mut land = Landscape::default();
    land.rebuild(0, (384, 240), |_, _| Some([Patch::default(); 4]))
        .unwrap();
    b.begin();
    b.ground(&land, camera).unwrap();
    // Mark both scenery planes. A projected dungeon shadow would corrupt them.
    for row in b.atlas_mut().as_chunks_mut::<STRIDE>().0 {
        row[..448].fill(0x778899aa);
    }
    b
}

fn publish(gc: &mut GroundCast, video: &Video, list: &DisplayList, camera: Camera) -> Batch {
    let mut b = terrain(camera);
    gc.compose(video, list, camera, &mut b).unwrap();
    assert!(
        b.atlas_mut()
            .as_chunks::<STRIDE>()
            .0
            .iter()
            .all(|row| row[..448].iter().all(|&p| p == 0x778899aa))
    );
    assert!(b.finish(gc.overlay()));
    b
}

fn quad(batch: &Batch, n: usize) -> [f32; 12] {
    let p = batch.packet().unwrap();
    let start = 16 + sky_relief::batch::ATLAS_ROWS * STRIDE + 12 * (p[1] as usize + n);
    std::array::from_fn(|i| f32::from_bits(p[start + i]))
}

// Deliberately use high bits that would mean a dungeon object or item under
// the wrong key layout. Two fragments share a single verified foot.
const KIND: u16 = 0xc063;
const BODY: u64 = ((KIND as u64) << 48) | (3 << 43) | (7 << 36) | 2;
const SHADOW: u64 = ((KIND as u64) << 48) | (3 << 43) | (127 << 36);

#[test]
fn current_ink_only_extends_an_observed_actor_and_respects_native_occlusion() {
    let (mut video, mut list, mut gc) = frame();
    gc.feet[3] = Some(Foot {
        kind: KIND,
        anchor: (2, 12),
    });
    list.current[7] = Piece::example(BODY, [-2, 10, 6, 2], None);
    list.current[8] = Piece::example(SHADOW, [1, 11, 4, 2], None);
    list.pixels[..6].copy_from_slice(&[
        0xff001122, 0xff334455, 0xff667788, 0xffaabbcc, 0, 0xff778899,
    ]);
    let i = 10 * 256;
    let owners = video.owners.as_mut().unwrap();
    owners[i] = 135;
    owners[i + 1] = 4;
    owners[i + 3] = 135;
    owners[i + 256 + 2] = 136;
    video.panels[1][i] = 0xffabcdef;
    video.panels[1][i + 3] = 0xff032f54;
    video.panels[1][i + 256 + 2] = 0xff453871;
    let b = publish(&mut gc, &video, &list, Camera::default());
    let p = b.packet().unwrap();
    assert_eq!((p[2], p[9], p[10]), (2, 0, 2));
    assert_eq!(quad(&b, 0)[8], 3.);
    assert_eq!(quad(&b, 1)[8], 2.);
    assert_eq!(&quad(&b, 0)[..2], &quad(&b, 1)[..2]);
    assert_eq!(p[16 + 448], 0xff453871);
    assert_eq!(
        &p[16 + 480..16 + 486],
        &[0xff001122, 0xff334455, 0xffabcdef, 0, 0, 0xff032f54]
    );
    // The records alone do not generate silhouettes or shadows next frame.
    list.current.fill(Piece::default());
    video.owners.as_mut().unwrap().fill(8);
    let b = publish(&mut gc, &video, &list, Camera::default());
    assert_eq!(b.packet().unwrap()[2], 0);
    assert!(gc.overlay().is_none());
}

#[test]
fn a_held_pan_keeps_the_foot_but_takes_only_current_visible_pixels() {
    let (mut video, list, mut gc) = frame();
    gc.held = true;
    gc.feet[3] = Some(Foot {
        kind: KIND,
        anchor: (28, 32),
    });
    let mut last = Stamp::new(Layer::Body, (27, 32), BODY);
    last.add(23, 31);
    gc.last[2] = Some(last);
    let i = 30 * 256 + 26;
    video.owners.as_mut().unwrap()[i] = 130;
    video.panels[1][i] = 0xff123456;
    let b = publish(&mut gc, &video, &list, Camera::default());
    assert_eq!(quad(&b, 0)[8], 2.);
    assert_eq!(gc.last[2].unwrap().anchor, (27, 32));
    assert_eq!(gc.last[2].unwrap().bounds, [26, 30, 27, 31]);
    assert_eq!(b.packet().unwrap()[16 + 448], 0xff123456);
    gc.feet[3].as_mut().unwrap().kind -= 1;
    let b = publish(&mut gc, &video, &list, Camera::default());
    assert_eq!(quad(&b, 0)[8], 5.);
    video.owners.as_mut().unwrap().fill(8);
    let b = publish(&mut gc, &video, &list, Camera::default());
    assert_eq!(b.packet().unwrap()[2], 0);
}

#[test]
fn motion_follows_actor_identity_across_a_sort_and_stops_at_a_cut() {
    let (mut video, mut list, mut gc) = frame();
    for (slot, x, cut, expected) in [
        (7, 45, false, 1.),
        (10, 48, false, -3.),
        (11, 51, true, 1.),
        (1, 142, false, 1.),
    ] {
        if cut {
            gc.clear();
        }
        gc.feet[3] = Some(Foot {
            kind: KIND,
            anchor: (x, 92),
        });
        list.current.fill(Piece::default());
        list.current[slot] = Piece::example(BODY, [x - 5, 80, 10, 12], None);
        let owners = video.owners.as_mut().unwrap();
        owners.fill(8);
        owners[80 * 256 + x as usize] = 128 + slot as u8;
        let camera = Camera {
            delta: (1, 0),
            ..Camera::default()
        };
        let b = publish(&mut gc, &video, &list, camera);
        let q = quad(&b, 0);
        assert_eq!(
            &q[..4],
            &[(x + LEFT as i32) as f32, (92 + TOP) as f32, expected, 0.]
        );
        assert_eq!(q[8], 2.);
    }
}

#[test]
fn translucent_window_preserves_the_underlying_actor_and_opaque_text() {
    let (mut video, mut list, mut gc) = frame();
    let mut io = vec![0; 0x2000];
    for (at, v) in [
        (0, 0xc021_1f18u32),
        (8, 0x1b80_0001),
        (12, 0x5e1b_5c12),
        (0x50, 0x0808_3e41),
        (0x304, 0x207),
        (0x350, 0x0010_03e0),
    ] {
        io[at..at + 4].copy_from_slice(&v.to_le_bytes());
    }
    video.set_bank(1, 0x82);
    video.write8(true, 0x0500_0202, 31);
    video.write8(true, 0x0640_0080, 0x11);
    for i in 0..128 {
        video.write8(true, 0x0700_0001 + i * 8, 2);
    }
    for (n, v) in [48, 0, 64, 0, 1, 8].into_iter().enumerate() {
        video.write8(true, 0x0700_0000 + n as u32, v);
    }
    list.layers.prepare_relief(&video, &io);
    video.record = true;
    for line in 0..192 {
        video.render_line(line, &io);
    }
    let at = 48 * 256 + 64;
    assert_eq!(video.owners.as_ref().unwrap()[at], 1);
    assert_eq!(list.layers.underneath(at), (128, 0xffff0000));
    // A native letter in the second pixel covers the same actor.
    video.owners.as_mut().unwrap()[at + 1] = 2;
    video.panels[1][at + 1] = 0xffedcba9;
    gc.feet[3] = Some(Foot {
        kind: KIND,
        anchor: (68, 54),
    });
    list.current[0] = Piece::example(BODY, [64, 48, 8, 8], None);
    let b = publish(&mut gc, &video, &list, Camera::default());
    let packet = b.packet().unwrap();
    assert_eq!((packet[2], packet[9]), (1, 2));
    let overlay = &packet[packet.len() - PANEL..];
    assert_eq!(overlay[at], 0x8700ff00);
    assert_eq!(overlay[at + 1], 0xffedcba9);
    assert_eq!(&packet[16 + 448..16 + 450], &[0xffff0000; 2]);
    gc.clear();
    assert!(gc.overlay().is_none());
}

#[test]
fn unknown_objects_use_only_native_ink_and_never_own_an_actor_or_a_margin() {
    let (mut video, mut list, mut gc) = frame();
    list.current[7] = Piece::example(BODY, [-1, 1, 4, 4], None);
    list.pixels[0] = 0xffbb8844;
    gc.feet[3] = Some(Foot {
        kind: KIND - 1,
        anchor: (23, 45),
    });
    gc.screen[6] = true;
    let tags = video.owners.as_mut().unwrap();
    tags[256] = 135;
    tags[257] = 134;
    let b = publish(&mut gc, &video, &list, Camera::default());
    let p = b.packet().unwrap();
    assert_eq!((p[2], p[10]), (1, 0));
    assert_eq!(quad(&b, 0)[8], 5.);
    assert_eq!(p[16 + 448], 0xffffffff);
    assert_eq!(p[16 + 449], 0);
    assert_eq!(p[p.len() - PANEL + 257], 0xffffffff);
}

#[test]
fn rejected_frames_never_publish_an_incomplete_cast() {
    let (mut video, list, mut gc) = frame();
    let camera = Camera::default();
    let mut b = terrain(camera);
    for (i, owner) in video.owners.as_mut().unwrap()[..=CARDS]
        .iter_mut()
        .enumerate()
    {
        *owner = 128 + i as u8;
    }
    assert!(gc.compose(&video, &list, camera, &mut b).is_none());
    assert!(b.packet().is_none());
    gc.clear();
    video.owners = None;
    assert!(gc.compose(&video, &list, camera, &mut b).is_none());
    assert!(gc.overlay().is_none());
    assert!(b.packet().is_none());
}
