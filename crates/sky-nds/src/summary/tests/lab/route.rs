//! A normal save made after returning from an interrupted mission. Exercise
//! only regular inputs and compare the next native boot with the new summary.

use super::*;
use sky_saves::{ChecksumProfile, ChecksumReport, RegionChecksum, SaveImage};

fn advance(machine: &mut Machine, frames: usize, keys: u16, touch: Option<(u8, u8)>) {
    for _ in 0..frames {
        machine.frame(keys, touch, false).unwrap();
    }
}

fn pulse(machine: &mut Machine, keys: u16, frames: usize, rest: usize) {
    advance(machine, frames, keys, None);
    advance(machine, rest, 0, None);
}

fn open_rest(machine: &mut Machine) {
    pulse(machine, 1024, 5, 45);
    advance(machine, 5, 0, Some((45, 91)));
    advance(machine, 40, 0, None);
}

fn verify(machine: &Machine, state: Interruption) -> Summary {
    let image = SaveImage::parse(machine.save()).unwrap();
    let profile = ChecksumProfile::EuropeanBaseRev0 {
        context_sha256: storage::context(machine.fingerprint()),
    };
    assert_eq!(
        image.compare_checksums(profile),
        ChecksumReport::Compared {
            first: RegionChecksum::Matches,
            second: RegionChecksum::Matches,
            quicksave: RegionChecksum::Matches,
        }
    );
    assert!(machine.save_idle());
    assert!(image.raw()[..0xb65c] == image.raw()[0xc800..0x17e5c]);
    let result = read(image.raw());
    assert_eq!(result.interruption, state);
    assert_eq!(can_copy(image.raw()), state == Interruption::Normal);
    result
}

#[test]
#[ignore = "read-only first guild save, second mission inputs and local EU image"]
fn private_normal_after_consumption_does_not_resurrect_the_dungeon() {
    let image = input("SKY_MENU_IMAGE");
    let hash = env::var("SKY_MENU_SHA").unwrap();
    let mut first = Machine::new(Cartridge::open(&image, &hash).unwrap());
    let origin = fixture("SKY_SUMMARY_FIRST", first.fingerprint(), "normal1", 1);
    assert!(first.load_save(&origin));
    for key in buttons(&input("SKY_SUMMARY_MISSION"), 14948) {
        first.frame(key, None, false).unwrap();
    }
    let floor = first.peek::<true>(0x0235_4138, 4).unwrap();
    assert_eq!(first.peek::<true>(0x0235_413c, 4), Some(floor));
    let place = first.peek::<true>(floor + 0x748, 2).unwrap() as u16;
    assert_eq!(place.to_le_bytes(), [3, 1]);

    // Let the game create the interruption, including its control page.
    advance(&mut first, 49, 0, None);
    open_rest(&mut first);
    advance(&mut first, 5, 0, None);
    pulse(&mut first, 1, 4, 152);
    pulse(&mut first, 64, 5, 22);
    pulse(&mut first, 1, 5, 703);
    let active = verify(&first, Interruption::Active);
    assert_eq!(active.rest, Some(Rest::Guild));
    assert_eq!(half(first.save(), PAGE + 0x2c), place);
    let quick = first.save().to_vec();
    let mut resumed = Machine::new(first.into_cartridge());
    assert!(resumed.load_save(&quick));
    let press = buttons(&input("SKY_NATIVE_INPUTS"), 891);
    for (i, &key) in press.iter().enumerate() {
        resumed.frame(key, None, i == 710).unwrap();
        if i == 710 {
            let label = super::place(&resumed, active.location_message.unwrap()).unwrap();
            drawn(&resumed, &label, 96, 44, 0xffff_c663);
            assert!(resumed.save() == quick);
        }
    }
    advance(&mut resumed, 2651 - 891, 0, None);
    assert_eq!(verify(&resumed, Interruption::Consumed).rest, None);

    // Give up the mission. Return to the bed and save normally.
    open_rest(&mut resumed);
    pulse(&mut resumed, 128, 5, 28);
    pulse(&mut resumed, 1, 5, 155);
    pulse(&mut resumed, 64, 5, 22);
    pulse(&mut resumed, 1, 5, 500);
    for _ in 0..163 {
        pulse(&mut resumed, 1, 4, 20)
    }
    pulse(&mut resumed, 128, 20, 38);
    pulse(&mut resumed, 64, 38, 70);
    advance(&mut resumed, 4, 0, Some((124, 80)));
    advance(&mut resumed, 330, 0, None);
    let normal = verify(&resumed, Interruption::Normal);
    assert_eq!(normal.rest, Some(Rest::Guild));
    let saved = resumed.save().to_vec();
    assert!(saved[0x19000..0x1e800] == quick[0x19000..0x1e800]);
    assert_eq!(half(&saved, PAGE + 0x2c), place);
    assert_ne!(normal.location_message, active.location_message);
    let mut next = Machine::new(resumed.into_cartridge());
    assert!(next.load_save(&saved));
    for (i, &key) in press.iter().enumerate() {
        next.frame(key, None, i == 710).unwrap();
        if i == 710 {
            let label = super::place(&next, normal.location_message.unwrap()).unwrap();
            drawn(&next, &label, 96, 44, 0xffff_c663);
        }
    }
    advance(&mut next, 1500 - 891, 0, None);
    assert!(next.save() == saved);
    assert!(origin == fixture("SKY_SUMMARY_FIRST", next.fingerprint(), "normal1", 1));
}
