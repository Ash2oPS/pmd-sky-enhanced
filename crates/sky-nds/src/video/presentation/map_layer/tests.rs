//! All colors, positions and patterns below are synthetic.
use super::*;
use crate::video::HEIGHT;

const BG: u32 = 0x0600_0000;
const OBJ: u32 = 0x0640_0000;
const OAM: u32 = 0x0700_0000;
const TILE: u32 = BG + 32 * 64;
const CELL: u32 = BG + 0xd800 + 33 * 2;
const RED: u32 = 0xffff_0000;

fn write(v: &mut Video, at: u32, value: u16) {
    for (i, b) in value.to_le_bytes().into_iter().enumerate() {
        v.write8(true, at + i as u32, b);
    }
}

fn word_at(io: &mut [u8], at: usize, value: u32) {
    io[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

struct Fixture {
    video: Video,
    io: Vec<u8>,
    map: Vec<u32>,
}

impl Fixture {
    fn new() -> Self {
        let mut io = vec![0; 0x2000];
        word_at(&mut io, 0, 0xc021_1f18);
        word_at(&mut io, 8, 0x1b80_0001);
        word_at(&mut io, 12, 0x5e1b_5c12);
        word_at(&mut io, 0x50, 0x0808_3e41);
        word_at(&mut io, 0x304, 0x20f);
        let mut v = Video::new();
        v.record = true;
        v.owners = Some(vec![0; HEIGHT * WIDTH].into_boxed_slice());
        v.set_bank(0, 0x81);
        v.set_bank(1, 0x82);
        v.set_bank(4, 0x80);
        write(&mut v, 0x0688_2202, 31);
        v.set_bank(4, 0x84);
        v.set_bank(5, 0x80);
        write(&mut v, 0x0689_0002, 0x03ff);
        write(&mut v, 0x0689_0004, 0x7fff);
        v.set_bank(5, 0x85);
        write(&mut v, 0x0500_0002, 0x7c00);
        write(&mut v, 0x0500_0004, 0x03e0);
        write(&mut v, 0x0500_0202, 0x7c1f);
        for id in 0..128 {
            write(&mut v, OAM + 8 * id, 0x200);
        }
        // A lower-priority actor spans half the first map cell.
        write(&mut v, OAM + 8, 8);
        write(&mut v, OAM + 10, 4);
        write(&mut v, OAM + 12, 0x802);
        for k in 0..32 {
            v.write8(true, BG + 0x10000 + k, 0x01);
            v.write8(true, BG + 0x18000 + k, 0x22);
            v.write8(true, OBJ + 256 + k, 0x11);
        }
        // BG1 map and unrelated text immediately below it use the same tile.
        write(&mut v, CELL, 0x1020);
        write(&mut v, CELL + 16 * 64, 0x1020);
        let mut map = vec![0; AREA];
        for (x, y) in [(0, 0), (1, 2), (3, 5), (4, 4), (7, 7)] {
            v.write8(true, TILE + (y * 8 + x) as u32, 1);
            map[y * MAP_WIDTH + x] = RED;
        }
        Self { video: v, io, map }
    }

    fn mark(&mut self, x: u16, y: u16) {
        write(&mut self.video, OAM, 0x2000 | (y + 6));
        write(&mut self.video, OAM + 2, x + 6);
        write(&mut self.video, OAM + 4, 1);
        // Generate two classes of samples by squared distance to cell center.
        for j in 0..4 {
            for i in 0..4 {
                let d = (2 * i as i32 - 3).pow(2) + (2 * j as i32 - 3).pow(2);
                self.video.write8(
                    true,
                    OBJ + 128 + 8 * j + i,
                    match d {
                        2 => 2,
                        10 => 1,
                        _ => 0,
                    },
                );
            }
        }
    }

    fn scan(&mut self) {
        for y in 0..HEIGHT {
            self.video.render_line(y, &self.io);
        }
    }
}

#[test]
fn fixed_priority_rows_match_the_full_compositor_for_every_lower_layer() {
    let mut f = Fixture::new();
    f.mark(2, 2);
    let mut owners = [0; WIDTH];
    let mut fixed = [0; MAP_WIDTH];
    let mut seen = [false; 256];
    // Both OBJ priorities, both tile planes, their holes and the backdrop.
    // Keep an overlapping slot to exercise arbitration before BG selection.
    write(&mut f.video, OAM + 16, 8);
    write(&mut f.video, OAM + 18, 8);
    write(&mut f.video, OAM + 20, 0xc02);
    for priority in [0x800, 0xc00] {
        write(&mut f.video, OAM + 12, priority | 2);
        for mask in 0..4 {
            for k in 0..32 {
                let near = if mask & 1 == 0 { 0x01 } else { 0 };
                let far = if mask & 2 == 0 { 0x22 } else { 0 };
                f.video.write8(true, BG + 0x10000 + k, near);
                f.video.write8(true, BG + 0x18000 + k, far);
            }
            for y in 8..16 {
                f.io[0x18] = (y % 3) as u8;
                let reference = compositor::compose::<2>(
                    &f.video.memory,
                    0,
                    y,
                    &f.io,
                    &f.video.transforms[0],
                    None,
                    compositor::Sources::only(&mut owners),
                );
                MapLayer::underlying(&f.video, &f.io, y, &mut fixed);
                for (dx, &packed) in fixed.iter().enumerate() {
                    let x = dx + ORIGIN;
                    assert_eq!((packed >> 24) as u8, owners[x]);
                    assert_eq!(packed as u16, reference[x]);
                    seen[usize::from(owners[x])] = true;
                }
            }
        }
    }
    assert!([4, 8, 32, 129, 130].into_iter().all(|i| seen[i]));
}

#[test]
fn the_reference_scanout_and_owners_survive_every_host_replacement() {
    let mut layer = MapLayer::new();
    for marker in [None, Some((2, 2)), Some((222, 126))] {
        let mut f = Fixture::new();
        if let Some((x, y)) = marker {
            f.mark(x as u16, y as u16);
        } else {
            // An ordinary object occupies slot zero while the marker blinks off.
            write(&mut f.video, OAM, 8);
            write(&mut f.video, OAM + 2, 4);
            write(&mut f.video, OAM + 4, 0x802);
        }
        for alpha in [0, 1, 16, 30, 31, 0] {
            word_at(&mut f.io, 0x350, alpha << 16 | 0x4321);
            assert!(layer.stage(&f.video, &f.io, &f.map, marker));
            assert_eq!(layer.pixel(8 * WIDTH + 8), None);
            f.scan();
            let original = f.video.screens().1.to_vec();
            let tags = f.video.owners.clone().unwrap();
            assert!(layer.finish(&f.video));
            assert_eq!(f.video.screens().1, original);
            assert_eq!(f.video.owners.as_deref(), Some(tags.as_ref()));
            assert_eq!(tags[136 * WIDTH + 8], 2);

            // Independent normal scan with just the proven map cell and OBJ
            // removed. Keep the text, actors, priorities, effects and GX.
            write(&mut f.video, CELL, 0);
            if marker.is_some() {
                write(&mut f.video, OAM, 0x200);
            }
            f.scan();
            let mut changed = 0;
            let reference = f.video.screens().1;
            let owners = f.video.owners.as_deref().unwrap();
            for i in 0..HEIGHT * WIDTH {
                let source = (tags[i], original[i]);
                let dot = layer.pixel(i);
                assert_eq!(dot.unwrap_or(source), (owners[i], reference[i]));
                changed += usize::from(dot.is_some());
            }
            assert_eq!(
                changed,
                match marker {
                    None => 5,
                    Some((2, 2)) => 16,
                    _ => 17,
                }
            );
            assert_eq!(layer.pixel(136 * WIDTH + 8), None);
            assert_eq!(layer.pixel(usize::MAX), None);
            if alpha == 0 {
                assert_eq!(
                    layer.pixel(8 * WIDTH + 8).unwrap().0,
                    if marker.is_some() { 129 } else { 128 }
                );
                assert_eq!(layer.pixel(12 * WIDTH + 12).unwrap().0, 4);
                assert_eq!(layer.pixel(15 * WIDTH + 15).unwrap().0, 8);
            } else {
                assert_eq!(layer.pixel(8 * WIDTH + 8).unwrap().0, 1);
            }
            write(&mut f.video, CELL, 0x1020);
            if let Some((x, y)) = marker {
                f.mark(x as u16, y as u16);
            }
        }
    }
}

#[test]
fn any_owner_color_or_gx_neighbor_mismatch_revokes_the_whole_frame() {
    let mut f = Fixture::new();
    f.mark(2, 2);
    let mut layer = MapLayer::new();
    let marker = Some((2, 2));
    word_at(&mut f.io, 0x350, 16 << 16 | 0x1f);
    for failure in 0..10 {
        assert!(layer.stage(&f.video, &f.io, &f.map, marker));
        f.scan();
        let tags = f.video.owners.as_mut().unwrap();
        let screen = &mut f.video.panels[1];
        let first = 8 * WIDTH + 8;
        match failure {
            0 => tags[first] = 4,
            1 => screen[first] ^= 1,
            2 => tags[first + 1] = 2,
            3 => screen[first + 1] ^= 1,
            4 => screen[first + 30] ^= 1,
            5 => tags[90 * WIDTH + 9] = 2,
            6 => tags[90 * WIDTH + 9] = 0,
            7 => tags[90 * WIDTH + 9] = 128,
            8 => {
                word_at(&mut f.io, 0x350, 16 << 16 | 0x7c00);
                f.video.raster.render(&f.video.memory, &f.io);
            }
            _ => f.video.owners = None,
        }
        assert!(!layer.finish(&f.video));
        assert_eq!(layer.pixel(15 * WIDTH + 15), None);
    }
}

#[test]
fn current_gx_edges_and_last_object_slot_survive_a_corner_overlap() {
    use crate::video::gx::{Polygon, Vertex};
    let mut f = Fixture::new();
    let mut layer = MapLayer::new();
    f.mark(222, 126);
    write(&mut f.video, OAM + 127 * 8, 128);
    write(&mut f.video, OAM + 127 * 8 + 2, 224);
    write(&mut f.video, OAM + 127 * 8 + 4, 0x802);
    f.io[0x60] = 8;
    word_at(&mut f.io, 0x354, 0x7fff);
    assert!(layer.stage(&f.video, &f.io, &f.map, Some((222, 126))));
    let vertex = |x, y| Vertex {
        x: x * 16,
        y: y * 16,
        z: 256,
        w: 4096,
        color: 0x43ff,
        ..Default::default()
    };
    f.video.raster.latch(&[Polygon {
        count: 4,
        vertices: [
            vertex(225, 125),
            vertex(230, 125),
            vertex(230, 140),
            vertex(225, 140),
        ],
        attr: (16 << 16) | 0xc0,
        ..Default::default()
    }]);
    f.scan();
    assert!(layer.finish(&f.video));
    write(&mut f.video, OAM, 0x200);
    f.scan();
    for x in 228..232 {
        let i = 133 * WIDTH + x;
        let owner = f.video.owners.as_ref().unwrap()[i];
        assert_eq!(owner, if x < 230 { 1 } else { 255 });
        assert_eq!(layer.pixel(i), Some((owner, f.video.screens().1[i])));
    }
    // The unused quarter beyond both map boundaries is still observable.
    f.mark(222, 126);
    assert!(layer.stage(&f.video, &f.io, &f.map, Some((222, 126))));
    f.video.write8(true, OBJ + 128 + 63, 1);
    f.scan();
    assert_eq!(f.video.owners.as_ref().unwrap()[139 * WIDTH + 235], 128);
    assert!(!layer.finish(&f.video));
    assert_eq!(layer.pixel(133 * WIDTH + 229), None);
}

#[test]
fn another_profile_cursor_or_unverified_marker_fails_closed() {
    let mut f = Fixture::new();
    let mut layer = MapLayer::new();
    assert!(!layer.stage(&f.video, &[], &f.map, None));
    assert!(!layer.stage(&f.video, &f.io, &f.map[1..], None));
    assert!(!layer.stage(&f.video, &f.io, &vec![0; AREA], None));
    for at in [0, 8, 12, 0x10, 0x14, 0x16, 0x50, 0x6c, 0x304] {
        f.io[at] ^= 1;
        assert!(!layer.stage(&f.video, &f.io, &f.map, None));
        f.io[at] ^= 1;
    }
    write(&mut f.video, OAM + 12, 0x402);
    assert!(!layer.stage(&f.video, &f.io, &f.map, None));
    write(&mut f.video, OAM + 12, 0x802);
    write(&mut f.video, OAM + 8, 0x408);
    assert!(!layer.stage(&f.video, &f.io, &f.map, None));
    write(&mut f.video, OAM + 8, 8);
    f.mark(2, 2);
    for invalid in [None, Some((usize::MAX, 2)), Some((0, 2)), Some((6, 2))] {
        assert!(!layer.stage(&f.video, &f.io, &f.map, invalid));
    }
    for (dot, value, restore) in [(63, 1, 0), (1, 0, 1), (9, 1, 2)] {
        f.video.write8(true, OBJ + 128 + dot, value);
        assert!(!layer.stage(&f.video, &f.io, &f.map, Some((2, 2))));
        f.video.write8(true, OBJ + 128 + dot, restore);
    }
}

#[test]
fn vblank_reuse_does_not_change_the_witness_or_revive_a_stale_sample() {
    let mut f = Fixture::new();
    let mut layer = MapLayer::new();
    let i = 8 * WIDTH + 8;
    assert!(!layer.finish(&f.video));
    assert!(layer.stage(&f.video, &f.io, &f.map, None));
    f.scan();
    // An upload after the last visible scanline cannot alter this frame.
    write(&mut f.video, OAM + 8, 0x200);
    write(&mut f.video, CELL, 0);
    write(&mut f.video, 0x0500_0202, 0);
    assert!(layer.finish(&f.video));
    assert_eq!(layer.pixel(i), Some((129, 0xffff_00ff)));
    assert!(!layer.prepare(&f.video, &f.io, &Readout::default()));
    assert_eq!(layer.pixel(i), None);
    assert!(layer.stage(&f.video, &f.io, &f.map, None));
    layer.clear();
    assert!(!layer.finish(&f.video));
    assert_eq!(layer.pixel(i), None);
}
