//! Headless playback against `tests/data/tiny.mp4`.
//!
//! The clip was generated with:
//!
//! ```text
//! ffmpeg -y -hide_banner -loglevel error \
//!   -f lavfi -i "testsrc=size=160x90:rate=10:duration=2" \
//!   -f lavfi -i "sine=frequency=440:sample_rate=22050:duration=2" \
//!   -c:v libx264 -pix_fmt yuv420p -profile:v baseline -preset veryslow -crf 40 -g 20 \
//!   -c:a aac -b:a 24k -ac 1 -movflags +faststart \
//!   tests/data/tiny.mp4
//! ```

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use patmos_video::{AudioOutput, Video, VideoError, VideoOptions, audio_devices, probe};

fn clip() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/tiny.mp4")
}

fn options(looping: bool, paused: bool) -> VideoOptions {
    VideoOptions {
        looping,
        silent: false,
        volume: 1.0,
        audio: AudioOutput::Null,
        max_render: [320, 180],
        paused,
    }
}

fn open(path: &Path, looping: bool, paused: bool) -> Result<Video, VideoError> {
    Video::open(path, options(looping, paused), Box::new(|| {}))
}

fn assert_opaque(frame: &patmos_video::Frame) {
    let [width, height] = frame.size;
    assert!(width > 0 && height > 0);
    assert_eq!(frame.rgba.len(), width as usize * height as usize * 4);
    let (pixels, rest) = frame.rgba.as_chunks::<4>();
    assert!(rest.is_empty());
    assert!(pixels.iter().all(|pixel| pixel[3] == 255));
    assert!(pixels.iter().any(|pixel| pixel[..3] != [0, 0, 0]));
}

#[test]
fn probe_reads_size_duration_and_a_thumbnail() {
    let probe = probe(&clip()).expect("probe");
    assert_eq!((probe.width, probe.height), (160, 90));
    assert!(
        (1_800..2_200).contains(&probe.duration_ms),
        "duration {}",
        probe.duration_ms
    );
    assert!(probe.thumbnail.size[0] <= 320 && probe.thumbnail.size[1] <= 180);
    assert_eq!(probe.thumbnail.size, [160, 90]);
    assert_opaque(&probe.thumbnail);
}

#[test]
fn open_with_null_audio_renders_a_frame_within_3s() {
    let video = open(&clip(), false, false).expect("open");
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        if let Some(frame) = video.take_frame() {
            assert_opaque(&frame);
            video.recycle(frame);
            return;
        }
        assert!(Instant::now() < deadline, "no frame within 3s");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn playback_ends_after_about_2s_when_not_looping() {
    let started = Instant::now();
    let video = open(&clip(), false, false).expect("open");
    let mut ended_at = None;
    while started.elapsed() < Duration::from_secs(4) {
        if video.ended() {
            ended_at = Some(started.elapsed());
            break;
        }
        if let Some(err) = video.error() {
            panic!("playback error: {err}");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let ended_at = ended_at.expect("file did not end within 4s");
    assert!(
        ended_at > Duration::from_millis(1_200) && ended_at < Duration::from_millis(3_500),
        "ended after {ended_at:?}"
    );
}

#[test]
fn looping_does_not_end_within_4s() {
    let started = Instant::now();
    let video = open(&clip(), true, false).expect("open");
    while started.elapsed() < Duration::from_secs(4) {
        assert!(!video.ended(), "loop ended after {:?}", started.elapsed());
        if let Some(err) = video.error() {
            panic!("playback error: {err}");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_missing_file_is_an_open_error() {
    match open(Path::new("/no/such/patmos-video-file.mp4"), false, false) {
        Err(VideoError::Open(_)) => {}
        Err(err) => panic!("expected Open, got {err}"),
        Ok(_) => panic!("missing file opened"),
    }
}

#[test]
fn paused_open_does_not_advance_until_unpaused() {
    let video = open(&clip(), false, true).expect("open");
    assert!(video.is_paused());
    std::thread::sleep(Duration::from_millis(400));
    assert!(video.is_paused());
    let position = video.position_ms().unwrap_or(0);
    assert!(position < 250, "position {position}");
    video.set_paused(false);
    let deadline = Instant::now() + Duration::from_secs(2);
    while video.is_paused() {
        assert!(Instant::now() < deadline, "stayed paused");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn audio_device_list_starts_with_auto() {
    let devices = audio_devices();
    assert!(!devices.is_empty(), "no audio devices");
    assert_eq!(devices[0].name, "auto");
    assert!(!devices[0].description.is_empty());
}

#[test]
fn dropping_a_playing_video_does_not_wait_for_its_threads() {
    for _ in 0..3 {
        let video = open(&clip(), true, false).expect("open");
        let deadline = Instant::now() + Duration::from_secs(3);
        while video.take_frame().is_none() {
            assert!(Instant::now() < deadline, "no frame within 3s");
            std::thread::sleep(Duration::from_millis(10));
        }
        let started = Instant::now();
        drop(video);
        let took = started.elapsed();
        assert!(took < Duration::from_millis(20), "drop took {took:?}");
    }
    // The reaper freed the earlier cores: a new player still opens and renders.
    let video = open(&clip(), false, false).expect("open after drops");
    let deadline = Instant::now() + Duration::from_secs(3);
    while video.take_frame().is_none() {
        assert!(Instant::now() < deadline, "no frame within 3s");
        std::thread::sleep(Duration::from_millis(10));
    }
}
