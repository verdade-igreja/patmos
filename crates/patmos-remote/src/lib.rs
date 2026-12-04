//! HTTP server for a phone remote. No operator UI.
//!
//! The app owns playback. This crate owns the socket: it authenticates with
//! [`RemoteHost`], reads [`patmos_core::PatmosEvent`]s, and queues [`RemoteCommand`]s.
//! Pairing rules live in [`Pairing`] so tests can run without the app. `POST /api/pair`
//! still calls [`RemoteHost::pair`].

#![forbid(unsafe_code)]

mod bind;
mod command;
mod host;
mod pairing;
mod rate_limit;
mod router;
mod server;
mod sse;
mod sync;

pub use command::{RemoteCommand, refused_while_blocked};
pub use host::{
    Authenticated, PairError, RemoteFile, RemoteHost, RemoteSong, TokenScope, media_content_type,
};
pub use pairing::{CODE_ALPHABET, CODE_LEN, CODE_TTL, Pairing, new_token, token_hash};
pub use rate_limit::{
    COMMAND_WINDOW, COMMANDS_PER_SECOND, Clock, ManualClock, PAIR_ATTEMPTS_PER_MINUTE, PAIR_WINDOW,
};
pub use server::{DEFAULT_PORT, PORT_CEILING, RemoteServer, ServerOptions, StartError};

#[cfg(test)]
mod integration;
