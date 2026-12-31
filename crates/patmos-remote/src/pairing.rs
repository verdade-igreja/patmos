//! One active pairing code and the tokens it has issued.
//!
//! The plain token is returned once and is not stored. Lookup uses the lowercase
//! sha256 hex of that token.

use std::collections::HashMap;
use std::time::Duration;

use sha2::{Digest, Sha256};

use crate::PairError;

/// Characters in a pairing code. No `0`, `O`, `1`, or `I`.
pub const CODE_ALPHABET: &str = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// Length of a pairing code.
pub const CODE_LEN: usize = 8;

/// How long a code stays valid.
pub const CODE_TTL: Duration = Duration::from_secs(5 * 60);

const CODE_TTL_MS: u64 = 5 * 60 * 1000;

#[derive(Debug)]
struct ActiveCode {
    code: String,
    issued_at_ms: u64,
}

#[derive(Debug)]
struct Paired {
    id: i64,
    name: String,
    last_seen_ms: Option<u64>,
}

/// In-memory pairing. The app can wrap it; tests use it directly.
#[derive(Debug)]
pub struct Pairing {
    active: Option<ActiveCode>,
    remotes: HashMap<String, Paired>,
    next_id: i64,
}

impl Default for Pairing {
    fn default() -> Self {
        Self::new()
    }
}

impl Pairing {
    pub fn new() -> Self {
        Self {
            active: None,
            remotes: HashMap::new(),
            next_id: 1,
        }
    }

    /// Replace any current code with a new 8-character code.
    pub fn issue(&mut self, now_ms: u64) -> String {
        let code = random_code();
        self.active = Some(ActiveCode {
            code: code.clone(),
            issued_at_ms: now_ms,
        });
        code
    }

    /// Whether `code` would still pair: it is the current one, unused and not expired.
    pub fn is_live(&self, code: &str, now_ms: u64) -> bool {
        self.active.as_ref().is_some_and(|active| {
            active.code == code && now_ms.saturating_sub(active.issued_at_ms) < CODE_TTL_MS
        })
    }

    /// Consume `code` and return a new plain token.
    ///
    /// An expired code is left in place so a retry still reports [`PairError::Expired`].
    pub fn pair(&mut self, code: &str, name: &str, now_ms: u64) -> Result<String, PairError> {
        let Some(active) = &self.active else {
            return Err(PairError::InvalidCode);
        };
        if active.code != code {
            return Err(PairError::InvalidCode);
        }
        if now_ms.saturating_sub(active.issued_at_ms) >= CODE_TTL_MS {
            return Err(PairError::Expired);
        }
        self.active = None;
        let token = new_token();
        let hash = token_hash(&token);
        let id = self.next_id;
        self.next_id += 1;
        self.remotes.insert(
            hash,
            Paired {
                id,
                name: name.to_owned(),
                last_seen_ms: None,
            },
        );
        Ok(token)
    }

    /// The remote stored under this hash, and the time it was seen.
    pub fn authenticate(&mut self, token_hash: &str, now_ms: u64) -> Option<i64> {
        let remote = self.remotes.get_mut(token_hash)?;
        remote.last_seen_ms = Some(now_ms);
        Some(remote.id)
    }

    /// Drop a paired remote. Later [`Self::authenticate`] calls return `None`.
    pub fn revoke(&mut self, id: i64) -> bool {
        let before = self.remotes.len();
        self.remotes.retain(|_, remote| remote.id != id);
        self.remotes.len() != before
    }

    pub fn name(&self, id: i64) -> Option<&str> {
        self.remotes
            .values()
            .find(|remote| remote.id == id)
            .map(|remote| remote.name.as_str())
    }

    pub fn last_seen_ms(&self, id: i64) -> Option<u64> {
        self.remotes
            .values()
            .find(|remote| remote.id == id)
            .and_then(|remote| remote.last_seen_ms)
    }

    pub fn token_hash_of(&self, id: i64) -> Option<&str> {
        self.remotes
            .iter()
            .find(|(_, remote)| remote.id == id)
            .map(|(hash, _)| hash.as_str())
    }
}

/// Lowercase sha256 hex of the plain token.
pub fn token_hash(token: &str) -> String {
    hex(&Sha256::digest(token.as_bytes()))
}

fn random_code() -> String {
    let bytes = random_bytes::<CODE_LEN>();
    let alphabet = CODE_ALPHABET.as_bytes();
    let mut code = String::with_capacity(CODE_LEN);
    for byte in bytes {
        let index = usize::from(byte) % alphabet.len();
        code.push(alphabet[index] as char);
    }
    code
}

/// 32 random bytes as 64 lowercase hex characters. The caller stores [`token_hash`] of it.
pub fn new_token() -> String {
    hex(&random_bytes::<32>())
}

fn random_bytes<const N: usize>() -> [u8; N] {
    let mut buf = [0u8; N];
    getrandom::fill(&mut buf).expect("operating system random source");
    buf
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(DIGITS[usize::from(byte >> 4)] as char);
        out.push(DIGITS[usize::from(byte & 0x0f)] as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairing_expiry_one_time_use_hash_and_revoke() {
        let mut pairing = Pairing::new();
        let first = pairing.issue(0);
        let second = pairing.issue(1);
        assert_eq!(first.len(), CODE_LEN);
        assert_eq!(second.len(), CODE_LEN);
        assert_ne!(first, second);
        assert!(first.chars().all(|ch| CODE_ALPHABET.contains(ch)));
        assert_eq!(pairing.pair(&first, "old", 1), Err(PairError::InvalidCode));
        assert!(!pairing.is_live(&first, 1));
        assert!(pairing.is_live(&second, 1));
        assert!(!pairing.is_live(&second, 1 + CODE_TTL_MS));

        let mut pairing = Pairing::new();
        let code = pairing.issue(0);
        assert_eq!(
            pairing
                .pair(&code, "phone", CODE_TTL_MS - 1)
                .as_ref()
                .map(|_| ()),
            Ok(())
        );

        let mut pairing = Pairing::new();
        let code = pairing.issue(0);
        assert_eq!(
            pairing.pair(&code, "phone", CODE_TTL_MS),
            Err(PairError::Expired)
        );
        assert_eq!(
            pairing.pair(&code, "phone", CODE_TTL_MS + 1),
            Err(PairError::Expired)
        );

        let mut pairing = Pairing::new();
        let code = pairing.issue(10);
        assert_eq!(
            pairing.pair("NOPE2345", "phone", 10),
            Err(PairError::InvalidCode)
        );
        let token = pairing.pair(&code, "Celular do Lucas", 10).unwrap();
        assert_eq!(
            pairing.pair(&code, "again", 10),
            Err(PairError::InvalidCode)
        );

        assert_eq!(token.len(), 64);
        assert!(
            token
                .chars()
                .all(|ch| ch.is_ascii_hexdigit() && !ch.is_ascii_uppercase())
        );
        let hash = token_hash(&token);
        assert_eq!(
            token_hash(""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(pairing.token_hash_of(1), Some(hash.as_str()));
        assert_ne!(pairing.token_hash_of(1), Some(token.as_str()));
        assert_eq!(pairing.name(1), Some("Celular do Lucas"));
        assert_eq!(pairing.authenticate(&token, 11), None);
        assert_eq!(pairing.authenticate(&hash, 12), Some(1));
        assert_eq!(pairing.last_seen_ms(1), Some(12));

        assert!(pairing.revoke(1));
        assert!(!pairing.revoke(1));
        assert_eq!(pairing.authenticate(&hash, 13), None);
        assert_eq!(pairing.name(1), None);
    }
}
