//! User-selected HTTPS sources only. No cookies, platform proxy, redirects,
//! uploads, account data, telemetry, retries or background update checks.
use crate::package::{Error, Result};
use std::io::Read;
use std::time::Duration;
use ureq::{Agent, http::Uri, tls::TlsConfig};

#[derive(Clone, PartialEq, Eq)]
pub struct Address(String);

impl Address {
    pub fn parse(b: &[u8]) -> Result<Self> {
        if b.len() > 2050 {
            return Err(Error::Invalid);
        }
        let s = std::str::from_utf8(b)
            .map_err(|_| Error::Invalid)?
            .trim_end_matches(['\n', '\r']);
        let uri = s.parse::<Uri>().map_err(|_| Error::Invalid)?;
        if !s.starts_with("https://")
            || s.len() > 2048
            || !s.is_ascii()
            || s.contains(['#', '\\', '?', '@'])
            || s.bytes().any(|b| b <= 32 || b == 127)
            || uri.host().is_none_or(str::is_empty)
            || uri.path().len() < 2
        {
            return Err(Error::Invalid);
        }
        Ok(Self(s.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

pub fn client() -> Agent {
    configure(TlsConfig::default())
}
pub fn configure(tls: TlsConfig) -> Agent {
    let timeout = Some(Duration::from_secs(12));
    Agent::config_builder()
        .tls_config(tls)
        .https_only(true)
        .max_redirects(0)
        .proxy(None)
        .http_status_as_error(false)
        .timeout_resolve(timeout)
        .timeout_connect(timeout)
        .timeout_recv_response(timeout)
        .timeout_per_read(timeout)
        .timeout_per_write(timeout)
        .user_agent("Sky-Art/1")
        .build()
        .new_agent()
}

pub struct Response {
    pub body: Box<dyn Read>,
    pub offset: u64,
    pub length: Option<u64>,
}

pub fn request(
    agent: &Agent,
    address: &Address,
    offset: u64,
    total: Option<u64>,
) -> Result<Response> {
    let mut get = agent
        .get(address.as_str())
        .header("Accept-Encoding", "identity");
    if offset > 0 {
        get = get.header("Range", format!("bytes={offset}-"));
    }
    let response = get.call().map_err(|_| Error::Offline)?;
    let fields = response.headers();
    if fields.contains_key("content-encoding") && fields["content-encoding"] != "identity" {
        return Err(Error::Invalid);
    }
    let length = fields
        .get("content-length")
        .map(|v| {
            v.to_str()
                .ok()
                .and_then(|s| s.parse::<u64>().ok())
                .ok_or(Error::Invalid)
        })
        .transpose()?;
    let actual = match response.status().as_u16() {
        200 if !fields.contains_key("content-range") => 0,
        206 if offset > 0 => {
            let total = total.ok_or(Error::Invalid)?;
            let expected = format!("bytes {offset}-{}/{total}", total - 1);
            if fields.get("content-range").and_then(|s| s.to_str().ok()) != Some(expected.as_str())
            {
                return Err(Error::Invalid);
            }
            offset
        }
        408 | 429 | 500..=599 => return Err(Error::Offline),
        _ => return Err(Error::Invalid),
    };
    if let (Some(n), Some(t)) = (length, total)
        && actual.checked_add(n) != Some(t)
    {
        return Err(Error::Invalid);
    }
    if actual == 0 && length.is_some_and(|n| n < crate::package::HEADER as u64) {
        return Err(Error::Invalid);
    }
    Ok(Response {
        body: Box::new(response.into_body().into_reader()),
        offset: actual,
        length,
    })
}
