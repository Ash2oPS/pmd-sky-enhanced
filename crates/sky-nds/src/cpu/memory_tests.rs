use super::*;

#[test]
fn odd_addresses_use_distinct_architectural_behaviour() {
    let mut m = Ram::default();
    m.write32(0x80, 0xabcd_8012);
    let mut old = cpu::<false>();
    let mut new = cpu::<true>();
    old.r[1] = 0x81;
    new.r[1] = 0x81;
    for (op, a, b) in [
        (0xe591_0000, 0x12ab_cd80, 0x12ab_cd80),
        (0xe1d1_00b0, 0x1200_0080, 0x8012),
        (0xe1d1_00f0, 0xffff_ff80, 0xffff_8012),
    ] {
        old.step_decoded(&mut m, op).unwrap();
        new.step_decoded(&mut m, op).unwrap();
        assert_eq!((old.r[0], new.r[0]), (a, b));
    }
}

#[test]
fn arm_indexing_widths_and_doubleword() {
    let mut m = Ram::default();
    let mut p = cpu::<true>();
    p.r[1] = 0x100;
    p.r[2] = 3;
    p.r[3] = 0x8002;
    m.write32(0x10c, 0xaabb_ccdd);
    p.step_decoded(&mut m, 0xe7b1_4102).unwrap();
    assert_eq!((p.r[4], p.r[1]), (0xaabb_ccdd, 0x10c));
    p.step_decoded(&mut m, 0xe641_3002).unwrap();
    assert_eq!((m.read32(0x10c), p.r[1]), (0xaabb_cc02, 0x109));
    p.step_decoded(&mut m, 0xe1e1_30be).unwrap();
    assert_eq!((m.read16(0x116), p.r[1]), (0x8002, 0x117));
    m.write8(0x114, 0xab);
    p.step_decoded(&mut m, 0xe111_50d2).unwrap();
    assert_eq!(p.r[5], 0xffff_ffab);
    p.r[1] = 0x118;
    p.step_decoded(&mut m, 0xe151_50f2).unwrap();
    assert_eq!(p.r[5], 0xffff_8002);
    m.write16(0x118, 0xfedc);
    p.step_decoded(&mut m, 0xe091_50b2).unwrap();
    assert_eq!((p.r[5], p.r[1]), (0xfedc, 0x11b));
    p.r[1] = 0x100;
    p.step_decoded(&mut m, 0xe0c1_40f8).unwrap();
    assert_eq!(
        (p.r[1], m.read32(0x100), m.read32(0x104)),
        (0x108, 0xaabb_ccdd, 0xfedc)
    );
    p.r[1] = 0xf8;
    p.r[4] = 0;
    p.r[5] = 0;
    p.step_decoded(&mut m, 0xe1e1_40d8).unwrap();
    assert_eq!((p.r[1], p.r[4], p.r[5]), (0x100, 0xaabb_ccdd, 0xfedc));
}

#[test]
fn load_pc_and_swap_effects() {
    let mut m = Ram::default();
    let mut p = cpu::<true>();
    let mut q = cpu::<false>();
    p.r[1] = 0x80;
    p.step_decoded(&mut m, 0xe581_f000).unwrap();
    assert_eq!(m.read32(0x80), 12);
    m.write32(0x80, 0x1237);
    q.r[1] = 0x80;
    p.step_decoded(&mut m, 0xe591_f000).unwrap();
    q.step_decoded(&mut m, 0xe591_f000).unwrap();
    assert_eq!((p.r[PC], p.thumb()), (0x1236, true));
    assert_eq!((q.r[PC], q.thumb()), (0x1234, false));
    q.r[1] += 1;
    q.r[0] = 0x6543_21ff;
    q.step_decoded(&mut m, 0xe101_2090).unwrap();
    assert_eq!((q.r[2], m.read32(0x80)), (0x3700_0012, 0x6543_21ff));
    q.step_decoded(&mut m, 0xe141_2090).unwrap();
    assert_eq!((q.r[2], m.read32(0x80)), (0x21, 0x6543_ffff));
}

#[test]
fn all_arm_block_address_modes_and_base_overlap() {
    let mut m = Ram::default();
    for (op, start, end) in [
        (0xe8a1_0029, 0x80, 0x8c),
        (0xe9a1_0029, 0x84, 0x8c),
        (0xe821_0029, 0x78, 0x74),
        (0xe921_0029, 0x74, 0x74),
    ] {
        let mut p = cpu::<true>();
        p.r[0] = 4;
        p.r[1] = 0x80;
        p.r[3] = 7;
        p.r[5] = 9;
        p.step_decoded(&mut m, op).unwrap();
        assert_eq!(p.r[1], end);
        assert_eq!(
            [m.read32(start), m.read32(start + 4), m.read32(start + 8)],
            [4, 7, 9]
        );
        p.r[0] = 0;
        p.r[1] = 0x80;
        p.r[3] = 0;
        p.r[5] = 0;
        p.step_decoded(&mut m, op | (1 << 20)).unwrap();
        assert_eq!([p.r[1], p.r[0], p.r[3], p.r[5]], [end, 4, 7, 9]);
    }
    let mut old = cpu::<false>();
    let mut new = cpu::<true>();
    old.r[1] = 0x80;
    new.r[1] = 0x80;
    old.step_decoded(&mut m, 0xe8a1_0007).unwrap();
    assert_eq!(m.read32(0x84), 0x8c);
    new.step_decoded(&mut m, 0xe8a1_0007).unwrap();
    assert_eq!(m.read32(0x84), 0x80);
    old.r[1] = 0x80;
    new.r[1] = 0x80;
    m.write32(0x84, 0x55);
    old.step_decoded(&mut m, 0xe8b1_0007).unwrap();
    new.step_decoded(&mut m, 0xe8b1_0007).unwrap();
    assert_eq!((old.r[1], new.r[1]), (0x55, 0x8c));
    new.r[1] = 0x80;
    new.step_decoded(&mut m, 0xe8b1_0003).unwrap();
    assert_eq!(new.r[1], 0x55);
}

#[test]
fn thumb_high_registers_stack_and_literal_alignment() {
    let mut m = Ram::default();
    let mut p = cpu::<true>();
    p.cpsr |= T;
    p.r[1] = 100;
    p.r[2] = 37;
    p.r[0] = 137;
    for op in [0x4688, 0x4490, 0x4580] {
        p.step_decoded(&mut m, op).unwrap();
    }
    assert_eq!(p.r[8], 137);
    assert_eq!(p.cpsr, Z | C | T | SYSTEM);
    m.write32(28, 999);
    p.step_decoded(&mut m, 0x4a05).unwrap();
    assert_eq!(p.r[2], 999);
    p.step_decoded(&mut m, 0xac0b).unwrap();
    assert_eq!(p.r[4], 0x32c);
    p.step_decoded(&mut m, 0xb094).unwrap();
    assert_eq!(p.r[SP], 0x2b0);
    p.step_decoded(&mut m, 0xb014).unwrap();
    assert_eq!(p.r[SP], 0x300);
    p.r[LR] = 0x508;
    p.step_decoded(&mut m, 0xb591).unwrap();
    assert_eq!(p.r[SP], 0x2f0);
    assert_eq!((m.read32(0x2f0), m.read32(0x2fc)), (137, 0x508));
    p.r[0] = 0;
    p.r[4] = 0;
    p.step_decoded(&mut m, 0xbd91).unwrap();
    assert_eq!(
        (p.r[SP], p.r[0], p.r[4], p.r[PC], p.thumb()),
        (0x300, 137, 0x32c, 0x508, false)
    );
}

#[test]
fn thumb_memory_register_and_immediate_variants() {
    let mut m = Ram::default();
    let mut p = cpu::<false>();
    p.cpsr |= T;
    p.r[1] = 0x80;
    p.r[2] = 8;
    p.r[0] = 0x8137_80cc;
    for (store, load, address, expected) in [
        (0x5088, 0x5888, 0x88, 0x8137_80cc),
        (0x5288, 0x5a88, 0x88, 0x80cc),
        (0x5488, 0x5c88, 0x88, 0xcc),
        (0x6088, 0x6888, 0x88, 0x8137_80cc),
        (0x8088, 0x8888, 0x84, 0x80cc),
        (0x7088, 0x7888, 0x82, 0xcc),
        (0x9002, 0x9802, 0x308, 0x8137_80cc),
    ] {
        m.bytes.fill(0);
        p.r[0] = 0x8137_80cc;
        p.step_decoded(&mut m, store).unwrap();
        assert_eq!(m.read8(address), 0xcc);
        p.r[0] = 0;
        p.step_decoded(&mut m, load).unwrap();
        assert_eq!(p.r[0], expected);
    }
    m.write16(0x88, 0x80cc);
    p.step_decoded(&mut m, 0x5688).unwrap();
    assert_eq!(p.r[0], 0xffff_ffcc);
    p.step_decoded(&mut m, 0x5e88).unwrap();
    assert_eq!(p.r[0], 0xffff_80cc);
    p.r[0] = 3;
    p.r[3] = 4;
    p.r[5] = 5;
    p.step_decoded(&mut m, 0xc129).unwrap();
    assert_eq!(p.r[1], 0x8c);
    p.r[0] = 0;
    p.r[1] = 0x80;
    p.r[3] = 0;
    p.r[5] = 0;
    p.step_decoded(&mut m, 0xc929).unwrap();
    assert_eq!((p.r[0], p.r[1], p.r[3], p.r[5]), (3, 0x8c, 4, 5));
}
