//! Synthetic windows and physical VRAM banks, with no guest image or fixture.
use super::*;
use crate::video::presentation::{DisplayList, Focus, Surface, TextStatus};
use sha2::{Digest, Sha256};

const TABLE: usize = 0x2a_921c;
const CONTEXT: usize = 0x20_0000;
const BG: u32 = 0x0600_0000;
const OBJ: u32 = 0x0640_0000;
const OAM: u32 = 0x0700_0000;
const PAL: u32 = 0x0500_0000;
const RED: u32 = 0xffff_0000;
const GREEN: u32 = 0xff00_ff00;
const BLUE: u32 = 0xff00_00ff;
const YELLOW: u32 = 0xffff_ff00;
const MAGENTA: u32 = 0xffff_00ff;

fn h(bytes: &mut [u8], at: usize, value: u16) {
    bytes[at..at + 2].copy_from_slice(&value.to_le_bytes());
}

fn w(bytes: &mut [u8], at: usize, value: u32) {
    bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

fn put(video: &mut Video, address: u32, value: u16) {
    let [a, b] = value.to_le_bytes();
    video.write8(true, address, a);
    video.write8(true, address + 1, b);
}

fn at(x: usize, y: usize) -> usize {
    y * WIDTH + x
}

struct Rig {
    video: Video,
    io: Vec<u8>,
    ram: Vec<u8>,
}

impl Rig {
    fn new() -> Self {
        let mut io = vec![0; 0x2000];
        w(&mut io, 0, 0xc021_1f18);
        w(&mut io, 8, 0x1b80_0001);
        w(&mut io, 12, 0x5e1b_5c12);
        w(&mut io, 0x50, 0x0808_3e41);
        h(&mut io, 0x304, 0x0207);
        let mut video = Video::new();
        video.set_bank(0, 0x81); // BG A
        video.set_bank(1, 0x82); // OBJ A
        video.set_bank(4, 0x80);
        put(&mut video, 0x0688_2002, 31); // BG1 extended palette index 1
        video.set_bank(4, 0x84);
        put(&mut video, PAL + 2, 0x7c00);
        put(&mut video, PAL + 4, 0x03e0);
        put(&mut video, PAL + 0x202, 0x03ff);
        put(&mut video, PAL + 0x204, 0x7c1f);
        for i in 0..128 {
            put(&mut video, OAM + 8 * i, 0x200);
        }
        for i in 0..32 {
            video.write8(true, BG + 0x10000 + i, 0x01); // BG2, blue even columns
            video.write8(true, BG + 0x18000 + i, 0x22); // BG3, solid green
            video.write8(true, OBJ + 128 + i, 0x01); // Yellow cursor with holes
            video.write8(true, OBJ + 256 + i, 0x22); // Solid magenta actor
        }
        let mut rig = Self {
            video,
            io,
            ram: vec![0; 0x40_0000],
        };
        rig.menu(0, [2, 2, 4, 4], false);
        rig
    }

    // Build the actual reader input, including a distinct context per list.
    // Only the first tile contains ink. No font or transcript is fabricated.
    fn menu(&mut self, id: usize, rect: [u8; 4], retained: bool) {
        let [x, y, width, height] = rect.map(u16::from);
        let tile = 32 + 16 * id as u16;
        let start = TABLE + id * 224;
        let ctx = CONTEXT + id * 0x400;
        let callback = if id == 0 { 0x0202_aef0 } else { 0x0202_b8bc };
        let s = &mut self.ram[start..start + 224];
        s[4..8].copy_from_slice(&rect);
        s[9] = 0xff;
        s[0xb4] = 3;
        s[0xb6] = 2;
        w(s, 0, callback);
        w(s, 0x0c, 0x0200_0000 + ctx as u32);
        w(s, 0x14, 0x0210_0000 + id as u32 * 0x10000);
        w(s, 0x18, BG + u32::from(tile) * 64);
        w(s, 0x1c, u32::from(width * height) * 64);
        h(s, 0x12, tile);
        h(s, 0x30, tile);
        h(s, 0x70, 2);
        h(s, 0xb0, 6);
        h(s, 0x9e, 21 - 2 * id as u16);
        h(s, 0x5e, 22 - 2 * id as u16);
        for (off, values) in [
            (0x34, [8 * x - 1, 8 * y - 2, 8 * width + 2, 8 * height + 6]),
            (
                0x74,
                [8 * x - 8, 8 * y - 8, 8 * width + 16, 8 * height + 16],
            ),
        ] {
            for (i, value) in values.into_iter().enumerate() {
                h(s, off + i * 2, value);
            }
        }
        w(s, 0xbc, if retained { 2 } else { 1 });
        w(s, 0xc4, u32::from(x) * 8);
        w(s, 0xc8, u32::from(y) * 8 + 15);
        w(&mut self.ram, ctx, callback);
        for (i, value) in [1, 14 << 8, 1, 2, 2, 0, 0, 2].into_iter().enumerate() {
            w(&mut self.ram, ctx + 0xb8 + 4 * i, value);
        }
        for row in 0..height {
            for col in 0..width {
                let cell = u32::from((y + row) * 32 + x + col);
                put(
                    &mut self.video,
                    BG + 0xd800 + 2 * cell,
                    tile + row * width + col,
                );
            }
        }
        for i in 0..64 {
            let ink = u8::from((i + i / 8) % 2 == 0);
            self.video.write8(true, BG + u32::from(tile) * 64 + i, ink);
        }
    }

    fn sprite(&mut self, index: u32, x: u16, tile: u16, priority: u16, semi: bool) {
        let slot = OAM + 8 * index;
        put(&mut self.video, slot, 32 | (u16::from(semi) << 10));
        put(&mut self.video, slot + 2, x);
        put(&mut self.video, slot + 4, tile | (priority << 10));
    }

    fn gx_dots(&mut self, positions: &[(usize, usize)]) {
        h(&mut self.io, 0x60, 1 << 14);
        self.video.set_bank(2, 0x80);
        for &(x, y) in positions {
            put(&mut self.video, 0x0684_0000 + 2 * at(x, y) as u32, 0x83ff);
        }
        self.video.set_bank(2, 0x93); // GX rear bitmap in texture slot 2
    }

    fn prepare(&mut self, out: &mut DisplayList) {
        out.prepare(
            &mut self.video,
            &self.ram,
            &self.io,
            0,
            Surface::new(256, 192).unwrap(),
        );
        assert!(out.native_layers().is_none());
    }

    fn scan(&mut self) {
        for line in 0..HEIGHT {
            self.video.render_line(line, &self.io);
        }
    }

    fn step(&mut self, out: &mut DisplayList) {
        self.prepare(out);
        self.scan();
        out.finish(&mut self.video);
        assert!(!self.video.record);
    }

    fn fingerprint(&self) -> [u8; 32] {
        let mut digest = Sha256::new().chain_update(&self.ram).chain_update(&self.io);
        for (base, len) in [(BG, 0x20000), (OBJ, 0x20000), (PAL, 2048), (OAM, 2048)] {
            for start in (0..len).step_by(1024) {
                let bytes: [u8; 1024] =
                    std::array::from_fn(|i| self.video.read8(true, base + start + i as u32));
                digest.update(bytes);
            }
        }
        for start in (0..0x8000).step_by(1024) {
            let bytes: [u8; 1024] = std::array::from_fn(|i| {
                self.video
                    .memory
                    .byte(crate::video::memory::BG_EXT[0], start + i)
            });
            digest.update(bytes);
        }
        digest.finalize().into()
    }

    fn check_split<'a>(&self, out: &'a DisplayList) -> (&'a [u32], &'a [u32]) {
        let (under, cover) = out.native_layers().expect("expected complete split");
        assert_eq!((under.len(), cover.len()), (AREA, AREA));
        for (i, &visible) in self.video.screens().1.iter().enumerate() {
            assert_eq!(under[i] >> 24, 255);
            assert!(cover[i] == 0 || cover[i] >> 24 == 255);
            assert_eq!(
                if cover[i] == 0 { under[i] } else { cover[i] },
                visible,
                "pixel {i}"
            );
        }
        (under, cover)
    }
}

fn observing() -> DisplayList {
    let mut list = DisplayList::new();
    list.observe_windows(true);
    list
}

#[test]
fn ground_reuses_the_native_rectangle_without_losing_object_priority_or_alpha() {
    let mut r = Rig::new();
    assert!(Layers::eligible(&r.io));
    r.sprite(0, 32, 1, 0, false); // UI sprite ahead of an actor
    r.sprite(3, 32, 2, 2, false);
    r.sprite(5, 64, 2, 3, false); // Hidden behind the near plane only
    r.sprite(6, 96, 2, 2, true);
    r.sprite(7, 128, 2, 3, true);
    r.sprite(127, 252, 2, 2, false);
    // Bitmap object with independent per-object alpha.
    put(&mut r.video, OAM + 64, 32 | (3 << 10));
    put(&mut r.video, OAM + 66, 160);
    put(&mut r.video, OAM + 68, 3 | (2 << 10) | (4 << 12));
    put(&mut r.video, OBJ + 48, 0x801f);
    let mut reference = Layers::new();
    let mut fast = Layers::new();
    const STRIDE: usize = 512;
    let mut colors = vec![0; STRIDE * HEIGHT];
    let mut priorities = vec![0; STRIDE * HEIGHT];
    for (near, back) in [(true, true), (true, false), (false, true), (false, false)] {
        for i in 0..32 {
            r.video.write8(true, BG + 0x10000 + i, u8::from(near));
            r.video
                .write8(true, BG + 0x18000 + i, if back { 0x22 } else { 0 });
        }
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let i = y * STRIDE + x;
                (colors[i], priorities[i]) = if near && x % 2 == 0 {
                    (BLUE, 2)
                } else if back {
                    (GREEN, 3)
                } else {
                    (0xff00_0000, 4)
                };
            }
        }
        reference.capture(&r.video, &r.io, HEIGHT);
        fast.prepare_ground(&r.video, &r.io, near, &colors, &priorities, STRIDE);
        assert_eq!(fast.sources[at(32, 32)], 131);
        assert_eq!(fast.sources[at(160, 32)], 136);
        assert_eq!(fast.sources[at(255, 32)], 255);
        assert!(fast.sources == reference.sources);
        assert!(fast.pixels == reference.pixels);
        assert!(fast.pair().is_none());
    }
}

#[test]
fn ground_keeps_prepared_menus_and_falls_back_on_unverified_front_or_registers() {
    let mut r = Rig::new();
    let mut reference = Layers::new();
    let mut layers = Layers::new();
    for case in 0..4 {
        match case {
            0 => {} // A non-transparent tile zero in an otherwise empty map.
            1 => {
                for i in 0..32 {
                    r.video.write8(true, BG + 0x10000 + i, 0);
                }
                put(&mut r.video, BG + 0xeffe, 1);
            }
            2 => h(&mut r.io, 0x50, 0),
            _ => {
                h(&mut r.io, 0x50, 0x3e41);
                h(&mut r.io, 0x6c, 0x4008);
            }
        }
        reference.capture(&r.video, &r.io, HEIGHT);
        layers.sources.fill(0);
        layers.prepare_ground(&r.video, &r.io, case >= 2, &[], &[], 0);
        assert!(layers.sources == reference.sources);
        assert!(layers.pixels == reference.pixels);
    }
    layers.pending = true;
    layers.pixels.fill(0x1234_5678);
    layers.sources.fill(17);
    layers.prepare_ground(&r.video, &r.io, true, &[], &[], 0);
    assert!(layers.pixels.iter().all(|&p| p == 0x1234_5678));
    assert!(layers.sources.iter().all(|&p| p == 17));
}

#[test]
fn retained_and_active_lists_leave_every_hole_and_guest_byte_intact() {
    let scene = || {
        let mut r = Rig::new();
        r.menu(0, [2, 2, 4, 4], true);
        r.menu(1, [8, 2, 4, 4], false);
        r
    };
    let mut native = scene();
    native.scan();
    let mut r = scene();
    let before = r.fingerprint();
    let mut list = observing();
    r.step(&mut list);
    assert!(r.fingerprint() == before);
    assert!(r.video.screens() == native.video.screens());
    assert!(list.quads().is_empty()); // Independent of map expansion
    let windows = list.transcript().windows();
    assert_eq!(windows.len(), 2);
    for (record, focus) in windows.iter().zip([Focus::Parent, Focus::Active]) {
        assert_eq!(record.focus, Some(focus));
        assert_eq!(record.menu.unwrap().selected, 1);
        assert_eq!(record.status, TextStatus::Rejected);
    }
    let (under, cover) = r.check_split(&list);
    for i in 0..AREA {
        let (x, y) = (i % WIDTH, i / WIDTH);
        let ink = (16..24).contains(&y)
            && ((16..24).contains(&x) || (64..72).contains(&x))
            && (x + y) % 2 == 0;
        assert_eq!(under[i], if x % 2 == 0 { BLUE } else { GREEN });
        assert_eq!(cover[i], if ink { RED } else { 0 });
    }
}

#[test]
fn black_and_identically_colored_ink_remain_opaque() {
    let mut r = Rig::new();
    let mut list = observing();
    for (color, expected) in [(0, 0xff00_0000), (0x7c00, BLUE)] {
        r.video.set_bank(4, 0x80);
        put(&mut r.video, 0x0688_2002, color);
        r.video.set_bank(4, 0x84);
        r.step(&mut list);
        let (under, cover) = r.check_split(&list);
        assert_eq!((under[at(16, 16)], cover[at(16, 16)]), (BLUE, expected));
        assert_eq!((under[at(17, 16)], cover[at(17, 16)]), (GREEN, 0));
    }
}

#[test]
fn removing_cursor_before_object_arbitration_restores_the_hidden_actor() {
    let mut r = Rig::new();
    let mut list = observing();
    r.sprite(0, 32, 2, 2, false);
    r.sprite(5, 120, 2, 2, false); // World object outside any window
    for (priority, semi, expected) in [
        (0, false, YELLOW),
        (1, false, YELLOW),
        (1, true, 0xff7b_7b7b),
        (2, false, 0),
        (3, false, 0),
    ] {
        r.sprite(127, 32, 1, priority, semi);
        r.step(&mut list);
        let (under, cover) = r.check_split(&list);
        let owners = r.video.owners.as_deref().unwrap();
        for y in 32..40 {
            for x in 32..40 {
                let i = at(x, y);
                let cursor = x % 2 == 0 && priority < 2;
                assert_eq!(owners[i], if cursor { 255 } else { 128 });
                assert_eq!(list.layers.owners()[i], 128);
                assert_eq!(under[i], MAGENTA);
                assert_eq!(cover[i], if cursor { expected } else { 0 });
                assert_eq!((under[i + 88], cover[i + 88]), (MAGENTA, 0));
            }
        }
    }
}

#[test]
fn gx_may_touch_frame_edges_but_one_pixel_outside_rejects_both_planes() {
    let mut r = Rig::new();
    let mut list = observing();
    r.gx_dots(&[(8, 8), (55, 55), (16, 16)]);
    r.step(&mut list);
    let (_, cover) = r.check_split(&list);
    assert_eq!(cover[at(8, 8)], YELLOW);
    assert_eq!(cover[at(55, 55)], YELLOW);
    assert_eq!(cover[at(16, 16)], RED); // BG1 wins over GX
    for point in [(7, 8), (56, 8), (8, 7), (8, 56)] {
        let mut r = Rig::new();
        r.gx_dots(&[point]);
        r.step(&mut list);
        assert!(list.native_layers().is_none());
        assert_eq!(r.video.screens().1[at(point.0, point.1)], YELLOW);
    }
}

#[test]
fn incomplete_lists_stale_tiles_and_absent_selections_never_authorize_a_split() {
    let mut list = observing();
    for (offset, value, complete) in [
        (0xb6, 0, true),   // Destroyed list
        (0xb6, 1, false),  // Transition
        (0xbc, 2, false),  // Retained without an active list
        (0xc8, 30, false), // Anchor inconsistent with selection
    ] {
        let mut r = Rig::new();
        r.ram[TABLE + offset] = value;
        r.step(&mut list);
        assert_eq!(list.transcript().complete(0), complete);
        assert!(list.native_layers().is_none());
    }
    let mut r = Rig::new();
    r.ram[CONTEXT..CONTEXT + 0xd8].fill(0);
    r.step(&mut list);
    assert!(list.transcript().complete(0));
    assert!(list.transcript().windows()[0].menu.is_none());
    assert!(list.native_layers().is_none());
    put(&mut r.video, BG + 0xd800 + 2 * (32 * 2 + 2), 0);
    r.step(&mut list);
    assert!(!list.transcript().complete(0));
    assert!(list.native_layers().is_none());
}

#[test]
fn profile_rejections_invalidate_previous_and_pending_output() {
    let mut r = Rig::new();
    let mut list = observing();
    r.step(&mut list);
    r.check_split(&list);
    let buffers = (list.layers.pixels.as_ptr(), list.layers.sources.as_ptr());
    let owner_buffer = r.video.owners.as_ref().unwrap().as_ptr();
    for (offset, mask) in [
        (0, 1),
        (8, 1),
        (10, 1),
        (12, 1),
        (14, 1),
        (0x50, 1),
        (0x52, 1),
        (0x67, 0x80),
        (0x6c, 1),
        (0x304, 1),
        (0x304, 2),
        (0x304, 4),
        (0x305, 0x80),
    ] {
        let mut io = r.io.clone();
        io[offset] ^= mask;
        // Keep the accepted transcript fixed to exercise the register guard itself.
        assert!(!list.layers.prepare(&r.video, &io, &list.transcript));
        list.layers.finish(&r.video);
        assert!(list.native_layers().is_none());
    }
    assert!(
        !list
            .layers
            .prepare(&r.video, &r.io[..0x305], &list.transcript)
    );
    r.prepare(&mut list);
    assert!(r.video.record);
    list.cancel(&mut r.video);
    list.finish(&mut r.video);
    assert!(list.native_layers().is_none());
    assert!(list.transcript().windows().is_empty());
    r.step(&mut list);
    r.check_split(&list);
    assert_eq!(
        (list.layers.pixels.as_ptr(), list.layers.sources.as_ptr()),
        buffers
    );
    assert_eq!(r.video.owners.as_ref().unwrap().as_ptr(), owner_buffer);
    list.observe_windows(false);
    assert!(list.native_layers().is_none());
    r.step(&mut list);
    assert!(list.native_layers().is_none());
    assert!(list.transcript().windows().is_empty());
}

#[test]
fn missing_tags_and_last_pixel_disagreement_leave_no_partial_pair() {
    let mut r = Rig::new();
    let mut list = observing();
    for fault in 0..5 {
        r.prepare(&mut list);
        r.scan();
        let ink = at(16, 16);
        match fault {
            0 => r.video.owners = None,
            1 => r.video.owners.as_mut().unwrap()[ink] = 0,
            2 => list.layers.sources[ink] = 0,
            3 => r.video.panels[1][AREA - 1] ^= 1,
            _ => r.video.owners.as_mut().unwrap()[AREA - 1] = 0,
        }
        let last = r.video.screens().1[AREA - 1];
        list.finish(&mut r.video);
        assert!(list.native_layers().is_none(), "fault {fault}");
        assert_eq!(r.video.screens().1[AREA - 1], last);
        r.step(&mut list);
        r.check_split(&list);
    }
}

#[test]
fn identical_color_does_not_hide_a_last_pixel_owner_change() {
    let mut r = Rig::new();
    let mut list = observing();
    put(&mut r.video, PAL + 0x204, 0x03e0);
    r.step(&mut list);
    r.check_split(&list);
    let prior = r.video.screens().1.to_vec();
    r.prepare(&mut list);
    r.sprite(0, 255, 2, 2, false);
    put(&mut r.video, OAM, 191); // Only the last pixel is on screen.
    r.scan();
    assert!(r.video.screens().1 == prior);
    assert_eq!(list.layers.owners()[AREA - 1], 8);
    assert_eq!(r.video.owners.as_ref().unwrap()[AREA - 1], 128);
    list.finish(&mut r.video);
    assert!(list.native_layers().is_none());
}

#[test]
fn the_mask_requires_at_least_one_pixel_of_each_plane() {
    let mut r = Rig::new();
    let mut list = observing();
    for i in 0..64 {
        r.video.write8(true, BG + 32 * 64 + i, 0);
    }
    r.prepare(&mut list);
    assert!(r.video.record);
    r.scan();
    list.finish(&mut r.video);
    assert!(list.native_layers().is_none());
    r.menu(0, [1, 1, 30, 22], false);
    w(&mut r.io, 0x350, 0x001f_03ff); // Opaque GX clear over the full frame
    r.prepare(&mut list);
    assert!(r.video.record);
    assert_eq!(list.transcript().windows()[0].frame, [0, 0, 256, 192]);
    r.scan();
    list.finish(&mut r.video);
    assert!(list.native_layers().is_none());
}

#[test]
fn a_fully_hidden_change_cannot_be_inferred_from_exact_recomposition() {
    let mut r = Rig::new();
    let mut list = observing();
    r.sprite(0, 32, 2, 2, false);
    r.sprite(127, 32, 1, 1, false);
    r.prepare(&mut list);
    // The actor loses one opaque dot under an opaque cursor after sampling.
    r.video.write8(true, OBJ + 256, 0x20);
    r.scan();
    list.finish(&mut r.video);
    let (under, cover) = r.check_split(&list);
    let i = at(32, 32);
    assert_eq!((under[i], cover[i]), (MAGENTA, YELLOW));
    // A second native scan without the cursor exposes the more recent tile.
    put(&mut r.video, OAM + 127 * 8, 0x200);
    r.scan();
    assert_eq!(r.video.screens().1[i], BLUE);
}

#[test]
fn the_hud_mask_recovers_objects_beneath_the_readout_without_absorbing_the_menu() {
    let mut r = Rig::new();
    r.sprite(5, 80, 2, 2, false);
    put(&mut r.video, OAM + 40, 0);
    let mut dots: Vec<_> = (0..8).map(|y| (8 + y, y)).collect();
    dots.extend([(81, 1), (150, 2)]);
    r.gx_dots(&dots);
    let mut out = observing();
    r.prepare(&mut out);
    out.layers.prepare_hud(&r.video, &r.io);
    r.scan();
    out.finish(&mut r.video);
    assert!(out.layers.hud());
    let (scene, windows) = out.native_layers().unwrap();
    assert_eq!(out.layers.underneath(at(81, 1)), (133, MAGENTA));
    assert_ne!(r.video.screens().1[at(81, 1)], scene[at(81, 1)]);
    assert!(windows[..8 * WIDTH].iter().all(|&p| p == 0));
    assert!(windows[8 * WIDTH..].iter().any(|&p| p != 0));
    out.layers.clear();
    assert!(!out.layers.hud());
}

#[test]
fn a_gx_spill_or_late_change_disables_the_hud_split() {
    let mut layers = Layers::new();
    let mut screen = vec![GREEN; AREA];
    let mut tags = vec![8; AREA];
    layers.pixels[..AREA].fill(GREEN);
    layers.sources.fill(8);
    for y in 0..8 {
        for x in [9, 81, 151] {
            tags[at(x, y)] = 1;
        }
    }
    // Even an equal-colored foreground still owns its pixel.
    let solid = |_, _| (0x03e0, 31);
    assert!(layers.validate_hud(&screen, &tags, solid).is_some());
    for (x, y) in [(7, 1), (19, 8), (255, 9)] {
        tags[at(x, y)] = 1;
        assert!(layers.validate_hud(&screen, &tags, solid).is_none());
        tags[at(x, y)] = 8;
    }
    screen[at(40, 2)] = BLUE;
    assert!(layers.validate_hud(&screen, &tags, solid).is_none());
}

// Opaque quads in front of a translucent plane. The second scan omits
// the quads so even the background under a fully hidden pixel is known.
fn mock_strip(r: &mut Rig, edge: i32, with_ink: bool) {
    use crate::video::gx::{Polygon, Vertex};
    let rect = |left, right, bottom, color, alpha: u32, z| {
        let vertex = |x, y| Vertex {
            x: x * 16,
            y: y * 16,
            z,
            w: 4096,
            color,
            ..Default::default()
        };
        Polygon {
            count: 4,
            vertices: [
                vertex(left, 0),
                vertex(right, 0),
                vertex(right, bottom),
                vertex(left, bottom),
            ],
            attr: (alpha << 16) | 0xc0,
            ..Default::default()
        }
    };
    h(&mut r.io, 0x60, 8);
    h(&mut r.io, 0x354, 0x7fff);
    let mut list = Vec::new();
    if edge < 256 {
        list.push(rect(edge, 256, 10, 0, 16, 512));
    }
    if with_ink {
        list.push(rect(9, 13, 8, 0, 31, 64));
        list.push(rect(93, 100, 8, 0x7fff, 31, 64));
        list.push(rect(144, 181, 8, 0x03ff, 31, 64));
    }
    r.video.raster.latch(&list);
    r.video.record = true;
    r.video.owners = Some(vec![0; AREA].into_boxed_slice());
    r.scan();
}

#[test]
fn a_shared_gx_plane_moves_only_the_opaque_readout_and_restores_the_original_shade() {
    let mut r = Rig::new();
    // Hide some of the first guard row with the higher-priority BG1 map.
    put(&mut r.video, BG + 0xd800 + 2 * (32 + 1), 32);
    r.sprite(5, 96, 2, 2, false);
    put(&mut r.video, OAM + 40, 0);
    let mut layers = Layers::new();
    for edge in [0, 210, 256] {
        layers.clear();
        layers.prepare_hud(&r.video, &r.io);
        mock_strip(&mut r, edge, true);
        let shown = r.video.screens().1.to_vec();
        let owners = r.video.owners.clone().unwrap();
        assert_eq!(owners[at(8, 8)], 2);
        layers.finish(&r.video);
        assert!(layers.hud());
        assert_eq!(r.video.screens().1, shown);
        assert_eq!(r.video.owners.as_deref(), Some(owners.as_ref()));
        mock_strip(&mut r, edge, false);
        let reference = r.video.screens().1;
        let tags = r.video.owners.as_deref().unwrap();
        for i in 0..AREA {
            let ink = i < HUD && matches!(i % WIDTH, 9..=12 | 93..=99 | 144..=180);
            assert_eq!(layers.hud_pixel(i, owners[i]), ink);
            assert!(!layers.hud_pixel(i, 2));
            let restored = if ink {
                layers.underneath(i)
            } else {
                (owners[i], shown[i])
            };
            assert_eq!(restored, (tags[i], reference[i]), "edge {edge}, pixel {i}");
        }
    }
    layers.clear();
    assert!(!layers.hud_pixel(at(9, 0), 1));
    h(&mut r.io, 0x10, 1);
    layers.prepare_hud(&r.video, &r.io);
    assert!(!layers.hud_pending);
}

#[test]
fn ambiguous_shading_and_invalid_gx_samples_preserve_the_native_strip() {
    let mut r = Rig::new();
    let mut layers = Layers::new();
    for edge in [0, 210] {
        layers.clear();
        layers.prepare_hud(&r.video, &r.io);
        mock_strip(&mut r, edge, true);
        let tags = r.video.owners.as_deref().unwrap();
        let mut screen = r.video.screens().1.to_vec();
        let gx = |x, y| r.video.raster.pixel(x, y);
        assert!(layers.validate_hud(&screen, tags, gx).is_some());
        for (x, y, bad) in [
            (255, 0, (0, 15)),      // Other alpha, even on black.
            (255, 1, (0x8001, 16)), // Tinted veil.
            (94, 2, (0x7fff, 30)),  // Translucent glyph.
            (94, 3, (0x7ffe, 31)),  // Opaque color disagrees with scanout.
            (251, 8, (0, 0)),       // Hole in the dark guard row.
            (251, 9, (0x7fff, 31)), // Other GX geometry.
        ] {
            let edited = |u, v| if (x, y) == (u, v) { bad } else { gx(u, v) };
            assert!(layers.validate_hud(&screen, tags, edited).is_none());
        }
        screen[at(240, 2)] ^= 1;
        assert!(layers.validate_hud(&screen, tags, gx).is_none());
        let i = at(160, 4);
        screen[at(240, 2)] ^= 1;
        screen[i] = dimmed(layers.pixels[i]);
        let hole = |x, y| if at(x, y) == i { (0, 16) } else { gx(x, y) };
        assert!(layers.validate_hud(&screen, tags, hole).is_none());
    }
    // An edge touching or crossing the gauge is not evidence that the
    // entire strip behind the opaque bar is unshaded.
    for edge in [181, 153, 94, 9] {
        layers.clear();
        layers.prepare_hud(&r.video, &r.io);
        mock_strip(&mut r, edge, true);
        layers.finish(&r.video);
        assert!(!layers.hud());
    }
}

#[test]
fn the_window_carries_only_verified_unmixed_gx_color() {
    for alpha in 1..31u8 {
        for background in [0, 0x7fff, 0x1629, 0x512d, 0x03e0] {
            let foreground = 0x1671;
            let solid = compositor::output(foreground, 0);
            let scene = compositor::output(background, 0);
            let shown = compositor::output(
                crate::video::geometry::mix(foreground, background, alpha),
                0,
            );
            let projected = unmixed(foreground, alpha, scene, shown).unwrap();
            assert_eq!(projected & 0xffffff, solid & 0xffffff);
            assert!((1..255).contains(&(projected >> 24)));
            assert!(unmixed(foreground, alpha, scene, shown ^ 1).is_none());
        }
    }
}

#[path = "tests/rising.rs"]
mod rising;
