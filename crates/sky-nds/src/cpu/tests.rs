use super::*;

#[path = "control_tests.rs"]
mod control_tests;
#[path = "memory_tests.rs"]
mod memory_tests;
#[path = "vectors.rs"]
mod vectors;

// Physically aligned, little-endian memory. Unaligned virtual accesses must
// have been split into their architectural value and physical address by CPU.
#[derive(Debug)]
struct Ram {
    bytes: [u8; 1024],
    accesses: usize,
    cp: (u8, u8, u8, u32),
    call: Option<u8>,
}

impl Default for Ram {
    fn default() -> Self {
        Self {
            bytes: [0; 1024],
            accesses: 0,
            cp: (0, 0, 0, 0),
            call: None,
        }
    }
}

impl Ram {
    fn at(&mut self, addr: u32, size: usize) -> usize {
        assert_eq!(addr as usize % size, 0);
        self.accesses += 1;
        addr as usize % self.bytes.len()
    }
}
impl Bus for Ram {
    fn read8(&mut self, addr: u32) -> u8 {
        let n = self.at(addr, 1);
        self.bytes[n]
    }
    fn read16(&mut self, addr: u32) -> u16 {
        let n = self.at(addr, 2);
        u16::from_le_bytes(self.bytes[n..n + 2].try_into().unwrap())
    }
    fn read32(&mut self, addr: u32) -> u32 {
        let n = self.at(addr, 4);
        u32::from_le_bytes(self.bytes[n..n + 4].try_into().unwrap())
    }
    fn write8(&mut self, addr: u32, value: u8) {
        let n = self.at(addr, 1);
        self.bytes[n] = value;
    }
    fn write16(&mut self, addr: u32, value: u16) {
        let n = self.at(addr, 2);
        self.bytes[n..n + 2].copy_from_slice(&value.to_le_bytes());
    }
    fn write32(&mut self, addr: u32, value: u32) {
        let n = self.at(addr, 4);
        self.bytes[n..n + 4].copy_from_slice(&value.to_le_bytes());
    }
    fn cp_read(&mut self, a: u8, b: u8, c: u8) -> u32 {
        assert_eq!((a, b, c), (self.cp.0, self.cp.1, self.cp.2));
        self.cp.3
    }
    fn cp_write(&mut self, a: u8, b: u8, c: u8, d: u32) {
        self.cp = (a, b, c, d);
    }
    fn swi(&mut self, n: u8, r: &mut [u32; 16]) -> bool {
        r[0] = r[0].wrapping_add(3);
        if n != 9 {
            return false;
        }
        self.call = Some(n);
        true
    }
}

fn cpu<const NINE: bool>() -> Cpu<NINE> {
    Cpu::new(0, 0x300, 0x200, 0x100)
}

fn irq_cycle<const NINE: bool>(thumb: bool) {
    let mut m = Ram::default();
    let mut p = cpu::<NINE>();
    let original = (if thumb { T } else { 0 }) | SYSTEM | C | V;
    p.cpsr = original;
    p.r[LR] = 0x1001;
    let resume = if thumb { 0x402 } else { 0x404 };
    p.r[PC] = resume;
    p.halted = true;
    p.irq();
    assert!(!p.halted);
    assert_eq!(p.cpsr, IRQ | I | C | V);
    assert_eq!(p.spsr(), Some(original));
    assert_eq!(p.r[PC], if NINE { 0xffff_0018 } else { 0x18 });
    assert_eq!((p.r[SP], p.r[LR]), (0x200, resume + 4));
    p.irq();
    assert_eq!(p.spsr(), Some(original));
    p.cpsr ^= NZCV;
    p.step_decoded(&mut m, 0xe25e_f004).unwrap(); // subs pc, lr, #4
    assert_eq!(p.cpsr, original);
    assert_eq!((p.r[SP], p.r[LR], p.r[PC]), (0x300, 0x1001, resume));
    assert_eq!(m.accesses, 0);
}

#[test]
fn irq_subs_restores_each_state_and_bank() {
    for thumb in [true, false] {
        irq_cycle::<true>(thumb);
        irq_cycle::<false>(thumb);
    }
}

#[test]
fn arm_and_thumb_program_crosses_the_bus() {
    let mut m = Ram::default();
    let mut p = cpu::<true>();
    // ARM: mov r1,#0x80 / mov r0,#7 / str r0,[r1] / mov r2,#33 / bx r2.
    for (n, word) in [
        0xe3a0_1080,
        0xe3a0_0007,
        0xe581_0000,
        0xe3a0_2021,
        0xe12f_ff12,
    ]
    .into_iter()
    .enumerate()
    {
        m.write32(4 * n as u32, word);
    }
    // Thumb: ldr r3,[r1] / adds r3,#6 / str r3,[r1,#4] / bx lr.
    for (n, half) in [0x680b, 0x3306, 0x604b, 0x4770].into_iter().enumerate() {
        m.write16(32 + 2 * n as u32, half);
    }
    p.r[LR] = 0x100;
    for _ in 0..9 {
        assert!(p.step(&mut m).unwrap() > 0);
    }
    assert_eq!(p.r[PC], 0x100);
    assert_eq!(p.cpsr, SYSTEM);
    assert_eq!(m.read32(0x84), 13);
}

const ARM_LOOP: [u32; 6] = [
    0xe591_2000,
    0xe082_2000,
    0xe581_2000,
    0xe023_3002,
    0xe250_0001,
    0x1aff_fff9,
];
const THUMB_LOOP: [u32; 6] = [0x680a, 0x1812, 0x600a, 0x4053, 0x3801, 0xd1f9];

fn setup_loop<const NINE: bool>(thumb: bool) -> (Cpu<NINE>, Ram) {
    let mut ram = Ram::default();
    let mut p = cpu::<NINE>();
    if thumb {
        p.cpsr |= T;
    }
    p.r[1] = 0x100;
    for i in 0..6 {
        if thumb {
            ram.write16(i as u32 * 2, THUMB_LOOP[i] as u16);
        } else {
            ram.write32(i as u32 * 4, ARM_LOOP[i]);
        }
    }
    (p, ram)
}

fn loop_answer(rounds: u32) -> (u32, u32) {
    let (mut value, mut bits) = (0_u32, 0);
    for n in (1..=rounds).rev() {
        value = value.wrapping_add(n);
        bits ^= value;
    }
    (value, bits)
}

#[test]
fn fetched_and_prefetched_loops_produce_the_same_observable_work() {
    use std::hint::black_box;
    use std::time::Instant;
    let measure = std::env::var_os("SKY_CPU_BENCH").is_some();
    let samples = if measure { 19 } else { 1 };
    let rounds = if measure { 65536 } else { 1024 };
    let expected = loop_answer(rounds);
    for thumb in [false, true] {
        let (mut p, mut m) = setup_loop::<true>(thumb);
        let ops = black_box(if thumb { THUMB_LOOP } else { ARM_LOOP });
        let stride = if thumb { 2 } else { 4 };
        let mut batches = [Vec::new(), Vec::new()];
        for i in 0..samples {
            for j in 0..2 {
                let mode = (i + j) % 2;
                p.r[0] = black_box(rounds);
                p.r[PC] = 0;
                p.r[3] = 0;
                m.write32(0x100, 0);
                let mut cycles = 0;
                let start = Instant::now();
                for _ in 0..rounds * 6 {
                    cycles += if mode == 0 {
                        p.step(&mut m)
                    } else {
                        p.step_decoded(&mut m, ops[(p.r[PC] / stride) as usize])
                    }
                    .unwrap();
                }
                let elapsed = start.elapsed().as_secs_f64() * 1e9 / f64::from(rounds * 6);
                assert_eq!(
                    (p.r[PC], p.r[0], p.thumb(), cycles),
                    (6 * stride, 0, thumb, 11 * rounds - 2)
                );
                assert_eq!((p.r[2], p.r[3]), expected);
                assert_eq!(m.read32(0x100), expected.0);
                if i >= 2 {
                    batches[mode].push(elapsed);
                }
            }
        }
        if measure {
            for (mode, values) in batches.iter_mut().enumerate() {
                values.sort_by(f64::total_cmp);
                println!(
                    "thumb={thumb} prefetched={} ns_per_instruction min={:.3} median={:.3} max={:.3} answer={expected:?}",
                    mode != 0,
                    values[0],
                    values[8],
                    values[16]
                );
            }
        }
    }
}
