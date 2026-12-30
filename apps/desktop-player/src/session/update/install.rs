//! The verified new player is its own Windows helper. Run it beside the
//! original, then rename it into place after the original releases its lock.
//! No shell, arbitrary destination, elevated installer or writable script.
use super::github::{BINARY, Release};
use sha2::{Digest, Sha256};
use std::{
    env,
    fs::{self, File},
    io,
    os::windows::fs::OpenOptionsExt,
    path::Path,
    process::Command,
    thread,
    time::{Duration, Instant},
};

const STAGED: &str = "sky-desktop.pending.exe";

fn digest(mut file: &File) -> io::Result<String> {
    let mut hash = Sha256::new();
    io::copy(&mut file, &mut hash)?;
    Ok(format!("{:x}", hash.finalize()))
}

fn locked(path: &Path) -> io::Result<File> {
    // Deny writes and deletion between verifying a file and launching it.
    let handle = File::options().read(true).share_mode(1).open(path)?;
    if !path.symlink_metadata()?.is_file() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    Ok(handle)
}

pub fn start(path: &Path, release: &Release) -> io::Result<()> {
    let exe = env::current_exe()?;
    if exe.file_name().is_none_or(|n| n != BINARY) {
        return Err(io::Error::other("unexpected executable name"));
    }
    let old = digest(&locked(&exe)?)?;
    let staged = exe.with_file_name(STAGED);
    let mut source = locked(path)?;
    let mut temp = tempfile::NamedTempFile::new_in(exe.parent().unwrap())?;
    io::copy(&mut source, &mut temp)?;
    temp.as_file().sync_all()?;
    if !release.verify(temp.as_file())? {
        return Err(io::ErrorKind::InvalidData.into());
    }
    drop(temp.persist(&staged)?);
    let verified = locked(&staged)?;
    if !release.verify(&verified)? {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Command::new(staged)
        .arg("--apply-release")
        .arg(old)
        .args(env::args_os().skip(1))
        .spawn()?;
    drop(source);
    let _ = fs::remove_file(path);
    Ok(())
}

pub fn apply() -> io::Result<()> {
    let staged = env::current_exe()?;
    if staged.file_name().is_none_or(|n| n != STAGED) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut args = env::args_os().skip(2);
    let expected = args.next().ok_or(io::ErrorKind::InvalidInput)?;
    let families = match (args.next(), args.next()) {
        (None, None) => false,
        (Some(flag), None) if flag == "--families" => true,
        _ => return Err(io::ErrorKind::InvalidInput.into()),
    };
    let exe = staged.with_file_name(BINARY);
    let mut guard = locked(&exe)?;
    if expected != digest(&guard)?.as_str() {
        return Err(io::Error::other("player changed during installation"));
    }
    let mut backup = tempfile::NamedTempFile::new_in(exe.parent().unwrap())?;
    io::Seek::rewind(&mut guard)?;
    io::copy(&mut guard, &mut backup)?;
    backup.as_file().sync_all()?;

    drop(guard);
    let backup = backup.into_temp_path();
    let deadline = Instant::now() + Duration::from_secs(12);
    loop {
        match fs::rename(&staged, &exe) {
            Ok(()) => break,
            Err(e) if Instant::now() >= deadline => return Err(e),
            Err(_) => thread::sleep(Duration::from_millis(100)),
        }
    }
    let mut restart = Command::new(&exe);
    if families {
        restart.arg("--families");
    }
    if let Err(e) = restart.spawn() {
        backup.persist(&exe).map_err(|e| e.error)?;
        return Err(e);
    }
    Ok(())
}
