//! Desktop controls are separate from the portable simulation and its clock.
#![deny(unsafe_code)]
#[cfg(windows)]
pub mod audio;
pub mod controls;
#[cfg(windows)]
pub mod painter;
#[cfg(windows)]
mod xinput;

/// Version metadata travels with the binary, independently of Cargo or Git.
#[cfg(windows)]
pub fn release() -> &'static serde_json::Value {
    static INFO: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
    INFO.get_or_init(|| {
        serde_json::from_str(include_str!("../../../release.json"))
            .expect("invalid embedded release.json")
    })
}
