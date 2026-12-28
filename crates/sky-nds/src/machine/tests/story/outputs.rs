//! Ordered private comparisons. No guest values or captures are published.
use super::*;
use sha2::{Digest, Sha256};
use std::io::Read;

#[derive(Default)]
pub(super) struct Outputs {
    audio: Sha256,
    pictures: Sha256,
    states: Sha256,
    pub samples: usize,
    pub captures: usize,
    pub frames: usize,
}

impl Outputs {
    // Match the CLI's externally produced report, hashing a complete little-
    // endian stream per field, including sound between display checkpoints.
    pub fn record(&mut self, m: &Machine, expected: Option<&[u32]>) {
        self.frames += 1;
        assert_eq!(m.frames(), self.frames as u64);
        assert_eq!(m.cycles(), m.frames() * 560190);
        let mut bytes = [0; 4096];
        for chunk in m.samples().chunks(2048) {
            for (dst, sample) in bytes.as_chunks_mut::<2>().0.iter_mut().zip(chunk) {
                dst.copy_from_slice(&sample.to_le_bytes());
            }
            self.audio.update(&bytes[..2 * chunk.len()]);
        }
        self.samples += m.samples().len() / 2;
        let (top, bottom) = m.screens();
        if let Some(pixels) = expected {
            assert!(
                top.iter().chain(bottom).eq(pixels),
                "capture mismatch at {}",
                self.frames
            );
            self.captures += 1;
        }
        if !self.frames.is_multiple_of(60) {
            return;
        }
        self.states.update(m.cycles().to_le_bytes());
        self.states.update(m.words_read().to_le_bytes());
        for c in m.cores() {
            for value in c.regs.into_iter().chain([c.cpsr, c.mask, c.flags]) {
                self.states.update(value.to_le_bytes());
            }
            self.states.update([c.sleep as u8, c.master as u8]);
            self.states.update(c.instructions.to_le_bytes());
            self.states.update(c.interrupts.to_le_bytes());
        }
        for pixels in [top, bottom] {
            for chunk in pixels.chunks(1024) {
                for (dst, px) in bytes.as_chunks_mut::<4>().0.iter_mut().zip(chunk) {
                    dst.copy_from_slice(&px.to_le_bytes());
                }
                self.pictures.update(&bytes[..4 * chunk.len()]);
            }
        }
    }

    pub fn finish(self, m: &Machine, root: &Path, slot: &str) {
        let dir = root
            .join("target/evidence/qa-slot/profiles/local/saves")
            .join(slot);
        let origin = dir.join("g00000000000000000001/save.sav");
        let expected = crate::storage::check_trial(&origin).expect("invalid reference generation");
        assert!(
            m.save_idle() && m.save() == expected.raw(),
            "working EEPROM differs from reference"
        );
        let report = format!(
            "checks={} pixels={:x} audio={:x} states={:x} save={:x}",
            self.frames / 60,
            self.pictures.finalize(),
            self.audio.finalize(),
            self.states.finalize(),
            Sha256::digest(m.save())
        );
        let mut log = String::new();
        sky_inspect::open_read_only(root.join("result.log"))
            .unwrap()
            .take(1 << 20)
            .read_to_string(&mut log)
            .unwrap();
        assert!(log.lines().any(|line| line == "opened_generation=0"));
        assert!(
            log.lines()
                .any(|line| line == "closed_generation=1 dirty=false")
        );
        assert!(
            log.lines().any(|line| line == report),
            "ordered reference mismatch"
        );
    }
}
