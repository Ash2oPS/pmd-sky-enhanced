//! Tiny programs written specifically for the scheduler and the dual CPU bus.
//! No external input. Tests enter at the validated-cartridge boundary.
use super::*;
use crate::boot::{MAIN, Segment};

mod automatic;
mod balance;
mod block_dispatch;
mod boot_blocks;
mod boot_ipc;
mod boot_loop;
mod boot_modules;
mod boot_parity;
mod boot_transfers;
mod busproof_cache;
mod busproof_contract;
mod busproof_control;
mod busproof_order;
mod busproof_registers;
mod busproof_timing;
mod dungeon_cost;
mod dungeon_progress;
mod dungeon_turns;
pub(crate) mod families;
mod floor_origin;
mod french_start;
mod hover;
mod isolated_replay;
mod menu_language;
mod menu_video;
mod realtime;
mod resume_story;
mod scanout_checks;
mod shortcut;
mod story;
mod warnings;

const NINE: u32 = MAIN + 0x1000;
const SEVEN: u32 = MAIN + 0x2000;
const ID: u32 = u32::from_le_bytes(*b"TEST");
const HALT: u32 = 0xef06_0000;

pub(super) fn system(arm9: &[u32], arm7: &[u32], translate: bool) -> Machine {
    let mut bytes = vec![0; 0x200];
    let mut segment = |entry: u32, words: &[u32]| {
        assert!(!words.is_empty() && words.len() <= 256);
        let start = bytes.len();
        for word in words {
            bytes.extend_from_slice(&word.to_le_bytes());
        }
        Segment {
            source: start..bytes.len(),
            target: entry..entry + (bytes.len() - start) as u32,
            entry,
        }
    };
    let arm9 = segment(NINE, arm9);
    let arm7 = segment(SEVEN, arm7);
    bytes.resize(bytes.len().next_power_of_two(), 0);
    let mut machine = Machine::new(Cartridge {
        bytes: bytes.into_boxed_slice(),
        families: false,
        arm9,
        arm7,
        overlays: vec![],
        id: ID,
        fingerprint: [0; 32],
    });
    machine.set_translation(translate);
    machine
}

#[test]
fn direct_boot_and_idle_frame_share_one_clock() {
    let mut m = system(&[HALT], &[HALT], true);
    assert_eq!(m.peek::<true>(0x027f_f800, 4), Some(ID));
    assert_eq!(m.peek::<false>(0x023f_fc04, 4), Some(ID));
    m.frame(0, None, false).unwrap();
    assert_eq!(
        (m.frames(), m.cycles()),
        (1, u64::from(crate::FRAME_CYCLES))
    );
    for (core, entry) in m.cores().iter().zip([NINE, SEVEN]) {
        assert!(core.sleep);
        assert_eq!(
            (core.regs[15], core.instructions, core.calls[6]),
            (entry + 4, 1, 1)
        );
    }
}

#[test]
fn variable_display_requests_never_resample_input_or_advance_an_extra_tick() {
    use crate::video::presentation::{DisplayList, ONE, Surface};
    let mut baseline = system(&[HALT], &[HALT], true);
    let mut current = system(&[HALT], &[HALT], true);
    let mut list = DisplayList::new();
    for (tick, (w, h)) in [(1920, 1080), (1240, 1080), (5120, 2160), (7680, 2160)]
        .into_iter()
        .enumerate()
    {
        let target = Surface::new(w, h).unwrap();
        let buttons = 1 << tick;
        let point = (tick % 2 == 0).then_some((113, 71));
        baseline.frame(buttons, point, true).unwrap();
        current
            .frame_present(buttons, point, &mut list, target)
            .unwrap();
        assert!(list.quads().is_empty());
        for alpha in [0, ONE / 4, ONE / 2, ONE] {
            assert!(!list.draw(target, alpha, &mut []));
            assert_eq!(current.frames(), baseline.frames());
            assert_eq!(current.cycles(), baseline.cycles());
            assert_eq!(current.screens(), baseline.screens());
            assert_eq!(current.samples(), baseline.samples());
            assert_eq!(current.save(), baseline.save());
            for (a, b) in baseline.cores().iter().zip(current.cores()) {
                assert_eq!(
                    (a.regs, a.instructions, a.interrupts),
                    (b.regs, b.instructions, b.interrupts)
                );
            }
        }
    }
}

/// A fault preserves the committed prefix. A new frame must not repeat it.
fn stopped(program: &[u32], index: usize, cause: Cause) {
    for translated in [false, true] {
        let mut m = system(program, &[HALT], translated);
        let expected = Stop {
            nine: true,
            pc: NINE + 4 * index as u32,
            cycle: 0,
            cause,
        };
        for buttons in [0, 1] {
            let stop = m.frame(buttons, None, false).unwrap_err();
            assert_eq!(stop, expected, "translation={translated}");
            assert_eq!((m.frames(), m.cycles()), (0, 0));
            let [a, b] = m.cores();
            assert_eq!(
                (a.regs[0], a.instructions, b.instructions),
                (1, index as u64, 0),
                "translation={translated}"
            );
        }
    }
}

#[test]
fn processor_fault_is_sticky_and_counts_the_committed_prefix() {
    stopped(
        &[0xe280_0001, 0xe3a0_105a, 0xe600_0010, 0xe280_0001],
        2,
        Cause::Processor(Reason::Undefined),
    );
}

#[test]
fn device_fault_names_the_command_write_not_its_successor() {
    stopped(
        &[
            0xe280_0001, // add r0,r0,#1
            0xe3a0_1301, // mov r1,#0x04000000
            0xe3a0_2042, // mov r2,#0x42
            0xe581_21a8, // str r2,[r1,#0x1a8]
            0xe3a0_2487, // mov r2,#0x87000000
            0xe581_21a4, // start a four-byte transfer with unsupported command
            0xe280_0001,
        ],
        5,
        Cause::Device(DeviceFault::UnsupportedCommand(0x42)),
    );
}

/// Keep one real scheduler per execution path. The synthetic programs define
/// the expected effects independently of the comparison between paths.
struct Pair {
    reference: Machine,
    compiled: Machine,
}

impl Pair {
    fn new(arm9: &[u32], arm7: &[u32]) -> Self {
        Self {
            reference: system(arm9, arm7, false),
            compiled: system(arm9, arm7, true),
        }
    }

    fn check(&self) {
        let a = &self.reference;
        let b = &self.compiled;
        assert_eq!(
            (a.cycles(), a.frames(), a.a.credit, a.b.credit),
            (b.cycles(), b.frames(), b.a.credit, b.b.credit)
        );
        assert_eq!(
            (a.a.cpu.spsr(), a.b.cpu.spsr()),
            (b.a.cpu.spsr(), b.b.cpu.spsr())
        );
        for (x, y) in a.cores().iter().zip(b.cores()) {
            assert_eq!(x.regs, y.regs, "cycle {}", a.cycles());
            assert_eq!(
                (x.cpsr, x.sleep, x.mask, x.flags, x.master),
                (y.cpsr, y.sleep, y.mask, y.flags, y.master)
            );
            assert_eq!(
                (x.instructions, x.interrupts, x.calls),
                (y.instructions, y.interrupts, y.calls)
            );
        }
        assert_eq!(a.hw.delay, b.hw.delay);
        assert_eq!(a.hw.wait_mask, b.hw.wait_mask);
        for p in 0..2 {
            assert!(
                a.hw.io[p][..] == b.hw.io[p][..],
                "I/O registers cpu {p} at {}",
                a.cycles()
            );
        }
    }

    fn tick(&mut self, n: u32) -> [CoreState; 2] {
        let before = self.reference.cycles();
        self.reference.interval(n).unwrap();
        self.compiled.interval(n).unwrap();
        assert_eq!(self.reference.cycles(), before + u64::from(n));
        self.check();
        self.compiled.cores()
    }

    fn finish(&self) {
        self.check();
        assert!(self.reference.hw.mem.bytes == self.compiled.hw.mem.bytes);
        assert_eq!(self.reference.translation_stats(), [Stats::default(); 2]);
        for stats in self.compiled.translation_stats() {
            assert!(stats.compiled > 0 && stats.blocks > 0);
        }
    }
}

fn timer_program(nine: bool) -> [u32; 24] {
    let mut code = [
        0xe3a0_4301, // mov r4,#0x04000000
        0xe59f_5050, // load vector slot
        0xe28f_6030, // adr r6,handler
        0xe585_6000, // str r6,[r5]
        0xe3a0_7008, // IE = timer 0
        0xe584_7210,
        0xe3a0_8001, // IME = 1
        0xe584_8208,
        0xe59f_9030, // load timer control with reload
        0xe584_9100, // str r9,[r4,#0x100]
        0xe3a0_103f, // mov r1,#63
        0xe151_0001, // cmp r1,r1 (Z=1,C=1)
        0xee07_0f90, // CP15 wait for interrupt
        0xe28a_a001, // add r10,r10,#1
        HALT,
        0xe120_0070, // guard
        0xe3a0_0000, // handler: stop the timer
        0xe584_0100,
        0xe584_7214, // acknowledge timer interrupt
        0xe3b0_10ed, // clobber r1 and flags
        0xe3a0_c012, // clobber r12
        0xe12f_ff1e, // bx lr
        0x00c0_ffc0, // interrupt every 64 bus clocks
        0x0300_3ffc,
    ];
    if !nine {
        code[10..16].copy_from_slice(&[
            0xe28f_1001, // add r1,pc,#1
            0xe12f_ff11, // bx r1
            0x4289_213f, // movs r1,#63 ; cmp r1,r1
            0x46c2_df06, // swi #6 ; mov r10,r8
            0x46c0_df06, // swi #6 ; nop
            0x46c0_46c0,
        ]);
        code[23] = 0x0380_fffc;
    }
    code
}

#[test]
fn timer_irq_returns_to_both_arm_and_thumb_with_banked_stacks() {
    let mut pair = Pair::new(&timer_program(true), &timer_program(false));
    // Both programs finish setup and sleep inside the first bus quantum.
    let before = pair.tick(32);
    let next = [NINE + 0x34, SEVEN + 0x36];
    let entries = [NINE, SEVEN];
    let irq_sp = [0x0300_3f80_u32, 0x0380_ff80];
    for (i, c) in before.iter().enumerate() {
        assert!(c.sleep && c.master);
        assert_eq!((c.mask, c.flags, c.regs[15]), (8, 0, next[i]));
        assert_eq!(c.cpsr, 0x6000_001f | ((i as u32) << 5));
    }
    for c in pair.tick(31) {
        assert!(c.sleep);
        assert_eq!((c.interrupts, c.flags), (0, 0));
    }
    for c in pair.tick(1) {
        assert!(c.sleep);
        assert_eq!((c.interrupts, c.flags), (0, 8));
    }
    assert_eq!(pair.compiled.cycles(), 64);
    let entering = pair.tick(1);
    for (i, c) in entering.iter().enumerate() {
        assert!(!c.sleep);
        assert_eq!((c.interrupts, c.regs[15]), (1, entries[i] + 0x40));
        assert_eq!(c.cpsr, 0x6000_0092);
        assert_eq!(c.regs[13], irq_sp[i] - 24);
        assert_eq!(c.regs[14], if i == 0 { 0xffff_0100 } else { 0x100 });
        let saved_lr = if i == 0 {
            pair.compiled.peek::<true>(irq_sp[i] - 4, 4)
        } else {
            pair.compiled.peek::<false>(irq_sp[i] - 4, 4)
        };
        assert_eq!(saved_lr, Some(next[i] + 4));
    }
    // Entry costs 12 local cycles. The ARM9 services the request at twice
    // the ARM7 rate, which also exercises the carried instruction debt.
    assert_eq!((pair.compiled.a.credit, pair.compiled.b.credit), (-10, -11));
    let midway = pair.tick(10);
    assert_eq!((midway[0].flags, midway[1].flags), (0, 8));
    assert_eq!(
        (midway[0].regs[15], midway[1].regs[15]),
        (0xffff_0100, SEVEN + 0x40)
    );
    let returning = pair.tick(1);
    assert_eq!(returning[0].regs, before[0].regs);
    assert_eq!(returning[0].cpsr, before[0].cpsr);
    pair.tick(10);
    let returning = pair.tick(1);
    assert_eq!(returning[1].regs, before[1].regs);
    assert_eq!(returning[1].cpsr, before[1].cpsr);
    let after = pair.tick(16);
    for (i, c) in after.iter().enumerate() {
        assert!(c.sleep);
        assert_eq!((c.flags, c.interrupts, c.regs[10]), (0, 1, 1));
        assert_eq!(c.regs[13..15], before[i].regs[13..15]);
        assert_eq!(c.cpsr, before[i].cpsr);
        assert_eq!(c.calls[6], (i + 1) as u32);
    }
    pair.finish();
}

const SHARED: u32 = MAIN + 0x3000;
const PATCH: u32 = NINE + 0x54;
const ALIAS: u32 = PATCH + 0x40_0000;
const UPDATED: u32 = 0xe288_8009;

fn fifo_exchange(delay: u32, send: bool) {
    // IRQ18 receives a pointer into main RAM. The two BL instructions
    // target the very same ARM9 address on either side of the interrupt.
    let arm9 = [
        0xe3a0_4301, // r4 = I/O base
        0xe3a0_0b21,
        0xe584_0184, // enable FIFO and receive IRQ
        0xe3a0_0701,
        0xe584_0210, // IE = 1 << 18
        0xe3a0_0001,
        0xe584_0208, // IME = 1
        0xe59f_003c,
        0xe28f_1018,
        0xe580_1000, // install handler
        0xeb00_0009,
        HALT,        // call patch before the DMA
        0xeb00_0007, // call patch after the IRQ
        0xe596_3004,
        0xe586_8008,
        HALT, // read payload then publish result
        0xe59f_5014,
        0xe595_6000, // handler: r6 = FIFO receive
        0xe3a0_0701,
        0xe584_0214,
        0xe12f_ff1e, // acknowledge, bx lr
        0xe288_8001,
        0xe12f_ff1e, // patch: add r8,r8,#1 ; bx lr
        0x0410_0000,
        0x0300_3ffc,
    ];
    let arm7 = [
        0xe3a0_0000 | delay,
        0xef03_0000, // wait 4*delay local clocks
        0xe3a0_4301,
        0xe3a0_0902,
        0xe584_0184, // FIFO on
        0xe59f_5030,
        0xe3a0_6066,
        0xe585_6004, // [shared+4] = 0x66
        0xe28f_0018,
        0xe584_00b0, // DMA0 source
        0xe59f_1014,
        0xe584_10b4, // DMA0 destination (physical alias)
        0xe59f_2010,
        0xe584_20b8,                           // immediate word transfer, request IRQ8
        if send { 0xe584_5188 } else { HALT }, // FIFO send
        HALT,
        UPDATED,
        ALIAS,
        0xc400_0001,
        SHARED,
    ];
    let mut pair = Pair::new(&arm9, &arm7);
    let [a, _] = pair.tick(16);
    assert!(a.sleep);
    assert_eq!((a.regs[8], a.flags, a.interrupts), (1, 0, 0));
    assert_eq!(pair.compiled.peek::<true>(PATCH, 4), Some(0xe288_8001));
    let [a, b] = pair.tick(13 + 4 * (delay - 1));
    assert_eq!((a.flags, b.flags), (0, 0));
    assert_eq!(pair.compiled.peek::<false>(ALIAS, 4), Some(0xe288_8001));
    let [a, b] = pair.tick(2);
    assert_eq!((a.flags, b.flags), (0, 1 << 8));
    for m in [&pair.reference, &pair.compiled] {
        assert_eq!(m.peek::<true>(PATCH, 4), Some(UPDATED));
        assert_eq!(m.peek::<false>(ALIAS, 4), Some(UPDATED));
        assert_eq!(m.peek::<true>(SHARED + 4, 4), Some(0x66));
    }
    let [a, _] = pair.tick(1);
    assert_eq!((a.regs[8], a.interrupts), (1, 0));
    assert_eq!(a.flags, if send { 1 << 18 } else { 0 });
    assert_eq!(
        pair.compiled.register9(0x184),
        Some(if send { 0x8401 } else { 0x8501 })
    );
    for n in [1, 3, 7, 5, 16, 64] {
        pair.tick(n);
    }
    let [a, b] = pair.compiled.cores();
    assert!(a.sleep && b.sleep);
    assert_eq!(a.flags, 0);
    assert_eq!(pair.compiled.register9(0x184), Some(0x8501));
    let invalidations = pair.compiled.translation_stats()[0].invalidations;
    if send {
        assert_eq!(
            (a.regs[3], a.regs[6], a.regs[8], a.interrupts),
            (0x66, SHARED, 10, 1)
        );
        assert_eq!(pair.compiled.peek::<false>(SHARED + 8, 4), Some(10));
        assert!(invalidations > 0);
    } else {
        // A missing producer leaves the receiver idle, not spuriously awake.
        assert_eq!((a.regs[8], a.interrupts), (1, 0));
        assert_eq!(pair.compiled.peek::<false>(SHARED + 8, 4), Some(0));
        assert_eq!(invalidations, 0);
    }
    pair.finish();
}

#[test]
fn arm7_dma_changes_cached_arm9_code_before_the_fifo_signal() {
    fifo_exchange(1, true);
    fifo_exchange(9, true);
    fifo_exchange(1, false);
}

#[test]
fn hblank_dma_collects_visible_lines_and_vblank_dma_fires_once() {
    // DMA0 repeatedly copies VCOUNT to consecutive halfwords during HBlank.
    // DMA1 copies VCOUNT once on entry into VBlank.
    let program = [
        0xe3a0_4301,
        0xe59f_0028,
        0xe59f_1028,
        0xe59f_2028,
        0xe584_00b0,
        0xe584_10b4,
        0xe584_20b8,
        0xe281_1c02,
        0xe59f_2018,
        0xe584_00bc,
        0xe584_10c0,
        0xe584_20c4,
        HALT,
        0x0400_0006,
        SHARED,
        0xd300_0001,
        0xc800_0001,
    ];
    let mut pair = Pair::new(&program, &[HALT]);
    for m in [&mut pair.reference, &mut pair.compiled] {
        m.frame(0, None, false).unwrap();
        assert_eq!(m.cycles(), 263 * 2130);
        for line in 0..192 {
            assert_eq!(m.peek::<false>(SHARED + line * 2, 2), Some(line));
        }
        assert_eq!(m.peek::<false>(SHARED + 384, 2), Some(0));
        assert_eq!(m.peek::<false>(SHARED + 512, 2), Some(192));
        assert_eq!(m.cores()[0].flags, 0x300);
        assert_eq!(m.register9(0xb8).unwrap() >> 31, 1);
        assert_eq!(m.register9(0xc4).unwrap() >> 31, 0);
    }
    pair.finish();
}

#[test]
fn timer_quantization_matches_both_paths_and_stays_within_a_slice() {
    // The setup before the timer store costs 16 local CPU clocks. With one
    // bus clock per step the timer starts at 8 (ARM9) or 16 (ARM7).
    // Coarser scheduling may round both start and observation boundaries.
    for step in [1_u32, 3, 7, 32] {
        let mut pair = Pair::new(&timer_program(true), &timer_program(false));
        let mut edge = [None, None];
        while pair.compiled.cycles() < 112 && edge.contains(&None) {
            for (p, state) in pair.tick(step).iter().enumerate() {
                if state.flags & 8 != 0 && edge[p].is_none() {
                    edge[p] = Some(pair.compiled.cycles());
                }
            }
        }
        let edge = edge.map(Option::unwrap);
        println!("slice={step} first_timer_flag={edge:?}");
        for (observed, expected) in edge.into_iter().zip([72, 80]) {
            assert!(observed.abs_diff(expected) < u64::from(step));
        }
        pair.finish();
    }
}

#[test]
fn card_id_reaches_shared_ram_by_dma_once_at_the_deadline() {
    // Program DMA0 for one word from the card port. Enable the card IRQ,
    // issue an ID request, then halt with interrupts masked at the device.
    let arm9 = [
        0xe3a0_4301,
        0xe59f_002c,
        0xe59f_102c,
        0xe59f_202c,
        0xe584_00b0,
        0xe584_10b4,
        0xe584_20b8,
        0xe3a0_0903,
        0xe584_01a0, // AUXSPICNT
        0xe3a0_00b8,
        0xe584_01a8, // command
        0xe3a0_0487,
        0xe584_01a4, // one word, fast clock
        HALT,
        0x0410_0010,
        SHARED,
        0xec00_0001,
    ];
    let mut pair = Pair::new(&arm9, &[HALT]);
    pair.tick(32);
    pair.tick(27);
    for m in [&pair.reference, &pair.compiled] {
        assert_eq!((m.words_read(), m.cores()[0].flags), (0, 0));
        assert_eq!(m.peek::<false>(SHARED, 4), Some(0));
        assert_eq!(m.register9(0x1a4).unwrap() >> 31, 1);
    }
    for slice in [1, 32, 64] {
        pair.tick(slice);
        for m in [&pair.reference, &pair.compiled] {
            assert_eq!(m.words_read(), 1);
            assert_eq!(m.peek::<false>(SHARED, 4), Some(ID));
            assert_eq!(m.cores()[0].flags, (1 << 8) | (1 << 19));
            assert_eq!(m.register9(0x1a4).unwrap() & 0x8080_0000, 0);
            assert_eq!(m.register9(0xb8).unwrap() >> 31, 0);
        }
    }
    pair.finish();
}
