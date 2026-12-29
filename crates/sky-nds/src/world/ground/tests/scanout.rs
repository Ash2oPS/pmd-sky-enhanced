//! Exercise the real bus palette, object scanout and the independent viewport.
use super::*;
use crate::video::{
    Video,
    presentation::{DisplayList, Kind, ONE, Plane, Surface},
};

fn put(v: &mut Video, addr: u32, word: u16) {
    for (i, b) in word.to_le_bytes().into_iter().enumerate() {
        v.write8(true, addr + i as u32, b);
    }
}
fn scene() -> (Fixture, Video, [u8; 8192]) {
    let mut f = with_fragment();
    f.pan(117, 58);
    write32(&mut f.io, 0, 0x0021_1810);
    write32(&mut f.ram, PEOPLE + 0x15c, 206 * 256);
    write32(&mut f.ram, PEOPLE + 0x164, 222 * 256);
    write16(&mut f.ram, CTRL + 0x1c, 97);
    let mut io = [0; 8192];
    io[..32].copy_from_slice(&f.io);
    write16(&mut io, 0x304, 0x203);
    let mut v = Video::new();
    v.set_bank(0, 0x81);
    v.set_bank(1, 0x82);
    for a in 0..128 {
        put(&mut v, 0x0700_0000 + 8 * a, 512);
    }
    for at in (0xf000..0x10000).step_by(2) {
        put(&mut v, 0x0600_0000 + at as u32, f.vram(at));
    }
    for i in 1..=27 {
        for y in 0..8 {
            put(&mut v, 0x0601_8000 + i * 32 + y * 4, 0x1122);
            put(&mut v, 0x0601_8000 + i * 32 + y * 4 + 2, 0x2211);
        }
    }
    put(&mut v, 0x0500_0000 + 10 * 32 + 2, 31);
    put(&mut v, 0x0500_0000 + 10 * 32 + 4, 31 << 10);
    put(&mut v, 0x0500_0200 + 5 * 32 + 2, 31 << 5);
    for off in (0..256).step_by(2) {
        put(&mut v, 0x0640_0000 + 39 * 128 + off, 0x1111);
    }
    (f, v, io)
}
fn offer(f: &Fixture, v: &mut Video, slot: u32) {
    let fragment = f.probe().unwrap().fragments().next().unwrap();
    for (i, word) in fragment.attributes.into_iter().enumerate() {
        put(v, 0x0700_0000 + 8 * slot + 2 * i as u32, word);
    }
}
fn sample(
    list: &mut DisplayList,
    v: &mut Video,
    f: &Fixture,
    io: &[u8],
    step: u64,
    target: Surface,
) {
    list.prepare(v, &f.ram, io, step, target);
    for line in 0..192 {
        v.render_line(line, io);
    }
    list.finish(v);
}

#[test]
fn original_texels_stay_exact_and_motion_does_not_depend_on_oam_order() {
    let (mut f, mut v, io) = scene();
    let mut list = DisplayList::new();
    let target = Surface::new(1920, 1080).unwrap();
    let mut image = vec![0; target.pixel_count()];
    let mut previous = 0;
    for (step, slot) in [5, 93, 0, 42].into_iter().enumerate() {
        put(&mut v, 0x0700_0000 + 8 * previous, 512);
        write32(&mut f.ram, PEOPLE + 0x15c, (206 + step as u32) * 256);
        write32(&mut f.ram, PEOPLE + 0x164, (222 + step as u32) * 256);
        write16(&mut f.ram, CTRL + 0x1c, 97 + step as u16);
        offer(&f, &mut v, slot);
        previous = slot;
        sample(&mut list, &mut v, &f, &io, step as u64, target);
        assert_eq!(list.stats().kind, Kind::Ground);
        assert_eq!(list.stats().mismatches, 0);
        assert_eq!(list.stats().known_side, 33792);
        assert_eq!(list.stats().tagged, 32 * 16);
        let actor = list
            .quads()
            .iter()
            .find(|q| q.plane == Plane::Actor)
            .unwrap();
        let delta = actor.position(ONE).0 - actor.position(0).0;
        assert_eq!(delta, if step == 0 { 0 } else { 5 });
        if step != 0 {
            assert_eq!(actor.position(ONE / 2).0, actor.position(0).0 + 3);
        }
        assert!(list.draw(target, ONE, &mut image));
        let [left, top, _, _] = list.original_rect();
        for y in 0..192 {
            for x in 0..256 {
                let base = (top as usize + 5 * y) * 1920 + left as usize + x * 5;
                let pixel = v.screens().1[y * 256 + x];
                assert_eq!(image[base], pixel);
                assert_eq!(image[base + 4 + 1920 * 4], pixel);
            }
        }
        assert!(image[..40].contains(&0xffff_0000) && image[..40].contains(&0xff00_00ff));
    }
    list.discontinuity();
    sample(&mut list, &mut v, &f, &io, 4, target);
    assert_eq!(list.stats().aligned, 0);
}

#[test]
fn a_story_insert_never_replaces_a_second_image_or_a_title_panel() {
    let (mut f, mut v, mut io) = scene();
    let target = Surface::new(1920, 1080).unwrap();
    let mut list = DisplayList::new();
    list.observe_windows(true);
    write32(&mut io, 0, 0xc021_1f18);
    write32(&mut io, 0x1000, 0x40a1_0010);
    write16(&mut io, 0x304, 0x20f);
    write16(&mut f.ram, START + 0x1be, 344);
    write16(&mut f.ram, START + 0x1e0, 33 | (24 << 8));
    for (step, dark) in [true, false, true].into_iter().enumerate() {
        list.prepare(&mut v, &f.ram, &io, step as u64, target);
        for line in 0..192 {
            write16(
                &mut io,
                0x106c,
                if !dark && line == 191 { 0x4010 } else { 0x8010 },
            );
            v.render_line(line, &io);
        }
        list.finish(&mut v);
        assert_eq!(
            list.role(),
            if dark { Kind::Ground } else { Kind::Original }
        );
        assert!(list.quads().is_empty() && list.relief().is_none());
    }
    write16(&mut f.ram, START + 0x1be, 276);
    list.prepare(&mut v, &f.ram, &io, 3, target);
    list.finish(&mut v);
    assert_eq!(list.role(), Kind::Original);
}

#[test]
fn a_pan_may_lead_both_scroll_registers_by_one_tick_on_the_same_ground() {
    let (mut f, mut v, mut io) = scene();
    let target = Surface::new(1920, 1080).unwrap();
    let mut list = DisplayList::new();
    list.observe_relief(true);
    offer(&f, &mut v, 4);
    sample(&mut list, &mut v, &f, &io, 0, target);
    let start = list.relief().unwrap()[3];
    assert_eq!(start, 117);
    f.pan(116, 58);
    write32(&mut f.ram, START + 0x25c, 20);
    write16(&mut f.ram, CTRL + 0x1c, 98);
    sample(&mut list, &mut v, &f, &io, 1, target);
    assert_eq!(list.stats().kind, Kind::Ground);
    assert_eq!(list.stats().mismatches, 0);
    assert_eq!(list.stats().tagged, 32 * 16);
    assert_eq!(list.relief().unwrap()[3], start);
    write16(&mut io, 0x1c, 20);
    sample(&mut list, &mut v, &f, &io, 2, target);
    assert_eq!(list.relief().unwrap()[3], 116);
    assert_eq!(list.relief().unwrap()[5] as i32, -1);
    write16(&mut io, 0x1c, 19);
    sample(&mut list, &mut v, &f, &io, 3, target);
    assert!(list.quads().is_empty());
    write16(&mut io, 0x1c, 21);
    sample(&mut list, &mut v, &f, &io, 4, target);
    assert!(list.quads().is_empty());
}

#[test]
fn a_full_screen_ground_fade_reaches_the_extended_edges_only_while_active() {
    let (f, mut v, mut io) = scene();
    write32(&mut io, 0, 0x0021_1918);
    write16(&mut io, 0x304, 0x207);
    write16(&mut io, 0x50, 0x3e41);
    let mut list = DisplayList::new();
    let target = Surface::new(2520, 1080).unwrap();
    let mut image = vec![0; target.pixel_count()];
    for (step, alpha) in [31_u32, 16, 0].into_iter().enumerate() {
        write32(&mut io, 0x350, alpha << 16);
        sample(&mut list, &mut v, &f, &io, step as u64, target);
        assert_eq!(list.stats().kind, Kind::Ground);
        assert!(list.draw(target, ONE, &mut image));
        let expected = match alpha {
            31 => 0,
            16 => 115,
            _ => 255,
        };
        assert!(
            image
                .iter()
                .all(|p| (p & 255).max((p >> 16) & 255) <= expected)
        );
        assert!(
            image[..512]
                .iter()
                .any(|p| (p & 255).max((p >> 16) & 255) == expected)
        );
        let [x, y, _, _] = list.original_rect();
        assert_eq!(image[(y * 2520 + x) as usize], v.screens().1[0]);
    }
}

#[test]
fn never_swap_static_art_masked_cast_or_unmatched_video_modes() {
    let (mut f, mut v, mut io) = scene();
    let mut list = DisplayList::new();
    let target = Surface::new(1920, 1080).unwrap();
    sample(&mut list, &mut v, &f, &io, 0, target);
    assert_eq!(list.quads().len(), 2);
    assert_eq!(list.stats().tagged, 0);
    for (at, value) in [(0, 0x1890), (0, 0x3810), (0x304, 0x8203), (0x66, 0x8000)] {
        let old = half(&io, at);
        write16(&mut io, at, value);
        sample(&mut list, &mut v, &f, &io, 1, target);
        assert!(list.quads().is_empty());
        write16(&mut io, at, old);
    }
    write16(&mut f.ram, PEOPLE + 4, 0);
    sample(&mut list, &mut v, &f, &io, 2, target);
    assert_eq!(list.stats().kind, Kind::Original);
    assert!(list.quads().is_empty());
}
