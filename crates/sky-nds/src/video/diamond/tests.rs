use super::*;

// Vary the low row to distinguish labels without storing the cartridge's glyphs.
fn face() -> Font {
    let mut font = [0; 224 * 13];
    for (i, glyph) in font.as_chunks_mut::<13>().0.iter_mut().enumerate() {
        glyph[0] = 6;
        if i != 0 {
            glyph[2] = 31;
            glyph[9] = (i as u16 & 31) + 1;
        }
    }
    font
}

fn ready() -> Slot {
    Slot {
        name: [b'a'; 20],
        status: Status::Ready,
        pp: 12,
        max_pp: 20,
    }
}

fn at(slot: usize, x: usize, y: usize) -> usize {
    let (left, top) = POSITIONS[slot];
    (top + y) * WIDTH + left + x
}

#[test]
fn redraw_retires_the_hint_and_keeps_straight_alpha() {
    let mut pixels = vec![u32::MAX; WIDTH * HEIGHT];
    let mut display = Display::default();
    let font = face();
    assert!(paint(&mut pixels, &font, &display));
    let hint = 382 * WIDTH + 740;
    assert_eq!(pixels[hint], 0xff242aa6);
    assert_eq!(pixels[at(0, 130, 0)], 0);
    display.mode = Mode::Open;
    assert!(paint(&mut pixels, &font, &display));
    assert_eq!(pixels[hint], 0);
    assert_eq!(pixels[at(0, 130, 0)], 0xff30375b);
    assert_eq!(pixels[at(0, 200, 80)], 0xf1151a28);
    assert_eq!(pixels[at(0, 130, SLOT_HEIGHT + 1)], 0x5406091e);
    assert_eq!(pixels[at(0, 130, SLOT_HEIGHT + 6)], 0);
}

#[test]
fn feedback_follows_the_logical_button_on_each_layout() {
    let mut pixels = vec![0; WIDTH * HEIGHT];
    let font = face();
    for i in 0..4 {
        let display = Display {
            slots: [ready(); 4],
            mode: Mode::Selected(i),
        };
        for (draw, target) in [
            (paint as fn(&mut [u32], &Font, &Display) -> bool, i),
            (paint_xbox, i ^ 1),
            (paint_keyboard, i),
        ] {
            assert!(draw(&mut pixels, &font, &display));
            for j in 0..4 {
                let expected = if target == j { 0xff975813 } else { 0xff242aa6 };
                assert_eq!(pixels[at(j.into(), 100, 0)], expected);
            }
        }
    }
}

#[test]
fn refusals_low_pp_and_empty_slots_are_distinct() {
    let mut pixels = vec![0; WIDTH * HEIGHT];
    let font = face();
    let mut display = Display {
        slots: [
            Slot {
                status: Status::Exhausted,
                pp: 0,
                ..ready()
            },
            Slot { pp: 3, ..ready() },
            Slot { pp: 4, ..ready() },
            Slot::default(),
        ],
        mode: Mode::Open,
    };
    assert!(paint(&mut pixels, &font, &display));
    for (i, color) in [CORAL, SUN, ICE].into_iter().enumerate() {
        assert_eq!(pixels[at(i, 114, 83)], 0xff000000 | color);
    }
    assert_eq!(pixels[at(3, 114, 54)], 0xff000000 | MUTED);
    display.mode = Mode::Refused(0);
    assert!(paint(&mut pixels, &font, &display));
    assert_eq!(pixels[at(0, 114, 0)], 0xff822d2b);
    assert_eq!(pixels[at(0, 114, 80)], 0xff000000 | CORAL);
    assert_eq!(pixels[at(1, 114, 0)], 0xff242aa6);
    for status in [Status::Linked, Status::Sealed, Status::Unavailable] {
        display.slots[2].status = status;
        assert!(paint(&mut pixels, &font, &display));
        assert_eq!(pixels[at(2, 114, 0)], 0xff30375b);
        assert_eq!(pixels[at(2, 114, 84)], 0xff000000 | CORAL);
        assert_eq!(pixels[at(2, 266, 83)], 0xff000000 | MUTED);
    }
}

#[test]
fn widest_allowed_name_preserves_both_edges() {
    let mut pixels = vec![0; WIDTH * HEIGHT];
    let mut font = face();
    let g = &mut font[(255 - 32) * 13..];
    g[0] = 12;
    g[2] = 0xfff;
    let display = Display {
        slots: [Slot {
            name: [255; 20],
            pp: 255,
            max_pp: 255,
            ..ready()
        }; 4],
        mode: Mode::Open,
    };
    assert!(paint(&mut pixels, &font, &display));
    let ink = 0xff000000 | WHITE;
    for i in 0..4 {
        let start = at(i, 114, 26);
        assert_ne!(pixels[start - 1], ink);
        assert!(pixels[start..start + 240].iter().all(|&p| p == ink));
        assert_ne!(pixels[start + 240], ink);
    }
}

#[test]
fn capital_accent_is_presentation_only() {
    let mut font = face();
    font[(0xc9 - 32) * 13 + 1] = 1;
    let mut display = Display {
        slots: [ready(); 4],
        mode: Mode::Open,
    };
    display.slots[0].name.fill(0);
    display.slots[0].name[..6].copy_from_slice(b"Eclair");
    let mut pixels = vec![0; WIDTH * HEIGHT];
    assert!(paint(&mut pixels, &font, &display));
    assert_eq!(pixels[at(0, 114, 22)], 0xff000000 | WHITE);
    assert_eq!(display.slots[0].name[0], b'E');
}

#[test]
fn invalid_region_selection_name_and_glyph_are_not_published() {
    let mut pixels = vec![0; WIDTH * HEIGHT];
    let mut font = face();
    let mut display = Display {
        slots: [ready(); 4],
        mode: Mode::Open,
    };
    assert!(!paint(&mut pixels[1..], &font, &display));
    display.mode = Mode::Refused(4);
    assert!(!paint(&mut pixels, &font, &display));
    display.mode = Mode::Open;
    display.slots[3].name[0] = 31;
    assert!(!paint(&mut pixels, &font, &display));
    assert!(pixels.iter().all(|&p| p == 0));
    display.slots[3] = ready();
    let k = usize::from(b'a' - 32) * 13;
    font[k + 1] = 1 << font[k];
    assert!(!paint(&mut pixels, &font, &display));
    font[k] = u16::MAX;
    assert!(!paint(&mut pixels, &font, &display));
}
