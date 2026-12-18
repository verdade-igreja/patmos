//! GET requests to Emet. There is no method that writes.

use std::io::Read;
use std::time::Duration;

use serde::Deserialize;

use super::{Lyric, MediaFile, Service};

/// How long one read may take.
const TIMEOUT: Duration = Duration::from_secs(15);
/// A lyrics library is text. Anything larger is not an answer we asked for.
const BODY_LIMIT: u64 = 8 * 1024 * 1024;
/// One screen file. Emet refuses anything over 50 MB.
const FILE_LIMIT: u64 = 50 * 1024 * 1024;
/// A video can take longer than a page of lyrics.
const FILE_TIMEOUT: Duration = Duration::from_secs(120);

/// Why a read failed. The words never include the token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Error {
    /// The address or the key was empty, so nothing was sent.
    Missing,
    Unauthorized,
    Network,
    Malformed,
    /// The file is over 50 MB, so it was not kept.
    TooLarge,
    /// The address is not `https://`, so the token would cross the network in the clear.
    /// Nothing was sent.
    Insecure,
}

pub(crate) struct Client {
    base: String,
    token: String,
    church: String,
    agent: ureq::Agent,
}

impl Client {
    /// `base` is the site, such as `https://emet.verdadeigreja.com`. `church` may be empty: a
    /// key pinned to one church (AUTH-13) needs no header, and [`Self::whoami`] names it.
    pub(crate) fn new(base: &str, token: &str, church: &str) -> Result<Self, Error> {
        let base = base.trim().trim_end_matches('/').to_owned();
        let token = token.trim().to_owned();
        let church = church.trim().to_owned();
        if base.is_empty() || token.is_empty() {
            return Err(Error::Missing);
        }
        if !secure(&base) {
            return Err(Error::Insecure);
        }
        let agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(TIMEOUT))
            .user_agent("patmos")
            .build()
            .into();
        Ok(Self {
            base,
            token,
            church,
            agent,
        })
    }

    /// Which church the key reaches. A key Emet refuses is [`Error::Unauthorized`]; so is a
    /// church the person is not in (Emet answers 404 there).
    pub(crate) fn whoami(&self) -> Result<Whoami, Error> {
        let text = self.read("/api/patmos/whoami", Error::Unauthorized)?;
        let row: WhoamiJson = serde_json::from_str(&text).map_err(|_| Error::Malformed)?;
        if row.church_id.trim().is_empty() {
            return Err(Error::Malformed);
        }
        Ok(Whoami {
            church_id: row.church_id,
            church_name: row.church_name,
        })
    }

    pub(crate) fn services(&self, days: u32) -> Result<Vec<Service>, Error> {
        let text = self.get(&format!("/api/patmos/services?days={days}"))?;
        let rows: Vec<ServiceJson> = serde_json::from_str(&text).map_err(|_| Error::Malformed)?;
        Ok(rows.into_iter().map(Service::from).collect())
    }

    pub(crate) fn lyrics(&self) -> Result<Vec<Lyric>, Error> {
        let text = self.get("/api/patmos/lyrics")?;
        let rows: Vec<LyricJson> = serde_json::from_str(&text).map_err(|_| Error::Malformed)?;
        Ok(rows.into_iter().map(Lyric::from).collect())
    }

    /// The screen files prepared for one service. `event_id` is the id Emet sent.
    pub(crate) fn media(&self, event_id: &str) -> Result<Vec<MediaFile>, Error> {
        if !safe_id(event_id) {
            return Err(Error::Malformed);
        }
        let text = self.get(&format!("/api/patmos/services/{event_id}/media"))?;
        let rows: Vec<MediaJson> = serde_json::from_str(&text).map_err(|_| Error::Malformed)?;
        Ok(rows.into_iter().map(MediaFile::from).collect())
    }

    /// The bytes of one file from [`Self::media`].
    pub(crate) fn media_file(&self, event_id: &str, variant_id: &str) -> Result<Vec<u8>, Error> {
        if !safe_id(event_id) || !safe_id(variant_id) {
            return Err(Error::Malformed);
        }
        self.get_bytes(&format!(
            "/api/patmos/services/{event_id}/media/{variant_id}"
        ))
    }

    fn get(&self, path: &str) -> Result<String, Error> {
        self.read(path, Error::Network)
    }

    /// One JSON read; `not_found` is what a 404 means on this route.
    fn read(&self, path: &str, not_found: Error) -> Result<String, Error> {
        let url = format!("{}{path}", self.base);
        let bearer = format!("Bearer {}", self.token);
        let mut request = self
            .agent
            .get(&url)
            .header("Authorization", &bearer)
            .header("Accept", "application/json");
        if !self.church.is_empty() {
            request = request.header("X-Church-Id", &self.church);
        }
        let mut response = request.call().map_err(|_| Error::Network)?;
        match response.status().as_u16() {
            200 => {}
            401 | 403 => return Err(Error::Unauthorized),
            404 => return Err(not_found),
            _ => return Err(Error::Network),
        }
        let mut text = String::new();
        response
            .body_mut()
            .as_reader()
            .take(BODY_LIMIT)
            .read_to_string(&mut text)
            .map_err(|_| Error::Network)?;
        Ok(text)
    }

    fn get_bytes(&self, path: &str) -> Result<Vec<u8>, Error> {
        let url = format!("{}{path}", self.base);
        let bearer = format!("Bearer {}", self.token);
        let mut request = self
            .agent
            .get(&url)
            .config()
            .timeout_global(Some(FILE_TIMEOUT))
            .build()
            .header("Authorization", &bearer);
        if !self.church.is_empty() {
            request = request.header("X-Church-Id", &self.church);
        }
        let mut response = request.call().map_err(|_| Error::Network)?;
        match response.status().as_u16() {
            200 => {}
            401 | 403 => return Err(Error::Unauthorized),
            413 => return Err(Error::TooLarge),
            _ => return Err(Error::Network),
        }
        let mut bytes = Vec::new();
        response
            .body_mut()
            .as_reader()
            .take(FILE_LIMIT + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| Error::Network)?;
        if bytes.len() as u64 > FILE_LIMIT {
            return Err(Error::TooLarge);
        }
        Ok(bytes)
    }
}

/// `https://`, or plain `http://` to this machine only (a local Emet, and the tests).
fn secure(base: &str) -> bool {
    let lower = base.to_ascii_lowercase();
    if lower.starts_with("https://") {
        return true;
    }
    let Some(rest) = lower.strip_prefix("http://") else {
        return false;
    };
    let authority = rest.split('/').next().unwrap_or("");
    let host = if authority.starts_with("[::1]") {
        "[::1]"
    } else {
        authority.split(':').next().unwrap_or("")
    };
    matches!(host, "localhost" | "127.0.0.1" | "[::1]")
}

/// A service id or a variant id: one path segment, nothing else.
fn safe_id(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

/// The church a key reaches (`GET /api/patmos/whoami`). The person is never named.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Whoami {
    pub church_id: String,
    pub church_name: String,
}

#[derive(Deserialize)]
struct WhoamiJson {
    church_id: String,
    church_name: String,
}

#[derive(Deserialize)]
struct LyricJson {
    title: String,
    #[serde(default)]
    artist: Option<String>,
    #[serde(default)]
    lyrics: Option<String>,
    #[serde(default)]
    link: Option<String>,
    updated_at: String,
}

#[derive(Deserialize)]
struct MediaJson {
    variant_id: String,
    name: String,
    file_name: String,
}

#[derive(Deserialize)]
struct ServiceJson {
    id: String,
    name: String,
    starts_at: String,
    songs: Vec<LyricJson>,
}

impl From<LyricJson> for Lyric {
    fn from(row: LyricJson) -> Self {
        Self {
            title: row.title,
            artist: row.artist.unwrap_or_default(),
            lyrics: row.lyrics.unwrap_or_default(),
            link: row.link.unwrap_or_default(),
            updated_at: row.updated_at,
        }
    }
}

impl From<MediaJson> for MediaFile {
    fn from(row: MediaJson) -> Self {
        Self {
            variant_id: row.variant_id,
            name: row.name,
            file_name: row.file_name,
        }
    }
}

impl From<ServiceJson> for Service {
    fn from(row: ServiceJson) -> Self {
        Self {
            id: row.id,
            name: row.name,
            starts_at: row.starts_at,
            songs: row.songs.into_iter().map(Lyric::from).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use tiny_http::{Header, Response, Server, StatusCode};

    use super::*;

    struct Hit {
        method: String,
        url: String,
        authorization: String,
        church: String,
    }

    fn serve(status: u16, body: &str) -> (String, mpsc::Receiver<Hit>) {
        let server = Server::http("127.0.0.1:0").expect("port");
        let address = format!("http://{}", server.server_addr());
        let (sender, receiver) = mpsc::channel();
        let body = body.to_owned();
        std::thread::spawn(move || {
            let request = server.recv().expect("request");
            let hit = Hit {
                method: request.method().to_string(),
                url: request.url().to_owned(),
                authorization: header(&request, "authorization"),
                church: header(&request, "x-church-id"),
            };
            let response = Response::from_string(body)
                .with_status_code(StatusCode(status))
                .with_header(
                    Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap(),
                );
            let _ = request.respond(response);
            let _ = sender.send(hit);
        });
        (address, receiver)
    }

    fn header(request: &tiny_http::Request, name: &str) -> String {
        request
            .headers()
            .iter()
            .find(|item| item.field.as_str().as_str().eq_ignore_ascii_case(name))
            .map(|item| item.value.as_str().to_owned())
            .unwrap_or_default()
    }

    #[test]
    fn lyrics_and_services_are_get_and_carry_the_token_and_church() {
        let (address, hits) = serve(
            200,
            r#"[{"title":"Grande é o Senhor","artist":"Adhemar","lyrics":"verso","link":null,"updated_at":"2026-12-01T12:00:00Z"}]"#,
        );
        let client = Client::new(&address, "segredo", "church-1").expect("client");
        let lyrics = client.lyrics().expect("lyrics");
        let hit = hits.recv().expect("hit");
        assert_eq!(hit.method, "GET");
        assert_eq!(hit.url, "/api/patmos/lyrics");
        assert_eq!(hit.authorization, "Bearer segredo");
        assert_eq!(hit.church, "church-1");
        assert_eq!(lyrics[0].title, "Grande é o Senhor");
        assert_eq!(lyrics[0].link, "");

        let (address, hits) = serve(
            200,
            r#"[{"id":"svc","name":"Domingo","starts_at":"2026-12-20T13:00:00Z","ends_at":"2026-12-20T15:00:00Z","songs":[{"id":"song","title":"Santo","artist":null,"lyrics":null,"link":null,"updated_at":"2026-12-01T12:00:00Z"}]}]"#,
        );
        let client = Client::new(&format!("{address}/"), "segredo", "church-1").expect("client");
        let services = client.services(14).expect("services");
        let hit = hits.recv().expect("hit");
        assert_eq!(hit.method, "GET");
        assert_eq!(hit.url, "/api/patmos/services?days=14");
        assert_eq!(services[0].name, "Domingo");
        assert_eq!(services[0].songs[0].lyrics, "");
    }

    #[test]
    fn a_refusal_is_unauthorized_and_an_empty_token_sends_nothing() {
        let (address, hits) = serve(401, "");
        let client = Client::new(&address, "segredo", "church-1").expect("client");
        assert_eq!(client.lyrics(), Err(Error::Unauthorized));
        assert_eq!(hits.recv().expect("hit").method, "GET");
        assert!(Client::new(&address, "  ", "church-1").is_err());
    }

    #[test]
    fn only_https_or_this_machine_gets_the_token() {
        let insecure = |base: &str| matches!(Client::new(base, "t", "c"), Err(Error::Insecure));
        assert!(!insecure("https://emet.verdadeigreja.com"));
        assert!(!insecure("HTTPS://emet.verdadeigreja.com/"));
        assert!(!insecure("http://127.0.0.1:8080"));
        assert!(!insecure("http://localhost"));
        assert!(!insecure("http://[::1]:3000"));
        assert!(insecure("http://emet.verdadeigreja.com"));
        assert!(insecure("http://localhost.evil.example"));
        assert!(insecure("http://127.0.0.1.evil.example"));
        assert!(insecure("emet.verdadeigreja.com"));
    }

    #[test]
    fn media_is_a_get_for_that_service_and_a_bad_id_is_not_sent() {
        let (address, hits) = serve(
            200,
            r#"[{"variant_id":"file-1","name":"Dízimos","file_name":"dizimos.png","mime_type":"image/png","updated_at":"2026-12-01T12:00:00Z"}]"#,
        );
        let client = Client::new(&address, "segredo", "church-1").expect("client");
        let files = client.media("svc-1").expect("media");
        let hit = hits.recv().expect("hit");
        assert_eq!(hit.method, "GET");
        assert_eq!(hit.url, "/api/patmos/services/svc-1/media");
        assert_eq!(hit.authorization, "Bearer segredo");
        assert_eq!(files[0].name, "Dízimos");
        assert_eq!(files[0].file_name, "dizimos.png");
        assert_eq!(client.media("svc/1"), Err(Error::Malformed));
        assert_eq!(client.media_file("svc-1", "../x"), Err(Error::Malformed));
    }

    #[test]
    fn a_media_file_is_the_bytes_and_an_oversize_refusal_is_too_large() {
        let (address, hits) = serve(200, "png-bytes");
        let client = Client::new(&address, "segredo", "church-1").expect("client");
        let bytes = client.media_file("svc-1", "file-1").expect("file");
        let hit = hits.recv().expect("hit");
        assert_eq!(hit.url, "/api/patmos/services/svc-1/media/file-1");
        assert_eq!(bytes, b"png-bytes");

        let (address, _hits) = serve(413, "");
        let client = Client::new(&address, "segredo", "church-1").expect("client");
        assert_eq!(client.media_file("svc-1", "file-1"), Err(Error::TooLarge));
    }

    #[test]
    fn whoami_names_the_church_and_a_pinned_key_sends_no_church_header() {
        let (address, hits) = serve(
            200,
            r#"{"church_id":"church-1","church_name":"Igreja Central","scope":"patmos","expires_at":null,"can_read_songs":true,"can_write_lyrics":false,"features":["church_pinned_token"]}"#,
        );
        let client = Client::new(&address, "segredo", "").expect("client");
        let who = client.whoami().expect("whoami");
        let hit = hits.recv().expect("hit");
        assert_eq!(hit.url, "/api/patmos/whoami");
        assert_eq!(hit.authorization, "Bearer segredo");
        assert_eq!(hit.church, "", "no X-Church-Id without a church");
        assert_eq!(
            who,
            Whoami {
                church_id: "church-1".to_owned(),
                church_name: "Igreja Central".to_owned(),
            }
        );

        let (address, _hits) = serve(404, r#"{"detail":"Church not found."}"#);
        let client = Client::new(&address, "segredo", "").expect("client");
        assert_eq!(client.whoami(), Err(Error::Unauthorized));
        let (address, _hits) = serve(404, "");
        let client = Client::new(&address, "segredo", "").expect("client");
        assert_eq!(
            client.services(14),
            Err(Error::Network),
            "404 elsewhere is not a refusal"
        );
        let (address, _hits) = serve(200, r#"{"church_id":"","church_name":"x"}"#);
        let client = Client::new(&address, "segredo", "").expect("client");
        assert_eq!(client.whoami(), Err(Error::Malformed));
    }

    #[test]
    fn a_broken_answer_is_malformed() {
        let (address, _hits) = serve(200, "not-json");
        let client = Client::new(&address, "segredo", "church-1").expect("client");
        assert_eq!(client.services(14), Err(Error::Malformed));
    }
}
