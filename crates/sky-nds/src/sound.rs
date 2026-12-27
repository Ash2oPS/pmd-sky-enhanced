//! ARM7 sound channels and the stereo DAC. Playback reads guest RAM only.
//! No host audio device, sequence parser, file access or host time dependency.

use crate::memory::Memory;

mod adpcm;
mod channel;
use channel::Channel;

const BUS_HZ: u64 = 33_513_982;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AudioProfile {
    Original,
    #[default]
    Enhanced,
    EnhancedPlus,
}

impl AudioProfile {
    pub fn rate(self) -> u64 {
        match self {
            Self::Original => 32_768,
            Self::Enhanced | Self::EnhancedPlus => 48_000,
        }
    }
}
const CHANNELS: usize = 16;
const BASE: usize = 0x400;
const STRIDE: usize = 16;
const QUEUE_FRAMES: usize = 4096;

/// The host can drain or discard audio without changing guest channel state.
pub struct Sound {
    profile: AudioProfile,
    previous: [i32; 2],
    channels: [Channel; CHANNELS],
    active: u16,
    cycle: u64,
    next_tick: u64,
    phase: u64,
    output: Output,
}

impl Default for Sound {
    fn default() -> Self {
        Self::new()
    }
}

impl Sound {
    pub fn new() -> Self {
        Self::with_profile(AudioProfile::default())
    }

    pub fn with_profile(profile: AudioProfile) -> Self {
        Self {
            profile,
            previous: [0; 2],
            channels: std::array::from_fn(|_| Channel::default()),
            active: 0,
            cycle: 0,
            next_tick: u64::MAX,
            phase: 0,
            output: Output::new(),
        }
    }

    /// Switch output between blocks. Anchor the new sample grid to the same
    /// bus epoch without touching channel timers, decoder history or RAM.
    pub fn set_profile(&mut self, profile: AudioProfile) {
        if self.profile != profile {
            self.clear_samples();
            self.previous = [0; 2];
            self.phase = (self.cycle % BUS_HZ) * profile.rate() % BUS_HZ;
            self.profile = profile;
        }
    }

    /// Notify after merging a byte, halfword or word into the ARM7 I/O page.
    /// The caller passes the original or word-aligned page offset.
    pub fn on_write(&mut self, offset: usize, regs: &[u8]) {
        if !(BASE..0x500).contains(&offset) {
            // Global controls are sampled at the next DAC output.
            return;
        }
        let index = (offset - BASE) / STRIDE;
        let base = BASE + index * STRIDE;
        let Some(block) = regs.get(base..base + STRIDE) else {
            return;
        };
        let ch = &mut self.channels[index];
        ch.configure(index, block, self.cycle);
        let mask = 1 << index;
        if ch.audible_or_running() {
            self.active |= mask;
            self.next_tick = self.next_tick.min(ch.next_tick());
        } else {
            self.active &= !mask;
        }
    }

    /// Advance once per interval of shared bus cycles, even if host audio is muted.
    #[inline]
    pub fn advance(&mut self, n: u32, regs: &mut [u8], mem: &Memory) {
        let end = self.cycle + u64::from(n);
        let total = self.phase + u64::from(n) * self.profile.rate();
        if total >= BUS_HZ {
            self.render(total / BUS_HZ, regs, mem);
            self.phase = total % BUS_HZ;
        } else {
            self.phase = total;
        }
        if end >= self.next_tick {
            self.clock_to(end, regs, mem);
        }
        self.cycle = end;
    }

    fn render(&mut self, frames: u64, regs: &mut [u8], mem: &Memory) {
        let control = read16(regs, 0x500);
        let bias = i64::from(read16(regs, 0x504) & 0x3ff);
        // No register writes occur within one call. Catch up across discarded
        // frames in one step and retain only the most recent bounded window.
        // Prime the two-tap filter even when older output was discarded.
        let warmup = u64::from(self.profile == AudioProfile::EnhancedPlus);
        let skip = frames.saturating_sub(QUEUE_FRAMES as u64 + warmup);
        for frame in skip + 1..=frames {
            let at = self.cycle + (frame * BUS_HZ - self.phase).div_ceil(self.profile.rate());
            if at >= self.next_tick {
                self.clock_to(at, regs, mem);
            }
            let pair = self.mix(control, bias, at);
            self.output.push(pair);
        }
    }

    fn clock_to(&mut self, at: u64, regs: &mut [u8], mem: &Memory) {
        let mut next = u64::MAX;
        let mut mask = self.active;
        while mask != 0 {
            let index = mask.trailing_zeros() as usize;
            mask &= mask - 1;
            let ch = &mut self.channels[index];
            if at >= ch.next_tick() {
                if ch.advance(at, mem)
                    && let Some(control) = regs.get_mut(BASE + index * STRIDE + 3)
                {
                    *control &= 0x7f;
                }
                if !ch.audible_or_running() {
                    self.active &= !(1 << index);
                }
            }
            next = next.min(ch.next_tick());
        }
        self.next_tick = next;
    }

    fn mix(&mut self, control: u16, bias: i64, at: u64) -> [i16; 2] {
        let master = factor(control as u8);
        if self.active == 0 || control & 0x8000 == 0 || master == 0 {
            self.previous = [0; 2];
            return [0; 2];
        }
        // Direct outputs 1 and 3 remain selectable even when excluded from the mix.
        let mut mixer = [0_i32; 2];
        let mut ch1 = [0; 2];
        let mut ch3 = [0; 2];
        let mut mask = self.active;
        while mask != 0 {
            let index = mask.trailing_zeros() as usize;
            mask &= mask - 1;
            let pair = self.channels[index].stereo(at, self.profile != AudioProfile::Original);
            if index == 1 {
                ch1 = pair;
                if control & 0x1000 != 0 {
                    continue;
                }
            } else if index == 3 {
                ch3 = pair;
                if control & 0x2000 != 0 {
                    continue;
                }
            }
            mixer[0] += pair[0];
            mixer[1] += pair[1];
        }
        let pair: [i32; 2] = std::array::from_fn(|side| {
            let selected = match (control >> (8 + 2 * side)) & 3 {
                0 => mixer[side],
                1 => ch1[side],
                2 => ch3[side],
                _ => ch1[side] + ch3[side],
            };
            let scaled = i64::from(selected) * master;
            if self.profile != AudioProfile::Original {
                // Keep all 16 output bits and headroom for the optional filter.
                return ((scaled + (1 << 14)) >> 15) as i32;
            }
            let level = scaled >> 21;
            let dac = (level + bias).clamp(0, 1023);
            // Suppress the bias itself: the host expects signed, zero-centered PCM.
            ((dac - bias) * 64).clamp(i16::MIN.into(), i16::MAX.into()) as i32
        });
        self.process(pair)
    }

    fn process(&mut self, pair: [i32; 2]) -> [i16; 2] {
        let mut out = pair;
        if self.profile == AudioProfile::EnhancedPlus {
            // A mild treble roll-off (-1.16 dB at Nyquist) and 12.5% wider
            // side signal. Keep the centre unchanged and saturate only once.
            let previous = std::mem::replace(&mut self.previous, pair);
            let [l, r] = std::array::from_fn(|i| (15 * pair[i] + previous[i]) / 16);
            let side = (l - r) / 16;
            out = [l + side, r - side];
        }
        out.map(|s| s.clamp(i16::MIN.into(), i16::MAX.into()) as i16)
    }

    /// Interleaved left/right signed PCM, at the selected profile rate. Oldest frames expire first.
    pub fn samples(&self) -> &[i16] {
        self.output.samples()
    }

    /// Acknowledge the queued samples only. Preserve channel clocks and output phase.
    pub fn clear_samples(&mut self) {
        self.output.frames = 0;
        self.output.next = 0;
    }
}

fn read16(bytes: &[u8], at: usize) -> u16 {
    bytes
        .get(at..at + 2)
        .map_or(0, |p| u16::from_le_bytes([p[0], p[1]]))
}

// The encoded value 127 means unity, not 127/128.
fn factor(n: u8) -> i64 {
    match n & 127 {
        127 => 128,
        v => i64::from(v),
    }
}

// A mirrored ring gives the consumer one contiguous slice without a drain copy.
struct Output {
    data: Box<[i16]>,
    next: usize,
    frames: usize,
}

impl Output {
    fn new() -> Self {
        Self {
            data: vec![0; QUEUE_FRAMES * 4].into_boxed_slice(),
            next: 0,
            frames: 0,
        }
    }

    fn push(&mut self, pair: [i16; 2]) {
        let at = 2 * self.next;
        let mirror = at + QUEUE_FRAMES * 2;
        self.data[at..at + 2].copy_from_slice(&pair);
        self.data[mirror..mirror + 2].copy_from_slice(&pair);
        self.next = (self.next + 1) % QUEUE_FRAMES;
        self.frames = (self.frames + 1).min(QUEUE_FRAMES);
    }

    fn samples(&self) -> &[i16] {
        let first = (self.next + QUEUE_FRAMES - self.frames) % QUEUE_FRAMES;
        &self.data[2 * first..2 * (first + self.frames)]
    }
}

#[cfg(test)]
mod tests;
