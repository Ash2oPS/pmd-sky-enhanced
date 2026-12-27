//! Synthetic, independently placed ground bodies and live shadow commands.
use super::*;

#[path = "stationary.rs"]
mod stationary;

impl Lab {
    fn placed(x: i32, y: i32) -> Self {
        let mut lab = Lab::new(true);
        let ram = &mut lab.fixture.ram;
        for (off, value) in [
            (0x15c, 117 + x - 8),
            (0x164, 117 + x + 8),
            (0x160, 58 + y - 8),
            (0x168, 58 + y + 8),
        ] {
            write32(ram, NPC + off, (value * 256) as u32);
        }
        write16(ram, C + 0x1c, x as u16);
        write16(ram, C + 0x1e, y as u16);
        let mut i = 2;
        if (-64..256).contains(&(x - 16)) && (-64..192).contains(&(y - 24)) {
            lab.attrs[i] = [
                ((y - 24) as u16 & 255),
                0x9000 | ((x - 16) as u16 & 511),
                0x5802,
            ];
            i += 1;
        }
        lab.attrs[i] = [0x6000 | ((y - 4) as u16 & 255), (x - 8) as u16 & 511, 0xbc1];
        lab.sync(i + 1);
        lab
    }

    fn sync(&mut self, n: usize) {
        let data = &mut self.fixture.ram;
        write32(data, GRAPHICS + 0x40, n as u32);
        for (i, row) in self.attrs[..n].iter().enumerate() {
            for (j, &v) in row.iter().enumerate() {
                write16(data, GROUP + i * 8 + j * 2, v);
            }
        }
    }

    // One source pixel per physical pixel, with enough margin for all sides.
    fn field(&self, list: &mut DisplayList, v: &mut Video, step: u64) -> Vec<[i32; 4]> {
        let mut io = [0; 8192];
        io[..32].copy_from_slice(&self.fixture.io);
        write32(&mut io, 0, 0x0021_1810);
        write16(&mut io, 0x304, 0x203);
        for (i, row) in self.attrs.iter().enumerate() {
            for (j, &word) in row.iter().enumerate() {
                register(v, 0x0700_0000 + (i * 8 + 2 * j) as u32, word);
            }
        }
        let target = Surface::new(420, 300).unwrap();
        list.prepare(v, &self.fixture.ram, &io, step, target);
        for y in 0..192 {
            v.render_line(y, &io);
        }
        list.finish(v);
        assert_eq!(list.stats().kind, Kind::Ground);
        let [left, top, w, h] = list.original_rect();
        assert_eq!((w, h), (256, 192));
        let mut image = vec![0; target.pixel_count()];
        assert!(list.draw(target, ONE, &mut image));
        for y in 0..192 {
            let at = (top as usize + y) * 420 + left as usize;
            assert_eq!(&image[at..at + 256], &v.screens().1[y * 256..y * 256 + 256]);
        }
        list.quads()
            .iter()
            .filter(|q| q.plane == Plane::Actor)
            .filter_map(|q| {
                let [_, _, width, height, _, _, x, y, ..] = q.data;
                let (x, y) = (x - left, y - top);
                (x < 0 || y < 0 || x + width > 256 || y + height > 192)
                    .then_some([x, y, width, height])
            })
            .collect()
    }
    fn field_once(&self) -> Vec<[i32; 4]> {
        self.field(&mut DisplayList::new(), &mut self.video(), 0)
    }
}

#[test]
fn live_commands_restore_all_edges_and_corners_once_with_the_body_in_front() {
    for (x, y) in [
        (-61, 60),
        (280, 60),
        (70, -50),
        (70, 222),
        (-61, -50),
        (-61, 222),
        (280, -50),
        (280, 222),
    ] {
        let lab = Lab::placed(x, y);
        let ram = lab.fixture.ram.clone();
        let actual = lab.field_once();
        assert_eq!(
            actual,
            [[x - 8, y - 4, 16, 8], [x - 16, y - 24, 32, 32]],
            "foot {x},{y}"
        );
        assert_eq!(lab.fixture.ram, ram);
    }
}

#[test]
fn real_body_and_clipped_shadow_keep_their_ids_through_both_crossings() {
    for axis in [0, 1] {
        let mut list = DisplayList::new();
        for (step, offset) in [0, 1, 2, 1, 0].into_iter().enumerate() {
            let (x, y) = if axis == 0 {
                (271 + offset, 60)
            } else {
                (70, 215 + offset)
            };
            let lab = Lab::placed(x, y);
            let actual = lab.field(&mut list, &mut lab.video(), step as u64);
            assert_eq!(actual, [[x - 8, y - 4, 16, 8], [x - 16, y - 24, 32, 32]]);
            if step > 0 {
                let moved = list
                    .quads()
                    .iter()
                    .filter(|q| q.plane == Plane::Actor && q.position(0) != q.position(ONE))
                    .count();
                assert_eq!(moved, 2);
            }
        }
    }
}

#[test]
fn disjoint_live_shadows_do_not_imply_an_order_for_overlapping_absent_bodies() {
    let mut lab = Lab::placed(280, 222);
    let data = &mut lab.fixture.ram;
    let next = NPC + ACTOR_BYTES;
    data.copy_within(NPC..next, next);
    write16(data, next, 3);
    write16(data, next + 0x42, 3);
    write32(data, next + 0x3c, ptr(next));
    write32(data, next + 0x15c, (117 + 304 - 8) * 256);
    write32(data, next + 0x164, (117 + 304 + 8) * 256);
    write16(data, next + 0x198 + 0x1c, 304);
    write16(data, next + 0x198 + 0x32, 6);
    lab.attrs[3] = [0x60da, 296, 0xbc1];
    lab.sync(4);
    let mut v = lab.video();
    for i in 4..512 {
        v.write8(true, 0x0640_0000 + 6 * 128 + i, 0x32);
    }
    let mut list = DisplayList::new();
    assert!(lab.field(&mut list, &mut v, 0).is_empty());
    // The first body is valid on its own when the second leaves the scene.
    lab.fixture.ram[next + 4] = 0;
    lab.attrs[3] = [0x200, 0, 0];
    lab.sync(3);
    assert_eq!(lab.field(&mut list, &mut v, 1).len(), 2);
}

#[test]
fn static_first_phase_requires_a_live_unambiguous_nonempty_shadow() {
    let mut lab = Lab::placed(280, 60);
    let data = &mut lab.fixture.ram;
    write32(data, NPC + 0x180, 0xffff_0300);
    write32(data, C, 0x0231_8000);
    write16(data, C + 12, 0);
    write16(data, C + 6, 40);
    write16(data, FRAGMENTS + 14, 0x81e8);
    write16(data, FRAGMENTS + 16, 0x88f8);
    write32(data, RUNS + 16, 252);
    write16(data, SPECIES + 8 + 0x2e, 0);
    lab.attrs[2] = [0x2038, 276, 0xbc0];
    lab.sync(3);
    let mut v = lab.video();
    let mut list = DisplayList::new();
    assert!(lab.field(&mut list, &mut v, 0).is_empty());
    for i in 0..64 {
        v.write8(true, 0x0640_0000 + 960 * 128 + i, 1);
    }
    assert_eq!(
        lab.field(&mut list, &mut v, 1),
        [[276, 56, 8, 8], [272, 36, 16, 32]]
    );
    lab.attrs[3] = lab.attrs[2];
    lab.sync(4);
    assert!(lab.field(&mut list, &mut v, 2).is_empty());
    lab.attrs[2..].fill([0x200, 0, 0]);
    lab.sync(2);
    assert!(lab.field(&mut list, &mut v, 3).is_empty());
}

#[test]
fn stale_hidden_or_aliased_bodies_do_not_gain_authority_from_an_oam_shadow() {
    let mut lab = Lab::placed(280, 222);
    assert_eq!(lab.field_once().len(), 2);
    for (offset, change) in [
        (NPC + 4, 0),
        (NPC + 0x12a, 0x380),
        (NPC + 0x12a, 0x320),
        (NPC + 0x12a, 0x340),
        (NPC + 0x16c, 1),
        (NPC + 0x184, 1),
        (C + 6, 0),
        (C + 12, 0),
        (C + 0x1c, 279),
        (C + 0x1e, 221),
        (C + 0x2c, 1),
        (C + 0x3c, 0),
        (C + 0x4c, 0),
        (C + 0x6c, 1),
        (C + 0x32, 1023),
        (SPRITES + 0x2c, 0),
        (RUNS + 16, 507),
        (DATA + 506, 0),
        (COLORS + 60, 0),
    ] {
        let old = half(&lab.fixture.ram, offset);
        write16(&mut lab.fixture.ram, offset, change);
        assert!(lab.field_once().is_empty(), "changed {offset:x}");
        write16(&mut lab.fixture.ram, offset, old);
    }
    for (row, expected) in [
        ([40, 70, 6], 2),     // A disjoint central object cannot mask this corner.
        ([40, 70, 4], 0),     // Interior index of the 4-unit body allocation.
        ([40, 70, 961], 0),   // Reuses the shadow.
        ([40, 253, 6], 0),    // Crosses the native right edge.
        ([0x0100, 70, 6], 0), // Affine mode.
        ([0xc000, 70, 6], 0), // Invalid shape.
    ] {
        lab.attrs[3] = row;
        lab.sync(4);
        assert_eq!(lab.field_once().len(), expected, "row {row:?}");
    }
}

#[test]
fn submitted_movement_checks_the_whole_active_phase_including_signed_offsets() {
    let mut lab = Lab::placed(70, 222);
    let d = &mut lab.fixture.ram;
    write32(d, NPC + 0x17c, 3);
    write32(d, NPC + 0x180, 0xffff0800);
    write32(d, NPC + 0x188, 3);
    for index in 0..12 {
        let at = PHASE + index * 12;
        write16(d, at, 4);
        write16(d, at + 2, 1);
    }
    write16(d, PHASE + 11 * 12 + 6, (-1i16) as u16);
    write16(d, C + 0x22, (-1i16) as u16);
    write32(d, C + 0x4c, ptr(PHASE + 12 * 12));
    write16(d, C + 6, 3);
    write16(d, C + 12, 45);
    assert_eq!(lab.field_once(), [[62, 218, 16, 8], [54, 197, 32, 32]]);
    for (offset, change) in [
        (PHASE, 5),
        (PHASE + 11 * 12 + 6, 0),
        (PHASE + 12 * 12, 1),
        (C + 0x4c, 1),
    ] {
        let old = half(&lab.fixture.ram, offset);
        write16(&mut lab.fixture.ram, offset, change);
        assert!(lab.field_once().is_empty());
        write16(&mut lab.fixture.ram, offset, old);
    }
}
