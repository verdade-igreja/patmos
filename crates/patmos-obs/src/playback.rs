//! Which obs-websocket calls a Patmos video moment becomes.
//!
//! The operator window decides the moment. This module only lists the commands, so the
//! tests never open a socket. An empty input name means the operator cleared the field:
//! nothing is sent, and nothing is created.

use crate::client::{ObsCommand, ObsMediaAction};

/// How the video item ends. Matches the library's end action without depending on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObsVideoEnd {
    /// The picture goes back to the background chain. OBS stops the source.
    Background,
    /// The file keeps playing. OBS is told `looping=true`.
    Loop,
    /// The last frame stays. OBS pauses.
    Hold,
}

/// A change in the video that is on the projector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VideoMoment {
    /// The video item just went live. `url` is the read-token file URL.
    GoLive {
        url: String,
        end: ObsVideoEnd,
    },
    Pause,
    Play,
    Restart,
    /// Absolute cursor, in milliseconds.
    Seek {
        cursor_ms: u64,
    },
    Ended {
        end: ObsVideoEnd,
    },
    /// A different item replaced this video.
    Replaced,
    /// The output left the video with nothing in its place.
    Cleared,
}

/// The three playback rows. Empty scene names are `None` (that switch is off).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObsPlayback {
    pub input: String,
    pub scene_during: Option<String>,
    pub scene_after: Option<String>,
}

/// Commands for `moment`, in the order the socket should send them.
///
/// A go-live is the during-scene (when set), then the source settings, then a restart.
/// Leaving the item stops the source and then, when set, switches to the after-scene.
#[must_use]
pub fn commands_for(moment: &VideoMoment, playback: &ObsPlayback) -> Vec<ObsCommand> {
    let input = playback.input.trim();
    if input.is_empty() {
        return Vec::new();
    }
    let input = input.to_owned();
    match moment {
        VideoMoment::GoLive { url, end } => {
            let mut commands = Vec::new();
            if let Some(scene) = scene(playback.scene_during.as_deref()) {
                commands.push(ObsCommand::SwitchScene(scene));
            }
            commands.push(ObsCommand::SetSource {
                input: input.clone(),
                url: url.clone(),
                looping: *end == ObsVideoEnd::Loop,
            });
            commands.push(ObsCommand::Media {
                input,
                action: ObsMediaAction::Restart,
            });
            commands
        }
        VideoMoment::Pause => vec![media(&input, ObsMediaAction::Pause)],
        VideoMoment::Play => vec![media(&input, ObsMediaAction::Play)],
        VideoMoment::Restart => vec![media(&input, ObsMediaAction::Restart)],
        VideoMoment::Seek { cursor_ms } => vec![ObsCommand::Seek {
            input,
            cursor_ms: *cursor_ms,
        }],
        VideoMoment::Ended {
            end: ObsVideoEnd::Loop,
        } => {
            vec![ObsCommand::SetLooping {
                input,
                looping: true,
            }]
        }
        VideoMoment::Ended {
            end: ObsVideoEnd::Hold,
        } => {
            vec![media(&input, ObsMediaAction::Pause)]
        }
        VideoMoment::Ended {
            end: ObsVideoEnd::Background,
        }
        | VideoMoment::Replaced
        | VideoMoment::Cleared => stop_then_after(input, playback),
    }
}

fn media(input: &str, action: ObsMediaAction) -> ObsCommand {
    ObsCommand::Media {
        input: input.to_owned(),
        action,
    }
}

fn scene(name: Option<&str>) -> Option<String> {
    name.map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
}

fn stop_then_after(input: String, playback: &ObsPlayback) -> Vec<ObsCommand> {
    let mut commands = vec![media(&input, ObsMediaAction::Stop)];
    if let Some(scene) = scene(playback.scene_after.as_deref()) {
        commands.push(ObsCommand::SwitchScene(scene));
    }
    commands
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan() -> ObsPlayback {
        ObsPlayback {
            input: "Patmos Vídeo".to_owned(),
            scene_during: Some("Durante".to_owned()),
            scene_after: Some("Depois".to_owned()),
        }
    }

    fn url() -> String {
        "http://192.168.0.8:9847/api/v1/media/4/file?t=obs".to_owned()
    }

    #[test]
    fn go_live_switches_sets_the_remote_file_and_restarts() {
        let commands = commands_for(
            &VideoMoment::GoLive {
                url: url(),
                end: ObsVideoEnd::Background,
            },
            &plan(),
        );
        assert_eq!(
            commands,
            vec![
                ObsCommand::SwitchScene("Durante".to_owned()),
                ObsCommand::SetSource {
                    input: "Patmos Vídeo".to_owned(),
                    url: url(),
                    looping: false,
                },
                ObsCommand::Media {
                    input: "Patmos Vídeo".to_owned(),
                    action: ObsMediaAction::Restart,
                },
            ]
        );
    }

    #[test]
    fn go_live_loop_sets_looping_and_skips_an_empty_scene() {
        let playback = ObsPlayback {
            input: "Patmos Vídeo".to_owned(),
            scene_during: Some("  ".to_owned()),
            scene_after: None,
        };
        let commands = commands_for(
            &VideoMoment::GoLive {
                url: url(),
                end: ObsVideoEnd::Loop,
            },
            &playback,
        );
        assert_eq!(
            commands,
            vec![
                ObsCommand::SetSource {
                    input: "Patmos Vídeo".to_owned(),
                    url: url(),
                    looping: true,
                },
                ObsCommand::Media {
                    input: "Patmos Vídeo".to_owned(),
                    action: ObsMediaAction::Restart,
                },
            ]
        );
    }

    #[test]
    fn pause_play_restart_and_seek_name_the_input() {
        let playback = plan();
        assert_eq!(
            commands_for(&VideoMoment::Pause, &playback),
            vec![media("Patmos Vídeo", ObsMediaAction::Pause)]
        );
        assert_eq!(
            commands_for(&VideoMoment::Play, &playback),
            vec![media("Patmos Vídeo", ObsMediaAction::Play)]
        );
        assert_eq!(
            commands_for(&VideoMoment::Restart, &playback),
            vec![media("Patmos Vídeo", ObsMediaAction::Restart)]
        );
        assert_eq!(
            commands_for(&VideoMoment::Seek { cursor_ms: 12_500 }, &playback),
            vec![ObsCommand::Seek {
                input: "Patmos Vídeo".to_owned(),
                cursor_ms: 12_500,
            }]
        );
    }

    #[test]
    fn each_end_action_maps_to_its_own_command() {
        let playback = plan();
        assert_eq!(
            commands_for(
                &VideoMoment::Ended {
                    end: ObsVideoEnd::Loop,
                },
                &playback
            ),
            vec![ObsCommand::SetLooping {
                input: "Patmos Vídeo".to_owned(),
                looping: true,
            }]
        );
        assert_eq!(
            commands_for(
                &VideoMoment::Ended {
                    end: ObsVideoEnd::Hold,
                },
                &playback
            ),
            vec![media("Patmos Vídeo", ObsMediaAction::Pause)]
        );
        assert_eq!(
            commands_for(
                &VideoMoment::Ended {
                    end: ObsVideoEnd::Background,
                },
                &playback
            ),
            vec![
                media("Patmos Vídeo", ObsMediaAction::Stop),
                ObsCommand::SwitchScene("Depois".to_owned()),
            ]
        );
    }

    #[test]
    fn replace_and_clear_stop_then_switch_back() {
        let playback = plan();
        let expected = vec![
            media("Patmos Vídeo", ObsMediaAction::Stop),
            ObsCommand::SwitchScene("Depois".to_owned()),
        ];
        assert_eq!(commands_for(&VideoMoment::Replaced, &playback), expected);
        assert_eq!(commands_for(&VideoMoment::Cleared, &playback), expected);
    }

    #[test]
    fn a_blank_input_name_sends_nothing() {
        let playback = ObsPlayback {
            input: "   ".to_owned(),
            scene_during: Some("Durante".to_owned()),
            scene_after: Some("Depois".to_owned()),
        };
        assert!(commands_for(&VideoMoment::Pause, &playback).is_empty());
        assert!(
            commands_for(
                &VideoMoment::GoLive {
                    url: url(),
                    end: ObsVideoEnd::Hold,
                },
                &playback
            )
            .is_empty()
        );
    }
}
