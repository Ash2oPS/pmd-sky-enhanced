use super::*;

// Original synthetic witnesses, independently assembled with Clang 18 for ARMv5TE.
// Read c1 via r7, clear bit 14 in r6, set bit 15, write, read back via r5,
// then request three operations in a specified quiescent environment.
const QUIET: [u32; 9] = [
    0xee11_7f10,
    0xe3c7_6901,
    0xe386_6902,
    0xee01_6f10,
    0xee11_5f10,
    0xe3a0_3000,
    0xee07_3f9a,
    0xee07_3f15,
    0xee07_3f16,
];

fn bytes(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

fn run(words: &[u32], context: Context) -> Report {
    let image = Image {
        start: 0x3000,
        window: &bytes(words),
    };
    analyze(&image, image.start, context)
}

fn apply(transform: Change, input: u32) -> u32 {
    (input & transform.keep) | transform.ones
}

#[test]
fn isolated_writes_and_sync_have_a_strict_order() {
    let report = run(&QUIET, Context::Isolated);
    assert_eq!(report.boundary, Boundary::OutsideWindow);
    assert_eq!(
        report.events,
        [
            Event::Read,
            Event::Clear,
            Event::Set,
            Event::Write,
            Event::Read,
            Event::Move,
            Event::Drain,
            Event::FlushInstructions,
            Event::FlushData,
        ]
    );
    let mut reversed = QUIET;
    reversed.swap(7, 8);
    let alternative = run(&reversed, Context::Isolated);
    assert!(report != alternative);
    assert!(report.accepted == alternative.accepted);

    // Independent scalar oracle for all eleven nonreserved bits and four
    // hostile reserved patterns. No one pattern is a claimed reset value.
    for combination in 0u32..2048 {
        let fields = (combination & 1)
            | ((combination & 2) << 1)
            | ((combination & 4) << 5)
            | ((combination >> 3) << 12);
        for filler in [0, u32::MAX, 0xaaaa_aaaa, 0x5555_5555] {
            let input = fields | (filler & 0xfff0_0f7a);
            let actual = apply(report.accepted, input);
            assert_eq!(actual, input & !0x4000 | 0x8000);
            assert_eq!(actual & 0xfff0_0f7a, input & 0xfff0_0f7a);
        }
    }
}

#[test]
fn every_single_bit_is_classified_before_any_write() {
    // MRC to r11, PC-relative literal into r9, BIC to r8, ORR bit 14, MCR r8.
    // The following literal is data and must never be reached on refusal.
    for bit in 0..32 {
        let program = [
            0xee11_bf10,
            0xe59f_9008,
            0xe1cb_8009,
            0xe388_8901,
            0xee01_8f10,
            1 << bit,
        ];
        let report = run(&program, Context::Unknown);
        let reason = match bit {
            0 => Boundary::ProtectionControl,
            2 | 7 | 12 | 13 | 16..=19 => Boundary::UnmodelledControl,
            14 | 15 => Boundary::UnverifiedEnvironment,
            _ => Boundary::ReservedField,
        };
        assert_eq!(report.boundary, reason, "bit {bit}");
        assert!(report.accepted == Change::IDENTITY);
        assert_eq!(report.events.len(), 4);
        let change = report.rejected.unwrap();
        for input in [0, 0xfedc_ba98, u32::MAX] {
            assert_eq!(apply(change, input), (input & !(1 << bit)) | 0x4000);
        }
        let isolated = run(&program, Context::Isolated);
        assert_eq!(
            isolated.events.contains(&Event::Write),
            matches!(bit, 14 | 15)
        );
        if !matches!(bit, 14 | 15) {
            assert_eq!(isolated.boundary, reason);
            assert!(isolated.accepted == Change::IDENTITY);
        }
    }
}

#[test]
fn unknown_context_never_disposes_of_an_outstanding_access() {
    let report = run(&QUIET, Context::Unknown);
    assert_eq!(report.boundary, Boundary::UnverifiedEnvironment);
    assert_eq!(report.events, [Event::Read, Event::Clear, Event::Set]);
    assert!(report.accepted == Change::IDENTITY);
    for &op in &QUIET[6..] {
        let refused = run(&[QUIET[5], op], Context::Unknown);
        assert_eq!(refused.events, [Event::Move]);
        assert_eq!(refused.boundary, Boundary::UnverifiedEnvironment);
        assert_eq!(
            run(&[0xe3a0_3001, op], Context::Isolated).boundary,
            Boundary::NonzeroOperand
        );
        assert_eq!(
            run(&[op], Context::Isolated).boundary,
            Boundary::UnknownRegister
        );
    }
    assert_eq!(
        run(&[QUIET[5], 0xee07_3f90], Context::Isolated).boundary,
        Boundary::Unsupported
    );
}

#[test]
fn read_modify_write_cannot_reuse_a_stale_or_constant_source() {
    for (program, expected) in [
        (vec![QUIET[3]], Boundary::UnknownRegister),
        (vec![0xe3a0_6000, QUIET[3]], Boundary::MissingRead),
        (
            vec![QUIET[0], QUIET[1], QUIET[4], QUIET[3]],
            Boundary::StaleRead,
        ),
        (
            vec![QUIET[0], QUIET[1], QUIET[3], QUIET[3]],
            Boundary::StaleRead,
        ),
        (vec![QUIET[0], 0xe1c7_6007], Boundary::ExpectedConstant),
    ] {
        let report = run(&program, Context::Isolated);
        assert_eq!(report.boundary, expected);
        assert!(report.events.iter().filter(|&&e| e == Event::Write).count() <= 1);
    }
    // A second independent write is relative to the updated value of c1.
    let mut program = QUIET[..5].to_vec();
    program.extend([0xe3c5_5902, 0xee01_5f10]); // clear bit 15, write r5
    let report = run(&program, Context::Isolated);
    assert_eq!(report.events.last(), Some(&Event::Write));
    assert_eq!(apply(report.accepted, u32::MAX), 0xffff_3fff);
}

#[test]
fn literal_reads_use_the_pc_base_and_cannot_escape_or_wrap() {
    let words = [
        1 << 14,
        0xe51f_900c, // negative literal displacement
        0xee11_bf10,
        0xe1cb_8009,
        0xee01_8f10,
    ];
    let image = Image {
        start: 0x1000,
        window: &bytes(&words),
    };
    let report = analyze(&image, 0x1004, Context::Isolated);
    assert_eq!(report.events.last(), Some(&Event::Write));
    assert_eq!(apply(report.accepted, u32::MAX), 0xffff_bfff);
    for load in [0xe59f_9008, 0xe51f_900c, 0xe59f_9001] {
        let stopped = run(&[load, 0, 0, 0], Context::Unknown);
        assert_eq!(stopped.boundary, Boundary::OutsideWindow);
        assert!(stopped.events.is_empty());
    }
    let top = Image {
        start: u32::MAX - 3,
        window: &bytes(&[0xe59f_9000]),
    };
    let stopped = analyze(&top, top.start, Context::Unknown);
    assert_eq!(stopped.boundary, Boundary::OutsideWindow);
    assert!(stopped.events.is_empty());
}

#[test]
fn strict_selector_and_bounded_tail_preserve_the_original_stop() {
    let image = Image {
        start: 0x1000,
        window: &bytes(&QUIET),
    };
    let before = crate::machine::run(&image, |_| 0).unwrap();
    assert_eq!(before.steps, 0);
    let report = observe(&image, &before).unwrap();
    assert_eq!(report.boundary, Boundary::UnverifiedEnvironment);
    assert_eq!(crate::machine::run(&image, |_| 0).unwrap(), before);
    for code in [
        0xee11_5f30, // other opcode2
        0xee11_ff10, // flags destination
        0xee11_7f11, // other CRm
        0xee31_7f10, // other opcode1
        0xee13_7f10, // other CRn
        0x0e11_7f10, // conditional
        0xee11_7e10, // other coprocessor
        0xe1cb_8089, // shifted operand
        0xe3d7_6901, // changes flags
        0xe5bf_9000, // load with writeback
        0xe59f_f000, // load to PC
        0xeaff_fffe, // branch
    ] {
        assert_eq!(
            run(&[code], Context::Unknown).boundary,
            Boundary::Unsupported
        );
        let bad = Image {
            start: 0x1000,
            window: &bytes(&[code]),
        };
        assert!(matches!(observe(&bad, &before), Err(Fault::Unsupported)));
    }
    let stopped = run(&[QUIET[0]; LIMIT + 1], Context::Unknown);
    assert_eq!(stopped.events.len(), LIMIT);
    assert_eq!(stopped.boundary, Boundary::Limit);
}

#[test]
fn all_cp15_selectors_reject_unlisted_transfers() {
    // Enumerate the four selector fields independently of the decoder masks.
    // Three contexts: read, write from a fresh read, write from explicit zero.
    let mut admitted = [0; 3];
    for selector in 0u32..(1 << 14) {
        let op1 = selector >> 11;
        let crn = selector >> 7 & 15;
        let crm = selector >> 3 & 15;
        let op2 = selector & 7;
        let fields = (op1 << 21) | (crn << 16) | (op2 << 5) | crm;
        let key = (op1, crn, crm, op2);
        let control = key == (0, 1, 0, 0);
        let sync = match key {
            (0, 7, 5, 0) => Some(Event::FlushInstructions),
            (0, 7, 6, 0) => Some(Event::FlushData),
            (0, 7, 10, 4) => Some(Event::Drain),
            _ => None,
        };
        let read = run(&[0xee10_9f10 | fields], Context::Isolated);
        let write = run(&[QUIET[0], 0xee00_7f10 | fields], Context::Isolated);
        let zero = run(&[QUIET[5], 0xee00_3f10 | fields], Context::Isolated);
        for (i, (actual, expected)) in [
            (read.events.first(), control.then_some(Event::Read)),
            (write.events.get(1), control.then_some(Event::Write)),
            (zero.events.get(1), sync),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(actual.copied(), expected, "selector {key:?}, case {i}");
            admitted[i] += usize::from(actual.is_some());
        }
    }
    assert_eq!(admitted, [1, 1, 3]);
}
