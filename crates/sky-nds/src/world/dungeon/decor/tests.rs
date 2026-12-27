//! Invented background symbols and unconnected RAM. No game images.
use super::*;

fn fixture() -> (Vec<u8>, [u8; 0x70]) {
    let mut data = vec![0u8; DMA + 2304];
    let mut io = [0; 0x70];
    io[..4].copy_from_slice(&0x0001_0800_u32.to_le_bytes());
    io[14..16].copy_from_slice(&0x4018_u16.to_le_bytes());
    data[GEN + 0x10] = 8;
    let mut used = 0;
    for n in LAYOUT {
        let slot = &mut data[DMA + usize::from(n)];
        if *slot == 0 {
            *slot = 1 + used % 9;
            used += 1;
        }
    }
    for id in 1..=28 {
        for k in 0..9 {
            let at = PATTERNS + 18 * id + 2 * k;
            let tile = (9 * id + k) as u16 | ((k as u16 % 4) << 10) | (((k / 3 * 3) as u16) << 12);
            data[at..at + 2].copy_from_slice(&tile.to_le_bytes());
        }
    }
    (data, io)
}

fn colors(index: usize) -> u16 {
    assert!(matches!(index / 16, 0 | 3 | 6));
    match index % 16 {
        1 => 31,
        2 => 0x7c00,
        8 => 0x3e0,
        9 => 0x7fff,
        _ => 0,
    }
}

fn pixels(at: usize) -> u32 {
    assert!((CHARACTERS..CHARACTERS + 0x4000).contains(&at) && at.is_multiple_of(4));
    if at % 32 == 28 {
        0x98765432
    } else {
        0x87654321
    }
}

#[test]
fn rectangle_uses_all_four_corners_and_independent_floor_borders() {
    for (x, y, mask, variant) in [
        (0, 0, 253, 2),
        (17, 0, 127, 0),
        (0, 15, 247, 0),
        (17, 15, 223, 2),
        (4, 0, 124, 1),
        (0, 5, 241, 2),
        (17, 4, 31, 2),
        (12, 15, 199, 0),
        (1, 1, 519, 2),
        (16, 1, 705, 1),
        (1, 14, 540, 2),
        (16, 14, 624, 1),
        (8, 7, 767, 0),
        (15, 11, 767, 1),
    ] {
        assert_eq!(LAYOUT[y * COLUMNS + x], mask * 3 + variant);
    }
    let mut masks = LAYOUT.map(|n| n / 3);
    masks.sort_unstable();
    assert_eq!(
        1 + masks.windows(2).filter(|pair| pair[0] != pair[1]).count(),
        25
    );
}

#[test]
fn neither_layout_nor_key_consumes_world_cells_or_positions() {
    let (mut data, io) = fixture();
    let before = Plan::new(&data, &io).unwrap();
    assert_eq!(before.count, 9);
    data[GEN + 0x1c..PATTERNS].fill(0xff);
    let after = Plan::new(&data, &io).unwrap();
    assert_eq!(before.key, after.key);
    assert_eq!(before.grid, after.grid);
    assert_eq!(before.tiles, after.tiles);
    data[GEN + 0x10] += 1;
    assert_ne!(before.key, Plan::new(&data, &io).unwrap().key);
    data[GEN + 0x10] -= 1;
    data[PATTERNS + 18] ^= 2;
    assert_ne!(before.key, Plan::new(&data, &io).unwrap().key);
}

#[test]
fn packed_rows_follow_both_flips_and_leave_no_old_tail() {
    let (data, io) = fixture();
    let plan = Plan::new(&data, &io).unwrap();
    let mut output = vec![7; DECOR_LEN];
    assert!(plan.paint(pixels, colors, &mut output));
    assert_eq!(output[0], 0);
    assert_eq!(output[CELLS], 0xffff0000);
    assert_eq!(output[CELLS + 8], 0xff00ff00);
    assert_eq!(output[CELLS + 16], 0xff0000ff);
    assert_eq!(output[CELLS + 8 * 24], 0xffffffff);
    assert!(output[..CELLS].iter().all(|&n| n < 9));
    assert!(output[CELLS + 9 * BLOCK..].iter().all(|&n| n == 0));
}

#[test]
fn missing_pixels_palette_or_space_never_publishes_a_partial_grid() {
    let (data, io) = fixture();
    let plan = Plan::new(&data, &io).unwrap();
    let mut output = vec![17; DECOR_LEN];
    for pos in 0..8 {
        assert!(!plan.paint(
            |n| if n == CHARACTERS + 9 * 32 + 4 {
                pixels(n) & !(15 << (pos * 4))
            } else {
                pixels(n)
            },
            colors,
            &mut output
        ));
    }
    assert!(!plan.paint(pixels, |_| 0, &mut output));
    assert!(!plan.paint(|_| unreachable!(), |_| unreachable!(), &mut output[1..]));
    assert!(output.iter().all(|&n| n == 17));
}

#[test]
fn unqualified_modes_bounds_and_overflowing_profiles_are_rejected() {
    let (mut data, mut io) = fixture();
    for at in [0, 1, 2, 3, 14, 15, 0x6c] {
        let bit = if at == 1 {
            8
        } else if at == 14 {
            4
        } else if at == 15 {
            64
        } else {
            1
        };
        io[at] ^= bit;
        assert!(Plan::new(&data, &io).is_none());
        io[at] ^= bit;
    }
    assert!(Plan::new(&data, &io[..0x6d]).is_none());
    assert!(Plan::new(&data[..DMA + 2303], &io).is_none());
    for at in [GEN + 0x16, PATTERNS + 19] {
        data[at] ^= 0x10;
        assert!(Plan::new(&data, &io).is_none());
        data[at] ^= 0x10;
    }
    data[DMA..].fill(0);
    assert!(Plan::new(&data, &io).is_none());
    let mut used = 0;
    for n in LAYOUT {
        let slot = &mut data[DMA + usize::from(n)];
        if *slot == 0 {
            used += 1;
            *slot = used.min(28);
        }
    }
    assert!(used >= 28);
    assert!(Plan::new(&data, &io).is_none());
}
