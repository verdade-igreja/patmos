//! Wakes the projector's render thread. One waiter, any number of callers.

use std::sync::{Condvar, Mutex, PoisonError};
use std::time::Duration;

#[derive(Default)]
pub(in crate::app) struct Waker {
    /// A wake that no wait has taken yet, so one that comes while the thread paints is kept.
    asked: Mutex<bool>,
    changed: Condvar,
}

impl Waker {
    /// Never blocks on the paint: the lock is held only to flip the flag.
    pub(in crate::app) fn wake(&self) {
        *self.asked.lock().unwrap_or_else(PoisonError::into_inner) = true;
        self.changed.notify_one();
    }

    /// Returns after a wake, or after `timeout`. `None` waits for a wake. True when woken.
    pub(in crate::app) fn wait(&self, timeout: Option<Duration>) -> bool {
        let asked = self.asked.lock().unwrap_or_else(PoisonError::into_inner);
        let mut asked = match timeout {
            Some(timeout) => {
                self.changed
                    .wait_timeout_while(asked, timeout, |asked| !*asked)
                    .unwrap_or_else(PoisonError::into_inner)
                    .0
            }
            None => self
                .changed
                .wait_while(asked, |asked| !*asked)
                .unwrap_or_else(PoisonError::into_inner),
        };
        std::mem::take(&mut *asked)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Instant;

    use super::*;

    #[test]
    fn a_wake_before_the_wait_is_not_lost_and_counts_once() {
        let waker = Waker::default();
        waker.wake();
        waker.wake();
        waker.wait(None);
        let start = Instant::now();
        waker.wait(Some(Duration::from_millis(20)));
        assert!(start.elapsed() >= Duration::from_millis(20));
    }

    #[test]
    fn a_wake_from_another_thread_ends_an_endless_wait() {
        let waker = Arc::new(Waker::default());
        let caller = Arc::clone(&waker);
        let thread = std::thread::spawn(move || caller.wake());
        waker.wait(None);
        thread.join().unwrap();
    }
}
