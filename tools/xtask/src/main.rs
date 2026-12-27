//! Small, explicit developer entry point. Never discovers or copies personal files.
mod audit;
mod features;
mod measurements;
mod plan;

use std::env;
use std::error::Error;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;
const HELP: &str = "\
cargo xtask setup [--android]      Fetch the lock, optionally add the ARM64 target
            doctor [--android]     Inspect the host toolchain
            build-desktop          Compile the release tools
            build-android          Build and check an offline, signed lab APK
            test [--release]       Run workspace tests without game files
            lint                   Check formatting and Clippy
            docs                   Check the document set, links and public files
            plan [--write]         Check or refresh the work queue and backlog
            next [ID]              List available work or show a full task
            flags [--write]        Check or refresh the feature register
            run                    Replay seven deterministic synthetic scenarios
            benchmark [--gpu]      Measure CPU, optionally also offscreen Vulkan
            compare OLD NEW        Gate a pair of local benchmark JSON files
            profile [--pgo]        Compare release variants with fresh build outputs
            validate [--android]   Check the workspace, optionally build the APK";

fn cargo(args: &[&str]) -> Command {
    let mut cmd = Command::new(env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo")));
    cmd.args(args);
    cmd
}

fn execute(cmd: &mut Command) -> Result {
    let status = cmd.status()?;
    if !status.success() {
        return Err(format!("{:?} exited with {status}", cmd.get_program()).into());
    }
    Ok(())
}

fn capture(cmd: &mut Command) -> Result<String> {
    let out = cmd.output()?;
    if !out.status.success() {
        return Err(format!(
            "{:?} exited with {}: {}\n{}",
            cmd.get_program(),
            out.status,
            String::from_utf8_lossy(&out.stderr),
            String::from_utf8_lossy(&out.stdout)
        )
        .into());
    }
    Ok(String::from_utf8(out.stdout)?.trim().to_owned())
}

fn pwsh(path: &str) -> Result {
    execute(Command::new("pwsh").args(["-NoProfile", "-File", path]))
}

fn target_dir() -> Result<PathBuf> {
    let json: serde_json::Value = serde_json::from_str(&capture(&mut cargo(&[
        "metadata",
        "--format-version",
        "1",
        "--locked",
        "--no-deps",
    ]))?)?;
    Ok(PathBuf::from(
        json["target_directory"]
            .as_str()
            .ok_or("missing target directory")?,
    ))
}

fn doctor(android: bool) -> Result {
    for name in ["git", "rustc", "cargo", "rustup", "rustfmt"] {
        execute(Command::new(name).arg("--version"))?;
    }
    execute(&mut cargo(&["clippy", "--version"]))?;
    execute(Command::new("rustup").args(["target", "list", "--installed"]))?;
    println!("Build destination: {}", target_dir()?.display());
    if android {
        let installed = capture(Command::new("rustup").args(["target", "list", "--installed"]))?;
        if !installed.lines().any(|s| s == "aarch64-linux-android") {
            return Err("Use cargo xtask setup --android".into());
        }
        execute(&mut cargo(&["ndk", "--version"]))?;
        pwsh("tools/android/doctor.ps1")?;
    }
    Ok(())
}

fn lint() -> Result {
    execute(&mut cargo(&["fmt", "--all", "--", "--check"]))?;
    execute(&mut cargo(&[
        "clippy",
        "--workspace",
        "--locked",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ]))
}

fn test(release: bool) -> Result {
    let mut c = cargo(&["test", "--workspace", "--locked"]);
    if release {
        c.arg("--release");
    }
    execute(&mut c)
}

fn dispatch(args: &[String]) -> Result {
    let matches = |s: &str| args.get(1).is_some_and(|arg| arg == s);
    let flag = |s: &str| args.len() == 1 || (args.len() == 2 && matches(s));
    match args.first().map(String::as_str) {
        None | Some("help" | "--help" | "-h") => println!("{HELP}"),
        Some("setup") if flag("--android") => {
            execute(&mut cargo(&["fetch", "--locked"]))?;
            if matches("--android") {
                execute(Command::new("rustup").args(["target", "add", "aarch64-linux-android"]))?;
            }
        }
        Some("doctor") if flag("--android") => doctor(matches("--android"))?,
        Some("build-desktop") if args.len() == 1 => execute(&mut cargo(&[
            "build",
            "--workspace",
            "--exclude",
            "android-lab",
            "--release",
            "--locked",
        ]))?,
        Some("build-android") if args.len() == 1 => pwsh("tools/android/build.ps1")?,
        Some("lint") if args.len() == 1 => lint()?,
        Some("docs") if args.len() == 1 => audit::check()?,
        Some("plan") if flag("--write") => plan::check(matches("--write"))?,
        Some("next") if args.len() <= 2 => plan::next(args.get(1).map(String::as_str))?,
        Some("flags") if flag("--write") => features::check(matches("--write"))?,
        Some("test") if flag("--release") => test(matches("--release"))?,
        Some("run") if args.len() == 1 => execute(&mut cargo(&[
            "run",
            "--release",
            "--locked",
            "-p",
            "trace-probe",
        ]))?,
        Some("benchmark") if flag("--gpu") => measurements::benchmark(matches("--gpu"))?,
        Some("compare") if args.len() == 3 => measurements::compare(&args[1], &args[2])?,
        Some("profile") if flag("--pgo") => measurements::profile(matches("--pgo"))?,
        Some("validate") if flag("--android") => {
            features::check(false)?;
            plan::check(false)?;
            audit::check()?;
            lint()?;
            test(false)?;
            if matches("--android") {
                doctor(true)?;
                pwsh("tools/android/build.ps1")?;
            }
        }
        _ => return Err(format!("Invalid arguments.\n{HELP}").into()),
    }
    Ok(())
}

fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    if let Err(e) = env::set_current_dir(root)
        .map_err(Into::into)
        .and_then(|_| dispatch(&env::args().skip(1).collect::<Vec<_>>()))
    {
        eprintln!("xtask failed: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
