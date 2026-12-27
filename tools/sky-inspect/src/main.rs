use std::{env, fs::File, io, process::ExitCode};

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let path = args
        .next()
        .ok_or("usage: sky-inspect <image.nds> [expected-sha256]")?;
    let expected = args.next();
    if args.next().is_some() {
        return Err("unexpected argument".into());
    }
    let mut options = File::options();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_SHARE_READ denies normal write/delete handles until inspection ends.
        options.share_mode(1);
    }
    let mut source = options.open(path)?;
    if !source.metadata()?.is_file() {
        return Err("expected a regular file".into());
    }
    #[cfg(unix)]
    source.try_lock_shared()?;
    let report = sky_inspect::inspect(&mut source)?;
    if let Some(expected) = expected
        && !report
            .sha256
            .eq_ignore_ascii_case(expected.to_str().ok_or("invalid hash")?)
    {
        return Err("SHA-256 mismatch".into());
    }
    serde_json::to_writer_pretty(io::stdout().lock(), &report)?;
    println!();
    Ok(())
}

fn main() -> ExitCode {
    if let Err(error) = run() {
        eprintln!("sky-inspect: {error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
