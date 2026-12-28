//! Synthetic register and RAM vectors. No encoded asset or host audio device.

use super::{AudioProfile, Memory, Sound, adpcm::Decoder};
use crate::boot::RAM;

const START: u32 = 1 << 31;
const PCM16: u32 = 1 << 29;
const ADPCM: u32 = 2 << 29;
const PSG: u32 = 3 << 29;
const ONCE: u32 = 2 << 27;
const LOOP: u32 = 1 << 27;
const HOLD: u32 = 1 << 15;
const TICK: u32 = 1022;

struct Rig {
    spu: Sound,
    io: [u8; 0x2000],
    ram: Memory,
}

fn time(frames: u32) -> u32 {
    (u64::from(frames) * 33_513_982).div_ceil(32_768) as u32
}

impl Rig {
    fn new() -> Self {
        let mut rig = Self {
            spu: Sound::with_profile(AudioProfile::Original),
            io: [0; 0x2000],
            ram: Memory::new(vec![0; RAM].into_boxed_slice()),
        };
        rig.reg(0x500, 0x807f);
        rig.reg(0x504, 0x200);
        rig
    }

    fn reg(&mut self, offset: usize, value: u32) {
        self.io[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        self.spu.on_write(offset, &self.io);
    }

    fn start(&mut self, channel: usize, ctrl: u32, prefix: u32, length: u32) {
        let base = 0x400 + 16 * channel;
        self.reg(base + 4, 0x0200_0000 + (channel as u32 * 0x100));
        self.reg(base + 8, 0xfe01 | (prefix << 16));
        self.reg(base + 12, length);
        self.reg(base, START | ctrl);
    }

    fn run(&mut self, cycles: u32) {
        self.spu.advance(cycles, &mut self.io, &self.ram);
    }

    fn busy(&self, channel: usize) -> bool {
        self.io[0x403 + 16 * channel] & 0x80 != 0
    }

    fn frame(&self, n: usize) -> [i16; 2] {
        let s = self.spu.samples();
        [s[2 * n], s[2 * n + 1]]
    }
}

#[test]
fn pcm8_one_shot_clears_busy_at_the_beginning_of_the_final_period() {
    let mut rig = Rig::new();
    rig.ram.bytes[..16].copy_from_slice(&[0x80, 0xff, 1, 0x7f, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4]);
    rig.start(0, ONCE | 127, 1, 3);
    rig.run(18 * TICK - 1);
    assert!(rig.busy(0));
    rig.run(1);
    assert!(!rig.busy(0));
    rig.run(time(19) - 18 * TICK);
    assert_eq!(rig.spu.samples().len(), 38);
    assert_eq!(rig.frame(0), [0; 2]);
    assert_eq!(rig.frame(1), [0; 2]);
    assert_eq!(rig.frame(2), [i16::MIN, 0]);
    assert_eq!(rig.frame(3), [-256, 0]);
    assert_eq!(rig.frame(4), [256, 0]);
    assert_eq!(rig.frame(5), [32512, 0]);
    assert_eq!(rig.frame(17), [1024, 0]);
    assert_eq!(rig.frame(18), [0; 2]);
}

#[test]
fn decoder_uses_individual_weight_rounding_and_saturates_both_extremes() {
    let mut d = Decoder::from_header(0);
    let deltas = [7, 7, 7, 7, 7, 8, 0, 9, 1, 1, 2, 4];
    assert_eq!(
        deltas.map(|n| d.decode(n)),
        [11, 41, 104, 240, 533, 491, 529, 426, 520, 605, 735, 948]
    );
    let mut d = Decoder::from_header(0x007f_8000);
    assert_eq!(d.decode(15), -32767);
    assert_eq!(d.decode(7), 28669);
    assert_eq!(d.decode(7), 32767);
}

#[test]
fn pcm16_is_little_endian_and_repeats_only_the_length_after_the_prefix() {
    let mut rig = Rig::new();
    let values = [1024_i16, -1024, 128, 256, 384, 512, 640, -768];
    for (sample, pair) in values.iter().zip(rig.ram.bytes.chunks_mut(2)) {
        pair.copy_from_slice(&sample.to_le_bytes());
    }
    rig.start(0, PCM16 | LOOP | (127 << 16) | 127, 1, 3);
    rig.run(time(32));
    assert!(rig.busy(0));
    for n in 0..30 {
        let index = if n < 2 { n } else { 2 + (n - 2) % 6 };
        assert_eq!(rig.frame(n + 2), [0, values[index]]);
    }
    rig.reg(0x400, 0);
    rig.run(time(1));
    assert_eq!(rig.frame(32), [0; 2]);
}

#[test]
fn hold_and_restart_observe_the_final_period_and_the_startup_silence() {
    let mut rig = Rig::new();
    rig.ram.bytes[..16].fill(12);
    rig.start(0, ONCE | HOLD | 127, 0, 4);
    rig.run(time(28));
    assert_eq!(rig.frame(27), [3072, 0]);
    assert!(!rig.busy(0));
    rig.ram.bytes[..16].fill(7);
    rig.reg(0x400, START | ONCE | HOLD | 127);
    rig.run(time(28));
    assert_eq!(rig.frame(29), [0, 0]);
    assert_eq!(rig.frame(30), [1792, 0]);
    assert_eq!(rig.frame(55), [1792, 0]);
    rig.reg(0x400, ONCE | 127);
    rig.run(time(1));
    assert_eq!(rig.frame(56), [0; 2]);
}

#[test]
fn adpcm_skips_the_header_reads_low_nibble_first_and_restores_loop_state() {
    let mut rig = Rig::new();
    rig.ram.bytes[4..10].copy_from_slice(&[0x77, 0x77, 0x87, 0x90, 0x11, 0x42]);
    rig.start(0, ADPCM | LOOP | 127, 2, 2);
    rig.run(time(50));
    assert!(rig.spu.samples()[..20].iter().all(|&s| s == 0));
    for (i, sample) in [0, 0, 64, 192, 512, 448, 512, 384, 512, 576, 704, 896]
        .into_iter()
        .enumerate()
    {
        assert_eq!(rig.frame(10 + i), [sample, 0]);
    }
    for i in 0..16 {
        assert_eq!(rig.frame(18 + i), rig.frame(34 + i));
    }
    assert!(rig.busy(0));
}

#[test]
fn panning_divider_master_gain_and_bias_follow_live_register_writes() {
    let mut rig = Rig::new();
    rig.ram.bytes[..16].fill(64);
    rig.start(0, LOOP | (64 << 16) | 127, 0, 4);
    rig.run(time(3));
    assert_eq!(rig.frame(2), [8192; 2]);
    rig.reg(0x400, START | LOOP | (3 << 8) | 64);
    rig.run(time(1));
    assert_eq!(rig.frame(3), [512, 0]);
    rig.reg(0x500, 0x8040);
    rig.run(time(1));
    assert_eq!(rig.frame(4), [256, 0]);
    rig.reg(0x504, 1022);
    rig.run(time(1));
    assert_eq!(rig.frame(5), [64, 0]);
    rig.reg(0x500, 0x7f);
    rig.run(time(1));
    assert_eq!(rig.frame(6), [0; 2]);
}

#[test]
fn direct_routes_bypass_exclusions_and_sixteen_channels_saturate_without_wrap() {
    let mut rig = Rig::new();
    for index in 0..16 {
        let level = match index {
            1 => 4,
            3 => 12,
            _ => 120,
        };
        rig.ram.bytes[index * 256..index * 256 + 16].fill(level);
        rig.start(index, LOOP | (64 << 16) | 127, 0, 4);
    }
    rig.run(time(3));
    assert_eq!(rig.frame(2), [32704; 2]);
    rig.reg(0x500, 0xb97f);
    rig.run(time(1));
    assert_eq!(rig.frame(3), [512, 1536]);
    rig.reg(0x500, 0xbf7f);
    rig.run(time(1));
    assert_eq!(rig.frame(4), [2048; 2]);
    rig.reg(0x500, 0xb07f);
    rig.ram.bytes[..0x1000].fill(128);
    rig.run(time(1));
    assert_eq!(rig.frame(5), [i16::MIN; 2]);
}

#[test]
fn all_pulse_duties_and_noise_reset_are_deterministic() {
    let mut rig = Rig::new();
    for duty in 0..8 {
        rig.start(8, PSG | (duty << 24) | 127, 0, 0);
        // Keep the output clock continuous across restarts. Rounding each
        // eight-frame duration separately would move the start past the DAC.
        rig.run(time(8 * (duty + 1)) - time(8 * duty));
        for phase in 0..8 {
            let high = duty != 7 && (phase as u32) + duty >= 7;
            assert_eq!(rig.frame(phase), [if high { 32704 } else { i16::MIN }, 0]);
        }
        rig.reg(0x480, 0);
        rig.spu.clear_samples();
    }
    for pass in 0..2 {
        rig.start(14, PSG | 127, 0, 0);
        rig.run(time(96 + pass * 32) - time(64 + pass * 32));
        for i in 0..32 {
            let high = (14..28).contains(&i) || i > 28;
            assert_eq!(rig.frame(i), [if high { 32704 } else { i16::MIN }, 0]);
        }
        rig.reg(0x4e0, 0);
        rig.spu.clear_samples();
    }
}

#[test]
fn erased_or_malformed_registers_cannot_reach_unmapped_memory() {
    let mut sound = Sound::with_profile(AudioProfile::Original);
    let mut rig = Rig::new();
    sound.on_write(usize::MAX, &[]);
    sound.on_write(0x403, &[0; 1]);
    sound.advance(time(3), &mut [], &rig.ram);
    assert_eq!(sound.samples(), [0; 6]);
    rig.start(2, ONCE | 127, 0, 3);
    rig.start(3, LOOP | 127, 4, 0);
    rig.start(4, PSG | 127, 0, 0);
    rig.start(5, (3 << 27) | 127, 0, 4);
    rig.reg(0x404, u32::MAX);
    rig.reg(0x408, 0xfe01);
    rig.reg(0x40c, 4);
    rig.reg(0x400, START | ONCE | PCM16 | 127);
    rig.run(time(32));
    assert!(!rig.busy(0));
    assert!((2..=5).all(|ch| rig.busy(ch)));
    assert!(rig.spu.samples().iter().all(|&s| s == 0));
}

#[test]
fn muted_master_and_discarding_audio_do_not_stop_the_channel_clock() {
    let mut rig = Rig::new();
    rig.reg(0x500, 0);
    rig.ram.bytes[..16].fill(42);
    rig.start(0, PCM16 | ONCE | 127, 0, 4);
    rig.run(time(5));
    assert!(rig.busy(0));
    assert_eq!(rig.spu.samples(), [0; 10]);
    rig.spu.clear_samples();
    assert!(rig.spu.samples().is_empty());
    rig.run(time(16) - time(5));
    assert!(!rig.busy(0));
    assert_eq!(rig.spu.samples(), [0; 22]);
}

#[test]
fn queue_retains_the_exact_last_4096_frames_across_an_extreme_batch() {
    let mut rig = Rig::new();
    for (i, b) in rig.ram.bytes[..16].iter_mut().enumerate() {
        *b = (i + 1) as u8;
    }
    rig.start(0, LOOP | 127, 0, 4);
    let allocation = rig.spu.output.data.as_ptr();
    rig.run(u32::MAX);
    let frames = (u64::from(u32::MAX) * 32_768 / 33_513_982) as u32;
    assert_eq!(rig.spu.samples().len(), 8192);
    for i in 0..4096 {
        let tick = time(frames - 4095 + i) / TICK;
        let sample = (((tick - 3) % 16) + 1) as i16 * 256;
        assert_eq!(rig.frame(i as usize), [sample, 0]);
    }
    rig.spu.clear_samples();
    rig.run(1024);
    assert_eq!(rig.spu.output.data.as_ptr(), allocation);
    assert_eq!(rig.spu.samples().len(), 2);
}

fn mixed() -> Rig {
    let mut rig = Rig::new();
    for (i, b) in rig.ram.bytes[..0x1000].iter_mut().enumerate() {
        *b = (i ^ (i >> 3)) as u8;
    }
    rig.start(0, ADPCM | LOOP | 16, 2, 4);
    rig.start(1, PCM16 | LOOP | (91 << 16) | 48, 1, 5);
    rig.start(2, ONCE | 127, 0, 6);
    rig.start(8, PSG | (2 << 24) | (64 << 16) | 16, 0, 0);
    rig.start(15, PSG | (127 << 16) | 32, 0, 0);
    rig.reg(0x408, (2 << 16) | 0xfff0);
    rig.reg(0x418, (1 << 16) | 0xfd03);
    rig.reg(0x488, 0xff7f);
    rig.reg(0x4f8, 0xfc12);
    rig
}

#[test]
fn variable_bus_slices_match_single_batch_even_after_the_ring_wraps() {
    let mut one = mixed();
    let mut many = mixed();
    let mut remaining = 7_234_121;
    one.run(remaining);
    let intervals = [0, 1, 16, 1022, 601, 36, 27, 2048, 3, 10_721, 29];
    for n in intervals.into_iter().cycle() {
        let elapsed = remaining.min(n);
        many.run(elapsed);
        remaining -= elapsed;
        if remaining == 0 {
            break;
        }
    }
    assert_eq!(one.spu.samples().len(), 8192);
    assert_eq!(one.spu.samples(), many.spu.samples());
    assert_eq!(one.io, many.io);
    for machine in [&mut one, &mut many] {
        assert!(!machine.busy(2));
        machine.spu.clear_samples();
        machine.run(25_003);
    }
    assert_eq!(one.spu.samples(), many.spu.samples());
    assert!(one.spu.samples().iter().any(|&value| value != 0));
}

#[test]
fn one_guest_second_has_exactly_32768_pairs_without_phase_loss() {
    let mut rig = Rig::new();
    let mut total = 0;
    let mut remaining = 33_513_982;
    while remaining > 0 {
        let n = remaining.min(560_190);
        rig.run(n);
        total += rig.spu.samples().len() / 2;
        rig.spu.clear_samples();
        remaining -= n;
    }
    assert_eq!(total, 32_768);
    rig.run(1022);
    assert!(rig.spu.samples().is_empty());
    rig.run(1);
    assert_eq!(rig.spu.samples(), [0, 0]);
}

#[test]
fn enhanced_profiles_deliver_one_second_in_bounded_stereo_blocks() {
    for profile in [AudioProfile::Enhanced, AudioProfile::EnhancedPlus] {
        let mut rig = mixed();
        rig.spu.set_profile(profile);
        let mut elapsed = 0u32;
        let mut total = 0u64;
        while elapsed < 33_513_982 {
            let step = (33_513_982 - elapsed).min(560_190);
            rig.run(step);
            elapsed += step;
            let samples = rig.spu.samples();
            assert!(samples.len().is_multiple_of(2));
            let pairs = samples.len() as u64 / 2;
            assert!(pairs <= 1024);
            if step == 560_190 {
                assert!(matches!(pairs, 802 | 803));
            }
            total += pairs;
            assert_eq!(total, u64::from(elapsed) * 48_000 / 33_513_982);
            rig.spu.clear_samples();
        }
        assert_eq!(total, 48_000);
        assert_eq!(rig.spu.phase, 0);
    }
}

#[test]
fn sixty_frames_at_the_machine_quantum_preserve_the_output_count() {
    // Diagnostic timings only. Host scheduling is not a correctness assertion.
    const FRAMES: u64 = 60;
    for profile in [
        AudioProfile::Original,
        AudioProfile::Enhanced,
        AudioProfile::EnhancedPlus,
    ] {
        let expected = FRAMES * 560_190 * profile.rate() / 33_513_982;
        for (voices, staggered) in [(0, false), (16, false), (16, true)] {
            let mut rig = Rig::new();
            rig.spu.profile = profile;
            for ch in 0..voices {
                let at = ch * 0x100;
                for (i, b) in rig.ram.bytes[at + 4..at + 32].iter_mut().enumerate() {
                    *b = (i ^ (ch * 13)) as u8;
                }
                let format = match ch {
                    0..=3 => 0,
                    4..=7 => PCM16,
                    8..=11 => ADPCM,
                    _ => PSG,
                };
                let control = format | LOOP | (64 << 16) | 16;
                rig.start(ch, control, 2, 6);
                if staggered {
                    // Periods range from 992 to 1052 cycles, centered on 1022.
                    let base = 0x400 + 16 * ch;
                    let reload = 0xfe10 - 2 * ch as u32;
                    rig.reg(base, 0);
                    rig.reg(base + 8, (2 << 16) | reload);
                    rig.reg(base, START | control);
                }
            }
            let mut pairs = 0;
            let begin = std::time::Instant::now();
            for _ in 0..FRAMES {
                for _ in 0..263 {
                    for mut remaining in [1606, 7, 517] {
                        while remaining != 0 {
                            let n = remaining.min(32);
                            rig.run(n);
                            remaining -= n;
                        }
                    }
                }
                pairs += std::hint::black_box(rig.spu.samples()).len() as u64 / 2;
                rig.spu.clear_samples();
            }
            let elapsed = begin.elapsed();
            assert_eq!(pairs, expected);
            println!(
                "profile={profile:?} voices={voices} staggered={staggered} frames={FRAMES} pairs={pairs} ns_per_frame={} state_bytes={} queue_bytes={}",
                elapsed.as_nanos() / u128::from(FRAMES),
                std::mem::size_of::<Sound>(),
                std::mem::size_of_val(&*rig.spu.output.data)
            );
        }
    }
}
#[test]
fn enhanced_profiles_keep_guest_state_and_phase_across_loops_and_overflow() {
    for profile in [AudioProfile::Enhanced, AudioProfile::EnhancedPlus] {
        let mut original = mixed();
        let mut one = mixed();
        let mut many = mixed();
        one.spu.profile = profile;
        many.spu.profile = profile;
        let mut cycles = 7_234_121;
        original.run(cycles);
        one.run(cycles);
        while cycles > 0 {
            let n = cycles.min(537);
            many.run(n);
            cycles -= n;
        }
        assert_eq!(one.io, original.io);
        assert_eq!(one.io, many.io);
        assert_eq!(one.spu.samples(), many.spu.samples());
        assert!(one.spu.samples().iter().any(|v| v % 64 != 0));
        for (a, b) in one.spu.channels.iter().zip(&original.spu.channels) {
            assert_eq!(a.next_tick(), b.next_tick());
        }
    }
}

#[test]
fn live_profile_switch_rejoins_the_target_grid_without_restarting_voices() {
    let profiles = [
        AudioProfile::Original,
        AudioProfile::Enhanced,
        AudioProfile::EnhancedPlus,
    ];
    for from in profiles {
        for to in profiles {
            let mut live = mixed();
            live.spu.set_profile(from);
            live.run(560_190);
            let cycle = live.spu.cycle;
            let mut reference = mixed();
            reference.spu.set_profile(to);
            reference.run(cycle as u32);
            reference.spu.clear_samples();

            let same = from == to;
            let old = live.spu.samples().to_vec();
            let previous = live.spu.previous;
            live.spu.set_profile(to);
            if same {
                assert_eq!(live.spu.samples(), old);
                assert_eq!(live.spu.previous, previous);
                live.spu.clear_samples();
            } else {
                assert!(live.spu.samples().is_empty());
                assert_eq!(live.spu.previous, [0; 2]);
            }
            assert_eq!(live.spu.cycle, cycle);
            assert_eq!(live.spu.phase, reference.spu.phase);
            assert_eq!(live.io, reference.io);
            // Only the first pair uses the cold filter after switching to Plus.
            live.run(560_190);
            reference.run(560_190);
            let skip = if !same && to == AudioProfile::EnhancedPlus {
                2
            } else {
                0
            };
            assert_eq!(live.io, reference.io);
            assert_eq!(live.spu.samples()[skip..], reference.spu.samples()[skip..]);
        }
    }
}

#[test]
fn enhanced_is_default_and_interpolates_before_quantization() {
    let mut rig = Rig::new();
    rig.spu = Sound::new();
    assert_eq!(rig.spu.profile, AudioProfile::Enhanced);
    for chunk in rig.ram.bytes[..16].as_chunks_mut::<2>().0 {
        chunk.copy_from_slice(&12345_i16.to_le_bytes());
    }
    rig.start(0, PCM16 | LOOP | 127, 0, 4);
    rig.run(560_190);
    // The fifth output falls between the third and fourth timer edges.
    assert_eq!(rig.frame(3), [0, 0]);
    assert_eq!(rig.frame(4), [5146, 0]);
    assert_eq!(rig.frame(5), [12345, 0]);
    let mut pairs = rig.spu.samples().len() / 2;
    let mut remaining = 33_513_982 - 560_190;
    while remaining > 0 {
        rig.spu.clear_samples();
        let step = remaining.min(560_190);
        rig.run(step);
        assert!(rig.spu.samples().len() <= 2048);
        pairs += rig.spu.samples().len() / 2;
        remaining -= step;
    }
    assert_eq!(pairs, 48_000);
}

#[test]
fn plus_softens_highs_preserves_steady_mono_and_limits_peaks() {
    let mut plus = Sound::with_profile(AudioProfile::EnhancedPlus);
    assert_eq!(plus.process([1600; 2]), [1500; 2]);
    assert_eq!(plus.process([1600; 2]), [1600; 2]);
    assert_eq!(plus.process([-1600; 2]), [-1400; 2]);
    plus.process([1600, -1600]);
    assert_eq!(plus.process([1600, -1600]), [1800, -1800]);
    assert_eq!(plus.process([32767, -32768]), [32767, -32768]);
}
