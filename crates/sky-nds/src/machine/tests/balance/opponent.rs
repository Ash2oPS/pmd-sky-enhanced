//! Test-only defensive profiles and a straight, verified lane on this floor.
use super::*;

const ACTOR: usize = ENTITY + 4 * 184;
fn cell(distance: usize) -> usize {
    0x40e0 + (20 * 56 + 12 + distance) * 20
}

pub(super) fn configure(m: &mut Machine, base: usize, spec: &str, root: &Path) -> u16 {
    let [kind, level, range]: [&str; 3] = spec.split(';').collect::<Vec<_>>().try_into().unwrap();
    let index: u16 = kind.parse().unwrap();
    let distance: usize = range.parse().unwrap();
    assert!(matches!(index, 1 | 4 | 7 | 19 | 25 | 74));
    assert!((1..=4).contains(&distance));
    let data = fs::read_to_string(root.join("progressions.csv")).unwrap();
    let p = row(&data, 15, |r| r[0] == kind && r[3] == level);
    let level: u8 = level.parse().unwrap();
    assert!((1..=100).contains(&level));
    let info = crate::world::portrait::combat_row(&m.hw.cart.bytes, index).unwrap();
    assert_eq!(half(info, 4), p[1].parse::<u16>().unwrap());
    let hp: u16 = p[5].parse().unwrap();
    assert!((1..=999).contains(&hp));
    let stats: [u8; 4] = std::array::from_fn(|i| p[6 + i].parse().unwrap());
    assert!(!stats.contains(&0));
    let mem = &mut m.hw.mem;
    let d = &mem.bytes[base..];
    let ptr = MAIN + base as u32 + ACTOR as u32;
    assert_eq!(word(d, cell(1) + 12), ptr);
    assert_eq!(half(d, FOE + 22), 0);
    for n in 2..=distance {
        let pos = cell(n);
        assert_eq!(half(d, pos) & 3, 1, "blocked lane");
        assert_eq!(word(d, pos + 12), 0);
        assert_eq!(word(d, pos + 16), 0);
    }
    // Keep the host identity and AI intact. Only the combat attributes change.
    mem.store::<1>(base + FOE + 10, level.into());
    for off in [16, 18] {
        mem.store::<2>(base + FOE + off, hp.into());
    }
    for (off, bytes) in [
        (0x1a, &stats[..]),
        (0x5e, &info[20..22]),
        (0x60, &info[24..26]),
    ] {
        for (i, &v) in bytes.iter().enumerate() {
            mem.store::<1>(base + FOE + off + i, v.into());
        }
    }
    if distance > 1 {
        let x = 12 + distance as u32;
        mem.store::<4>(base + cell(1) + 12, 0);
        mem.store::<4>(base + cell(distance) + 12, ptr);
        for off in [4, 8] {
            mem.store::<2>(base + ACTOR + off, x);
        }
        for off in [12, 20] {
            mem.store::<4>(base + ACTOR + off, (24 * x + 12) << 8);
        }
    }
    hp
}

#[test]
fn lane_and_bounds() {
    assert_eq!(cell(1), 0x9964);
    assert_eq!(cell(4) - cell(1), 60);
}
