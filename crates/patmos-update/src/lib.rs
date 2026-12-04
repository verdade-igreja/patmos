//! Looks for a newer Patmos release on GitHub and downloads its installer.
//!
//! No UI and no global state. A [`Client`] asks GitHub for the latest release of a repository
//! without a token, compares its tag with the running version, and downloads the Windows
//! installer to a folder after checking it against the release's `SHA256SUMS.txt`. The API
//! address is a parameter, so the tests point it at a local fake server and never touch the
//! internet.
//!
//! Every call blocks. The caller runs them on a worker thread.

use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};

/// The repository the app updates from.
pub const REPO: &str = "verdade-igreja/patmos";
/// GitHub's API.
pub const API_BASE: &str = "https://api.github.com";

/// How long the check may take in all. A slow network is an error, not a frozen button.
const CHECK_TIMEOUT: Duration = Duration::from_secs(15);
/// Silence on the connection that ends a download.
const DOWNLOAD_IDLE: Duration = Duration::from_secs(30);
/// The checksum file is a few lines; anything bigger is not ours.
const SUMS_LIMIT: u64 = 64 * 1024;

/// What can go wrong, in terms the page can say in plain words. None carries a token or a path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// GitHub answered 404: no published release, or the repository is not public.
    NotFound,
    /// No answer, a timeout, or an HTTP error other than 404.
    Network(String),
    /// The answer was not a release, or its tag is not a version.
    Malformed(String),
    /// The release has no installer or no checksum file for this version.
    MissingAsset,
    /// The installer's hash is not the one in `SHA256SUMS.txt`. The file was deleted.
    HashMismatch,
    /// The installer could not be written to disk.
    Disk(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::NotFound => f.write_str("release not found"),
            Error::Network(why) => write!(f, "network error: {why}"),
            Error::Malformed(why) => write!(f, "unexpected answer: {why}"),
            Error::MissingAsset => f.write_str("the release has no installer"),
            Error::HashMismatch => f.write_str("the installer does not match its checksum"),
            Error::Disk(why) => write!(f, "could not save the installer: {why}"),
        }
    }
}

impl std::error::Error for Error {}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Asset {
    name: String,
    url: String,
}

/// A published release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
    /// The release notes, as written on GitHub.
    pub notes: String,
    /// The release's page, for systems that have no installer.
    pub page_url: String,
    installer: Option<Asset>,
    sums: Option<Asset>,
}

impl Release {
    /// Reads GitHub's answer for a release. Public so a caller can build a release from a
    /// recorded answer in its own tests.
    pub fn from_json(text: &str) -> Result<Self, Error> {
        parse_release(text)
    }

    /// The Windows installer's file name for `version`.
    pub fn installer_name(version: &Version) -> String {
        format!("patmos-setup-{version}.exe")
    }

    /// Whether the release carries what [`Client::download`] needs.
    pub fn has_installer(&self) -> bool {
        self.installer.is_some() && self.sums.is_some()
    }
}

/// The result of a check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// The latest release is the running version or older.
    UpToDate,
    Newer(Release),
}

#[derive(Deserialize)]
struct ReleaseJson {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    assets: Vec<AssetJson>,
}

#[derive(Deserialize)]
struct AssetJson {
    name: String,
    browser_download_url: String,
}

pub struct Client {
    api_base: String,
    repo: String,
    check: ureq::Agent,
    download: ureq::Agent,
}

impl Client {
    /// `api_base` is `https://api.github.com` outside the tests; `repo` is `owner/name`.
    pub fn new(api_base: &str, repo: &str) -> Self {
        let agent = |global: Option<Duration>, recv_body: Option<Duration>| {
            ureq::Agent::config_builder()
                // A 404 is an answer to read, not an exception.
                .http_status_as_error(false)
                .timeout_global(global)
                .timeout_recv_body(recv_body)
                .user_agent("patmos-update")
                .build()
                .into()
        };
        Self {
            api_base: api_base.trim_end_matches('/').to_owned(),
            repo: repo.to_owned(),
            check: agent(Some(CHECK_TIMEOUT), None),
            download: agent(None, Some(DOWNLOAD_IDLE)),
        }
    }

    /// Asks for the latest release and compares it with `current`.
    pub fn latest(&self, current: &Version) -> Result<Found, Error> {
        let url = format!("{}/repos/{}/releases/latest", self.api_base, self.repo);
        let mut response = self
            .check
            .get(&url)
            .header("Accept", "application/vnd.github+json")
            .call()
            .map_err(network)?;
        match response.status().as_u16() {
            200 => {}
            404 => return Err(Error::NotFound),
            other => return Err(Error::Network(format!("HTTP {other}"))),
        }
        let text = response.body_mut().read_to_string().map_err(network)?;
        let release = parse_release(&text)?;
        Ok(if release.version > *current {
            Found::Newer(release)
        } else {
            Found::UpToDate
        })
    }

    /// Downloads the installer of `release` into `dir` and checks it against the release's
    /// `SHA256SUMS.txt`. A file that does not match is deleted and refused, so the path this
    /// returns always names a verified installer. `progress` gets the bytes so far and the
    /// total when the server says it.
    pub fn download(
        &self,
        release: &Release,
        dir: &Path,
        progress: &mut dyn FnMut(u64, Option<u64>),
    ) -> Result<PathBuf, Error> {
        let (Some(installer), Some(sums)) = (&release.installer, &release.sums) else {
            return Err(Error::MissingAsset);
        };
        let listed = self.fetch_sums(&sums.url, &installer.name)?;
        fs::create_dir_all(dir).map_err(|error| Error::Disk(error.to_string()))?;
        let part = dir.join(format!("{}.part", installer.name));
        let done = dir.join(&installer.name);
        let result = self.save(&installer.url, &part, progress);
        let digest = match result {
            Ok(digest) => digest,
            Err(error) => {
                let _ = fs::remove_file(&part);
                return Err(error);
            }
        };
        if !digest.eq_ignore_ascii_case(&listed) {
            let _ = fs::remove_file(&part);
            return Err(Error::HashMismatch);
        }
        fs::rename(&part, &done).map_err(|error| {
            let _ = fs::remove_file(&part);
            Error::Disk(error.to_string())
        })?;
        Ok(done)
    }

    fn fetch_sums(&self, url: &str, installer: &str) -> Result<String, Error> {
        let mut response = self.download.get(url).call().map_err(network)?;
        match response.status().as_u16() {
            200 => {}
            404 => return Err(Error::MissingAsset),
            other => return Err(Error::Network(format!("HTTP {other}"))),
        }
        let mut text = String::new();
        response
            .body_mut()
            .as_reader()
            .take(SUMS_LIMIT)
            .read_to_string(&mut text)
            .map_err(|error| Error::Network(error.to_string()))?;
        hash_for(&text, installer).ok_or(Error::MissingAsset)
    }

    /// Streams `url` into `path` and returns the SHA-256 of what was written, in hex.
    fn save(
        &self,
        url: &str,
        path: &Path,
        progress: &mut dyn FnMut(u64, Option<u64>),
    ) -> Result<String, Error> {
        let mut response = self.download.get(url).call().map_err(network)?;
        match response.status().as_u16() {
            200 => {}
            404 => return Err(Error::MissingAsset),
            other => return Err(Error::Network(format!("HTTP {other}"))),
        }
        let total = response.body().content_length();
        let mut reader = response.body_mut().as_reader();
        let mut file = fs::File::create(path).map_err(|error| Error::Disk(error.to_string()))?;
        let mut hasher = Sha256::new();
        let mut buffer = vec![0u8; 64 * 1024];
        let mut so_far = 0u64;
        progress(0, total);
        loop {
            let read = reader
                .read(&mut buffer)
                .map_err(|error| Error::Network(error.to_string()))?;
            if read == 0 {
                break;
            }
            hasher.update(&buffer[..read]);
            file.write_all(&buffer[..read])
                .map_err(|error| Error::Disk(error.to_string()))?;
            so_far += read as u64;
            progress(so_far, total);
        }
        file.flush()
            .map_err(|error| Error::Disk(error.to_string()))?;
        if total.is_some_and(|total| total != so_far) {
            return Err(Error::Network("the download stopped early".to_owned()));
        }
        Ok(hex(&hasher.finalize()))
    }
}

fn network(error: ureq::Error) -> Error {
    Error::Network(error.to_string())
}

fn parse_release(text: &str) -> Result<Release, Error> {
    let json: ReleaseJson =
        serde_json::from_str(text).map_err(|error| Error::Malformed(error.to_string()))?;
    let tag = json.tag_name.trim();
    let version = Version::parse(tag.strip_prefix('v').unwrap_or(tag))
        .map_err(|_| Error::Malformed(format!("tag {tag:?} is not a version")))?;
    let find = |name: &str| {
        json.assets
            .iter()
            .find(|asset| asset.name == name)
            .map(|asset| Asset {
                name: asset.name.clone(),
                url: asset.browser_download_url.clone(),
            })
    };
    Ok(Release {
        installer: find(&Release::installer_name(&version)),
        sums: find("SHA256SUMS.txt"),
        notes: json.body.unwrap_or_default().trim().to_owned(),
        page_url: json.html_url,
        version,
    })
}

/// The hash `name` has in a `sha256sum`-style listing: `<hex>  <name>`, with an optional `*`
/// before the name for binary mode.
fn hash_for(sums: &str, name: &str) -> Option<String> {
    sums.lines().find_map(|line| {
        let (hash, rest) = line.split_once(char::is_whitespace)?;
        let file = rest.trim().trim_start_matches('*');
        (file == name && hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit()))
            .then(|| hash.to_ascii_lowercase())
    })
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The arguments that make the Inno Setup installer replace the running app without asking
/// anything, and start Patmos again when it is done (`/RELAUNCH=1`, read in `patmos.iss`).
pub const SILENT_INSTALL_ARGS: [&str; 4] = [
    "/VERYSILENT",
    "/SUPPRESSMSGBOXES",
    "/NORESTART",
    "/RELAUNCH=1",
];

/// Starts the installer at `path` silently and returns without waiting. The caller closes the
/// app next: the installer stops a running Patmos anyway, but a clean exit saves its state.
/// Only Windows has an installer.
pub fn start_install(path: &Path) -> io::Result<()> {
    if !cfg!(windows) {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "only Windows has an installer",
        ));
    }
    std::process::Command::new(path)
        .args(SILENT_INSTALL_ARGS)
        .spawn()
        .map(|_| ())
}

#[cfg(test)]
mod tests;
