use super::*;
use crate::video::presentation::{Frame, Surface};

#[test]
fn pigment_endpoints_and_luminance() {
    for x in 0..=255 {
        let p = 0xff000000 | (x * 0x010101);
        assert_eq!(darken(p, 0), p);
        assert_eq!(darken(p, 255), 0xff000000 | SHADOW_COLOR);
        let mut last = u32::MAX;
        for &a in AMBIENT.iter().rev() {
            let q = darken(0xffffffff, a);
            assert!(q < last);
            last = q;
        }
    }
}

fn scene() -> (DisplayList, Lighting) {
    let mut list = DisplayList::new();
    list.view = Frame::place((400, 240), (1344, 768), Surface::new(1920, 1080).unwrap()).unwrap();
    list.width = 512;
    list.height = list.view.source_height() + 192;
    list.occupied.fill(3);
    list.pixels[..list.view.source_height() * list.width].fill(0xff000000);
    let mut lights = Lighting::new(None);
    lights.floor[0] = 1;
    lights.cursor = (0, list.height);
    lights.live = true;
    (list, lights)
}

#[test]
fn overlapping_owned_strip_fills_holes_without_erasing_the_body() {
    let (mut list, mut lights) = scene();
    let dest = reserve(&mut lights.cursor, &mut list, -3, 5, 6, 3).unwrap();
    let body = Patch {
        u: 10,
        v: 0,
        x: -2,
        y: 6,
        w: 3,
        h: 1,
    };
    let strip = Patch {
        u: 20,
        v: 0,
        x: -1,
        y: 6,
        w: 3,
        h: 1,
    };
    list.pixels[10..13].copy_from_slice(&[0xff000001, 0xff000002, 0]);
    list.pixels[20..23].copy_from_slice(&[0, 0xff000003, 0xff000004]);
    dest.copy::<false>(&mut list, body);
    dest.copy::<true>(&mut list, strip);
    let at = dest.at(list.width, 0, 1);
    assert_eq!(
        &list.pixels[at..at + 6],
        &[0, 0xff000001, 0xff000002, 0xff000003, 0xff000004, 0]
    );
}

#[test]
fn native_owners_and_palette_protect_non_floor_pixels() {
    let (mut list, mut lights) = scene();
    let (x, y) = list.view.native_offset();
    let i = y * list.width + x;
    lights.mask[i..i + 4].fill(112);
    list.occupied[i + 1] = 0;
    list.occupied[i + 2] = 2;
    list.pixels[i + 3] = 0xffffffff;
    lights.ambient(&mut list);
    assert_eq!(list.stats.ambient, 1);
    assert_eq!(lights.floor_at(&list, 0, 0), Some(112));
    assert_ne!(list.pixels[i], 0xff000000);
    for x in 1..=3 {
        assert_eq!(lights.floor_at(&list, x, 0), None);
    }
    assert_eq!(lights.floor_at(&list, 4, 0), Some(0));
    assert_eq!(lights.floor_at(&list, -5000, 0), None);
    assert_eq!(lights.floor_at(&list, 0, -5000), None);
}

fn subject() -> Subject {
    Subject {
        foot: Footing {
            id: 7,
            kind: 12,
            member: Some(0),
            leader: true,
            x: 80,
            y: 60,
        },
        motion: None,
        shadow: 9,
        strips: [None; 4],
    }
}

fn actors(list: &mut DisplayList) {
    use super::super::Pose;
    list.current[2] = Piece {
        pose: Some(Pose {
            id: 7,
            x: 76,
            y: 52,
            w: 8,
            h: 8,
            priority: 3,
        }),
        src: (0, list.height),
        visible: true,
        ..Piece::default()
    };
    list.current[4] = Piece {
        pose: Some(Pose {
            id: 9,
            x: 72,
            y: 56,
            w: 16,
            h: 8,
            priority: 3,
        }),
        src: (8, list.height),
        visible: true,
        ..Piece::default()
    };
    list.pixels[(list.height + 2) * list.width + 4] = 0xff0099ff;
    list.pixels[(list.height + 3) * list.width + 4] = 0xff00c8aa;
    for y in 0..8 {
        let start = (y + list.height) * list.width + 8;
        list.pixels[start..start + 16].fill(0xffffff00);
    }
    list.height += 8;
}

#[test]
fn an_unpaired_team_body_uses_only_current_owner_pixels_and_never_creates_a_disk() {
    for (visible, same, leader) in [
        (true, true, true),
        (true, true, false),
        (true, false, false),
        (false, true, true),
    ] {
        let (mut list, mut lights) = scene();
        actors(&mut list);
        list.current[4] = Piece::default();
        let mut pose = list.current[2].pose.unwrap();
        pose.id |= 1 << 63;
        list.current[2].pose = Some(pose);
        list.current[2].visible = visible;
        pose.id += u64::from(!same);
        lights.native[0] = Some((2, pose, leader));
        list.light = Some(Box::new(lights));
        list.light_scene();
        assert_eq!(list.stats.outlines, usize::from(same && visible));
        assert_eq!((list.stats.costumes, list.stats.shadows), (0, 0));
        assert!(list.current[2].joined.is_none());
        if same && visible {
            let ink = list.current[2].relief_ink(&list).unwrap();
            assert!(ink.pivot.is_none() && !ink.substitute);
            assert_eq!(ink.pixel(&list, 80, 54), 0xff0099ff);
            assert_eq!(ink.pixel(&list, 81, 54), if leader { LEADER } else { ALLY });
            assert_eq!(ink.pixel(&list, 82, 54), 0);
        } else {
            assert!(list.current[2].patch.is_none());
        }
    }
}

#[test]
fn a_painted_floor_keeps_verified_ally_ink_and_the_original_contact() {
    let (mut list, mut lights) = scene();
    actors(&mut list);
    lights.live = false;
    lights.floor.fill(0);
    lights.subjects.push(subject());
    list.light = Some(Box::new(lights));
    list.light_scene();
    assert_eq!(list.stats.outlines, 1);
    assert_eq!((list.stats.ambient, list.stats.shadows), (0, 0));
    assert!(list.current[4].visible && list.current[4].patch.is_none());
    let body = list.current[2].patch.unwrap();
    assert_eq!(
        list.pixels[body.at(list.width, 81 - body.x, 54 - body.y)],
        LEADER
    );
}

#[test]
fn team_has_one_translucent_pixel_and_never_tints_a_native_overlay() {
    for (member, leader, expected) in [
        (Some(0), true, LEADER),
        (Some(2), false, ALLY),
        (None, false, 0),
    ] {
        let (mut list, mut lights) = scene();
        actors(&mut list);
        let mut s = subject();
        s.foot.member = member;
        s.foot.leader = leader;
        let (x, y) = list.view.native_offset();
        list.occupied[(y + 54) * list.width + x + 79] = 0;
        lights.subjects.push(s);
        list.light = Some(Box::new(lights));
        list.light_scene();
        let p = list.current[2].patch.unwrap();
        let pixel = |u, v| list.pixels[p.at(list.width, u - p.x, v - p.y)];
        assert_eq!(pixel(80, 54), 0xff0099ff);
        assert_eq!(pixel(79, 54), 0);
        assert_eq!(pixel(81, 54), expected);
        assert_eq!(pixel(82, 54), 0);
        assert_eq!(pixel(81, 53), 0);
        assert_eq!(list.stats.outlines, usize::from(member.is_some()));
        assert_eq!(list.stats.shadows, 1);
        let q = list.current[4].patch.unwrap();
        assert_ne!(list.pixels[q.at(list.width, 80 - q.x, 60 - q.y)] >> 24, 0);
        for y in 0..q.h {
            for x in 0..q.w {
                let v = list.pixels[q.at(list.width, x, y)];
                assert!(v == 0 || (v & 0x00ffffff == SHADOW_COLOR && v >> 24 <= 141));
            }
        }
    }
}

#[test]
fn tint_follows_the_joined_pose_and_preserves_the_original_sprite_and_shadow() {
    let (mut list, mut lights) = scene();
    actors(&mut list);
    let mut s = subject();
    s.foot.id |= 1 << 63;
    list.current[2].pose.as_mut().unwrap().id = s.foot.id;
    let source = list.current[2].src.1 * list.width + 2 * list.width + 4;
    lights.subjects.push(s);
    list.light = Some(Box::new(lights));
    list.light_scene();
    let body = list.current[2].patch.unwrap();
    let head = body.at(list.width, 80 - body.x, 54 - body.y);
    let mut calls = Vec::new();
    list.tint_bodies(|x, y, edge, _| {
        calls.push((x, y, edge));
        0xff5599ff
    });
    assert_eq!(calls, [(80, 54, true), (80, 55, true)]);
    assert_eq!(list.pixels[head], 0xff5599ff);
    assert_eq!(list.pixels[head + 1], LEADER);
    assert_eq!(list.pixels[source], 0xff0099ff);
}

#[test]
fn projected_pixels_follow_the_pose_and_do_not_accumulate_on_walls() {
    let (mut list, mut lights) = scene();
    let foot = subject().foot;
    let (x, y) = list.view.native_offset();
    let point = |u: usize, v: usize| (v + y) * 512 + x + u;
    list.occupied[point(81, 60)] = 2;
    list.pixels[point(79, 60)] = 0xffffffff;
    lights.mask[point(80, 60)] = 112;
    lights.ambient(&mut list);
    let p = reserve(&mut lights.cursor, &mut list, 72, 41, 16, 19).unwrap();
    let inspect =
        |q: Patch, l: &DisplayList, u: i32, v: i32| l.pixels[q.at(l.width, u - q.x, v - q.y)] >> 24;
    for i in [3, 11] {
        list.pixels[p.at(list.width, i, 1)] = 0xff0000ff;
        let q = lights.projection(&mut list, p, foot).unwrap();
        assert!(inspect(q, &list, 72 + i + 11, 66) > 0);
        assert_eq!(inspect(q, &list, 72 + 14 - i + 11, 66), 0);
        assert_eq!(inspect(q, &list, 81, 60), 0);
        assert_eq!(inspect(q, &list, 79, 60), 0);
        assert!((49..=51).contains(&inspect(q, &list, 80, 60)));
        list.pixels[p.at(list.width, i, 1)] = 0;
    }
}

#[test]
fn refused_or_ambiguous_pairs_preserve_native_artwork() {
    for case in 0..6 {
        let (mut list, mut lights) = scene();
        actors(&mut list);
        let mut s = subject();
        match case {
            0 => list.current[0] = list.current[2],
            1 => s.foot.y += 1,
            2 => s.strips[0] = Some(5),
            3 => list.current[2].visible = false,
            4 => list.height = MAX_SIDE - 11,
            _ => s.shadow = 91,
        }
        let start = list.height;
        lights.cursor = (0, start);
        lights.paint(&mut list, s);
        assert_eq!(list.height, start);
        assert_eq!(list.stats.outlines, 0);
        assert_eq!(list.stats.shadows, 0);
        assert!(list.current[4].visible && list.current[4].patch.is_none());
        assert!(list.current[2].patch.is_none());
    }
}

#[test]
fn an_abandoned_drawing_cannot_ghost_into_a_later_subject() {
    let (mut list, mut lights) = scene();
    let p = reserve(&mut lights.cursor, &mut list, 0, 0, 8, 24).unwrap();
    list.pixels[p.at(list.width, 7, 0)] = 0xffff0000;
    let before = lights.cursor;
    let prev = reserve(&mut lights.cursor, &mut list, 0, 0, 12, 8).unwrap();
    list.pixels[prev.at(list.width, 3, 6)] = 0xffffffff;
    lights.cursor = before;
    let q = reserve(&mut lights.cursor, &mut list, 1, 1, 10, 9).unwrap();
    assert_eq!(list.pixels[q.at(list.width, 3, 6)], 0);
    assert_eq!(list.pixels[p.at(list.width, 7, 0)], 0xffff0000);
}

struct Costume {
    pixels: [u8; 32],
    ax: i32,
}
impl DungeonArt for Costume {
    fn drawing(&self, a: Action) -> Option<Drawing<'_>> {
        assert_eq!(
            (
                a.kind,
                a.animation,
                a.direction,
                a.frame,
                a.frames,
                a.elapsed,
                a.duration
            ),
            (12, 7, 3, 1, 2, 8, 12)
        );
        Some(Drawing {
            width: 4,
            height: 2,
            anchor_x: self.ax,
            anchor_y: 2,
            pixels: &self.pixels,
        })
    }
}

fn motion() -> Motion {
    Motion {
        id: 7,
        kind: 12,
        member: Some(0),
        leader: true,
        animation: 7,
        direction: 3,
        frame: 1,
        frames: 2,
        elapsed: 8,
        duration: 12,
        x: 80,
        y: 60,
    }
}

#[test]
fn replacements_use_the_live_foot_and_respect_opaque_foreground() {
    for case in 0..4 {
        let (mut list, mut lights) = scene();
        let mut s = subject();
        actors(&mut list);
        let mut pixels = [0; 32];
        pixels[4..8].copy_from_slice(&0xff442200u32.to_le_bytes());
        if case != 1 {
            pixels[8..12].copy_from_slice(&0xff663311u32.to_le_bytes());
        }
        lights.art = Some(Box::new(Costume {
            pixels,
            ax: if case == 2 { 5000 } else { 2 },
        }));
        s.motion = (case != 3).then(motion);
        lights.subjects.push(s);
        let (x, y) = list.view.native_offset();
        list.occupied[(y + 58) * list.width + x + 79] = 0;
        list.light = Some(Box::new(lights));
        list.light_scene();
        assert_eq!(list.stats.costumes, usize::from(case == 0));
        // A fully masked local drawing cannot suppress the visible native
        // body's contour or leave the bright hardware disk on the floor.
        assert_eq!((list.stats.outlines, list.stats.shadows), (1, 1));
        if case == 0 {
            let replaced = list.current[2].patch.unwrap();
            assert_eq!(
                (replaced.x, replaced.y, replaced.w, replaced.h),
                (77, 57, 6, 4)
            );
            assert_eq!(list.pixels[replaced.at(list.width, 2, 1)], 0);
            assert_eq!(list.pixels[replaced.at(list.width, 3, 1)], 0xff663311);
            assert!(list.current[2].anchor == list.current[4].pose);
        } else {
            assert!(list.current[2].anchor.is_none());
            assert!(list.current[2].visible);
            let p = list.current[2].patch.unwrap();
            let at = p.at(list.width, 80 - p.x, 54 - p.y);
            assert_eq!(list.pixels[at], 0xff0099ff);
            assert_eq!(list.pixels[at + 1], LEADER);
        }
    }
}

#[test]
fn a_local_pose_tracks_the_foot_even_if_the_source_rectangle_changes() {
    let (mut list, mut lights) = scene();
    actors(&mut list);
    let mut s = subject();
    s.motion = Some(motion());
    let mut pixels = [0; 32];
    pixels[0..4].copy_from_slice(&0xff224466u32.to_le_bytes());
    lights.art = Some(Box::new(Costume { pixels, ax: 2 }));
    lights.subjects.push(s);
    list.light = Some(Box::new(lights));
    list.light_scene();
    list.commit_sprites();
    list.quads.clear();
    list.matched = true;
    let p = list.current[2].pose.as_mut().unwrap();
    p.x -= 2;
    p.w += 8;
    list.commit_sprites();
    assert_eq!(list.quads.len(), 2);
    for command in &list.quads {
        assert_eq!(command.position(0), command.position(65536));
    }
    assert_eq!(list.stats.moving, 0);
}

#[test]
fn targeting_piece_only_reserves_native_and_unwritten_coordinates() {
    let (mut list, mut lights) = scene();
    let mut f = Fragment {
        attributes: [0x2010, 0x8018, 0x0800],
        identity: 13,
        x: 24,
        y: 16,
    };
    let p = list.targeting_piece(f, &mut lights.cursor).unwrap();
    assert_eq!(p.pose.unwrap().priority, 2);
    assert!(!p.visible && !p.extra);
    for x in [-1, 225, 256] {
        f.x = x;
        f.attributes[1] = 0x8000 | (x as u16 & 511);
        assert!(list.targeting_piece(f, &mut lights.cursor).is_none());
    }
}
