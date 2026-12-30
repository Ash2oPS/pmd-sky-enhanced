#![cfg(windows)]
//! Exercise the real two-process Windows handoff without a ROM or window.
//! Only a temporary fake player is eligible for replacement.
use sha2::{Digest, Sha256};
use std::{fs, io, process::Command};

#[test]
fn replacing_a_player_requires_the_unchanged_previous_binary() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let old = dir.path().join("sky-desktop.exe");
    let staged = dir.path().join("sky-desktop.pending.exe");
    let profile = dir.path().join("private");
    let source = env!("CARGO_BIN_EXE_sky-desktop");
    fs::create_dir(&profile)?;
    fs::write(profile.join("sentinel"), b"untouched")?;
    fs::write(&old, b"original")?;
    fs::copy(source, &staged)?;
    let launch = |digest: &str| {
        Command::new(&staged)
            .args(["--apply-release", digest])
            .output()
    };
    assert!(!launch("wrong")?.status.success());
    let expected = format!("{:x}", Sha256::digest(b"original"));
    let extra = Command::new(&staged)
        .args(["--apply-release", &expected, "--unexpected"])
        .output()?;
    assert!(!extra.status.success());
    assert_eq!(fs::read(&old)?, b"original");
    let result = launch(&expected)?;
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(!staged.exists());
    assert_eq!(fs::read(old)?, fs::read(source)?);
    assert_eq!(fs::read(profile.join("sentinel"))?, b"untouched");
    Ok(())
}
