//! Real, loopback-only TLS with a fresh certificate. No trust-store edits,
//! mock network clients, external hosts, embedded keys or production artwork.
use super::*;
use rustls::{ServerConfig, ServerConnection, StreamOwned, pki_types::PrivatePkcs8KeyDer};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use ureq::tls::{Certificate, RootCerts, TlsConfig};

type Stream = StreamOwned<ServerConnection, TcpStream>;

struct Site {
    listener: TcpListener,
    config: Arc<ServerConfig>,
    agent: ureq::Agent,
    url: String,
}

impl Site {
    fn new() -> Self {
        let keys = rcgen::generate_simple_self_signed(vec!["127.0.0.1".into()]).unwrap();
        let roots = RootCerts::new_with_certs(&[Certificate::from_der(keys.cert.der()).to_owned()]);
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let tls = TlsConfig::builder().root_certs(roots).build();
        let agent = network::configure(tls);
        let config = ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(
                vec![keys.cert.der().clone()],
                PrivatePkcs8KeyDer::from(keys.signing_key.serialize_der()).into(),
            )
            .unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let url = format!("https://{}/pack.skypack", listener.local_addr().unwrap());
        Self {
            listener,
            config: Arc::new(config),
            agent,
            url,
        }
    }
    fn accept(&self) -> (Stream, Vec<String>) {
        let now = Instant::now();
        let stream = loop {
            if let Ok((stream, _)) = self.listener.accept() {
                break stream;
            }
            assert!(now.elapsed() < Duration::from_secs(8), "No HTTPS request");
            thread::yield_now()
        };
        stream.set_nonblocking(false).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut tls = StreamOwned::new(ServerConnection::new(self.config.clone()).unwrap(), stream);
        let lines: Vec<String> = BufReader::new(&mut tls)
            .lines()
            .map(|l| l.unwrap().to_lowercase())
            .take_while(|l| !l.is_empty())
            .collect();
        assert_eq!(lines[0], "get /pack.skypack http/1.1");
        assert!(
            !lines
                .iter()
                .any(|l| l.starts_with("cookie:") || l.starts_with("authorization:"))
        );
        (tls, lines)
    }
}

fn send(mut tls: Stream, bytes: &[u8], start: usize, end: usize) {
    if start == 0 {
        write!(tls, "HTTP/1.1 200 OK\r\n").unwrap();
    } else {
        write!(
            tls,
            "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{}/{}\r\n",
            bytes.len() - 1,
            bytes.len()
        )
        .unwrap();
    }
    write!(
        tls,
        "Content-Length: {}\r\nConnection: close\r\n\r\n",
        bytes.len() - start
    )
    .unwrap();
    tls.write_all(&bytes[start..end]).unwrap();
    tls.flush().unwrap();
    tls.conn.send_close_notify();
    let _ = tls.flush();
}

#[test]
fn https_install_check_update_and_recover_a_disconnected_stream() {
    let root = temp_dir();
    let site = Site::new();
    let source = selected(site.url.as_bytes());
    let first = generated(1, true, true);
    let next = generated(3, true, true);
    let manager = Manager::open(root.path(), render::test_forms(), Some(site.agent.clone()));
    let old_len = first.len();
    let server = thread::spawn(move || {
        let (r, headers) = site.accept();
        assert!(!headers.iter().any(|l| l.starts_with("range:")));
        send(r, &first, 0, 500);
        let (r, headers) = site.accept();
        assert!(headers.contains(&"range: bytes=500-".to_string()));
        send(r, &first, 500, first.len());
        let (r, _) = site.accept();
        send(r, &first, 0, package::HEADER);
        let (r, _) = site.accept();
        send(r, &next, 0, next.len());
    });
    manager.install(source);
    until(&manager, Phase::Interrupted);
    let s = manager.snapshot();
    assert_eq!(s.percent as usize, 500 * 100 / old_len);
    assert!(!s.installed());
    manager.resume();
    until(&manager, Phase::Installed);
    let before = fs::read(root.path().join("visuals/current")).unwrap();
    assert!(manager.apply(1, true));
    until(&manager, Phase::Idle);
    assert!(manager.start());
    until(&manager, Phase::Current);
    assert_eq!(
        before,
        fs::read(root.path().join("visuals/current")).unwrap()
    );
    assert!(manager.start());
    until(&manager, Phase::Installed);
    assert_ne!(
        before,
        fs::read(root.path().join("visuals/current")).unwrap()
    );
    assert_eq!(
        (manager.snapshot().faces, manager.snapshot().sprites),
        (1, true)
    );
    server.join().unwrap();
}

#[test]
fn resume_only_on_request_after_cold_start_and_accept_a_full_200() {
    let root = temp_dir();
    let site = Site::new();
    let bytes = generated(1, true, true);
    let partial = root.path().join("visuals");
    fs::create_dir(&partial).unwrap();
    fs::write(partial.join("pending"), site.url.as_bytes()).unwrap();
    fs::write(partial.join("incoming.part"), &bytes[..900]).unwrap();
    let manager = Manager::open(root.path(), render::test_forms(), Some(site.agent.clone()));
    assert_eq!(manager.snapshot().phase, Phase::Paused);
    assert!(site.listener.accept().is_err());
    manager.resume();
    let (r, headers) = site.accept();
    assert!(headers.contains(&"range: bytes=900-".to_string()));
    send(r, &bytes, 0, bytes.len());
    until(&manager, Phase::Installed);
    assert!(!partial.join("pending").exists());
    assert!(!partial.join("incoming.part").exists());
}

#[test]
fn incompatible_ranges_and_redirects_never_replace_a_usable_pack() {
    let root = temp_dir();
    let site = Site::new();
    let manager = Manager::open(root.path(), render::test_forms(), Some(site.agent.clone()));
    let bytes = generated(1, true, true);
    manager.install(selected(&bytes));
    until(&manager, Phase::Installed);
    let id = fs::read(root.path().join("visuals/current")).unwrap();
    for reply in [
        "302 Found\r\nLocation: https://example.invalid/test",
        "206 Partial Content\r\nContent-Range: bytes 110-119/120",
        "404 Not Found",
    ] {
        manager.install(selected(site.url.as_bytes()));
        let (mut r, _) = site.accept();
        write!(
            r,
            "HTTP/1.1 {reply}\r\nConnection: close\r\nContent-Length: 0\r\n\r\n"
        )
        .unwrap();
        r.flush().unwrap();
        drop(r);
        until(&manager, Phase::Invalid);
        assert!(manager.snapshot().installed());
        assert_eq!(id, fs::read(root.path().join("visuals/current")).unwrap());
    }
}

#[test]
fn pause_cancel_and_change_a_setting_during_update() {
    let root = temp_dir();
    let site = Site::new();
    let manager = Manager::open(root.path(), render::test_forms(), Some(site.agent.clone()));
    manager.install(selected(&generated(1, true, true)));
    until(&manager, Phase::Installed);
    manager.install(selected(site.url.as_bytes()));
    let (r, _) = site.accept();
    manager.pause();
    until(&manager, Phase::Paused);
    let bytes = generated(2, true, true);
    send(r, &bytes, 0, bytes.len());
    assert!(manager.apply(2, true));
    until(&manager, Phase::Paused);
    assert_eq!(
        (manager.snapshot().faces, manager.snapshot().sprites),
        (2, true)
    );
    manager.cancel();
    until(&manager, Phase::Idle);
    assert!(manager.snapshot().installed());
    assert!(!manager.start());
    assert!(!root.path().join("visuals/incoming.part").exists());
}

#[test]
fn closing_releases_the_transfer_and_cold_cancel_never_contacts_the_server() {
    let root = temp_dir();
    let site = Site::new();
    let bytes = generated(1, true, true);
    let manager = Manager::open(root.path(), render::test_forms(), Some(site.agent.clone()));
    manager.install(selected(site.url.as_bytes()));
    let (r, _) = site.accept();
    send(r, &bytes, 0, 500);
    until(&manager, Phase::Interrupted);
    let worker = Arc::downgrade(&manager.0);
    drop(manager);
    let start = Instant::now();
    while worker.strong_count() != 0 {
        assert!(start.elapsed() < Duration::from_secs(8));
        thread::yield_now()
    }
    let m = Manager::open(root.path(), render::test_forms(), Some(site.agent.clone()));
    assert_eq!(m.snapshot().phase, Phase::Paused);
    assert!(root.path().join("visuals/incoming.part").exists());
    m.cancel();
    until(&m, Phase::Idle);
    assert!(!root.path().join("visuals/incoming.part").exists());
    assert!(!root.path().join("visuals/pending").exists());
    assert!(site.listener.accept().is_err());
}

#[test]
fn changed_generation_during_resume_cannot_mix_content() {
    let root = temp_dir();
    let site = Site::new();
    let first = generated(1, true, true);
    let newer = generated(2, true, true);
    let manager = Manager::open(root.path(), render::test_forms(), Some(site.agent.clone()));
    manager.install(selected(site.url.as_bytes()));
    let (r, _) = site.accept();
    send(r, &first, 0, 500);
    until(&manager, Phase::Interrupted);
    manager.resume();
    let (r, _) = site.accept();
    send(r, &newer, 0, newer.len());
    until(&manager, Phase::Invalid);
    assert!(!manager.snapshot().installed());
    assert!(!root.path().join("visuals/current").exists());
}

#[test]
fn only_explicit_plain_https_source_descriptors_are_accepted() {
    use network::Address;
    assert!(Address::parse(b"https://example.invalid/art.skypack\r\n").is_ok());
    for candidate in [
        "",
        "http://example.invalid/path",
        "data:empty",
        "file:///test",
        "https://user@example.invalid/path",
        "https://example.invalid/path?secret=unused",
        "https://example.invalid/test\nhttps://example.invalid/art",
        "https://example.invalid/a#b",
    ] {
        assert!(Address::parse(candidate.as_bytes()).is_err());
    }
}
