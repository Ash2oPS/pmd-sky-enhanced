use super::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::io::Cursor;

fn manifest(tag: &str, data: &[u8]) -> Value {
    let digest = format!("sha256:{:x}", Sha256::digest(data));
    json!({
        "tag_name": tag,
        "prerelease": false,
        "draft": false,
        "body": "Nouvelle zone.\r\n\r\n  Correctifs.\nTroisième ligne.",
        "assets": [
            {"name":"sky-desktop.exe", "size": data.len(),"state":"uploaded","digest":digest},
            {"name":"sky-player.apk", "size": 20,"state":"uploaded","digest":digest}
        ]
    })
}

#[test]
fn only_complete_newer_stable_releases_are_visible() {
    assert!(
        !sky_desktop::release()["repository"]
            .as_str()
            .unwrap()
            .is_empty()
    );
    assert!(github::newer(&manifest(&format!("v{}", current()), b"abc"), current()).is_none());
    for tag in [
        "v0.1.0",
        "v0.0.99",
        "v00.2.0",
        "v0.2.0-beta",
        "main",
        "0.2.0",
        "v0.2",
        "v1.0.0.1",
        "v1.+0.0",
        "v1000000000.1.1",
    ] {
        assert!(
            github::newer(&manifest(tag, b"abc"), "0.1.0").is_none(),
            "{tag}"
        );
    }
    let valid = manifest("v0.10.0", b"abc");
    let result = github::newer(&valid, "0.9.9").unwrap();
    assert_eq!(result.notes, ["Nouvelle zone.", "Correctifs."]);
    for key in ["draft", "prerelease"] {
        let mut bad = valid.clone();
        bad[key] = true.into();
        assert!(github::newer(&bad, "0.1.0").is_none());
    }
    for i in [0, 1] {
        let mut bad = valid.clone();
        bad["assets"][i]["digest"] = format!("sha256:{}", "A".repeat(64)).into();
        assert!(github::newer(&bad, "0.1.0").is_none());
        bad["assets"][i]["digest"] = Value::Null;
        assert!(github::newer(&bad, "0.1.0").is_none());
        bad["assets"].as_array_mut().unwrap().remove(i);
        assert!(github::newer(&bad, "0.1.0").is_none());
    }
}

#[test]
fn only_https_release_download_hosts_can_receive_the_range() {
    assert!(github::trusted_cdn(
        "https://release-assets.githubusercontent.com/file?test=1"
    ));
    for rejected in [
        "http://objects.githubusercontent.com/file",
        "https://objects.githubusercontent.com@example.invalid/file",
        "https://release-assets.githubusercontent.com.example.invalid/file",
    ] {
        assert!(!github::trusted_cdn(rejected));
    }
}

#[test]
fn partial_progress_is_reused_and_tampered_files_never_launch() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let release = github::newer(&manifest("v1.0.0", b"abcdef"), "0.1.0").unwrap();
    let path = release.partial(dir.path());
    let status = Status::new();
    let state = || status.latest.lock().unwrap().view.state;
    let interrupted = github::receive(&release, &path, &status, |n| {
        assert_eq!(n, 0);
        Ok((0, Box::new(Cursor::new(b"abc"))))
    });
    assert_eq!(
        interrupted.unwrap_err().kind(),
        io::ErrorKind::UnexpectedEof
    );
    status.pause.store(true, Ordering::Release);
    let tail = |n| -> io::Result<(u64, Box<dyn io::Read>)> {
        assert_eq!(n, 3);
        Ok((3, Box::new(Cursor::new(b"def"))))
    };
    github::receive(&release, &path, &status, tail)?;
    assert_eq!(state(), UpdateState::Paused);
    status.pause.store(false, Ordering::Release);
    github::receive(&release, &path, &status, tail)?;
    assert_eq!(state(), UpdateState::Ready);
    std::fs::write(&path, b"abcdeX")?;
    github::receive(&release, &path, &status, |_| panic!("already complete"))?;
    assert_eq!(state(), UpdateState::Failed);
    assert_eq!(path.metadata()?.len(), 0);
    std::fs::write(&path, b"ab")?;
    github::receive(&release, &path, &status, |n| {
        assert_eq!(n, 2);
        // A server ignoring Range must completely replace the partial file.
        Ok((0, Box::new(Cursor::new(b"abcdef"))))
    })?;
    assert_eq!(state(), UpdateState::Ready);
    Ok(())
}
