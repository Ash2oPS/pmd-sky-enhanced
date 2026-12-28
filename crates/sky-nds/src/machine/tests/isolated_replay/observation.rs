use super::*;

// Keep only the simulation's own working EEPROM. No path, slot or writer is
// attached. Reads for comparison are limited to the designated captures.
pub(super) struct Trial<'a> {
    machine: Machine,
    case: &'a Case,
    pixels: Sha256,
    sound: Sha256,
    state: Sha256,
    writes: usize,
}

impl<'a> Trial<'a> {
    pub(super) fn new(mut machine: Machine, case: &'a Case) -> Self {
        assert!(machine.fingerprint() == case.context.content);
        assert!(machine.load_save(case.source.raw()));
        assert_eq!(machine.revision(), 1);
        assert!(machine.save() == case.source.raw());
        Self {
            machine,
            case,
            pixels: Sha256::new(),
            sound: Sha256::new(),
            state: Sha256::new(),
            writes: 0,
        }
    }

    pub(super) fn steps(&self) -> usize {
        self.machine.frames() as usize
    }

    pub(super) fn step(&mut self, keys: u16) -> u64 {
        let m = &mut self.machine;
        let revision = m.revision();
        assert!(m.frame(keys, None, true).is_ok());
        let frame = m.frames() as usize;
        if m.revision() != revision {
            self.writes += 1;
            assert!(self.case.consumed.is_some() && m.completed_write().is_some());
        }
        let mut state = Sha256::new();
        // Include the actual guest button register. A changed input can be
        // visible here even when guest code doesn't poll it in this frame.
        state.update((m.hw.io[0].w(0x130) as u16).to_le_bytes());
        state.update(m.revision().to_le_bytes());
        let sample = frame.is_multiple_of(60);
        let mut append = |data: &[u8]| {
            state.update(data);
            if sample {
                self.state.update(data);
            }
        };
        append(&m.cycles().to_le_bytes());
        append(&m.words_read().to_le_bytes());
        for cpu in m.cores() {
            for value in cpu.regs.into_iter().chain([cpu.cpsr, cpu.mask, cpu.flags]) {
                append(&value.to_le_bytes());
            }
            append(&[cpu.sleep as u8, cpu.master as u8]);
            append(&cpu.instructions.to_le_bytes());
            append(&cpu.interrupts.to_le_bytes());
        }
        let mut buffer = [0; 4096];
        for samples in m.samples().chunks(2048) {
            for (dst, s) in buffer.as_chunks_mut::<2>().0.iter_mut().zip(samples) {
                *dst = s.to_le_bytes();
            }
            self.sound.update(&buffer[..samples.len() * 2]);
            state.update(&buffer[..samples.len() * 2]);
        }
        let (a, b) = m.screens();
        if sample {
            for screen in [a, b] {
                for block in screen.chunks(1024) {
                    for (dst, px) in buffer.as_chunks_mut::<4>().0.iter_mut().zip(block) {
                        *dst = px.to_le_bytes();
                    }
                    self.pixels.update(&buffer[..block.len() * 4]);
                    state.update(&buffer[..block.len() * 4]);
                }
            }
        }
        if self.case.checks.contains(&frame) {
            let reference = menu_video::capture(&self.case.captures.join(format!("{frame}.bmp")));
            let mismatch = a.iter().chain(b).zip(&reference).position(|(x, y)| x != y);
            assert_eq!(mismatch, None, "frame {frame}");
        }
        u64::from_le_bytes(*state.finalize().first_chunk::<8>().unwrap())
    }

    pub(super) fn finish(&self) -> u64 {
        assert_eq!(self.steps(), self.case.steps());
        assert_eq!(self.writes, usize::from(self.case.consumed.is_some()));
        let expected = self.case.consumed.as_ref().unwrap_or(&self.case.source);
        assert!(self.machine.save_idle() && self.machine.save() == expected.raw());
        let save = Sha256::digest(self.machine.save());
        let computed = format!(
            "checks={} pixels={:x} audio={:x} states={:x} save={:x}",
            self.steps() / 60,
            self.pixels.clone().finalize(),
            self.sound.clone().finalize(),
            self.state.clone().finalize(),
            save
        );
        assert!(computed == self.case.report, "CLI resume digests diverge");
        u64::from_le_bytes(*save.first_chunk::<8>().unwrap())
    }
}
