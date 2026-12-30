use super::*;

// Two overlapping OBJ and an identical unmarked neighbor. All three are
// generated here. The higher-priority one wins all but three columns.
fn rig() -> (Video, [u8; 8192]) {
    let mut v = Video::new();
    let mut io = [0; 8192];
    io[..4].copy_from_slice(&0x0021_1810_u32.to_le_bytes());
    io[0x304] = 3;
    v.set_bank(1, 0x82);
    let mut put = |a, c: u16| {
        v.write8(true, a, c as u8);
        v.write8(true, a + 1, (c >> 8) as u8);
    };
    for i in 0..128 {
        put(0x0700_0000 + i * 8, 0x200);
    }
    for (n, x, attr) in [(0, 80, 0x0800), (1, 83, 0x0c01), (2, 99, 0x0c01)] {
        put(0x0700_0000 + n * 8, 80);
        put(0x0700_0002 + n * 8, x);
        put(0x0700_0004 + n * 8, attr);
    }
    put(0x0500_0202, 0x7c00);
    put(0x0500_0204, 0x03e0);
    for i in 0..16 {
        put(0x0640_0000 + i * 2, 0x1111);
        put(0x0640_0080 + i * 2, 0x2222);
    }
    // A transparent hole in the bottom right corner.
    put(0x0640_009e, 0x0222);
    (v, io)
}

fn arm(v: &mut Video, level: u8) {
    let mut strength = [0; 128];
    strength[1] = level;
    v.warnings.arm(
        strength,
        [Warning::default(); 20],
        &v.memory.oam,
        Some((Sight::corridor((0, 0)), (0, 0))),
    );
}

fn scan(v: &mut Video, io: &[u8]) {
    for y in 0..HEIGHT {
        v.render_line(y, io);
    }
    assert!(!v.end_visible());
}

#[test]
fn only_the_visible_body_can_change_and_the_next_scanout_starts_clean() {
    let (mut video, io) = rig();
    scan(&mut video, &io);
    let original = video.panels.clone();
    assert!(video.warnings.layer.is_none());
    for level in [255, 96, 0, 221] {
        arm(&mut video, level);
        scan(&mut video, &io);
        assert!(original == video.panels);
        let mut count = 0;
        for (i, &shown) in video.screens().1.iter().enumerate() {
            let raw = original[1][i];
            let (x, y) = (i % WIDTH, i / WIDTH);
            let body = (88..91).contains(&x) && (80..88).contains(&y) && (x, y) != (90, 87);
            if body {
                assert_eq!(raw, 0xff00_ff00);
                assert_eq!(shown, warm(raw, level, false));
                count += 1;
            } else {
                assert_eq!(shown, raw);
            }
        }
        assert_eq!(count, 23);
        assert!(!video.record && video.owners.is_none());
        scan(&mut video, &io);
        assert!(video.warnings.output().is_none());
    }
}

#[test]
fn decline_moved_slots_swaps_capture_and_partial_rasters() {
    for case in 0..6 {
        let (mut video, mut io) = rig();
        arm(&mut video, 255);
        for y in 0..HEIGHT {
            if y == 90 {
                match case {
                    0 => video.write8(true, 0x0700_000a, 90),
                    1 => io[0x305] |= 0x80,
                    2 => io[0x67] = 0x80,
                    3 => continue,
                    4 => io[0x6c] = 3,
                    _ => video.set_warnings(&[], &[], &[]),
                }
            }
            video.render_line(y, &io);
        }
        video.end_visible();
        assert!(video.warnings.output().is_none());
    }
}

#[test]
fn only_the_blended_black_veil_can_pass_a_dimmed_warning() {
    let (mut video, mut io) = rig();
    io[0] |= 8;
    io[1] |= 1;
    io[0x304] |= 4;
    for (x, alpha, color, behind, allowed) in [
        (20, 16, 0, 0x10, true),
        (20, 16, 0, 0, false),
        (20, 16, 1, 0x10, false),
        (20, 31, 0, 0x10, false),
        (88, 16, 0, 0x10, false),
    ] {
        let index = 80 * WIDTH + usize::from(x);
        video.write8(true, 0x0700_000a, x);
        io[0x352] = alpha;
        io[0x350] = color;
        io[0x51] = behind;
        arm(&mut video, 255);
        scan(&mut video, &io);
        let raw = video.panels[1][index];
        let expected = if allowed { warm(raw, 255, true) } else { raw };
        assert_eq!(video.screens().1[index], expected);
        if allowed {
            assert_ne!(raw, expected);
        }
    }
}

#[test]
fn a_hardware_capture_reads_the_original_color() {
    let (mut video, mut io) = rig();
    video.set_bank(0, 0x80);
    io[0x64..0x68].copy_from_slice(&0x8030_0000u32.to_le_bytes());
    arm(&mut video, 255);
    for y in 0..HEIGHT {
        video.render_line(y, &io);
    }
    assert!(video.end_visible());
    let px = 80 * WIDTH + 88;
    let at = 0x0680_0000 + 2 * px as u32;
    let lcd = u16::from_le_bytes([video.read8(true, at), video.read8(true, at + 1)]);
    assert_eq!(lcd, 0x83e0);
    assert_eq!(video.screens().1[px], 0xff00_ff00);
    assert!(video.warnings.output().is_none());
}

#[test]
fn a_missing_floor_or_an_empty_request_never_creates_a_layer() {
    let (mut video, io) = rig();
    let sign = Warning {
        id: 9,
        intensity: 255,
    };
    video.set_warnings(&[sign], &[], &io);
    video.set_warnings(&[Warning::default()], &[], &[]);
    video.set_warnings(&[], &[], &[]);
    assert!(video.warnings.layer.is_none());
    assert_eq!(warm(0xff00_0000, 0, true), 0xff00_0000);
    let bright = warm(0xff00_0000, 255, false);
    let dark = warm(0xff00_0000, 255, true);
    for n in [0, 8, 16] {
        assert!((dark >> n & 255) * 2 <= bright >> n & 255);
    }
}
