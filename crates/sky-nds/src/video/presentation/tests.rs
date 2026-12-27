use super::*;

fn target(w: i32, h: i32) -> Surface {
    Surface::new(w, h).unwrap()
}

#[test]
fn actual_aspects_expand_the_world_in_both_axes() {
    for (w, h, scale, cols, rows) in [
        (1920, 1080, 5, 384, 216),
        (3840, 2160, 10, 384, 216),
        (5120, 2160, 10, 512, 216),
        (3440, 1440, 7, 492, 206),
        (3840, 1080, 5, 768, 216),
        (7680, 2160, 10, 768, 216),
        (1920, 1200, 6, 320, 200),
        (1366, 768, 4, 342, 192),
        (1280, 720, 3, 427, 240),
    ] {
        let f = Frame::place((521, 322), (1320, 960), target(w, h)).unwrap();
        assert_eq!(f.scale, scale);
        assert_eq!(f.source_width() as i32, cols + 2 * MARGIN);
        assert_eq!(f.source_height() as i32, rows + 2 * MARGIN);
        let [x, y, a, b] = f.original();
        assert_eq!((a, b), (256 * scale, 192 * scale));
        assert!(x >= 0 && y >= 0 && x + a <= w && y + b <= h);
        assert!(x + 256 * scale / 2 - w / 2 <= scale);
    }
}

#[test]
fn never_clip_a_native_pixel_on_odd_sized_panels_or_near_an_edge() {
    for h in (192..4200).step_by(7) {
        for w in [h * 4 / 3 + 1, h * 16 / 9, h * 21 / 9, h * 32 / 9] {
            for origin in [
                (-116, -92),
                (0, 0),
                (1, 3),
                (90, 72),
                (176, 144),
                (238, 167),
            ] {
                let Some(f) = Frame::place(origin, (432, 336), target(w, h)) else {
                    continue;
                };
                let [x, y, ww, hh] = f.original();
                assert!(x >= 0 && y >= 0 && x + ww <= w && y + hh <= h, "{f:?}");
                let (u, v) = f.native_offset();
                assert!(u >= MARGIN as usize && v >= MARGIN as usize);
                assert!(u + 256 + MARGIN as usize <= f.source_width());
                assert!(v + 192 + MARGIN as usize <= f.source_height());
                assert!(f.source_width() <= MAX_SIDE && f.source_height() <= 408);
            }
        }
    }
}

#[test]
fn do_not_stretch_incompatible_aspects_or_allocate_using_untrusted_dimensions() {
    for (w, h) in [(0, 1), (-1, 720), (1366, 0), (i32::MAX, 1), (5120, 16385)] {
        assert!(Surface::new(w, h).is_none());
    }
    for (w, h) in [
        (1240, 1080),
        (1024, 768),
        (1080, 1920),
        (8192, 192),
        (192, 144),
        (256, 192),
    ] {
        assert!(Frame::place((0, 0), (432, 336), target(w, h)).is_none());
    }
    let finite = Frame::place((90, 0), (432, 336), target(5120, 2160)).unwrap();
    assert_eq!(finite.scale, 11);
    assert_eq!(finite.x, -17);
}

#[test]
fn refuse_a_camera_jump_and_any_change_of_scale_or_surface() {
    let a = Frame::place((110, 30), (800, 440), target(1920, 1080)).unwrap();
    assert!(a.compatible(&a));
    let mut b = a;
    b.camera.1 += 13;
    assert!(!a.compatible(&b));
    b = a;
    b.x -= 13;
    assert!(!a.compatible(&b));
    b = a;
    b.target = target(1919, 1080);
    assert!(!a.compatible(&b));
    b = a;
    b.scale = 7;
    assert!(!a.compatible(&b));
}

#[test]
fn interpolation_is_signed_integer_translation_in_both_directions() {
    for (from, to, mid) in [
        (-17, 4, -6),
        (4, -17, -6),
        (521, 526, 524),
        (0, 0, 0),
        (i32::MIN, i32::MAX, 0),
    ] {
        let q = Quad {
            plane: Plane::World,
            data: [0, 0, 8, 8, from, to, to, from, 40, 40],
        };
        assert_eq!(q.position(0), (from, to));
        assert_eq!(q.position(ONE / 2), (mid, mid));
        assert_eq!(q.position(ONE), (to, from));
        assert_eq!(q.position(u32::MAX), (to, from));
    }
}

#[test]
fn veil_operates_before_master_brightness_in_all_color_combinations() {
    for value in 0u16..=32767 {
        let result = stage::veil(value);
        for shift in [0, 5, 10] {
            assert_eq!((result >> shift) & 31, (((value >> shift) & 31) * 15) / 32);
        }
    }
}

#[test]
fn direct_draw_clips_all_four_sides_keeps_alpha_holes_and_does_not_accumulate_motion() {
    let target = target(8, 5);
    let mut list = DisplayList::new();
    list.width = 4;
    list.height = 3;
    list.view.target = target;
    let a = 0xff12_4367;
    let b = 0xff01_2345;
    let c = 0xffab_cd01;
    let d = 0xff01_efab;
    list.pixels[..12].copy_from_slice(&[a, b, c, d, b, c, d, a, 0, 0xffff_ffff, 0, 0]);
    list.quads.extend([
        Quad {
            plane: Plane::World,
            data: [0, 0, 4, 2, -2, -1, -1, 0, 12, 6],
        },
        Quad {
            plane: Plane::Actor,
            data: [0, 2, 2, 1, -1, 1, 3, 1, 4, 2],
        },
        Quad {
            plane: Plane::Interface,
            data: [1, 2, 1, 1, 7, 4, 7, 4, 2, 2],
        },
    ]);
    let mut out = [0; 40];
    assert!(!list.draw(target, ONE + 1, &mut out));
    assert!(!list.draw(target, 0, &mut out[..39]));
    assert!(list.draw(target, ONE / 2, &mut out));
    let mid = out;
    assert_eq!(mid[8 + 3], u32::MAX);
    assert!(list.draw(target, ONE, &mut out));
    assert_eq!(out[8 + 3], b);
    assert_eq!(out[8 + 5], u32::MAX);
    assert_eq!(out[39], u32::MAX);
    assert!(list.draw(target, ONE / 2, &mut out));
    assert_eq!(mid, out);
    assert!(list.draw(target, 0, &mut out));
    assert_ne!(mid, out);
    list.abort();
    assert!(list.atlas().0.is_empty());
    assert!(!list.draw(target, 0, &mut out));
}

#[test]
fn missing_owners_force_a_clean_return_to_both_panels() {
    let mut list = DisplayList::new();
    let mut video = Video::new();
    let target = target(1920, 1080);
    list.active = true;
    video.record = true;
    list.finish(&mut video);
    assert!(!video.record && !list.active);
    list.prepare(&mut video, &[], &[], 0, target);
    list.finish(&mut video);
    assert_eq!(list.stats().kind, Kind::Original);
    assert!(list.quads().is_empty());
}
