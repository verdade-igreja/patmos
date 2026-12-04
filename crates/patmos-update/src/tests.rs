//! Every request goes to a local fake server. Nothing here reaches the internet or runs an
//! installer.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use sha2::{Digest, Sha256};

use super::*;

type Routes = Arc<Mutex<HashMap<String, (u16, Vec<u8>)>>>;

/// A tiny HTTP server answering fixed paths. Anything else is a 404.
struct Fake {
    base: String,
    routes: Routes,
    hits: Arc<AtomicUsize>,
    stop: Arc<AtomicBool>,
    /// Answer in chunks with no `Content-Length`, like a server that does not know the size.
    chunked: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Fake {
    fn start() -> Self {
        let server = tiny_http::Server::http("127.0.0.1:0").expect("bind");
        let base = format!("http://{}", server.server_addr().to_ip().expect("ip"));
        let routes = Routes::default();
        let hits = Arc::new(AtomicUsize::new(0));
        let stop = Arc::new(AtomicBool::new(false));
        let chunked = Arc::new(AtomicBool::new(false));
        let thread = {
            let (routes, hits, stop, chunked) =
                (routes.clone(), hits.clone(), stop.clone(), chunked.clone());
            std::thread::spawn(move || {
                while !stop.load(Ordering::SeqCst) {
                    let Ok(Some(request)) = server.recv_timeout(Duration::from_millis(20)) else {
                        continue;
                    };
                    hits.fetch_add(1, Ordering::SeqCst);
                    let (status, body) = routes
                        .lock()
                        .unwrap()
                        .get(request.url())
                        .cloned()
                        .unwrap_or((404, b"not found".to_vec()));
                    let _ = if chunked.load(Ordering::SeqCst) {
                        // No length given: tiny_http sends the body in chunks.
                        let reader = io::Cursor::new(body);
                        request.respond(tiny_http::Response::new(
                            tiny_http::StatusCode(status),
                            Vec::new(),
                            reader,
                            None,
                            None,
                        ))
                    } else {
                        // Like GitHub: the size is in `Content-Length`, however big the file.
                        request.respond(
                            tiny_http::Response::from_data(body)
                                .with_status_code(status)
                                .with_chunked_threshold(usize::MAX),
                        )
                    };
                }
            })
        };
        Self {
            base,
            routes,
            hits,
            stop,
            chunked,
            thread: Some(thread),
        }
    }

    fn serve(&self, path: &str, status: u16, body: impl Into<Vec<u8>>) {
        self.routes
            .lock()
            .unwrap()
            .insert(path.to_owned(), (status, body.into()));
    }

    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }

    fn client(&self) -> Client {
        Client::new(&self.base, "owner/patmos")
    }

    /// Publishes `tag` with its installer and checksum file. `sums_hash` is what the checksum
    /// file claims; pass the installer's real hash for a good release.
    fn release(&self, tag: &str, installer: &[u8], sums_hash: &str) {
        let version = tag.trim_start_matches('v');
        let name = format!("patmos-setup-{version}.exe");
        self.serve(&format!("/dl/{name}"), 200, installer);
        self.serve(
            "/dl/SHA256SUMS.txt",
            200,
            format!(
                "{sums_hash}  {name}\n{}  patmos-setup.exe\n",
                "0".repeat(64)
            ),
        );
        let json = format!(
            r#"{{"tag_name":"{tag}","body":"Notes for {tag}","html_url":"{base}/releases/{tag}",
                "assets":[
                  {{"name":"{name}","browser_download_url":"{base}/dl/{name}"}},
                  {{"name":"SHA256SUMS.txt","browser_download_url":"{base}/dl/SHA256SUMS.txt"}}
                ]}}"#,
            base = self.base
        );
        self.serve("/repos/owner/patmos/releases/latest", 200, json);
    }
}

impl Drop for Fake {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn sha(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

fn version(text: &str) -> Version {
    Version::parse(text).expect("version")
}

#[test]
fn a_newer_release_is_found_with_its_notes_and_page() {
    let fake = Fake::start();
    fake.release("v0.4.1", b"installer", &sha(b"installer"));
    let found = fake.client().latest(&version("0.4.0")).expect("check");
    let Found::Newer(release) = found else {
        panic!("expected a newer release, got {found:?}");
    };
    assert_eq!(release.version, version("0.4.1"));
    assert_eq!(release.notes, "Notes for v0.4.1");
    assert!(release.page_url.ends_with("/releases/v0.4.1"));
    assert!(release.has_installer());
}

#[test]
fn the_same_version_and_an_older_one_are_up_to_date() {
    let fake = Fake::start();
    fake.release("v0.4.0", b"x", &sha(b"x"));
    assert_eq!(
        fake.client().latest(&version("0.4.0")),
        Ok(Found::UpToDate),
        "same"
    );
    assert_eq!(
        fake.client().latest(&version("0.5.0")),
        Ok(Found::UpToDate),
        "the running build is newer than the release"
    );
}

#[test]
fn versions_compare_as_numbers_not_as_text() {
    let fake = Fake::start();
    fake.release("v0.10.0", b"x", &sha(b"x"));
    assert!(matches!(
        fake.client().latest(&version("0.9.0")),
        Ok(Found::Newer(_))
    ));
}

#[test]
fn a_tag_without_the_v_is_a_version_too() {
    let fake = Fake::start();
    fake.release("0.4.1", b"x", &sha(b"x"));
    assert!(matches!(
        fake.client().latest(&version("0.4.0")),
        Ok(Found::Newer(_))
    ));
}

#[test]
fn a_404_is_not_found() {
    let fake = Fake::start();
    assert_eq!(
        fake.client().latest(&version("0.4.0")),
        Err(Error::NotFound)
    );
}

#[test]
fn another_http_error_is_a_network_error_without_a_body() {
    let fake = Fake::start();
    fake.serve("/repos/owner/patmos/releases/latest", 503, "secret detail");
    let error = fake.client().latest(&version("0.4.0")).unwrap_err();
    assert_eq!(error, Error::Network("HTTP 503".to_owned()));
}

#[test]
fn a_dead_server_is_a_network_error() {
    let dead = {
        let fake = Fake::start();
        fake.base.clone()
    };
    let client = Client::new(&dead, "owner/patmos");
    assert!(matches!(
        client.latest(&version("0.4.0")),
        Err(Error::Network(_))
    ));
}

#[test]
fn an_answer_that_is_not_a_release_is_malformed() {
    let fake = Fake::start();
    fake.serve(
        "/repos/owner/patmos/releases/latest",
        200,
        "<html>hi</html>",
    );
    assert!(matches!(
        fake.client().latest(&version("0.4.0")),
        Err(Error::Malformed(_))
    ));
    fake.serve(
        "/repos/owner/patmos/releases/latest",
        200,
        r#"{"tag_name":"nightly","assets":[]}"#,
    );
    assert!(matches!(
        fake.client().latest(&version("0.4.0")),
        Err(Error::Malformed(_))
    ));
}

#[test]
fn a_good_installer_is_saved_after_its_hash_matches() {
    let fake = Fake::start();
    let bytes = vec![7u8; 200_000];
    fake.release("v0.4.1", &bytes, &sha(&bytes));
    let Found::Newer(release) = fake.client().latest(&version("0.4.0")).unwrap() else {
        panic!("newer");
    };
    let dir = tempfile::tempdir().unwrap();
    let mut seen = Vec::new();
    let path = fake
        .client()
        .download(&release, dir.path(), &mut |so_far, total| {
            seen.push((so_far, total));
        })
        .expect("download");
    assert_eq!(path, dir.path().join("patmos-setup-0.4.1.exe"));
    assert_eq!(fs::read(&path).unwrap(), bytes);
    let last = seen.last().copied().unwrap();
    assert_eq!(last, (200_000, Some(200_000)), "progress ends at the total");
    assert!(
        !dir.path().join("patmos-setup-0.4.1.exe.part").exists(),
        "no partial file is left"
    );
}

#[test]
fn an_installer_with_the_wrong_hash_is_refused_and_deleted() {
    let fake = Fake::start();
    fake.release("v0.4.1", b"tampered", &sha(b"the real one"));
    let Found::Newer(release) = fake.client().latest(&version("0.4.0")).unwrap() else {
        panic!("newer");
    };
    let dir = tempfile::tempdir().unwrap();
    let error = fake
        .client()
        .download(&release, dir.path(), &mut |_, _| {})
        .unwrap_err();
    assert_eq!(error, Error::HashMismatch);
    assert_eq!(
        fs::read_dir(dir.path()).unwrap().count(),
        0,
        "nothing is kept"
    );
}

#[test]
fn a_checksum_file_without_the_installer_refuses_the_download() {
    let fake = Fake::start();
    fake.release("v0.4.1", b"x", &sha(b"x"));
    fake.serve("/dl/SHA256SUMS.txt", 200, "nothing useful here\n");
    let Found::Newer(release) = fake.client().latest(&version("0.4.0")).unwrap() else {
        panic!("newer");
    };
    let dir = tempfile::tempdir().unwrap();
    let error = fake
        .client()
        .download(&release, dir.path(), &mut |_, _| {})
        .unwrap_err();
    assert_eq!(error, Error::MissingAsset);
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn a_release_without_assets_cannot_be_downloaded() {
    let fake = Fake::start();
    fake.serve(
        "/repos/owner/patmos/releases/latest",
        200,
        r#"{"tag_name":"v0.4.1","assets":[]}"#,
    );
    let Found::Newer(release) = fake.client().latest(&version("0.4.0")).unwrap() else {
        panic!("newer");
    };
    assert!(!release.has_installer());
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        fake.client()
            .download(&release, dir.path(), &mut |_, _| {})
            .unwrap_err(),
        Error::MissingAsset
    );
}

#[test]
fn a_failed_download_installs_nothing_and_leaves_no_file() {
    let fake = Fake::start();
    fake.release("v0.4.1", b"x", &sha(b"x"));
    fake.serve("/dl/patmos-setup-0.4.1.exe", 500, "boom");
    let Found::Newer(release) = fake.client().latest(&version("0.4.0")).unwrap() else {
        panic!("newer");
    };
    let dir = tempfile::tempdir().unwrap();
    let error = fake
        .client()
        .download(&release, dir.path(), &mut |_, _| {})
        .unwrap_err();
    assert_eq!(error, Error::Network("HTTP 500".to_owned()));
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn a_checking_client_makes_exactly_one_request() {
    let fake = Fake::start();
    fake.release("v0.4.1", b"x", &sha(b"x"));
    let _ = fake.client().latest(&version("0.4.0"));
    assert_eq!(fake.hits(), 1);
}

#[test]
fn the_checksum_listing_is_read_like_sha256sum_writes_it() {
    let hash = "a".repeat(64);
    let text = format!("{hash}  patmos-setup-1.0.0.exe\n{hash} *other.exe\nshort  bad.exe\n");
    assert_eq!(
        hash_for(&text, "patmos-setup-1.0.0.exe"),
        Some(hash.clone())
    );
    assert_eq!(hash_for(&text, "other.exe"), Some(hash));
    assert_eq!(hash_for(&text, "bad.exe"), None, "not a 64-digit hash");
    assert_eq!(hash_for(&text, "missing.exe"), None);
}

#[test]
fn the_silent_install_flags_are_the_ones_the_installer_reads() {
    assert!(SILENT_INSTALL_ARGS.contains(&"/VERYSILENT"));
    assert!(SILENT_INSTALL_ARGS.contains(&"/SUPPRESSMSGBOXES"));
    assert!(SILENT_INSTALL_ARGS.contains(&"/NORESTART"));
    assert!(SILENT_INSTALL_ARGS.contains(&"/RELAUNCH=1"));
}

#[cfg(not(windows))]
#[test]
fn only_windows_starts_an_installer() {
    let error = start_install(Path::new("/nonexistent")).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::Unsupported);
}

#[test]
fn a_download_with_no_known_size_still_works_and_reports_no_total() {
    let fake = Fake::start();
    fake.chunked.store(true, Ordering::SeqCst);
    let bytes = vec![3u8; 100_000];
    fake.release("v0.4.1", &bytes, &sha(&bytes));
    let Found::Newer(release) = fake.client().latest(&version("0.4.0")).unwrap() else {
        panic!("newer");
    };
    let dir = tempfile::tempdir().unwrap();
    let mut last = (0, Some(0));
    let path = fake
        .client()
        .download(&release, dir.path(), &mut |so_far, total| {
            last = (so_far, total);
        })
        .expect("download");
    assert_eq!(fs::read(path).unwrap(), bytes);
    assert_eq!(last, (100_000, None));
}
