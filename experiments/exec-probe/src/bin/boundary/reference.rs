//! One tick at a time. Latch the fetched word until its retirement.
//! Only the exact words below are part of this synthetic machine.
use super::ir::Bus;
use super::model::*;

fn fetch(s: &State, edit: Edit) -> Result<u32, Fault> {
    let a = s.resident.bank == Bank::A;
    Ok(match (s.pc.thumb, s.pc.address) {
        (false, 0x1000 | 0x1200) => 0xe597_0000, // LDR r0, [r7]
        (false, 0x1004) => 0xe280_0005,          // ADD r0, r0, #5
        (false, 0x1008 | 0x1208) => 0xe587_0000, // STR r0, [r7]
        (false, 0x100c | 0x1104) => 0xe597_1004, // LDR r1, [r7, #4]
        (false, 0x1010 | 0x1108) => 0xe12f_ff11, // BX r1
        (false, 0x1100) => 0xe597_2008,          // LDR r2, [r7, #8]
        (false, 0x1204) => 0xe280_0007,          // ADD r0, r0, #7
        (true, 0x2000) => 0x6838,                // LDR r0, [r7]
        (true, 0x2002) => {
            if a {
                0x3017
            } else {
                0x381d
            }
        } // ADDS #23 / SUBS #29
        (true, 0x2004 | 0x2008) => 0x6038,       // STR r0, [r7]
        (true, 0x2006) if s.resident.generation > 1 && edit == Edit::Patch => 0x3029,
        (true, 0x2006) if s.resident.generation > 1 && edit == Edit::UnknownWord => {
            return Err(Fault::BadWord(0xde00));
        }
        (true, 0x2006) => {
            if a {
                0x3003
            } else {
                0x3811
            }
        } // ADDS #3 / SUBS #17
        (true, 0x200a) => 0x4710, // BX r2
        _ => return Err(Fault::Missing(s.pc)),
    })
}

fn retire(s: &mut State, word: u32, case: Case) -> Result<(), Fault> {
    let mut next = s.pc;
    next.address += if next.thumb { 2 } else { 4 };
    match word {
        0xe597_0000 | 0x6838 => s.regs[0] = s.data,
        0xe597_1004 => s.regs[1] = case.indirect,
        0xe597_2008 => s.regs[2] = 0x1200,
        0xe587_0000 | 0x6038 => s.data = s.regs[0],
        0xe12f_ff11 => next = Pc::exchange(s.regs[1])?,
        0x4710 => next = Pc::exchange(s.regs[2])?,
        0xe280_0005 | 0xe280_0007 => s.regs[0] = s.regs[0].wrapping_add(word & 255),
        0x3017 | 0x3003 | 0x3029 | 0x381d | 0x3811 => {
            let add = word & 0x800 == 0;
            let immediate = i64::from(word & 255);
            let delta = if add { immediate } else { -immediate };
            let wide = i64::from(s.regs[0]) + delta;
            let signed = i64::from(s.regs[0] as i32) + delta;
            let v = wide as u32;
            s.nzcv = [
                v >> 31 == 1,
                v == 0,
                if add {
                    wide > i64::from(u32::MAX)
                } else {
                    wide >= 0
                },
                i32::try_from(signed).is_err(),
            ];
            s.regs[0] = v;
        }
        _ => return Err(Fault::BadWord(word)),
    }
    s.pc = next;
    Ok(())
}

pub fn run(case: Case, trace: &mut Trace) -> Outcome {
    run_with(case, Edit::Reload, trace)
}

pub fn run_with(case: Case, edit: Edit, trace: &mut impl Recorder) -> Outcome {
    trace.reset();
    let mut s = State::new(case);
    let mut in_flight = None;
    for tick in 0..=LIMIT {
        s.tick = tick;
        if let Some((due, word, source)) = in_flight
            && due == tick
        {
            let at = s.pc;
            retire(&mut s, word, case)?;
            let bus = match word {
                0xe597_0000 | 0x6838 => Bus::ReadData,
                0xe597_1004 => Bus::ReadEntry,
                0xe597_2008 => Bus::ReadReturn,
                0x6038 | 0xe587_0000 => Bus::WriteData,
                _ => Bus::Idle,
            };
            s.record(trace, Event::Retire { at, source, bus });
            in_flight = None;
        }
        if case.actor_at == tick {
            s.actor(trace);
        }
        if case.reload_at == tick {
            s.reload(trace, case.replacement)?;
        }
        if case.irq_at == tick {
            s.raise(trace);
        }
        if in_flight.is_some() {
            continue;
        }
        s.take(trace);
        if s.pc == Pc::STOP {
            return Ok(s);
        }
        let word = fetch(&s, edit)?;
        let memory = matches!(
            word,
            0xe597_0000 | 0xe597_1004 | 0xe597_2008 | 0xe587_0000 | 0x6838 | 0x6038
        );
        let due = tick + if memory { 2 } else { 1 };
        in_flight = Some((due, word, s.pc.thumb.then_some(s.resident)));
    }
    Err(Fault::Deadline)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn out_of_subset_has_no_effect() {
        let mut state = State::new(BASE);
        let before = state;
        assert_eq!(
            retire(&mut state, 0xe1a0_0000, BASE),
            Err(Fault::BadWord(0xe1a0_0000))
        );
        assert_eq!(state, before);
    }
}
