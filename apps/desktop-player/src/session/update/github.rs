//! Anonymous stable releases only. Never follow URLs supplied in release
//! notes or API asset fields. GitHub redirects the fixed asset URL to its CDN.
use super::{Status, UpdateState, current};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, Read, Seek, Write},
    os::windows::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    sync::atomic::Ordering,
    time::Duration,
};
use ureq::Agent;

pub const BINARY: &str = "sky-desktop.exe";

#[derive(Clone, Debug)]
pub struct Release {
    pub version: String,
    pub notes: [String; 2],
    pub size: u64,
    pub digest: String,
}

impl Release {
    pub fn partial(&self, cache: &Path) -> PathBuf {
        cache.join(format!("desktop-{}.part", self.digest))
    }

    pub fn verify(&self, mut file: &File) -> io::Result<bool> {
        if file.metadata()?.len() != self.size {
            return Ok(false);
        }
        file.rewind()?;
        let mut hash = Sha256::new();
        io::copy(&mut file, &mut hash)?;
        Ok(format!("{:x}", hash.finalize()) == self.digest)
    }
}

fn repository() -> &'static str {
    sky_desktop::release()["repository"]
        .as_str()
        .expect("release repository")
}

pub fn client() -> Agent {
    let timeout = Some(Duration::from_secs(12));
    Agent::config_builder()
        .https_only(true)
        .max_redirects(0)
        .proxy(None)
        .http_status_as_error(false)
        .timeout_resolve(timeout)
        .timeout_connect(timeout)
        .timeout_recv_response(timeout)
        .timeout_per_read(timeout)
        .timeout_per_write(timeout)
        .user_agent("Sky-Desktop")
        .build()
        .new_agent()
}

fn numbers(version: &str) -> Option<[u32; 3]> {
    let mut parts = version.split('.');
    let mut values = [0; 3];
    for value in &mut values {
        let part = parts.next()?;
        if part.len() > 9
            || !part.bytes().all(|c| c.is_ascii_digit())
            || (part.starts_with('0') && part.len() > 1)
        {
            return None;
        }
        *value = part.parse().ok()?;
    }
    parts.next().is_none().then_some(values)
}

fn asset(data: &Value, name: &str) -> Option<(u64, String)> {
    let mut matches = data["assets"]
        .as_array()?
        .iter()
        .filter(|a| a["name"] == name);
    let entry = matches.next()?;
    let size = entry["size"].as_u64()?;
    let digest = entry["digest"].as_str()?.strip_prefix("sha256:")?;
    if matches.next().is_some()
        || entry["state"] != "uploaded"
        || !(1..=512 * 1024 * 1024).contains(&size)
        || digest.len() != 64
        || !digest
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return None;
    }
    Some((size, digest.to_owned()))
}

pub(super) fn newer(data: &Value, installed: &str) -> Option<Release> {
    let version = data["tag_name"].as_str()?.strip_prefix('v')?;
    if data["draft"] != false
        || data["prerelease"] != false
        || numbers(version)? <= numbers(installed)?
    {
        return None;
    }
    asset(data, "sky-player.apk")?;
    let (size, digest) = asset(data, BINARY)?;
    let mut notes = data["body"]
        .as_str()
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    Some(Release {
        version: version.into(),
        size,
        digest,
        notes: std::array::from_fn(|_| {
            notes.next().unwrap_or_default().chars().take(128).collect()
        }),
    })
}

pub fn check(client: &Agent) -> io::Result<Option<Release>> {
    let url = format!(
        "https://api.github.com/repos/{}/releases/latest",
        repository()
    );
    let mut response = client
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(io::Error::other)?;
    match response.status().as_u16() {
        404 => Ok(None),
        200 => {
            let bytes = response
                .body_mut()
                .with_config()
                .limit(512 * 1024)
                .read_to_vec()
                .map_err(io::Error::other)?;
            Ok(newer(&serde_json::from_slice(&bytes)?, current()))
        }
        _ => Err(io::Error::other("release check unavailable")),
    }
}

fn download(client: &Agent, release: &Release, offset: u64) -> io::Result<(u64, Box<dyn Read>)> {
    let url = format!(
        "https://github.com/{}/releases/download/v{}/{BINARY}",
        repository(),
        release.version
    );
    let request = |url: &str| {
        let mut req = client.get(url).header("Accept-Encoding", "identity");
        if offset > 0 {
            req = req.header("Range", format!("bytes={offset}-"));
        }
        req.call().map_err(io::Error::other)
    };
    let mut response = request(&url)?;
    if matches!(response.status().as_u16(), 301 | 302 | 303 | 307 | 308) {
        let location = response
            .headers()
            .get("location")
            .and_then(|v| v.to_str().ok())
            .filter(|url| trusted_cdn(url))
            .ok_or(io::ErrorKind::InvalidData)?;
        response = request(location)?;
    }
    let headers = response.headers();
    let range = headers.get("content-range");
    let start = match response.status().as_u16() {
        200 if range.is_none() => 0,
        206 if offset > 0
            && range.is_some_and(|s| {
                *s == format!("bytes {offset}-{}/{}", release.size - 1, release.size)
            }) =>
        {
            offset
        }
        _ => return Err(io::Error::other("unexpected release range")),
    };
    if headers
        .get("content-encoding")
        .is_some_and(|v| v != "identity")
        || headers
            .get("content-length")
            .is_some_and(|v| *v != (release.size - start).to_string())
    {
        return Err(io::Error::other("unexpected release body"));
    }
    Ok((start, Box::new(response.into_body().into_reader())))
}

pub(super) fn trusted_cdn(url: &str) -> bool {
    let Ok(uri) = url.parse::<ureq::http::Uri>() else {
        return false;
    };
    uri.scheme_str() == Some("https")
        && matches!(
            uri.authority().map(|a| a.as_str()),
            Some("release-assets.githubusercontent.com" | "objects.githubusercontent.com")
        )
}

pub fn transfer(client: &Agent, release: &Release, path: &Path, status: &Status) -> io::Result<()> {
    receive(release, path, status, |offset| {
        download(client, release, offset)
    })
}

pub(super) fn receive(
    release: &Release,
    path: &Path,
    status: &Status,
    request: impl FnOnce(u64) -> io::Result<(u64, Box<dyn Read>)>,
) -> io::Result<()> {
    let dir = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(dir)?;
    if !dir.symlink_metadata()?.is_dir() || path.symlink_metadata().is_ok_and(|m| !m.is_file()) {
        return Err(io::Error::other("invalid update path"));
    }
    let mut file = File::options()
        .read(true)
        .write(true)
        .truncate(false)
        .create(true)
        .share_mode(0)
        .open(path)?;
    let mut offset = file.metadata()?.len();
    if offset > release.size {
        file.set_len(0)?;
        offset = 0;
    }
    if offset < release.size {
        let (mut n, mut reader) = request(offset)?;
        file.set_len(n)?;
        file.seek(io::SeekFrom::Start(n))?;
        let mut buffer = [0; 65536];
        let mut last = None;
        loop {
            let percent = (100 * n / release.size) as u8;
            if status.pause.load(Ordering::Acquire) {
                status.show(UpdateState::Paused, percent);
                return Ok(());
            }
            if last != Some(percent) {
                status.show(UpdateState::Downloading, percent);
                last = Some(percent);
            }
            let count = reader.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            n += count as u64;
            if n > release.size {
                return Err(io::ErrorKind::InvalidData.into());
            }
            file.write_all(&buffer[..count])?;
        }
        if n != release.size {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        file.sync_all()?;
    }
    status.show(UpdateState::Verifying, 100);
    if !release.verify(&file)? {
        file.set_len(0)?;
        status.show(UpdateState::Failed, 0);
    } else {
        drop(file);
        status.show(UpdateState::Ready, 100);
    }
    Ok(())
}
