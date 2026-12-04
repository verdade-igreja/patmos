//! Sliding windows for commands and pairing attempts.
//!
//! The clock is injectable so tests move time without sleeping.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// Commands accepted per token in [`COMMAND_WINDOW`].
pub const COMMANDS_PER_SECOND: usize = 20;

/// Width of the command window.
pub const COMMAND_WINDOW: Duration = Duration::from_secs(1);

/// Pairing attempts accepted per IP in [`PAIR_WINDOW`].
pub const PAIR_ATTEMPTS_PER_MINUTE: usize = 10;

/// Width of the pairing window.
pub const PAIR_WINDOW: Duration = Duration::from_secs(60);

const COMMAND_WINDOW_MS: u64 = 1_000;
const PAIR_WINDOW_MS: u64 = 60_000;

/// Monotonic milliseconds. [`ManualClock`] stands in for wall time in tests.
pub trait Clock: Send + Sync {
    fn now_ms(&self) -> u64;
}

/// Test clock. `advance` moves every limiter that shares it.
#[derive(Debug)]
pub struct ManualClock {
    ms: AtomicU64,
}

impl ManualClock {
    pub fn new(ms: u64) -> Self {
        Self {
            ms: AtomicU64::new(ms),
        }
    }

    pub fn set(&self, ms: u64) {
        self.ms.store(ms, Ordering::SeqCst);
    }

    pub fn advance(&self, by: u64) {
        self.ms.fetch_add(by, Ordering::SeqCst);
    }
}

impl Clock for ManualClock {
    fn now_ms(&self) -> u64 {
        self.ms.load(Ordering::SeqCst)
    }
}

pub(crate) struct SystemClock {
    start: Instant,
}

impl SystemClock {
    pub(crate) fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }
}

impl Clock for SystemClock {
    fn now_ms(&self) -> u64 {
        u64::try_from(self.start.elapsed().as_millis()).unwrap_or(u64::MAX)
    }
}

pub(crate) struct RateLimiter {
    clock: Arc<dyn Clock>,
    commands: HashMap<String, Vec<u64>>,
    pairs: HashMap<String, Vec<u64>>,
}

impl RateLimiter {
    pub(crate) fn new(clock: Arc<dyn Clock>) -> Self {
        Self {
            clock,
            commands: HashMap::new(),
            pairs: HashMap::new(),
        }
    }

    pub(crate) fn allow_command(&mut self, token_hash: &str) -> bool {
        allow(
            self.clock.as_ref(),
            &mut self.commands,
            token_hash,
            COMMAND_WINDOW_MS,
            COMMANDS_PER_SECOND,
        )
    }

    pub(crate) fn allow_pair(&mut self, ip: &str) -> bool {
        allow(
            self.clock.as_ref(),
            &mut self.pairs,
            ip,
            PAIR_WINDOW_MS,
            PAIR_ATTEMPTS_PER_MINUTE,
        )
    }
}

fn allow(
    clock: &dyn Clock,
    slots: &mut HashMap<String, Vec<u64>>,
    key: &str,
    window_ms: u64,
    limit: usize,
) -> bool {
    let now = clock.now_ms();
    if let Some(entry) = slots.get_mut(key) {
        entry.retain(|at| now.saturating_sub(*at) < window_ms);
        if entry.len() >= limit {
            return false;
        }
        entry.push(now);
        return true;
    }
    slots.insert(key.to_owned(), vec![now]);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_clock(clock: &Arc<ManualClock>) -> RateLimiter {
        RateLimiter::new(Arc::clone(clock) as Arc<dyn Clock>)
    }

    #[test]
    fn rate_limiting() {
        let clock = Arc::new(ManualClock::new(0));
        let mut commands = with_clock(&clock);

        for _ in 0..COMMANDS_PER_SECOND {
            assert!(commands.allow_command("token-a"));
        }
        assert!(!commands.allow_command("token-a"));
        assert!(commands.allow_command("token-b"));

        clock.advance(COMMAND_WINDOW_MS - 1);
        assert!(!commands.allow_command("token-a"));
        clock.advance(1);
        assert!(commands.allow_command("token-a"));

        let pair_clock = Arc::new(ManualClock::new(0));
        let mut pairs = with_clock(&pair_clock);
        for _ in 0..PAIR_ATTEMPTS_PER_MINUTE {
            assert!(pairs.allow_pair("10.0.0.1"));
        }
        assert!(!pairs.allow_pair("10.0.0.1"));
        assert!(pairs.allow_pair("10.0.0.2"));
        pair_clock.advance(PAIR_WINDOW_MS - 1);
        assert!(!pairs.allow_pair("10.0.0.1"));
        pair_clock.advance(1);
        assert!(pairs.allow_pair("10.0.0.1"));
    }
}
