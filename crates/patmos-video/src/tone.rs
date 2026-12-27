//! A short sound on one output, for "Testar som".

use std::ffi::CString;
use std::io::Write;
use std::path::Path;
use std::time::{Duration, Instant};

use crate::ffi;
use crate::probe::IdleCore;
use crate::{AudioOutput, VideoError, player};

const RATE: u32 = 44_100;
/// Two notes, so it is not taken for a hum of the desk.
const NOTES: [f32; 2] = [523.25, 783.99];
const NOTE_SECS: f32 = 0.35;
const FADE_SECS: f32 = 0.03;
const LEVEL: f32 = 0.35;
const GIVE_UP: Duration = Duration::from_secs(5);

/// Plays two notes on `audio` at `volume` and returns when they are over. It writes the sound to
/// `file` first and removes it at the end. Blocks for about a second: call it on a worker.
///
/// [`VideoError::Open`] when the output could not be opened.
pub fn play_tone(file: &Path, audio: &AudioOutput, volume: f32) -> Result<(), VideoError> {
    player::ensure_runtime()?;
    let failed = |err: std::io::Error| VideoError::Open(err.to_string());
    std::fs::File::create(file)
        .and_then(|mut out| out.write_all(&wav()))
        .map_err(failed)?;
    let played = play(file, audio, volume);
    let _ = std::fs::remove_file(file);
    played
}

fn play(file: &Path, audio: &AudioOutput, volume: f32) -> Result<(), VideoError> {
    let volume = player::volume_option(volume);
    let mut options = vec![("volume", volume.as_str())];
    match audio {
        AudioOutput::Null => options.push(("ao", "null")),
        AudioOutput::Device(name) => options.push(("audio-device", name)),
        AudioOutput::Default => {}
    }
    let core = IdleCore::with_options(&options)
        .ok_or_else(|| VideoError::Open("mpv could not start".to_owned()))?;
    let path = file
        .to_str()
        .and_then(|path| CString::new(path).ok())
        .ok_or_else(|| VideoError::Open("path is not Unicode".to_owned()))?;
    let args = [c"loadfile".as_ptr(), path.as_ptr(), std::ptr::null()];
    // SAFETY: `core` is initialized and this thread is its only user. `args` is a
    // null-terminated list of C strings that live for the call. mpv copies them.
    let code = unsafe { ffi::mpv_command(core.handle(), args.as_ptr()) };
    if code < 0 {
        return Err(VideoError::Open(ffi::error_to_string(code)));
    }
    let deadline = Instant::now() + GIVE_UP;
    while Instant::now() < deadline {
        // SAFETY: this thread is the only caller of `mpv_wait_event` on this core. The event
        // stays valid until the next wait and is fully read before then. For `END_FILE`, `data`
        // is an `mpv_event_end_file`.
        let end = unsafe {
            let event = ffi::mpv_wait_event(core.handle(), 0.1);
            if event.is_null() || (*event).event_id != ffi::MPV_EVENT_END_FILE {
                continue;
            }
            let data = (*event).data.cast::<ffi::MpvEventEndFile>();
            if data.is_null() {
                continue;
            }
            ((*data).reason, (*data).error)
        };
        return match end {
            (ffi::MPV_END_FILE_REASON_EOF, _) => Ok(()),
            (_, error) => Err(VideoError::Open(ffi::error_to_string(error))),
        };
    }
    Err(VideoError::Timeout)
}

/// The two notes as a 16-bit mono WAV file.
fn wav() -> Vec<u8> {
    let count = (NOTE_SECS * RATE as f32) as usize;
    let mut samples = Vec::with_capacity(count * NOTES.len() * 2);
    for note in NOTES {
        for index in 0..count {
            let at = index as f32 / RATE as f32;
            let edge = (at / FADE_SECS)
                .min((NOTE_SECS - at) / FADE_SECS)
                .clamp(0.0, 1.0);
            let wave = (at * note * std::f32::consts::TAU).sin() * edge * LEVEL;
            samples.extend(((wave * f32::from(i16::MAX)) as i16).to_le_bytes());
        }
    }
    let data = samples.len() as u32;
    let mut out = Vec::with_capacity(samples.len() + 44);
    out.extend(b"RIFF");
    out.extend((data + 36).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16_u32.to_le_bytes());
    out.extend(1_u16.to_le_bytes());
    out.extend(1_u16.to_le_bytes());
    out.extend(RATE.to_le_bytes());
    out.extend((RATE * 2).to_le_bytes());
    out.extend(2_u16.to_le_bytes());
    out.extend(16_u16.to_le_bytes());
    out.extend(b"data");
    out.extend(data.to_le_bytes());
    out.extend(samples);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tone_plays_to_its_end_and_leaves_no_file() {
        let file = std::env::temp_dir().join(format!("patmos-tone-{}.wav", std::process::id()));
        play_tone(&file, &AudioOutput::Null, 0.5).expect("played");
        assert!(!file.exists());
    }
}
