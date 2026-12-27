use super::*;

const EDGES: [u32; 10] = [
    0,
    1,
    2,
    0x7fff_fffe,
    0x7fff_ffff,
    0x8000_0000,
    0x8000_0001,
    0xffff_fffe,
    u32::MAX,
    0xa5a5_5a5a,
];

fn flags(value: u32, c: bool, v: bool) -> u32 {
    (if (value as i32) < 0 { N } else { 0 })
        | (if value == 0 { Z } else { 0 })
        | (if c { C } else { 0 })
        | (if v { V } else { 0 })
}

// Separate 64-bit signed and unsigned oracles, no dependency on the CPU's
// bitwise overflow or add-with-carry implementation.
fn answer(a: u32, b: u32, subtract: bool, extra: bool) -> (u32, u32) {
    let sign = if subtract { -1 } else { 1 };
    let unsigned = i64::from(a) + sign * (i64::from(b) + i64::from(extra));
    let signed = i64::from(a as i32) + sign * (i64::from(b as i32) + i64::from(extra));
    let value = signed as u32;
    assert_eq!(value, unsigned as u32);
    let carry = if subtract {
        unsigned >= 0
    } else {
        unsigned > i64::from(u32::MAX)
    };
    (value, flags(value, carry, i32::try_from(signed).is_err()))
}

fn check_arithmetic<const NINE: bool>() {
    let mut m = Ram::default();
    let mut p = cpu::<NINE>();
    for a in EDGES {
        for b in EDGES {
            for carry in [false, true] {
                for kind in [2_u32, 3, 4, 5, 6, 7, 10, 11] {
                    let sub = matches!(kind, 2 | 3 | 6 | 7 | 10);
                    let extra = match kind {
                        5 => carry,
                        6 | 7 => !carry,
                        _ => false,
                    };
                    let (left, right) = if matches!(kind, 3 | 7) {
                        (b, a)
                    } else {
                        (a, b)
                    };
                    let (value, expected) = answer(left, right, sub, extra);
                    let test = kind >= 10;
                    for update in [false, true] {
                        if test && !update {
                            continue;
                        }
                        let op = 0xe000_0001
                            | (kind << 21)
                            | (u32::from(update) << 20)
                            | if test { 0 } else { 0x2000 };
                        p.r[0] = a;
                        p.r[1] = b;
                        p.r[2] = 0x1234;
                        p.cpsr = SYSTEM | N | Z | V | if carry { C } else { 0 };
                        let mut regs = p.r;
                        let before = p.cpsr;
                        if !test {
                            regs[2] = value;
                        }
                        regs[PC] += 4;
                        p.step_decoded(&mut m, op).unwrap();
                        assert_eq!(p.r, regs, "{op:08x} {a:08x} {b:08x}");
                        assert_eq!(
                            p.cpsr,
                            if update { SYSTEM | expected } else { before },
                            "{op:08x}"
                        );
                    }
                }
                for (op, sub, extra, test) in [
                    (0x4148, false, carry, false),
                    (0x4188, true, !carry, false),
                    (0x4288, true, false, true),
                    (0x42c8, false, false, true),
                    (0x1840, false, false, false),
                    (0x1a40, true, false, false),
                ] {
                    let (value, expected) = answer(a, b, sub, extra);
                    p.r[0] = a;
                    p.r[1] = b;
                    p.cpsr = SYSTEM | T | if carry { C } else { 0 };
                    let mut regs = p.r;
                    if !test {
                        regs[0] = value;
                    }
                    regs[PC] += 2;
                    p.step_decoded(&mut m, op).unwrap();
                    assert_eq!(p.r, regs);
                    assert_eq!(p.cpsr, SYSTEM | T | expected);
                }
            }
        }
    }
    assert_eq!(m.accesses, 0);
}

#[test]
fn arithmetic_full_registers_and_flags() {
    check_arithmetic::<false>();
    check_arithmetic::<true>();
}

fn single_shifts(mut a: u32, kind: u32, count: u32, mut carry: bool) -> (u32, bool) {
    for _ in 0..count {
        let old = a;
        carry = if kind == 0 {
            old >= 1 << 31
        } else {
            !old.is_multiple_of(2)
        };
        a = match kind {
            0 => a.wrapping_mul(2),
            1 => a / 2,
            2 => (old as i32).div_euclid(2) as u32,
            _ => (old / 2) | if carry { 1 << 31 } else { 0 },
        };
    }
    (a, carry)
}

#[test]
fn all_shift_counts_and_boundary_carry() {
    let mut m = Ram::default();
    for a in EDGES {
        for kind in 0..4 {
            for carry in [true, false] {
                for raw in 0..=257_u32 {
                    let (want, bit) = single_shifts(a, kind, raw % 256, carry);
                    let mut p = cpu::<true>();
                    p.r[0] = a;
                    p.r[1] = raw | 0x10000;
                    p.cpsr |= V | if carry { C } else { 0 };
                    p.step_decoded(&mut m, 0xe1b0_2110 | (kind << 5)).unwrap();
                    assert_eq!((p.r[2], p.cpsr), (want, SYSTEM | flags(want, bit, true)));
                    let mut t = cpu::<false>();
                    t.cpsr |= T | V | if carry { C } else { 0 };
                    t.r[0] = a;
                    t.r[1] = raw;
                    let op = [0x4088, 0x40c8, 0x4108, 0x41c8][kind as usize];
                    t.step_decoded(&mut m, op).unwrap();
                    assert_eq!(
                        (t.r[0], t.cpsr),
                        (want, SYSTEM | T | flags(want, bit, true))
                    );
                }
                for count in 0..32_u32 {
                    let (want, bit) = match (kind, count) {
                        (3, 0) => ((a / 2) | if carry { 1 << 31 } else { 0 }, a & 1 != 0),
                        (1 | 2, 0) => single_shifts(a, kind, 32, carry),
                        _ => single_shifts(a, kind, count, carry),
                    };
                    let mut p = cpu::<false>();
                    p.r[0] = a;
                    p.cpsr |= if carry { C } else { 0 };
                    p.step_decoded(&mut m, 0xe1b0_2000 | (count << 7) | (kind << 5))
                        .unwrap();
                    assert_eq!((p.r[2], p.cpsr), (want, SYSTEM | flags(want, bit, false)));
                }
            }
        }
    }
}

#[test]
fn all_conditions_guard_before_effects() {
    let mut m = Ram::default();
    for f in 0..16 {
        let (n, z, c, v) = (f & 8 != 0, f & 4 != 0, f & 2 != 0, f & 1 != 0);
        let tests = [
            z,
            !z,
            c,
            !c,
            n,
            !n,
            v,
            !v,
            c && !z,
            !c || z,
            n == v,
            n != v,
            !z && n == v,
            z || n != v,
            true,
            false,
        ];
        for (i, want) in tests.into_iter().enumerate() {
            let mut p = cpu::<false>();
            p.cpsr |= f << 28;
            let op = ((i as u32) << 28) | 0x03a0_0001;
            p.step_decoded(&mut m, op).unwrap();
            assert_eq!(p.r[0], u32::from(want));
            assert_eq!(p.cpsr, (f << 28) | SYSTEM);
            if i < 14 {
                p.cpsr |= T;
                p.step_decoded(&mut m, 0xd001 | ((i as u32) << 8)).unwrap();
                assert_eq!(p.r[PC], if want { 10 } else { 6 });
            }
        }
    }
    let mut p = cpu::<true>();
    p.step_decoded(&mut m, 0x0581_0000).unwrap();
    p.step_decoded(&mut m, 0x0f02_0000).unwrap();
    assert_eq!(m.accesses, 0);
    assert_eq!(m.call, None);
}

#[test]
fn multiplication_and_accumulation_wrap_over_two_words() {
    let mut m = Ram::default();
    let mut p = cpu::<true>();
    for a in EDGES {
        for b in EDGES {
            for (op, signed, wide, acc) in [
                (0xe012_0190, false, false, false),
                (0xe032_3190, false, false, true),
                (0xe095_4190, false, true, false),
                (0xe0b5_4190, false, true, true),
                (0xe0d5_4190, true, true, false),
                (0xe0f5_4190, true, true, true),
            ] {
                p.r[0] = a;
                p.r[1] = b;
                p.r[3] = 0x1234_5678;
                p.r[4] = p.r[3];
                p.r[5] = u32::MAX;
                p.cpsr = SYSTEM | Q | C | V;
                let as_integer = |x: u32| if signed { x as i32 as i128 } else { x as i128 };
                let mut expected = as_integer(a) * as_integer(b);
                if acc {
                    expected += 0xffff_ffff_1234_5678_i128;
                }
                p.step_decoded(&mut m, op).unwrap();
                let (negative, zero) = if wide {
                    assert_eq!((p.r[5], p.r[4]), ((expected >> 32) as u32, expected as u32));
                    ((expected as i64) < 0, expected as i64 == 0)
                } else {
                    assert_eq!(p.r[2], expected as u32);
                    ((expected as i32) < 0, expected as i32 == 0)
                };
                let expected_flags = (if negative { N } else { 0 }) | (if zero { Z } else { 0 });
                assert_eq!(p.cpsr, expected_flags | Q | C | V | SYSTEM);
            }
        }
    }
}

#[test]
fn signed_dsp_halves_fractional_shift_and_sticky_q() {
    let mut m = Ram::default();
    let mut p = cpu::<true>();
    p.r[0] = 0xfffe_0003; // top -2, bottom 3
    p.r[1] = 0x0007_fffb; // top 7, bottom -5
    p.r[3] = 20;
    for (op, want) in [
        (0xe102_3180, 5),
        (0xe102_31c0, 41),
        (0xe102_31a0, 30),
        (0xe102_31e0, 6),
        (0xe162_01c0, 21),
        (0xe122_3180, 29),
        (0xe122_31c0, 6),
        (0xe122_01a0, 9),
        (0xe122_01e0, -14),
    ] {
        p.step_decoded(&mut m, op).unwrap();
        assert_eq!(p.r[2] as i32, want, "{op:x}");
        assert_eq!(p.cpsr, SYSTEM);
    }
    p.r[4] = u32::MAX;
    p.r[5] = 0x7fff_ffff;
    p.step_decoded(&mut m, 0xe145_41a0).unwrap();
    assert_eq!((p.r[4], p.r[5], p.cpsr), (9, 0x8000_0000, SYSTEM));
    p.r[3] = 0x7fff_ffff;
    p.step_decoded(&mut m, 0xe102_31c0).unwrap();
    assert_eq!(p.r[2], 0x8000_0014);
    assert_eq!(p.cpsr, Q | SYSTEM);
    p.r[0] = 0;
    p.step_decoded(&mut m, 0xe16f_2f10).unwrap();
    assert_eq!((p.r[2], p.cpsr), (32, Q | SYSTEM));
    p.r[0] = 1;
    p.step_decoded(&mut m, 0xe101_2050).unwrap();
    assert_eq!(p.cpsr, Q | SYSTEM);
}

#[test]
fn saturate_doubled_operand_before_add_or_subtract() {
    let mut m = Ram::default();
    for a in EDGES {
        for b in EDGES {
            for (op, double, subtract) in [
                (0xe101_2050, false, false),
                (0xe121_2050, false, true),
                (0xe141_2050, true, false),
                (0xe161_2050, true, true),
            ] {
                let mut p = cpu::<true>();
                p.cpsr |= NZCV;
                p.r[0] = a;
                p.r[1] = b;
                let a = a as i32;
                let b = b as i32;
                let over1 = double && b.checked_mul(2).is_none();
                let b = if double { b.saturating_mul(2) } else { b };
                let (want, over2) = if subtract {
                    (a.saturating_sub(b), a.checked_sub(b).is_none())
                } else {
                    (a.saturating_add(b), a.checked_add(b).is_none())
                };
                p.step_decoded(&mut m, op).unwrap();
                assert_eq!(p.r[2] as i32, want);
                assert_eq!(p.cpsr, NZCV | SYSTEM | if over1 || over2 { Q } else { 0 });
            }
        }
    }
}

#[test]
fn carry_rotation_and_logical_operations() {
    let mut m = Ram::default();
    let mut p = cpu::<true>();
    p.step_decoded(&mut m, 0xe3b0_2102).unwrap();
    assert_eq!((p.r[2], p.cpsr), (N, SYSTEM | N | C));
    p.r[1] = 4;
    p.step_decoded(&mut m, 0xe1b0_2061).unwrap();
    assert_eq!((p.r[2], p.cpsr), (N | 2, SYSTEM | N));
    for a in EDGES {
        for b in EDGES {
            for (kind, want) in [
                (0, a & b),
                (1, a ^ b),
                (8, a & b),
                (9, a ^ b),
                (12, a | b),
                (13, b),
                (14, a & !b),
                (15, !b),
            ] {
                let test = matches!(kind, 8 | 9);
                let rd = if test { 0 } else { 2 };
                let word = 0xe010_0001 | (kind << 21) | (rd << 12);
                p.r[0] = a;
                p.r[1] = b;
                p.r[2] = 0xaaaa_aaaa;
                p.cpsr = SYSTEM | V | C;
                p.step_decoded(&mut m, word).unwrap();
                assert_eq!(p.r[2], if test { 0xaaaa_aaaa } else { want });
                assert_eq!(p.cpsr, SYSTEM | flags(want, true, true));
            }
        }
    }
}

#[test]
fn deliberate_flag_corruption_is_detected_before_equivalent_final_state() {
    let mut m = Ram::default();
    let mut p = cpu::<false>();
    let mut traced = Vec::new();
    let mut damaged = Vec::new();
    let mut q = cpu::<false>();
    for (i, word) in [0xe3b0_0000, 0xe290_0001, 0xe350_0001]
        .into_iter()
        .enumerate()
    {
        p.step_decoded(&mut m, word).unwrap();
        q.step_decoded(&mut m, word).unwrap();
        if i == 1 {
            q.cpsr ^= V;
        }
        traced.push((p.r, p.cpsr));
        damaged.push((q.r, q.cpsr));
    }
    assert_eq!(traced.last(), damaged.last());
    assert_eq!(
        traced.iter().zip(&damaged).position(|(a, b)| a != b),
        Some(1)
    );
}
