use super::*;
use crate::{
    storage,
    summary::{self, Interruption},
};
use sky_saves::{ChecksumProfile, ChecksumReport, RegionChecksum, SaveImage};

fn check(m: &Machine, state: Interruption) {
    assert!(m.save_idle());
    let image = SaveImage::parse(m.save()).unwrap();
    let profile = ChecksumProfile::EuropeanBaseRev0 {
        context_sha256: storage::context(m.fingerprint()),
    };
    assert_eq!(
        image.compare_checksums(profile),
        ChecksumReport::Compared {
            first: RegionChecksum::Matches,
            second: RegionChecksum::Matches,
            quicksave: RegionChecksum::Matches
        }
    );
    assert_eq!(summary::read(image.raw()).interruption, state);
    assert!(!summary::can_copy(image.raw()));
}

#[test]
#[ignore = "local C2SP cartridge, read-only interruption and resume inputs"]
fn native_quicksave_and_restart_while_a_move_is_announced() {
    let (mut m, mut c) = combat::charge();
    let before = m.revision();
    let expected = actors(floor(&m));
    check(&m, Interruption::Consumed);
    advance(&mut m, &mut c, 5, 1024, BLANK);
    advance(&mut m, &mut c, 45, 0, BLANK);
    assert!(shortcuts::foreground(&m.hw.mem.bytes).is_none());
    for _ in 0..5 {
        c.frame(&mut m, 0, Some((45, 91)), BLANK, |m, k, p| {
            m.frame(k, p, false)
        })
        .unwrap();
    }
    advance(&mut m, &mut c, 45, 0, BLANK);
    for (k, frames, rest) in [(1, 4, 152), (64, 5, 22), (1, 5, 703)] {
        advance(&mut m, &mut c, frames, k, BLANK);
        advance(&mut m, &mut c, rest, 0, BLANK);
    }
    println!(
        "writes before={before} now={} active={:?}",
        m.revision(),
        summary::read(m.save()).interruption
    );
    assert!(m.revision() > before);
    check(&m, Interruption::Active);
    let raw = m.save().to_vec();
    let mut copy = Machine::new(m.into_cartridge());
    assert!(copy.load_save(&raw));
    // No clock, cached indicator or queued input is attached to the EEPROM.
    let mut controls = Shortcuts::new(&copy);
    for (k, t) in replay(&path("SKY_NATIVE_INPUTS"), 2651) {
        controls
            .frame(&mut copy, k, t, BLANK, |m, k, t| m.frame(k, t, false))
            .unwrap();
    }
    check(&copy, Interruption::Consumed);
    assert!(controls.charge().is_none());
    let after = actors(floor(&copy));
    println!(
        "resumed hp {:?} pp {:?}",
        [0, 1, 4].map(|i| (expected[i].1, after[i].1)),
        [0, 1, 4].map(|i| (expected[i].2, after[i].2))
    );
    for i in [0, 1, 4] {
        assert_eq!(expected[i].1, after[i].1);
        assert_eq!(expected[i].2, after[i].2);
    }
    controls.set_realtime(true);
    let phase = half(floor(&copy), 0x780);
    advance(&mut copy, &mut controls, 30, 0, BLANK);
    assert_eq!(half(floor(&copy), 0x780), phase);
}
