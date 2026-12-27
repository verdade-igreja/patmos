//! What the app provides. The server never opens the library.

use std::path::PathBuf;

use patmos_core::RemoteState;

/// What a token may do. Phones are [`Self::Control`]. The OBS link is [`Self::Read`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenScope {
    Control,
    Read,
}

/// A token the host accepted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Authenticated {
    pub id: i64,
    pub scope: TokenScope,
}

/// A media file the host resolved inside its media folder.
///
/// `path` is chosen by the host from the stored id. The HTTP request never supplies it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteFile {
    pub path: PathBuf,
    pub content_type: String,
}

/// One song in a remote search result. The host already applied the query and the cap.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct RemoteSong {
    pub id: i64,
    pub title: String,
    pub artist: String,
    pub has_lyrics: bool,
    /// The line of the lyrics that answered the query, when the title and artist did not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<String>,
}

/// Why [`RemoteHost::pair`] refused a code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairError {
    InvalidCode,
    Expired,
}

impl std::fmt::Display for PairError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PairError::InvalidCode => write!(f, "invalid code"),
            PairError::Expired => write!(f, "expired code"),
        }
    }
}

impl std::error::Error for PairError {}

/// App state the server is allowed to touch.
///
/// `authenticate` receives the lowercase sha256 hex of the bearer token. The server
/// hashes; the host compares that digest with the one it stored and marks the remote seen.
/// `pair` returns the plain token once. The host stores the hash, not the token.
/// A [`TokenScope::Read`] token may read state, events and media files. Commands and pairing
/// refuse it.
pub trait RemoteHost: Send + Sync {
    /// sha256 hex of the token → the remote and its scope, and marks it seen.
    fn authenticate(&self, token_hash: &str) -> Option<Authenticated>;

    /// Exchanges a valid unused pairing code for a new token (returns the plain token).
    fn pair(&self, code: &str, name: &str) -> Result<String, PairError>;

    /// Library search. At most 50 rows; the host already filtered.
    fn songs(&self, query: &str) -> Vec<RemoteSong>;

    fn state(&self) -> RemoteState;

    /// The file for media `id`, or `None` when that id is not in the media folder.
    fn media_file(&self, _id: i64) -> Option<RemoteFile> {
        None
    }

    /// Wake the egui loop after a command was queued (`Context::request_repaint`).
    fn wake(&self);
}

/// `Content-Type` for a media file name. Unknown extensions are `application/octet-stream`.
pub fn media_content_type(file_name: &str) -> &'static str {
    let ext = file_name
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "mp4" => "video/mp4",
        "mov" => "video/quicktime",
        "mkv" => "video/x-matroska",
        "webm" => "video/webm",
        "m4v" => "video/x-m4v",
        _ => "application/octet-stream",
    }
}
