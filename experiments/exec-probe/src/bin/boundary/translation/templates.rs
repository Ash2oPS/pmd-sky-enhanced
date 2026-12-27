//! Build input and runtime executable window. The independent single-tick
//! interpreter has its own address map, instruction words and arithmetic.
pub struct Template {
    pub base: u32,
    pub thumb: bool,
    pub words: &'static [u32],
}

pub const BLOCKS: [Template; 5] = [
    Template {
        base: 0x1000,
        thumb: false,
        words: &[
            0xe597_0000,
            0xe280_0005,
            0xe587_0000,
            0xe597_1004,
            0xe12f_ff11,
        ],
    },
    Template {
        base: 0x1100,
        thumb: false,
        words: &[0xe597_2008, 0xe597_1004, 0xe12f_ff11],
    },
    Template {
        base: 0x1200,
        thumb: false,
        words: &[0xe597_0000, 0xe280_0007, 0xe587_0000],
    },
    Template {
        base: 0x2000,
        thumb: true,
        words: &[0x6838, 0x3017, 0x6038, 0x3003, 0x6038, 0x4710],
    },
    Template {
        base: 0x2000,
        thumb: true,
        words: &[0x6838, 0x381d, 0x6038, 0x3811, 0x6038, 0x4710],
    },
];
