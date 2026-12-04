//! Announcements on air: short texts drawn over whatever the output shows.
//!
//! At most one announcement holds each position (top, centre, bottom). Publishing into a taken
//! position replaces it, and publishing an announcement that is already on air moves it. Each
//! entry keeps a copy of the text taken at publishing, so editing the library entry later does
//! not change what is on screen. Nothing here is saved: a restart starts with nothing on air.
//!
//! Drawing is the caller's job. This module owns the state, the time rules and the geometry
//! (where the band of each position sits, how far a scrolling text has travelled), so they can
//! be tested without a window.

use std::time::{Duration, Instant};

/// Where an announcement sits on the output.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AnnouncePos {
    Top,
    Centre,
    Bottom,
}

impl AnnouncePos {
    pub const ALL: [AnnouncePos; 3] = [AnnouncePos::Top, AnnouncePos::Centre, AnnouncePos::Bottom];
}

/// How the text moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AnnounceMotion {
    /// The text stays where it is.
    Still,
    /// The text runs right to left without stopping.
    Scrolling,
}

/// Duration choices: 10, 30 and 60 seconds as buttons, any value from 1 to 3600 seconds, or
/// until stopped (`None`).
pub const DURATION_PRESETS_SECS: [u32; 3] = [10, 30, 60];
pub const DEFAULT_DURATION_SECS: u32 = 30;
pub const MIN_DURATION_SECS: u32 = 1;
pub const MAX_DURATION_SECS: u32 = 3600;

/// A typed duration kept inside 1 to 3600 seconds.
pub fn clamp_duration_secs(secs: u32) -> u32 {
    secs.clamp(MIN_DURATION_SECS, MAX_DURATION_SECS)
}

/// A band is this fraction of the output height.
pub const BAND_HEIGHT_FRACTION: f32 = 0.10;
/// A text in a band is this fraction of the band height tall, so type scales with the output.
pub const TEXT_HEIGHT_FRACTION: f32 = 0.6;
/// A scrolling text crosses this many output widths each second.
pub const SCROLL_WIDTHS_PER_SECOND: f32 = 0.15;
/// The still box in the middle is at most this fraction of the output width.
pub const CENTRE_BOX_WIDTH_FRACTION: f32 = 0.7;

/// A rectangle in output pixels, origin at the top left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// The band of `pos` on an output of `width` by `height`: full width, 10% of the height, at the
/// top, at the bottom or centred vertically.
pub fn band(pos: AnnouncePos, width: f32, height: f32) -> Band {
    let h = height * BAND_HEIGHT_FRACTION;
    let y = match pos {
        AnnouncePos::Top => 0.0,
        AnnouncePos::Centre => (height - h) / 2.0,
        AnnouncePos::Bottom => height - h,
    };
    Band {
        x: 0.0,
        y,
        w: width,
        h,
    }
}

/// Font size for text on an output of `output_height`: type scales with the output.
pub fn text_size(output_height: f32) -> f32 {
    output_height * BAND_HEIGHT_FRACTION * TEXT_HEIGHT_FRACTION
}

/// Widest the still box in the middle may be on an output of `width`.
pub fn centre_box_max_width(width: f32) -> f32 {
    width * CENTRE_BOX_WIDTH_FRACTION
}

/// Left edge, inside a band of `band_width`, of a scrolling text of `text_width` that started
/// `elapsed` ago. It enters at the right edge, leaves at the left and enters again, so it never
/// stops. The speed is a fixed share of the band width per second.
pub fn scroll_x(elapsed: Duration, band_width: f32, text_width: f32) -> f32 {
    let cycle = band_width + text_width.max(0.0);
    if cycle <= 0.0 {
        return 0.0;
    }
    let travelled = (elapsed.as_secs_f32() * band_width * SCROLL_WIDTHS_PER_SECOND) % cycle;
    band_width - travelled
}

/// One announcement on air.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OnAir {
    /// Identifies this showing, so "stop" names one entry even when the same announcement
    /// is published again.
    pub key: u64,
    /// The library announcement it came from.
    pub announcement: i64,
    pub name: String,
    /// The text as it was at publishing.
    pub text: String,
    pub pos: AnnouncePos,
    pub motion: AnnounceMotion,
    pub started: Instant,
    /// `None`: until stopped.
    pub ends_at: Option<Instant>,
}

/// What is on air, at most one entry per position.
#[derive(Clone, Debug, Default)]
pub struct OnAirSet {
    entries: Vec<OnAir>,
    next_key: u64,
}

impl OnAirSet {
    pub fn new() -> Self {
        Self::default()
    }

    /// Puts the announcement on air now, for `duration` (`None`: until stopped).
    ///
    /// An entry in the same position is replaced, and an entry of the same announcement in
    /// another position is dropped, so the same announcement is never on air twice. A blank
    /// text is not published and returns `None`. Otherwise returns the new entry's key.
    #[allow(clippy::too_many_arguments)]
    pub fn publish(
        &mut self,
        announcement: i64,
        name: &str,
        text: &str,
        pos: AnnouncePos,
        motion: AnnounceMotion,
        duration: Option<Duration>,
        now: Instant,
    ) -> Option<u64> {
        if text.trim().is_empty() {
            return None;
        }
        self.entries
            .retain(|entry| entry.pos != pos && entry.announcement != announcement);
        let key = self.next_key;
        self.next_key += 1;
        self.entries.push(OnAir {
            key,
            announcement,
            name: name.to_owned(),
            text: text.to_owned(),
            pos,
            motion,
            started: now,
            ends_at: duration.map(|duration| now + duration),
        });
        Some(key)
    }

    /// Stops one entry. False when it was not on air.
    pub fn stop(&mut self, key: u64) -> bool {
        let before = self.entries.len();
        self.entries.retain(|entry| entry.key != key);
        self.entries.len() != before
    }

    /// Stops every entry. False when nothing was on air.
    pub fn stop_all(&mut self) -> bool {
        let any = !self.entries.is_empty();
        self.entries.clear();
        any
    }

    /// Removes the entries whose end time has come. True when any left.
    pub fn expire(&mut self, now: Instant) -> bool {
        let before = self.entries.len();
        self.entries
            .retain(|entry| entry.ends_at.is_none_or(|end| end > now));
        self.entries.len() != before
    }

    /// What is on air, oldest first.
    pub fn entries(&self) -> &[OnAir] {
        &self.entries
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// True while the library announcement is on air.
    pub fn contains_announcement(&self, announcement: i64) -> bool {
        self.entries
            .iter()
            .any(|entry| entry.announcement == announcement)
    }

    /// True when a scrolling text is on air, so the screen must redraw every frame.
    pub fn has_motion(&self) -> bool {
        self.entries
            .iter()
            .any(|entry| entry.motion == AnnounceMotion::Scrolling)
    }

    /// Time until the next entry ends, to schedule a redraw. `None` when none is timed.
    pub fn next_expiry(&self, now: Instant) -> Option<Duration> {
        self.entries
            .iter()
            .filter_map(|entry| entry.ends_at)
            .map(|end| end.saturating_duration_since(now))
            .min()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn publish(set: &mut OnAirSet, id: i64, text: &str, pos: AnnouncePos, now: Instant) -> u64 {
        set.publish(
            id,
            "name",
            text,
            pos,
            AnnounceMotion::Still,
            Some(Duration::from_secs(30)),
            now,
        )
        .unwrap()
    }

    #[test]
    fn publishing_in_a_taken_position_replaces_it() {
        let now = Instant::now();
        let mut set = OnAirSet::new();
        publish(&mut set, 1, "first", AnnouncePos::Top, now);
        publish(&mut set, 2, "second", AnnouncePos::Bottom, now);
        publish(&mut set, 3, "third", AnnouncePos::Top, now);
        let texts: Vec<_> = set.entries().iter().map(|e| e.text.as_str()).collect();
        assert_eq!(texts, ["second", "third"]);
    }

    #[test]
    fn the_same_announcement_twice_is_one() {
        let now = Instant::now();
        let mut set = OnAirSet::new();
        publish(&mut set, 1, "text", AnnouncePos::Top, now);
        publish(&mut set, 1, "text", AnnouncePos::Bottom, now);
        assert_eq!(set.entries().len(), 1);
        assert_eq!(set.entries()[0].pos, AnnouncePos::Bottom);
        publish(&mut set, 1, "text", AnnouncePos::Bottom, now);
        assert_eq!(set.entries().len(), 1);
    }

    #[test]
    fn a_blank_text_is_not_published() {
        let mut set = OnAirSet::new();
        let none = set.publish(
            1,
            "n",
            "  \n",
            AnnouncePos::Top,
            AnnounceMotion::Still,
            None,
            Instant::now(),
        );
        assert_eq!(none, None);
        assert!(set.is_empty());
    }

    #[test]
    fn an_entry_expires_at_its_end_time_and_not_before() {
        let now = Instant::now();
        let mut set = OnAirSet::new();
        publish(&mut set, 1, "timed", AnnouncePos::Top, now);
        set.publish(
            2,
            "n",
            "forever",
            AnnouncePos::Bottom,
            AnnounceMotion::Still,
            None,
            now,
        );
        assert_eq!(set.next_expiry(now), Some(Duration::from_secs(30)));
        assert!(!set.expire(now + Duration::from_millis(29_999)));
        assert_eq!(set.entries().len(), 2);
        assert!(set.expire(now + Duration::from_secs(30)));
        let texts: Vec<_> = set.entries().iter().map(|e| e.text.as_str()).collect();
        assert_eq!(texts, ["forever"]);
        assert_eq!(set.next_expiry(now), None);
        assert!(!set.expire(now + Duration::from_secs(100_000)));
    }

    #[test]
    fn stopping_one_and_stopping_all() {
        let now = Instant::now();
        let mut set = OnAirSet::new();
        let top = publish(&mut set, 1, "a", AnnouncePos::Top, now);
        publish(&mut set, 2, "b", AnnouncePos::Centre, now);
        publish(&mut set, 3, "c", AnnouncePos::Bottom, now);
        assert!(set.stop(top));
        assert!(!set.stop(top));
        assert_eq!(set.entries().len(), 2);
        assert!(set.stop_all());
        assert!(set.is_empty());
        assert!(!set.stop_all());
    }

    #[test]
    fn the_text_is_a_copy_taken_at_publishing() {
        let now = Instant::now();
        let mut library_text = String::from("before");
        let mut set = OnAirSet::new();
        publish(&mut set, 1, &library_text, AnnouncePos::Top, now);
        library_text.push_str(" and after an edit");
        assert_eq!(set.entries()[0].text, "before");
    }

    #[test]
    fn bands_cover_ten_percent_of_the_height_at_two_output_sizes() {
        for (w, h) in [(1920.0, 1080.0), (1280.0, 720.0)] {
            let top = band(AnnouncePos::Top, w, h);
            let centre = band(AnnouncePos::Centre, w, h);
            let bottom = band(AnnouncePos::Bottom, w, h);
            let tall = h * 0.1;
            assert_eq!(
                top,
                Band {
                    x: 0.0,
                    y: 0.0,
                    w,
                    h: tall
                }
            );
            assert_eq!(bottom.y + bottom.h, h);
            assert_eq!(bottom.h, tall);
            assert!((centre.y - (h - tall) / 2.0).abs() < 1e-3);
            assert_eq!(centre.w, w);
            assert!((centre.y + centre.h / 2.0 - h / 2.0).abs() < 1e-3);
        }
        assert_eq!(band(AnnouncePos::Top, 1920.0, 1080.0).h, 108.0);
        assert_eq!(band(AnnouncePos::Bottom, 1280.0, 720.0).y, 648.0);
        assert!(text_size(1080.0) > text_size(720.0));
    }

    #[test]
    fn a_scrolling_text_advances_with_time_and_wraps() {
        let (band_w, text_w) = (1000.0, 400.0);
        let start = scroll_x(Duration::ZERO, band_w, text_w);
        assert_eq!(start, band_w);
        let later = scroll_x(Duration::from_secs(1), band_w, text_w);
        assert!(later < start);
        assert!(scroll_x(Duration::from_secs(2), band_w, text_w) < later);
        // After one full cycle it is back at the right edge.
        let cycle_secs = (band_w + text_w) / (band_w * SCROLL_WIDTHS_PER_SECOND);
        let wrapped = scroll_x(Duration::from_secs_f32(cycle_secs + 1.0), band_w, text_w);
        assert!((wrapped - later).abs() < 1.0, "{wrapped} vs {later}");
        // It is fully off to the left just before the wrap.
        let end = scroll_x(Duration::from_secs_f32(cycle_secs - 0.01), band_w, text_w);
        assert!(end <= -text_w + 2.0);
    }

    #[test]
    fn typed_durations_stay_between_one_second_and_an_hour() {
        assert_eq!(clamp_duration_secs(0), 1);
        assert_eq!(clamp_duration_secs(45), 45);
        assert_eq!(clamp_duration_secs(99_999), 3600);
        assert_eq!(DEFAULT_DURATION_SECS, 30);
    }
}
