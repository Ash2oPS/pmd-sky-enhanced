#![deny(unsafe_code)]
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(windows)]
mod session;
#[cfg(windows)]
#[allow(unsafe_code)]
mod win;

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    if let Err(error) = session::play() {
        eprintln!("Sky Player: {error}");
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}

#[cfg(not(windows))]
fn main() -> std::process::ExitCode {
    eprintln!("The desktop player currently requires Windows.");
    std::process::ExitCode::FAILURE
}
