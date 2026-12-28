//! Desktop controls are separate from the portable simulation and its clock.
#![deny(unsafe_code)]
#[cfg(windows)]
pub mod audio;
pub mod controls;
#[cfg(windows)]
pub mod painter;
#[cfg(windows)]
mod xinput;
