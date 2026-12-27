use crate::backends::{Fault, State, native};
use crate::dispatch::{ENGINES, Engine, Program, Slot};
use crate::isa::{C, IMAGES, MAX_BATCH, Mode, N, V, Z, decode};

pub const TRIALS: u32 = 1024;

pub fn initial_state() -> State {
    let mut s = State::default();
    s.regs[2] = 7;
    s.regs[3] = 3;
    s.regs[6] = 12;
    s.ram[0] = 10;
    s.ram[2] = 42;
    s.ram[4] = 38;
    s
}

// Expected register, memory and flag values derived independently from the
// fixture descriptions. This also covers errors shared by both emitters.
pub fn known_answers() {
    for engine in ENGINES {
        for (i, image) in IMAGES.into_iter().enumerate() {
            let mut input = initial_state();
            let (regs, flags, extra) = match i {
                0 => {
                    input.ram[0] = u32::MAX - 16;
                    input.ram[4] = 0x8000_0000;
                    ([0, 0x7fff_fff9, 8, 3], C | V, 0)
                }
                1 => {
                    input.ram[0] = 4;
                    input.ram[4] = 0x7fff_fff5;
                    ([u32::MAX, 0x8000_0000, 6, 3], N | V, 0x8000_0000)
                }
                2 => ([33, 19, 8, 0], Z | C, 42),
                3 => ([0xffff_ffed, 69, 0, 16], 0, 42),
                _ => unreachable!(),
            };
            let mut expected = input;
            expected.regs[..4].copy_from_slice(&regs);
            expected.flags = flags;
            expected.ram[0] = regs[0];
            expected.ram[2] = extra;
            expected.ram[4] = regs[1];
            Program::load(image)
                .unwrap()
                .run(engine, &mut input, 1)
                .unwrap();
            assert_eq!(input, expected, "bank {i} on {engine:?}");
        }
    }
}

pub fn reject_invalid_inputs() {
    for arm in [
        0,
        0xe290_0101,
        0xe290_8001,
        0xe59f_0000,
        0xe5b7_0000,
        0xe557_0004,
        0xe12f_ff10,
    ] {
        assert_eq!(decode(Mode::Arm, arm), None);
    }
    for thumb in [0, 0x1_3017, 0x4770, 0xffff, 0x7000] {
        assert_eq!(decode(Mode::Thumb, thumb), None);
    }
    // Exactly four classes of 2^11 Thumb encodings are supported.
    for word in 0..=u32::from(u16::MAX) {
        let accepted = matches!(word, 0x3000..=0x3fff | 0x6000..=0x6fff);
        assert_eq!(decode(Mode::Thumb, word).is_some(), accepted, "{word:#06x}");
    }

    let p = Program::load(IMAGES[0]).unwrap();
    let mut state = initial_state();
    for count in [0, MAX_BATCH + 1, u32::MAX] {
        for engine in ENGINES {
            assert_eq!(p.run(engine, &mut state, count), Err(Fault::Batch));
        }
        assert_eq!(native::run(&mut state, 0, count), Err(Fault::Batch));
    }
    assert_eq!(
        native::run(&mut state, IMAGES.len(), 1),
        Err(Fault::InvalidBank)
    );
    assert_eq!(state, initial_state());

    for engine in ENGINES {
        for bad in [1, 2, 3, 64, u32::MAX] {
            let mut s = initial_state();
            s.regs[7] = bad;
            let before = s;
            assert_eq!(p.run(engine, &mut s, 1), Err(Fault::Address(bad)));
            assert_eq!(s, before);
        }
        // A failed second load keeps earlier writes, without executing the tail.
        let mut s = initial_state();
        s.regs[6] = 60;
        assert_eq!(p.run(engine, &mut s, 2), Err(Fault::Address(64)));
        assert_eq!((s.ram[0], s.ram[4]), (27, 38));
        // A 32-bit guest address wraps before the bounds check.
        let mut alias = initial_state();
        alias.regs[6] = 0xffff_fffc;
        p.run(engine, &mut alias, 1).unwrap();
        assert_eq!(alias.ram[0], 20);
        // A skipped STRVS does not touch the bus. Taken, it must fault.
        let mut conditional = initial_state();
        conditional.regs[7] = 60;
        p.run(engine, &mut conditional, 1).unwrap();
        conditional.ram[4] = 0x8000_0000;
        assert_eq!(p.run(engine, &mut conditional, 1), Err(Fault::Address(68)));
        assert_eq!(conditional.flags, C | V);
    }
}

pub fn overlay_changes() {
    for engine in ENGINES {
        let mut slot = Slot::default();
        let mut state = initial_state();
        let a = slot.activate(IMAGES[0]).unwrap();
        let b = slot.activate(IMAGES[1]).unwrap();
        assert_eq!(a.pc, b.pc);
        assert_eq!(slot.call(a, engine, &mut state), Err(Fault::StaleEntry));
        slot.call(b, engine, &mut state).unwrap();
        assert_eq!(state.ram[0], 5);
        let a2 = slot.activate(IMAGES[0]).unwrap();
        assert_eq!(slot.call(a, engine, &mut state), Err(Fault::StaleEntry));
        let mut interior = a2;
        interior.pc += 4;
        assert_eq!(
            slot.call(interior, engine, &mut state),
            Err(Fault::StaleEntry)
        );

        let mut altered = IMAGES[0];
        altered.words[1] = 0xe290_0003; // same prefix, ADDS #3 instead of #17
        assert_eq!(Program::load(altered).unwrap().compiled_bank(), None);
        let changed = slot.activate(altered).unwrap();
        slot.call(changed, engine, &mut state).unwrap();
        assert_eq!(state.ram[0], 8);
        altered.words[1] = 0;
        assert_eq!(slot.activate(altered), Err(Fault::Unsupported(1)));
        assert_eq!(
            slot.call(changed, engine, &mut state),
            Err(Fault::StaleEntry)
        );
        let thumb = slot.activate(IMAGES[2]).unwrap();
        slot.call(thumb, engine, &mut state).unwrap();
        assert_eq!(state.ram[0], 31);
    }
}

pub fn differential() {
    let mut seed = 0xd5be_1234u32;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        seed
    };
    for (bank, image) in IMAGES.into_iter().enumerate() {
        let program = Program::load(image).unwrap();
        // A comparison that accidentally took the fallback on both sides is vacuous.
        assert_eq!(program.compiled_bank(), Some(bank));
        for trial in 0..TRIALS {
            let mut input = State::default();
            for cell in input.regs.iter_mut().chain(input.ram.iter_mut()) {
                *cell = next();
            }
            // Mix aliasing, legal boundaries, unaligned addresses and late faults.
            input.regs[6] = (next() >> 24) % 16 * 4;
            input.regs[7] = (next() >> 24) % 16 * 4 + u32::from(trial % 19 == 0);
            input.flags = next() & (N | Z | C | V);
            if trial % 3 == 0 {
                let edges = [0, 1, 7, 0x7fff_fffe, 0x8000_0000, u32::MAX - 16, u32::MAX];
                for cell in &mut input.ram {
                    *cell = edges[next() as usize % edges.len()];
                }
            }
            let count = [1, 2, 7, MAX_BATCH][trial as usize % 4];
            let mut expected = input;
            let result = program.run(Engine::Interpreter, &mut expected, count);
            for engine in [Engine::Rust, Engine::C] {
                let mut actual = input;
                let status = program.run(engine, &mut actual, count);
                assert_eq!(
                    (status, actual),
                    (result, expected),
                    "{engine:?} bank={bank} trial={trial}"
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn hand_calculated_results() {
        super::known_answers()
    }

    #[test]
    fn malformed_instructions_and_illegal_accesses() {
        super::reject_invalid_inputs()
    }

    #[test]
    fn stale_entries_and_modified_code() {
        super::overlay_changes()
    }

    #[test]
    fn compare_all_backends() {
        super::differential()
    }
}
