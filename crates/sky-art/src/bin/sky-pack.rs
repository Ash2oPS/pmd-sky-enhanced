//! Package the validated output of the two offline converters.
use std::{env, path::Path, process::ExitCode};

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [art, output] = args.as_slice() else {
        eprintln!("Usage: sky-pack ART_DIR OUTPUT.skypack");
        return ExitCode::from(2);
    };
    if Path::new(output).extension().is_none_or(|v| v != "skypack") {
        eprintln!("Expected a new .skypack file.");
        return ExitCode::from(2);
    }
    match sky_art::write_pack(Path::new(art), Path::new(output)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Pack creation refused ({e:?}). Check the data, credits and destination.");
            ExitCode::FAILURE
        }
    }
}
