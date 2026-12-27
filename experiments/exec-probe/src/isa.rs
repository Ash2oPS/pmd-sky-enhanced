//! Shared decoding for the build-time emitters and the reference interpreter.
//! This is an allow-list of a few ARMv4T/ARMv5TE encodings, not a CPU model.

pub const RAM_WORDS: usize = 16;
pub const MAX_BATCH: u32 = 64;
pub const N: u32 = 1 << 31;
pub const Z: u32 = 1 << 30;
pub const C: u32 = 1 << 29;
pub const V: u32 = 1 << 28;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    Arm,
    Thumb,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Op {
    AddFlags,
    SubFlags,
    Load,
    Store,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Condition {
    Always,
    NonZero,
    Carry,
    NoCarry,
    Overflow,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Instruction {
    pub condition: Condition,
    pub op: Op,
    pub reg: usize,
    pub base: usize,
    pub imm: u32,
}

pub fn decode(mode: Mode, word: u32) -> Option<Instruction> {
    let (condition, op, reg, base, imm) = match mode {
        Mode::Arm => {
            let condition = match word >> 28 {
                1 => Condition::NonZero,
                2 => Condition::Carry,
                3 => Condition::NoCarry,
                6 => Condition::Overflow,
                14 => Condition::Always,
                _ => return None,
            };
            // No rotation, register shifts, PC access, byte load, or writeback.
            let imm = word & 0xfff;
            let op = match (word >> 20) & 0xff {
                0x29 if imm < 256 => Op::AddFlags,
                0x25 if imm < 256 => Op::SubFlags,
                0x59 => Op::Load,
                0x58 => Op::Store,
                _ => return None,
            };
            (condition, op, (word >> 12) & 15, (word >> 16) & 15, imm)
        }
        Mode::Thumb => {
            let opcode = word >> 11;
            let (op, reg, base, imm) = match opcode {
                0b00110 | 0b00111 => {
                    let reg = (word >> 8) & 7;
                    let op = if opcode == 0b00110 {
                        Op::AddFlags
                    } else {
                        Op::SubFlags
                    };
                    (op, reg, reg, word & 255)
                }
                0b01100 | 0b01101 => {
                    let op = if opcode == 0b01100 {
                        Op::Store
                    } else {
                        Op::Load
                    };
                    (op, word & 7, (word >> 3) & 7, ((word >> 6) & 31) * 4)
                }
                _ => return None,
            };
            (Condition::Always, op, reg, base, imm)
        }
    };
    (reg < 8 && base < 8).then_some(Instruction {
        condition,
        op,
        reg: reg as usize,
        base: base as usize,
        imm,
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Image {
    pub overlay: u8,
    pub mode: Mode,
    // One slot per instruction. Thumb requires the high half to be zero.
    pub words: [u32; 8],
}

impl Image {
    pub fn decode(&self) -> Result<Vec<Instruction>, usize> {
        self.words
            .iter()
            .enumerate()
            .map(|(i, word)| decode(self.mode, *word).ok_or(i))
            .collect()
    }
}

// Original fixtures, all at the same synthetic entry PC. Both ARM overlays
// start with the same word. Neither PC nor the entry instruction is a key.
pub const IMAGES: [Image; 4] = [
    Image {
        overlay: 0,
        mode: Mode::Arm,
        words: [
            0xe597_0000, // LDR r0, [r7]
            0xe290_0011, // ADDS r0, r0, #17
            0xe587_0000, // STR r0, [r7]
            0x2292_2001, // ADDS if carry set, r2, r2, #1
            0xe596_1004, // LDR r1, [r6, #4]
            0xe251_1007, // SUBS r1, r1, #7
            0xe586_1004, // STR r1, [r6, #4]
            0x6587_0008, // STRVS r0, [r7, #8]
        ],
    },
    Image {
        overlay: 1,
        mode: Mode::Arm,
        words: [
            0xe597_0000, // LDR r0, [r7]
            0xe250_0005, // SUBS r0, r0, #5
            0xe587_0000, // STR r0, [r7]
            0x3252_2001, // SUBS if carry clear, r2, r2, #1
            0xe596_1004, // LDR r1, [r6, #4]
            0xe291_100b, // ADDS r1, r1, #11
            0xe586_1004, // STR r1, [r6, #4]
            0x1587_1008, // STRNE r1, [r7, #8]
        ],
    },
    Image {
        overlay: 0,
        mode: Mode::Thumb,
        // r0 = [r7] + 23, r1 = [r6+4] - 19, write both back, then r2++, r3 -= 3.
        words: [
            0x6838, 0x3017, 0x6038, 0x6871, 0x3913, 0x6071, 0x3201, 0x3b03,
        ],
    },
    Image {
        overlay: 1,
        mode: Mode::Thumb,
        // Same loads and stores, subtract 29 and add 31, then r2 -= 7, r3 += 13.
        words: [
            0x6838, 0x381d, 0x6038, 0x6871, 0x311f, 0x6071, 0x3a07, 0x330d,
        ],
    },
];
