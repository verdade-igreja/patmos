//! Typed tempo for the Fundo editor: fold a BPM into 50–200, and fit whole beats so the
//! loop stays inside the speed slider. No microphone: that is ticket 14.

/// 50 is the floor and the fallback when no beat is found; 200 is the ceiling because real
/// worship/pop tempi sit well below it and anything faster a tracker reports is almost always
/// double time.
pub const BPM_MIN: f32 = 50.0;
pub const BPM_MAX: f32 = 200.0;
/// The most beats a loop can hold: the slider's 60 s at [`BPM_MAX`].
pub const BEATS_MAX: f32 = 200.0;

/// Folds `bpm` by octaves into `BPM_MIN..=BPM_MAX` (anything not a real tempo becomes `BPM_MIN`).
pub fn clamp_bpm(mut bpm: f32) -> f32 {
    if !(bpm.is_finite() && bpm > 0.0) {
        return BPM_MIN;
    }
    while bpm < BPM_MIN {
        bpm *= 2.0;
    }
    while bpm > BPM_MAX {
        bpm *= 0.5;
    }
    bpm.clamp(BPM_MIN, BPM_MAX)
}

/// Whole beats per loop at `bpm`: starts from `beats` and doubles or halves it until the loop
/// lasts between `min` and `max` seconds, so the motion stays locked to the beat.
pub fn fit_beats(beats: f32, bpm: f32, min: f32, max: f32) -> f32 {
    // Infinity would never halve down into range.
    let mut beats = if beats.is_finite() {
        beats.round().clamp(1.0, BEATS_MAX)
    } else {
        1.0
    };
    while beats * 60.0 / bpm < min {
        beats *= 2.0;
    }
    while beats * 60.0 / bpm > max && beats >= 2.0 {
        beats = (beats / 2.0).floor();
    }
    beats
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backdrop::{LOOP_MAX, LOOP_MIN};

    #[test]
    fn beats_stay_whole_and_keep_the_loop_in_range() {
        let (min, max) = (LOOP_MIN, LOOP_MAX);
        for bpm in [40.0, 60.0, 90.0, 120.0, 160.0, 200.0, 240.0] {
            for start in [1.0, 3.0, 5.0, 8.0, 500.0] {
                let b = fit_beats(start, bpm, min, max);
                let secs = b * 60.0 / bpm;
                assert!(
                    b >= 1.0 && b.fract() == 0.0,
                    "{bpm} from {start}: {b} beats"
                );
                assert!((min..=max).contains(&secs), "{bpm} from {start}: {secs}s");
            }
        }
        // In range already: left alone.
        assert_eq!(fit_beats(8.0, 120.0, min, max), 8.0);
        // One beat at 200 BPM is too short: grows instead of collapsing to the minimum.
        assert_eq!(fit_beats(1.0, 200.0, min, max), 8.0);
        // 120 BPM with 4 beats is 2 s, the slider's fast end.
        assert_eq!(fit_beats(4.0, 120.0, min, max), 4.0);
        assert!((4.0_f32 * 60.0 / 120.0 - 2.0).abs() < 1e-6);
    }

    #[test]
    fn a_beat_count_out_of_all_range_still_returns() {
        for beats in [f32::INFINITY, f32::NEG_INFINITY, f32::NAN, f32::MAX] {
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || tx.send(fit_beats(beats, 120.0, LOOP_MIN, LOOP_MAX)));
            let fitted = rx
                .recv_timeout(std::time::Duration::from_secs(5))
                .unwrap_or_else(|_| panic!("fit_beats({beats}) did not return"));
            let seconds = fitted * 60.0 / 120.0;
            assert!(
                (LOOP_MIN..=LOOP_MAX).contains(&seconds),
                "{beats}: {fitted}"
            );
        }
        for bpm in [
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::MAX,
            f32::MIN_POSITIVE,
        ] {
            assert!((BPM_MIN..=BPM_MAX).contains(&clamp_bpm(bpm)), "{bpm}");
        }
    }

    #[test]
    fn bpm_folds_into_range() {
        for (x, want) in [
            (25.0, 50.0),
            (30.0, 60.0),
            (240.0, 120.0),
            (400.0, 200.0),
            (120.0, 120.0),
            (0.0, 50.0),
            (-5.0, 50.0),
            (f32::NAN, 50.0),
        ] {
            assert_eq!(clamp_bpm(x), want, "{x}");
        }
    }
}
