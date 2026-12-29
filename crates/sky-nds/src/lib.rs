//! Host-independent NTR execution. No external emulation runtime.
pub mod boot;
pub mod cpu;
mod hardware;
pub mod machine;
pub mod memory;
pub mod pacing;
pub mod selection;
pub mod sound;
pub mod spi;
pub mod storage;
pub mod summary;
pub mod video;
mod world;
pub const WIDTH: usize = 256;
pub const HEIGHT: usize = 192;
pub const LINE_CYCLES: u32 = 2130;
pub const LINES: u32 = 263;
pub const FRAME_CYCLES: u32 = LINE_CYCLES * LINES;
