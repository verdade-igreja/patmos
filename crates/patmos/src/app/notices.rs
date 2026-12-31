//! The notice bar's queue. An [`info`](Notices::info) notice leaves by itself; a
//! [`problem`](Notices::problem) stays until the operator closes it, and is shown first. Within
//! each kind the newest comes first, so what was just done is answered at once and nothing
//! unread is lost.

use std::time::Duration;

/// Seconds an info notice stays on the bar.
const INFO_SECS: f64 = 6.0;
/// And one that offers a button.
const ACTION_SECS: f64 = 10.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Info,
    Problem,
}

#[derive(Clone, Debug)]
struct Entry {
    text: String,
    kind: Kind,
    /// Seconds it has been on the bar with the pointer elsewhere.
    spent: f64,
    /// When that count was last moved on. `None` when it was not running.
    since: Option<f64>,
}

#[derive(Clone, Debug, Default)]
pub(in crate::app) struct Notices {
    /// The bar shows the first: problems, then infos, each newest first.
    queue: Vec<Entry>,
}

impl Notices {
    /// Something that was done, or that needs no answer. It leaves by itself.
    pub fn info(&mut self, text: impl Into<String>) {
        self.put(text.into(), Kind::Info);
    }

    /// Something that went wrong or needs the operator. It stays until closed.
    pub fn problem(&mut self, text: impl Into<String>) {
        self.put(text.into(), Kind::Problem);
    }

    fn put(&mut self, text: String, kind: Kind) {
        if text.is_empty() {
            return;
        }
        self.retract(&text);
        let at = match kind {
            Kind::Problem => 0,
            Kind::Info => self.problems(),
        };
        let entry = Entry {
            text,
            kind,
            spent: 0.0,
            since: None,
        };
        self.queue.insert(at, entry);
    }

    fn problems(&self) -> usize {
        self.queue
            .iter()
            .filter(|entry| entry.kind == Kind::Problem)
            .count()
    }

    /// The text on the bar.
    pub fn as_deref(&self) -> Option<&str> {
        self.queue.first().map(|entry| entry.text.as_str())
    }

    pub fn is_some(&self) -> bool {
        !self.queue.is_empty()
    }

    #[cfg(test)]
    pub fn is_none(&self) -> bool {
        self.queue.is_empty()
    }

    /// The bar shows a problem.
    pub fn is_problem(&self) -> bool {
        self.queue
            .first()
            .is_some_and(|entry| entry.kind == Kind::Problem)
    }

    /// How many are waiting, the one on the bar included.
    pub fn len(&self) -> usize {
        self.queue.len()
    }

    /// Takes the one on the bar away.
    pub fn take(&mut self) -> Option<String> {
        (!self.queue.is_empty()).then(|| self.queue.remove(0).text)
    }

    /// Takes `text` away wherever it waits, because what it says is no longer so.
    pub fn retract(&mut self, text: &str) {
        self.queue.retain(|entry| entry.text != text);
    }

    #[cfg(test)]
    pub fn clear(&mut self) {
        self.queue.clear();
    }

    /// Moves the time of the notice on the bar on to `now`. The time stops while the pointer is
    /// on the bar. Returns when to look again; `None` when nothing is going to leave.
    pub fn tick(&mut self, now: f64, hovered: bool, has_action: bool) -> Option<Duration> {
        for entry in self.queue.iter_mut().skip(1) {
            entry.since = None;
        }
        let entry = self.queue.first_mut()?;
        if entry.kind == Kind::Problem || hovered {
            entry.since = None;
            return None;
        }
        if let Some(since) = entry.since {
            entry.spent += (now - since).max(0.0);
        }
        entry.since = Some(now);
        let limit = if has_action { ACTION_SECS } else { INFO_SECS };
        // A hair early counts: the frame asked for lands on the limit.
        if entry.spent + 0.001 >= limit {
            self.queue.remove(0);
            // The next one starts counting at once.
            return (!self.queue.is_empty()).then_some(Duration::ZERO);
        }
        Some(Duration::from_secs_f64(limit - entry.spent))
    }
}

/// What the tests ask: is this what the bar says?
impl PartialEq<Option<String>> for Notices {
    fn eq(&self, other: &Option<String>) -> bool {
        self.as_deref() == other.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(notices: &mut Notices, from: f64, to: f64, hovered: bool, action: bool) {
        let mut now = from;
        while now <= to + 1e-9 {
            notices.tick(now, hovered, action);
            now += 0.5;
        }
    }

    #[test]
    fn an_info_leaves_after_six_seconds_and_a_problem_stays() {
        let mut notices = Notices::default();
        notices.info("Exportação pronta.");
        run(&mut notices, 100.0, 105.5, false, false);
        assert!(notices.is_some());
        run(&mut notices, 106.0, 106.0, false, false);
        assert!(notices.is_none());
        notices.problem("Não foi possível abrir o vídeo.");
        run(&mut notices, 200.0, 900.0, false, false);
        assert!(notices.is_some() && notices.is_problem());
    }

    #[test]
    fn an_action_keeps_it_ten_seconds() {
        let mut notices = Notices::default();
        notices.info("Removido");
        run(&mut notices, 0.0, 9.5, false, true);
        assert!(notices.is_some());
        run(&mut notices, 10.0, 10.0, false, true);
        assert!(notices.is_none());
    }

    #[test]
    fn a_long_wait_before_it_is_first_seen_does_not_count() {
        let mut notices = Notices::default();
        notices.tick(0.0, false, false);
        notices.info("a");
        notices.tick(5000.0, false, false);
        assert!(notices.is_some());
    }

    #[test]
    fn the_time_stops_while_the_pointer_is_on_it() {
        let mut notices = Notices::default();
        notices.info("a");
        run(&mut notices, 0.0, 4.0, false, false);
        run(&mut notices, 4.5, 60.0, true, false);
        run(&mut notices, 60.5, 62.0, false, false);
        assert!(notices.is_some(), "4 s plus 1.5 s");
        run(&mut notices, 62.5, 63.0, false, false);
        assert!(notices.is_none());
    }

    #[test]
    fn problems_come_first_then_the_newest_and_a_repeat_shows_once() {
        let mut notices = Notices::default();
        notices.info("first");
        notices.problem("cable");
        notices.info("second");
        notices.info("second");
        assert_eq!(notices.len(), 3);
        assert_eq!(notices.take().as_deref(), Some("cable"));
        assert_eq!(notices.take().as_deref(), Some("second"));
        assert_eq!(notices.take().as_deref(), Some("first"));
        notices.info("a");
        notices.info("b");
        notices.info("a");
        assert_eq!((notices.len(), notices.as_deref()), (2, Some("a")));
    }

    #[test]
    fn a_waiting_info_keeps_the_time_it_has_not_used() {
        let mut notices = Notices::default();
        notices.info("a");
        run(&mut notices, 0.0, 4.0, false, false);
        notices.problem("p");
        run(&mut notices, 4.5, 30.0, false, false);
        notices.take();
        run(&mut notices, 30.5, 32.0, false, false);
        assert!(notices.is_some());
        run(&mut notices, 32.5, 33.0, false, false);
        assert!(notices.is_none());
    }
}
