//! Desktop controls are separate from the portable simulation and its clock.
#![deny(unsafe_code)]
pub mod controls;
#[cfg(windows)]
mod xinput;
