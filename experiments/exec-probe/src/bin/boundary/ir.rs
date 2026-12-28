//! Contract shared by build-time Rust emission and precise execution.
//! Inputs are synthetic words in one explicit instruction set. Costs are
//! abstract ticks, not hardware timings. R7 is the fixed zero base.
pub const VERSION: u8 = 1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Bus {
    Idle,
    ReadData,
    ReadEntry,
    ReadReturn,
    WriteData,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Op {
    Load,
    Store,
    LoadEntry,
    LoadReturn,
    Add(u32),
    AddFlags(u32),
    SubFlags(u32),
    Bx(usize),
}

impl Op {
    pub fn decode(thumb: bool, word: u32) -> Option<Self> {
        Some(match (thumb, word) {
            (true, 0x6838) | (false, 0xe597_0000) => Self::Load,
            (true, 0x6038) | (false, 0xe587_0000) => Self::Store,
            (true, 0x3017 | 0x3003 | 0x3029) => Self::AddFlags(word & 255),
            (true, 0x381d | 0x3811) => Self::SubFlags(word & 255),
            (true, 0x4710) => Self::Bx(2),
            (false, 0xe12f_ff11) => Self::Bx(1),
            (false, 0xe597_1004) => Self::LoadEntry,
            (false, 0xe597_2008) => Self::LoadReturn,
            (false, 0xe280_0005 | 0xe280_0007) => Self::Add(word & 255),
            _ => return None,
        })
    }

    pub fn bus(self) -> Bus {
        match self {
            Self::Load => Bus::ReadData,
            Self::Store => Bus::WriteData,
            Self::LoadEntry => Bus::ReadEntry,
            Self::LoadReturn => Bus::ReadReturn,
            Self::Add(_) | Self::AddFlags(_) | Self::SubFlags(_) | Self::Bx(_) => Bus::Idle,
        }
    }

    pub fn duration(self) -> u8 {
        if self.bus() == Bus::Idle { 1 } else { 2 }
    }

    pub fn ends_block(self) -> bool {
        matches!(self, Self::Bx(_))
    }
}
