//! Output frame intervals over the last second.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

pub struct FrameStats {
    frames: VecDeque<Instant>,
}

impl FrameStats {
    pub fn new() -> Self {
        Self {
            frames: VecDeque::new(),
        }
    }

    /// Records a frame and drops frames older than one second before `at`.
    pub fn record(&mut self, at: Instant) {
        let window = Duration::from_secs(1);
        while self
            .frames
            .front()
            .is_some_and(|frame| at.saturating_duration_since(*frame) > window)
        {
            self.frames.pop_front();
        }
        self.frames.push_back(at);
    }

    /// Mean and worst interval between recorded frames.
    ///
    /// `None` when fewer than two frames are recorded.
    pub fn intervals(&self) -> Option<(Duration, Duration)> {
        let mut frames = self.frames.iter();
        let mut previous = frames.next()?;
        let mut count = 0u32;
        let mut sum = Duration::ZERO;
        let mut worst = Duration::ZERO;
        for frame in frames {
            let interval = frame.saturating_duration_since(*previous);
            sum += interval;
            if interval > worst {
                worst = interval;
            }
            previous = frame;
            count += 1;
        }
        if count == 0 {
            return None;
        }
        Some((sum / count, worst))
    }
}

impl Default for FrameStats {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::FrameStats;

    #[test]
    fn intervals_are_none_with_fewer_than_two_frames() {
        let base = Instant::now();
        let mut stats = FrameStats::new();
        assert_eq!(stats.intervals(), None);
        stats.record(base);
        assert_eq!(stats.intervals(), None);
    }

    #[test]
    fn intervals_are_the_mean_and_the_worst() {
        let base = Instant::now();
        let mut stats = FrameStats::new();
        stats.record(base);
        stats.record(base + Duration::from_millis(10));
        stats.record(base + Duration::from_millis(40));
        assert_eq!(
            stats.intervals(),
            Some((Duration::from_millis(20), Duration::from_millis(30)))
        );
    }

    #[test]
    fn record_drops_frames_older_than_one_second() {
        let base = Instant::now();
        let mut stats = FrameStats::new();
        stats.record(base);
        stats.record(base + Duration::from_millis(200));
        stats.record(base + Duration::from_secs(1));

        let (mean, worst) = stats.intervals().expect("three frames inside the window");
        assert_eq!(mean, Duration::from_millis(500));
        assert_eq!(worst, Duration::from_millis(800));

        stats.record(base + Duration::from_secs(1) + Duration::from_millis(1));
        let (mean, worst) = stats
            .intervals()
            .expect("the frame from the start of the window was dropped");
        assert_eq!(mean, Duration::from_nanos(400_500_000));
        assert_eq!(worst, Duration::from_millis(800));
    }
}
