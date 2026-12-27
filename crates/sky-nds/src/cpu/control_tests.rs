use super::*;

#[test]
fn psr_privilege_and_nested_banks() {
    let mut m = Ram::default();
    let mut p = cpu::<true>();
    p.r[LR] = 0x1234;
    p.step_decoded(&mut m, 0xe10f_0000).unwrap();
    assert_eq!(p.r[0], SYSTEM);
    p.step_decoded(&mut m, 0xe321_f013).unwrap();
    assert_eq!((p.cpsr, p.r[SP], p.r[LR]), (0x13, 0x100, 0));
    p.r[LR] = 0x448;
    p.r[4] = u32::MAX;
    p.step_decoded(&mut m, 0xe128_f004).unwrap();
    assert_eq!(p.cpsr, NZCV | Q | 0x13);
    p.r[2] = C | Q | T | USER;
    p.step_decoded(&mut m, 0xe16f_f002).unwrap();
    p.irq();
    p.step_decoded(&mut m, 0xe14f_1000).unwrap();
    assert_eq!(p.r[1], NZCV | Q | 0x13);
    p.step_decoded(&mut m, 0xe25e_f004).unwrap();
    assert_eq!((p.r[SP], p.r[LR], p.spsr()), (0x100, 0x448, Some(p.r[2])));
    p.step_decoded(&mut m, 0xe1b0_f00e).unwrap();
    assert_eq!(p.cpsr, C | Q | T | USER);
    assert_eq!((p.r[PC], p.r[SP], p.r[LR]), (0x448, 0x300, 0x1234));
    p.r[2] = 0x800;
    p.step_decoded(&mut m, 0x4710).unwrap();
    p.step_decoded(&mut m, 0xe321_f013).unwrap();
    assert_eq!(p.cpsr, C | Q | USER);
    assert_eq!(p.spsr(), None);
    assert!(!p.set_cpsr(0));
    assert_eq!(p.cpsr, C | Q | USER);
}

#[test]
fn fiq_user_register_transfer_does_not_replace_active_registers() {
    let mut p = cpu::<true>();
    let mut m = Ram::default();
    for (i, reg) in p.r.iter_mut().enumerate().take(15).skip(8) {
        *reg = i as u32;
    }
    p.r[0] = 0x80;
    p.set_cpsr(0x11);
    assert_eq!(&p.r[8..=14], &[0; 7]);
    p.r[10] = 0x345;
    p.step_decoded(&mut m, 0xe8c0_7f00).unwrap(); // stmia r0,{r8-r14}^
    for i in 0..7 {
        assert_eq!(m.read32(0x80 + 4 * i), 8 + i);
        m.write32(0x80 + 4 * i, 15 + i);
    }
    p.step_decoded(&mut m, 0xe8d0_7f00).unwrap();
    assert_eq!(&p.r[8..=14], &[0, 0, 0x345, 0, 0, 0, 0]);
    p.set_cpsr(SYSTEM);
    assert_eq!(&p.r[8..=14], &[15, 16, 17, 18, 19, 20, 21]);
    p.set_cpsr(0x17);
    p.r[SP] = 0x88;
    p.set_cpsr(0x1b);
    assert_eq!(p.r[SP], 0);
    p.set_cpsr(0x17);
    assert_eq!(p.r[SP], 0x88);
}

#[test]
fn ldm_return_applies_writeback_before_restoring_mode() {
    let mut p = cpu::<true>();
    let mut m = Ram::default();
    p.cpsr |= T | N | V;
    p.r[PC] = 0x82;
    p.r[0] = 11;
    p.irq();
    p.step_decoded(&mut m, 0xe92d_500f).unwrap();
    assert_eq!(p.r[SP], 0x200 - 24);
    p.r[0] = 42;
    p.step_decoded(&mut m, 0xe8fd_900f).unwrap(); // ldmia sp!, {...,pc}^
    assert_eq!(
        (p.r[0], p.r[SP], p.r[PC], p.cpsr),
        (11, 0x300, 0x86, SYSTEM | T | N | V)
    );
    p.set_cpsr(IRQ);
    assert_eq!(p.r[SP], 0x200);
}

#[test]
fn cp15_status_wait_and_halted_fetch() {
    let mut p = cpu::<true>();
    let mut m = Ram::default();
    p.r[3] = 0xace0_0000;
    p.step_decoded(&mut m, 0xee09_3f31).unwrap();
    assert_eq!(m.cp, (9, 1, 1, 0xace0_0000));
    p.step_decoded(&mut m, 0xee19_2f31).unwrap();
    assert_eq!(p.r[2], p.r[3]);
    p.step_decoded(&mut m, 0xee19_ff31).unwrap();
    assert_eq!(p.cpsr, N | C | SYSTEM);
    p.step_decoded(&mut m, 0xf5d1_f008).unwrap(); // pld is a non-faulting hint
    p.cpsr |= I;
    p.step_decoded(&mut m, 0xee07_0f90).unwrap();
    assert!(p.halted);
    assert_eq!(m.cp, (7, 0, 4, 0));
    assert_eq!(p.step(&mut m), Ok(1));
    assert_eq!(p.step_decoded(&mut m, 0), Ok(1));
    assert_eq!((m.accesses, p.r[PC]), (0, 20));
    p.irq();
    assert!(!p.halted);
    assert_eq!(p.r[PC], 20);
    assert_eq!(p.cpsr, N | C | SYSTEM | I);
}

#[test]
fn firmware_hle_and_rejected_interrupts() {
    let mut p = cpu::<false>();
    let mut m = Ram::default();
    p.step_decoded(&mut m, 0xef09_0000).unwrap();
    assert_eq!(m.call, Some(9));
    assert_eq!(p.r[0], 3);
    p.cpsr |= T;
    p.step_decoded(&mut m, 0xdf09).unwrap();
    assert_eq!(p.r[0], 6);
    let before = p.r;
    let fault = p.step_decoded(&mut m, 0xdf0a).unwrap_err();
    assert_eq!(
        fault,
        Fault {
            pc: 6,
            opcode: 0xdf0a,
            reason: Reason::SoftwareInterrupt(10)
        }
    );
    assert_eq!(p.r, before);
}

#[test]
fn branch_displacements_links_modes_and_pc_operand() {
    let mut p = cpu::<true>();
    let mut m = Ram::default();
    p.step_decoded(&mut m, 0xeb00_0002).unwrap();
    assert_eq!((p.r[PC], p.r[LR]), (16, 4));
    p.step_decoded(&mut m, 0xeaff_fffa).unwrap();
    assert_eq!(p.r[PC], 0);
    p.step_decoded(&mut m, 0xfb00_0002).unwrap();
    assert_eq!((p.r[PC], p.r[LR], p.thumb()), (18, 4, true));
    p.step_decoded(&mut m, 0x467b).unwrap();
    assert_eq!(p.r[3], 22);
    p.step_decoded(&mut m, 0xf000).unwrap();
    assert_eq!(p.r[LR], 24);
    p.step_decoded(&mut m, 0xf802).unwrap();
    assert_eq!((p.r[PC], p.r[LR], p.thumb()), (28, 25, true));
    p.step_decoded(&mut m, 0xf7ff).unwrap();
    p.step_decoded(&mut m, 0xeffc).unwrap();
    assert_eq!((p.r[PC], p.r[LR], p.thumb()), (24, 33, false));
    p.r[0] = 1;
    p.step_decoded(&mut m, 0xe1a0_201f).unwrap();
    assert_eq!(p.r[2], 72);
    p.r[2] = 0x107;
    p.step_decoded(&mut m, 0xe12f_ff32).unwrap();
    assert_eq!((p.r[PC], p.r[LR], p.thumb()), (0x106, 32, true));
    p.r[2] = 0x204;
    p.step_decoded(&mut m, 0x4790).unwrap();
    assert_eq!((p.r[PC], p.r[LR], p.thumb()), (0x204, 0x109, false));
    p.r[PC] = 0xffff_fffc;
    p.step_decoded(&mut m, 0xea00_0001).unwrap();
    assert_eq!(p.r[PC], 8);
}

#[test]
fn architecture_and_invalid_encoding_guards() {
    let mut p = cpu::<false>();
    let mut m = Ram::default();
    for op in [
        0xe12f_ff32,
        0xe16f_2f10,
        0xe141_2050,
        0xe122_01a0,
        0xe1e1_40d8,
        0xee07_0f90,
        0xe600_0010,
        0xe14f_1000,
        0xe1b0_f00e,
    ] {
        let regs = p.r;
        let error = p.step_decoded(&mut m, op).unwrap_err();
        assert_eq!((error.pc, error.opcode), (0, op));
        assert_eq!(p.r, regs);
    }
    p.cpsr |= T;
    for op in [0x4790, 0xe800, 0xbe00, 0xde00, 0xb200, 0x10000] {
        assert!(p.step_decoded(&mut m, op).is_err());
    }
    p.r[PC] = 1;
    assert_eq!(p.step(&mut m).unwrap_err().reason, Reason::MisalignedPc);
    assert_eq!(m.accesses, 0);
}
