//! Arithmetic tiles only. No observation or game data is needed.
use super::super::{DisplayList, Piece, cut_pose};
use super::*;
use crate::video::presentation::{Frame, ONE, Plane, Quad, Surface};

const DISPLAY: u32 = 0xc021_1f18;
const COLORS: [u16; 5] = [0, 0x7d2f, 0x531a, 0x17ed, 0x2fee];

fn attr(code: u16, x: i32, y: i32, flip: u16) -> Attr {
    let (a, b) = match code {
        0x0e00 | 0x0e01 | 0x0e51 => (0x2000, 0),
        0x0e37 => (0x6000, 0),
        0x0e50 => (0xa000, 0),
        _ => (0x2000, 0x4000),
    };
    [
        a | (y as u16 & 255),
        b | (flip << 12) | (x as u16 & 511),
        code,
    ]
}

fn bank() -> Memory {
    let mut m = Memory::new();
    m.assign(1, 0x82);
    m.assign(6, 0x80);
    for palette in [0, 4, 6] {
        for (i, c) in COLORS.iter().copied().enumerate() {
            let at = 0x0689_4000 + 512 * palette + 2 * i as u32;
            m.store(true, at, c as u8);
            m.store(true, at + 1, (c >> 8) as u8);
        }
    }
    m.assign(6, 0x85);
    m
}

fn panel() -> DisplayList {
    let mut list = DisplayList::new();
    list.view = Frame::place((400, 240), (1344, 768), Surface::new(768, 432).unwrap()).unwrap();
    list.width = 512;
    list.height = list.view.source_height() + 192;
    list.occupied.fill(3);
    list
}

fn start(code: u16) -> u32 {
    0x0640_0000 + u32::from(code & 1023) * 128
}

fn quadrant(code: u16, x: i32, y: i32, dx: i32, dy: i32) -> [Attr; 4] {
    [
        attr(code, x + dx, y + dy, 3),
        attr(code, x, y + dy, 2),
        attr(code, x + dx, y, 1),
        attr(code, x, y, 0),
    ]
}

#[test]
fn mirrored_groups_require_all_flips_one_origin_and_live_siblings() {
    let mut m = bank();
    for (code, dx, dy) in [
        (0x4e21, -16, -16),
        (0x4e23, -16, -16),
        (0x4e25, -16, -16),
        (0x4e27, -16, 16),
        (0x4e29, -16, -16),
        (0x0e18, 16, 16),
        (0x0e14, 16, 16),
        (0x0e4e, 16, 16),
        (0x0e4c, 16, 16),
        (0x0e4a, 16, 16),
        (0x0e01, 8, 8),
        (0x0e00, 8, 8),
    ] {
        let q = quadrant(code, -3, -5, dx, dy);
        let unrelated = [0x200a, 0x4010, 0x0c01];
        let mut batch = [unrelated, q[0], q[1], q[2], q[3], unrelated];
        let p = profile(q[0]).unwrap();
        assert!(bound_group(&batch, 1, p, &m));
        assert!(!bound_group(&batch[..4], 1, p, &m));
        for (lane, delta) in [(0, 1), (1, 1), (1, 4096), (0, 256), (2, 1024)] {
            batch[3][lane] ^= delta;
            assert!(!bound_group(&batch, 1, p, &m));
            batch[3][lane] ^= delta;
        }
        batch[5] = q[0];
        assert!(!bound_group(&batch, 1, p, &m));
    }
    let a = quadrant(0x0e50, -8, 176, 24, 16);
    let b = quadrant(0x0e51, 0, 176, 8, 24);
    let mut both = [a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3]];
    let p = profile(a[0]).unwrap();
    assert!(!bound_group(&both, 0, p, &m));
    for n in 0..12 {
        m.store(true, start(0x0e51) + n, (n % 2 + 1) as u8);
    }
    assert!(bound_group(&both, 0, p, &m));
    both[6][1] ^= 1;
    assert!(!bound_group(&both, 0, p, &m));
}

#[test]
fn a_particle_triad_needs_a_full_interior_peer_and_its_measured_spacing() {
    let m = bank();
    let a = attr(0x6f44, -2, -2, 0);
    let p = profile(a).unwrap();
    let mut trio = [a, attr(0x6f44, 8, 4, 0), attr(0x6f44, 8, -8, 0)];
    assert!(bound_group(&trio, 0, p, &m));
    assert!(!bound_group(&trio[..2], 0, p, &m));
    trio[2][1] ^= 1;
    assert!(!bound_group(&trio, 0, p, &m));
    let outside = [
        attr(0x6f44, -13, -2, 0),
        attr(0x6f44, -3, 4, 0),
        attr(0x6f44, -3, -8, 0),
    ];
    assert!(triangle(&outside));
    assert!(!bound_group(&outside, 0, p, &m));
}

#[test]
fn one_transparent_leader_does_not_clear_other_reservations() {
    use crate::world::dungeon::Fragment;
    let mut m = bank();
    // Common support, different palettes. Leave the top row empty.
    for i in 0..76 {
        let y = 1 + i / 16;
        let x = i % 16;
        let t = (x / 8) * 64 + 8 * y + x % 8;
        m.store(true, start(0x6f40) + t, if i % 3 == 0 { 5 } else { 1 });
        m.store(true, start(0x6f42) + t, if i % 3 == 0 { 2 } else { 3 });
    }
    let mut group: [Attr; 9] = std::array::from_fn(|i| {
        attr(
            if i < 6 { 0x6f40 } else { 0x6f42 },
            42 + (i % 3) as i32 * 16,
            -1 + [0, 40, 16][i % 3] - 6 * (i / 3) as i32,
            0,
        )
    });
    let p = profile(group[3]).unwrap();
    let item = Fragment {
        identity: 1 << 61,
        x: 42,
        y: -7,
        attributes: group[3],
    };
    let list = panel();
    assert!(list.reserved(&group, 3, item, p));
    let skip = transparent_leader(&group, 3, &m);
    assert_eq!(skip, Some(0));
    assert!(!list.reserved_except(&group, 3, item, p, skip));
    let mut blocked = group.to_vec();
    blocked.push([0x20fe, 0x402a, 0x0800]);
    assert!(list.reserved_except(&blocked, 3, item, p, skip));
    assert_eq!(transparent_leader(&group[..8], 3, &m), None);
    for i in 0..9 {
        group[i][0] ^= 1;
        assert_eq!(transparent_leader(&group, 3, &m), None);
        group[i][0] ^= 1;
    }
    // Same populations, but different mask. Then same mask with a blocker.
    for tile in [0x6f40, 0x6f42] {
        let first = if tile == 0x6f40 { 5 } else { 2 };
        m.store(true, start(tile) + 8, 0);
        m.store(true, start(tile), first);
        assert_eq!(transparent_leader(&group, 3, &m), None);
    }
}

#[test]
fn a_cut_requires_its_own_opaque_pixel_or_its_exact_source_under_the_veil() {
    use crate::video::{Video, presentation};
    let mut v = Video::new();
    v.memory = bank();
    let a = attr(0x0e00, -3, -1, 0);
    for i in 0..41 {
        v.memory.store(true, start(a[2]) + i, (i % 3 + 1) as u8);
    }
    let mut regs = [0u8; 0x58];
    for (offset, word) in [
        (0, DISPLAY),
        (8, 0x1b80_0001),
        (12, 0x5e1b_5c12),
        (0x50, 0x0808_3e41),
    ] {
        regs[offset..offset + 4].copy_from_slice(&word.to_le_bytes());
    }
    let slot = 3;
    let id = proof::key(a, slot, 1, &regs);
    assert_ne!(id, proof::key(a, slot, 2, &regs));
    assert_ne!(id, proof::key(a, slot + 1, 1, &regs));
    let place = |video: &mut Video, j: usize| {
        for (i, c) in a.iter().enumerate() {
            let at = j * 8 + 2 * i;
            video.memory.oam[at..at + 2].copy_from_slice(&c.to_le_bytes());
        }
    };
    place(&mut v, slot);
    let shadow = |_: usize, _: usize| (0x8000, 16);
    assert!(!proof::witnessed(&v, slot, id, shadow));
    v.owners = Some(vec![32; 256 * 192].into_boxed_slice());
    v.owners.as_mut().unwrap()[0] = 131;
    v.panels[1][0] = color(3, false);
    assert!(proof::witnessed(&v, slot, id, shadow));
    v.panels[1][0] ^= 1;
    assert!(!proof::witnessed(&v, slot, id, shadow));
    v.panels[1][0] = color(3, true);
    v.owners.as_mut().unwrap()[0] = 1;
    assert!(proof::witnessed(&v, slot, id, shadow));
    for shade in [(0x8000, 31), (0x8001, 16), (0x8000, 15), (0, 0)] {
        assert!(!proof::witnessed(&v, slot, id, |_, _| shade));
    }
    for i in [8, 12, 16, 24, 0x4c, 0x50] {
        regs[i] ^= 1;
        assert!(!proof::witnessed(
            &v,
            slot,
            proof::key(a, slot, 1, &regs),
            shadow
        ));
        regs[i] ^= 1;
    }
    // A competing BG2 texel and an earlier OBJ of exactly the same color
    // must both prevent attribution to this slot.
    v.memory.assign(0, 0x81);
    v.memory.store(true, 0x0601_0000, 1);
    assert!(!proof::witnessed(&v, slot, id, shadow));
    v.memory.store(true, 0x0601_0000, 0);
    assert!(proof::witnessed(&v, slot, id, shadow));
    place(&mut v, 1);
    assert!(!proof::witnessed(&v, slot, id, shadow));
    v.memory.oam[8..14].fill(0);
    v.memory.oam[8 * slot + 2] ^= 1;
    assert!(!proof::witnessed(&v, slot, id, shadow));
    v.memory.oam[8 * slot + 2] ^= 1;
    let pose = cut_pose(a, profile(a).unwrap(), id).unwrap();
    let mut list = panel();
    list.stats.kind = presentation::Kind::Dungeon;
    for (i, key) in [(slot, id), (4, 1 << 63), (5, 1 << 62)] {
        list.current[i] = Piece {
            pose: Some(super::Pose { id: key, ..pose }),
            visible: true,
            ..Piece::default()
        };
    }
    // Actual GX is blank here. Clear the isolated cut only.
    list.verify_effects(&v);
    assert!(list.current[slot].pose.is_none());
    assert!(list.current[4].pose.is_some() && list.current[5].pose.is_some());
}

#[test]
fn unexplored_interior_never_uses_the_exterior_particle_exception() {
    for point in [(0, 0), (1343, 767), (400, 200), (1, 767)] {
        for kind in [Kind::Impact, Kind::Particle] {
            assert!(!allowed(kind, false, point, (1344, 768)));
            assert!(allowed(kind, true, point, (1344, 768)));
        }
    }
    for point in [(-1, 0), (1344, 0), (1, 768), (1, -1)] {
        assert!(allowed(Kind::Particle, false, point, (1344, 768)));
        assert!(!allowed(Kind::Impact, false, point, (1344, 768)));
    }
}

fn index(x: i32, y: i32) -> usize {
    if (x + 3 * y) % 7 == 0 {
        0
    } else {
        1 + ((x + 2 * y) % 4) as usize
    }
}

fn pattern(m: &mut Memory, code: u16, w: i32, h: i32) {
    for y in 0..h {
        for x in 0..w {
            let pos = (y / 8 * w / 8 + x / 8) * 64 + y % 8 * 8 + x % 8;
            m.store(true, start(code) + pos as u32, index(x, y) as u8);
        }
    }
}

fn color(i: usize, dim: bool) -> u32 {
    let channel = |shift: usize| {
        let component = u32::from(COLORS[i] >> shift) & 31;
        let v = if dim { 15 * component / 32 } else { component };
        (v << 3) | (v >> 2)
    };
    if i == 0 {
        0
    } else {
        0xff00_0000 | channel(0) << 16 | channel(5) << 8 | channel(10)
    }
}

#[test]
fn all_corner_depths_and_orientations_match_an_independent_pixel_oracle() {
    let mut m = bank();
    let mut list = panel();
    let base = list.height;
    let (left, top) = list.view.native_offset();
    let mut cuts = 0;
    for (code, w, h) in [
        (0x0e00, 8, 8),
        (0x0e37, 16, 8),
        (0x0e50, 8, 16),
        (0x4e25, 16, 16),
    ] {
        pattern(&mut m, code, w, h);
        for flip in 0..4 {
            for dx in 1..w {
                for dy in 1..h {
                    for (x, y) in [
                        (-dx, -dy),
                        (256 - dx, -dy),
                        (-dx, 192 - dy),
                        (256 - dx, 192 - dy),
                    ] {
                        cuts += 1;
                        list.height = base;
                        let a = attr(code, x, y, flip);
                        let pose = cut_pose(a, profile(a).unwrap(), 1 << 61).unwrap();
                        let shade = |x: i32, y: i32| {
                            if (x + 2 * y).rem_euclid(11) == 0 {
                                None
                            } else {
                                Some((x - y) & 1 == 1)
                            }
                        };
                        let occupied = |x: i32, y: i32| (2 * x + y).rem_euclid(13) == 0;
                        let off = |x: i32, y: i32| {
                            (top as i32 + y) as usize * list.width + (left as i32 + x) as usize
                        };
                        for v in 0..h {
                            for u in 0..w {
                                list.occupied[off(x + u, y + v)] =
                                    if occupied(x + u, y + v) { 2 } else { 3 };
                            }
                        }
                        let mut piece = list.effect_strip(pose, &m, DISPLAY, a, shade);
                        let mut ink = 0;
                        for v in 0..h {
                            for u in 0..w {
                                let (sx, sy) = (x + u, y + v);
                                let inside = (0..256).contains(&sx) && (0..192).contains(&sy);
                                let mut expected = 0;
                                if !inside
                                    && !occupied(sx, sy)
                                    && let Some(dim) = shade(sx, sy)
                                {
                                    let i = if flip & 1 == 0 { u } else { w - 1 - u };
                                    let j = if flip & 2 == 0 { v } else { h - 1 - v };
                                    expected = color(index(i, j), dim);
                                }
                                if inside && let Some(part) = piece.as_mut() {
                                    assert!(!part.stamp(
                                        &mut list.pixels,
                                        list.width,
                                        sx,
                                        sy,
                                        0xff00_ff00
                                    ));
                                }
                                let got =
                                    list.pixels[(base + v as usize) * list.width + u as usize];
                                assert_eq!(got, expected);
                                ink += usize::from(expected != 0);
                            }
                        }
                        assert_eq!(piece.is_some(), ink != 0);
                        if let Some(part) = piece {
                            let patch = part.patch.unwrap();
                            assert_eq!((patch.x, patch.y, patch.w, patch.h), (x, y, w, h));
                            assert_eq!((patch.u, patch.v), (0, base as i32));
                            assert_eq!(part.pose.unwrap().priority, 3);
                        }
                    }
                }
            }
        }
    }
    assert_eq!(cuts, 7744);
}

#[test]
fn a_corner_patch_cannot_slide_into_the_native_rectangle_or_change_draw_order() {
    let mut m = bank();
    pattern(&mut m, 0x4e23, 16, 16);
    let mut list = panel();
    let (left, top, scale) = (
        list.original_rect()[0],
        list.original_rect()[1],
        list.scale(),
    );
    let mut dst = vec![0; list.view.target.pixel_count()];
    let background = 0xff12_3456;
    for row in 0..192 {
        list.pixels[row * list.width..row * list.width + 256].fill(background);
    }
    for (x, y) in [(-5, -5), (251, -5), (-5, 187), (251, 187)] {
        list.discontinuity();
        for step in 0..2 {
            list.quads.clear();
            list.current.fill(Piece::default());
            let px = x - 1 + step;
            let a = attr(0x4e23, px, y, 0);
            let id = (1 << 61) | ((step as u64) << 16) | 3;
            let pose = cut_pose(a, profile(a).unwrap(), id).unwrap();
            let patch = list
                .effect_strip(pose, &m, DISPLAY, a, |_, _| Some(false))
                .unwrap();
            list.current[3] = patch;
            let mut other = patch;
            other.pose.as_mut().unwrap().priority = 2;
            other.pose.as_mut().unwrap().id = 5;
            other.patch.as_mut().unwrap().x -= 32;
            other.patch.as_mut().unwrap().y -= 400;
            list.current[5] = other;
            list.matched = step == 1;
            list.step = step as u64;
            list.quads.push(Quad {
                plane: Plane::World,
                data: [
                    0,
                    0,
                    256,
                    192,
                    left,
                    top,
                    left,
                    top,
                    256 * scale,
                    192 * scale,
                ],
            });
            list.commit_sprites();
            assert_eq!(list.quads.len(), 3);
            let q = list.quads[1];
            assert_eq!(q.plane, Plane::Actor);
            for phase in [0, 32768, ONE] {
                assert_eq!(q.position(phase), (left + px * scale, top + y * scale));
                assert!(list.draw(list.view.target, phase, &mut dst));
                let stride = list.view.target.size().0 as usize;
                for sy in top..top + 192 * scale {
                    let i = sy as usize * stride + left as usize;
                    assert!(
                        dst[i..i + 256 * scale as usize]
                            .iter()
                            .all(|&p| p == background)
                    );
                }
            }
        }
    }
}
