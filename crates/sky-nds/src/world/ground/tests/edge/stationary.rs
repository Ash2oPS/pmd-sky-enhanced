//! The last submitted small shadow is distinct from the remaining medium
//! one. The latter witnesses a palette entry, never a substitute texture.
use super::*;

fn still_at(x: i32) -> Lab {
    let mut lab = Lab::placed(280, 60);
    let camera = (418 - x) as u32;
    lab.fixture.pan(camera, 58);
    let scroll = 16 + (camera & 7);
    write16(&mut lab.fixture.io, 0x1c, scroll as u16);
    let data = &mut lab.fixture.ram;
    write32(data, START + 0x25c, scroll);
    for (i, wx) in [camera + 76, camera + 112, 418].into_iter().enumerate() {
        let start = PEOPLE + i * ACTOR_BYTES;
        write32(data, start + 0x15c, (wx - 8) * 256);
        write32(data, start + 0x164, (wx + 8) * 256);
    }
    write16(data, CTRL + 0x70, 0);
    write16(data, NPC + 10, 1);
    write32(data, NPC + 0x180, 0xffff_0300);
    write32(data, C, 0x0231_8000);
    write16(data, C + 12, 0);
    write16(data, C + 6, 40);
    write16(data, C + 0x1c, x.min(319) as u16);
    write16(data, FRAGMENTS + 14, 0x81e8);
    write16(data, FRAGMENTS + 16, 0x88f8);
    write32(data, RUNS + 16, 252);
    lab.attrs[2] = [0x6038, 68, 0xbc1];
    if x <= 319 {
        lab.attrs[3] = [0x2038, (x - 4) as u16, 0xbc0];
        lab.sync(4);
    } else {
        lab.sync(3);
    }
    lab
}

const FOOT: u32 = 0x0640_0000 + 960 * 128;
fn video(lab: &Lab) -> Video {
    let mut v = lab.video();
    for i in 0..64 {
        v.write8(true, FOOT + i, 1);
    }
    v
}

#[test]
fn two_inked_submissions_are_required_before_a_stationary_right_crossing() {
    let mut list = DisplayList::new();
    for (i, x) in [320, 319, 320, 318, 319, 320, 321, 321, 320, 319]
        .into_iter()
        .enumerate()
    {
        let lab = still_at(x);
        let parts = lab.field(&mut list, &mut video(&lab), i as u64);
        if matches!(i, 0 | 2) {
            assert!(parts.is_empty());
        } else {
            assert_eq!(
                parts,
                [[x - 4, 56, 8, 8], [x - 8, 36, 16, 32]],
                "x={x} step={i}"
            );
        }
    }
}

#[test]
fn map_pinning_can_keep_real_pixels_on_screen_past_another_sixty_four_steps() {
    let mut list = DisplayList::new();
    for x in 318..=393 {
        let lab = still_at(x);
        let parts = lab.field(&mut list, &mut video(&lab), x as u64);
        assert_eq!(parts, [[x - 4, 56, 8, 8], [x - 8, 36, 16, 32]], "x={x}");
    }
}

#[test]
fn right_continuation_drops_on_changes_to_identity_motion_pixels_or_palette() {
    for case in 0..15 {
        let mut list = DisplayList::new();
        for (i, x) in [318, 319].into_iter().enumerate() {
            let lab = still_at(x);
            assert_eq!(lab.field(&mut list, &mut video(&lab), i as u64).len(), 2);
        }
        let mut lab = still_at(if case == 12 { 321 } else { 320 });
        let mut v = video(&lab);
        let data = &mut lab.fixture.ram;
        match case {
            0 => list.discontinuity(),
            1 => write16(data, NPC + 2, 880),
            2 => write16(data, NPC + 0x15a, 2),
            3 => write32(data, NPC + 0x15c, 410 * 256 + 1), // Still the same integer centre.
            4 => register(&mut v, 0x0500_0202, 31),
            5 => v.write8(true, FOOT + 32, 0),
            6 => v.write8(true, FOOT + 128 + 51, 2),
            7 => {
                // Both current sources agree, but this is no longer the observed pose.
                data[DATA + 7] = 0x33;
                v.write8(true, 0x0640_0000 + 256 + 4 + 7, 0x33);
            }
            8 => {
                data[COLORS + 8] = 31 * 8;
                register(&mut v, 0x0500_0200 + 82 * 2, 31);
            }
            9 => write16(data, C + 0x1c, 320),
            10 => write16(data, NPC + 0x12a, 0x380),
            11 => write16(data, NPC + 0x17c, 3),
            12 | 13 => {}
            14 => {
                lab.attrs[2] = [0x200, 0, 0];
                lab.sync(2);
            }
            _ => unreachable!(),
        }
        assert!(
            lab.field(&mut list, &mut v, if case == 13 { 3 } else { 2 })
                .is_empty(),
            "case {case}"
        );
        let next = still_at(321);
        assert!(
            next.field(&mut list, &mut video(&next), 3).is_empty(),
            "rearmed {case}"
        );
    }
}
