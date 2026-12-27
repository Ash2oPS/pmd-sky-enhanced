//! Per-channel timer, source cursor, loop state and fixed-point stereo gain.

use super::{Memory, adpcm::Decoder, factor, read16};

const LOOP: u8 = 1;
const ONCE: u8 = 2;

#[derive(Default, PartialEq, Eq)]
enum State {
    #[default]
    Off,
    Running,
    Tail,
    Held,
    Stalled,
}

#[derive(Default, PartialEq, Eq)]
enum Format {
    #[default]
    Pcm8,
    Pcm16,
    Adpcm,
    Pulse,
    Noise,
}

#[derive(Default)]
pub(super) struct Channel {
    state: State,
    format: Format,
    hold: bool,
    repeat: u8,
    duty: u8,
    gain: [i64; 2],
    period: u64,
    tick: u64,
    delay: u32,
    address: u32,
    position: u32,
    loop_at: u32,
    end: u32,
    decoder: Option<Decoder>,
    loop_decoder: Decoder,
    noise: u16,
    sample: i16,
    previous: i16,
    interval: u64,
}

impl Channel {
    pub(super) fn configure(&mut self, index: usize, regs: &[u8], now: u64) {
        let control = word(regs, 0);
        let divider = [0, 1, 2, 4][usize::from(regs[1] & 3)];
        let volume = factor(regs[0]) << (4 - divider);
        let pan = factor(regs[2]);
        self.gain = [volume * (128 - pan), volume * pan];
        self.hold = control & 0x8000 != 0;
        self.duty = regs[3] & 7;
        self.period = 2 * (65_536 - u64::from(read16(regs, 8)));
        let was_busy = matches!(self.state, State::Running | State::Stalled)
            || (self.state == State::Tail && self.repeat == 0);
        if control & (1 << 31) != 0 {
            if !was_busy {
                self.start(index, regs, now);
            }
        } else if was_busy || (self.state == State::Held && !self.hold) {
            self.sample = 0;
            self.state = State::Off;
        }
    }

    fn start(&mut self, index: usize, regs: &[u8], now: u64) {
        if !self.hold || !matches!(self.state, State::Tail | State::Held) {
            self.sample = 0;
        }
        self.previous = self.sample;
        self.interval = 0;
        self.position = 0;
        self.decoder = None;
        self.tick = now + self.period;
        self.state = State::Running;
        self.repeat = (regs[3] >> 3) & 3;
        self.address = word(regs, 4) & 0x07ff_fffc;
        let prefix = u32::from(read16(regs, 10));
        let words = word(regs, 12) & 0x003f_ffff;
        self.format = match (regs[3] >> 5) & 3 {
            0 => Format::Pcm8,
            1 => Format::Pcm16,
            2 => Format::Adpcm,
            _ if index >= 14 => Format::Noise,
            _ if index >= 8 => Format::Pulse,
            _ => {
                self.state = State::Stalled;
                return;
            }
        };
        // The first timer expiration consumes one period. The source becomes
        // audible after 1, 3 or 11 periods for PSG, PCM or ADPCM respectively.
        self.delay = 2;
        let units = match self.format {
            Format::Pcm8 => 4,
            Format::Pcm16 => 2,
            Format::Adpcm => {
                self.delay = 10;
                self.position = 8; // Eight nibbles of header, not samples.
                8
            }
            Format::Pulse | Format::Noise => {
                self.noise = 0x7fff;
                self.delay = 0;
                return;
            }
        };
        self.loop_at = (prefix * units).max(self.position);
        self.end = (prefix + words) * units;
        if prefix + words < 4 || self.repeat == 3 || (self.repeat == LOOP && words == 0) {
            self.state = State::Stalled;
        }
    }

    pub(super) fn audible_or_running(&self) -> bool {
        matches!(self.state, State::Running | State::Tail | State::Held)
    }

    pub(super) fn next_tick(&self) -> u64 {
        match self.state {
            State::Running | State::Tail => self.tick,
            _ => u64::MAX,
        }
    }

    /// Return true only on the edge that clears the guest-visible busy bit.
    pub(super) fn advance(&mut self, now: u64, mem: &Memory) -> bool {
        let overdue = now - self.tick;
        let steps = if overdue < self.period {
            1
        } else {
            1 + overdue / self.period
        };
        self.tick += steps * self.period;
        if self.state == State::Tail {
            self.finish();
            return false;
        }
        let mut count = steps as u32;
        if self.delay != 0 {
            self.sample = 0;
            self.previous = 0;
            let skipped = self.delay.min(count);
            self.delay -= skipped;
            count -= skipped;
            if count == 0 {
                return false;
            }
        }
        match self.format {
            Format::Pulse => {
                let phase = (self.position + count - 1) & 7;
                self.position = (phase + 1) & 7;
                self.sample = if self.duty < 7 && phase >= u32::from(7 - self.duty) {
                    32767
                } else {
                    -32767
                };
                return false;
            }
            Format::Noise => {
                // A maximal 15-bit sequence returns to its state after 32767 steps.
                for _ in 0..(count - 1) % 32_767 + 1 {
                    let low = self.noise & 1;
                    self.noise = (self.noise >> 1) ^ (low * 0x6000);
                    self.sample = if low == 0 { 32767 } else { -32767 };
                }
                return false;
            }
            _ => {}
        }
        let played = if self.repeat == LOOP {
            count
        } else {
            count.min(self.end - self.position)
        };
        // Keep the last two decoded points, including across loop boundaries.
        // The current interval is fixed even if the reload register changes.
        self.interval = self.period;
        if self.format == Format::Adpcm {
            self.adpcm(played, mem);
        } else {
            if played > 1 {
                self.pcm(played - 1, mem);
            }
            self.previous = self.sample;
            self.pcm(1, mem);
        }
        if self.position == self.end {
            // The final sample lives for one period after the busy bit falls.
            self.state = State::Tail;
            if played < count {
                self.finish();
            }
            return self.repeat == ONCE;
        }
        false
    }

    fn finish(&mut self) {
        if self.hold && self.repeat == ONCE {
            self.state = State::Held;
        } else {
            self.sample = 0;
            // Manual mode waits for a guest stop even when the data runs out.
            self.state = if self.repeat == 0 {
                State::Stalled
            } else {
                State::Off
            };
        }
    }

    fn pcm(&mut self, count: u32, mem: &Memory) {
        let mut position = self.position + count - 1;
        if position >= self.end {
            position = self.loop_at + (position - self.loop_at) % (self.end - self.loop_at);
        }
        self.sample = if self.format == Format::Pcm8 {
            let byte = mem.peek::<false>(self.address + position, 1).unwrap_or(0);
            i16::from(byte as i8) << 8
        } else {
            mem.peek::<false>(self.address + position * 2, 2)
                .unwrap_or(0) as i16
        };
        self.position = position + 1;
        if self.position == self.end && self.repeat == LOOP {
            self.position = self.loop_at;
        }
    }

    fn adpcm(&mut self, mut count: u32, mem: &Memory) {
        let decoder = self.decoder.get_or_insert_with(|| {
            Decoder::from_header(mem.peek::<false>(self.address, 4).unwrap_or(0))
        });
        while count != 0 {
            if self.repeat == LOOP && self.position == self.loop_at {
                self.loop_decoder = *decoder;
                let width = self.end - self.loop_at;
                // Repeated complete passes see the same RAM during this advance.
                if count > width {
                    count = (count - 2) % width + 2;
                }
            }
            self.previous = self.sample;
            let at = self.address + self.position / 2;
            if let Some(byte) = mem.peek::<false>(at, 1) {
                let shift = (self.position & 1) * 4;
                self.sample = decoder.decode(((byte >> shift) & 15) as u8);
            } else {
                *decoder = Decoder::default();
                self.sample = 0;
            }
            self.position += 1;
            count -= 1;
            if self.position == self.end && self.repeat == LOOP {
                self.position = self.loop_at;
                *decoder = self.loop_decoder;
            }
        }
    }

    /// Panned signed 16.8 values. Keep fractional bits through both gain stages.
    pub(super) fn stereo(&self, at: u64, interpolate: bool) -> [i32; 2] {
        let mut sample = i64::from(self.sample);
        if interpolate && self.interval != 0 && matches!(self.state, State::Running | State::Tail) {
            let remaining = (self.tick - at) as i64;
            sample += (i64::from(self.previous) - sample) * remaining / self.interval as i64;
        }
        self.gain.map(|gain| ((sample * gain) >> 10) as i32)
    }
}

fn word(regs: &[u8], offset: usize) -> u32 {
    u32::from(read16(regs, offset)) | (u32::from(read16(regs, offset + 2)) << 16)
}
