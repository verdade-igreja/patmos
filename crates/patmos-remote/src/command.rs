//! A command from a phone, queued for the app.

use patmos_core::{RemoteBlock, RemoteKind, RemoteState};
use serde::Deserialize;

/// One remote action. JSON is internally tagged on `command`, in snake_case.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case")]
pub enum RemoteCommand {
    Next,
    Previous,
    Goto {
        row: u64,
    },
    Section {
        section: u64,
    },
    Black,
    ClearText,
    ClearBackground,
    AutoToggle,
    AddSong {
        song: i64,
    },
    GoLive {
        item: i64,
        row: u64,
    },
    /// Toggle play and pause on the live video.
    PlayPause,
    /// Take every announcement off the screen, as F6 does.
    StopAnnouncements,
}

/// Why a command body was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CommandError {
    Malformed,
    Unknown,
}

impl CommandError {
    pub(crate) fn reason(self) -> &'static str {
        match self {
            CommandError::Malformed => "malformed_json",
            CommandError::Unknown => "unknown_command",
        }
    }
}

const COMMANDS: &[&str] = &[
    "next",
    "previous",
    "goto",
    "section",
    "black",
    "clear_text",
    "clear_background",
    "auto_toggle",
    "add_song",
    "go_live",
    "play_pause",
    "stop_announcements",
];

/// Why a parsed command is refused before it is queued.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CommandRefusal {
    pub(crate) status: u16,
    pub(crate) reason: &'static str,
}

/// Song transport does not apply while a video is live. Section and the clear flags do not
/// apply while a deck or an image is live. An unknown `go_live` id is missing. A section or an
/// announcement never goes live from the phone.
///
/// `black`, `play_pause`, `add_song`, and `go_live` of a song, video, deck or image in the run
/// order are accepted. `go_live` on a video still carries `row`; the app ignores it. A deck
/// accepts next, previous, goto, black and auto_toggle. While the operator's centre is busy
/// (`state.blocked`) [`refused_while_blocked`] decides too.
pub(crate) fn command_refusal(
    command: &RemoteCommand,
    state: &RemoteState,
) -> Option<CommandRefusal> {
    let kind = live_kind(state);
    let live_video = state.live.as_ref().is_some_and(|live| live.video.is_some());
    if live_video && blocks_on_video(command) {
        return Some(CommandRefusal {
            status: 400,
            reason: "not_applicable",
        });
    }
    if kind == Some(RemoteKind::Deck) && blocks_on_deck(command) {
        return Some(CommandRefusal {
            status: 400,
            reason: "not_applicable",
        });
    }
    if let RemoteCommand::GoLive { item, .. } = command {
        let Some(target) = state.run_order.iter().find(|row| row.id == *item) else {
            return Some(CommandRefusal {
                status: 404,
                reason: "not_found",
            });
        };
        if matches!(target.kind, RemoteKind::Section | RemoteKind::Announcement) {
            return Some(CommandRefusal {
                status: 400,
                reason: "not_applicable",
            });
        }
    }
    let live_item = state.live.as_ref().map(|live| live.item);
    if refused_while_blocked(command, state.blocked, live_item) {
        // The phone says what the computer is doing.
        return Some(CommandRefusal {
            status: 400,
            reason: match state.blocked {
                RemoteBlock::Recording => "recording",
                RemoteBlock::Editing | RemoteBlock::None => "editing",
            },
        });
    }
    None
}

/// Whether a busy operator centre refuses `command`.
///
/// Editing (an open editor): only `go_live` of another item is refused; everything that moves
/// inside the live item, the clear flags and `add_song` stay. Recording: everything but `black`,
/// `clear_text`, `clear_background` and `add_song` is refused. `live_item` is the item id now on
/// the output. The app calls this again just before it applies a command, because the published
/// state can be 50 ms old.
pub fn refused_while_blocked(
    command: &RemoteCommand,
    blocked: RemoteBlock,
    live_item: Option<i64>,
) -> bool {
    match blocked {
        RemoteBlock::None => false,
        RemoteBlock::Editing => {
            matches!(command, RemoteCommand::GoLive { item, .. } if Some(*item) != live_item)
        }
        RemoteBlock::Recording => !matches!(
            command,
            RemoteCommand::Black
                | RemoteCommand::ClearText
                | RemoteCommand::ClearBackground
                | RemoteCommand::AddSong { .. }
        ),
    }
}

fn live_kind(state: &RemoteState) -> Option<RemoteKind> {
    let item = state.live.as_ref()?.item;
    state
        .run_order
        .iter()
        .find(|row| row.id == item)
        .map(|row| match row.kind {
            // An image is a deck of one image on the output.
            RemoteKind::Image => RemoteKind::Deck,
            other => other,
        })
}

fn blocks_on_deck(command: &RemoteCommand) -> bool {
    matches!(
        command,
        RemoteCommand::Section { .. } | RemoteCommand::ClearText | RemoteCommand::ClearBackground
    )
}

fn blocks_on_video(command: &RemoteCommand) -> bool {
    matches!(
        command,
        RemoteCommand::Next
            | RemoteCommand::Previous
            | RemoteCommand::Goto { .. }
            | RemoteCommand::Section { .. }
            | RemoteCommand::ClearText
            | RemoteCommand::ClearBackground
            | RemoteCommand::AutoToggle
    )
}

/// Parse one command object. Unknown tags and broken JSON stay distinct.
pub(crate) fn parse_command(bytes: &[u8]) -> Result<RemoteCommand, CommandError> {
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| CommandError::Malformed)?;
    let tag = value
        .as_object()
        .and_then(|object| object.get("command"))
        .ok_or(CommandError::Malformed)?;
    let Some(tag) = tag.as_str() else {
        return Err(CommandError::Malformed);
    };
    if !COMMANDS.contains(&tag) {
        return Err(CommandError::Unknown);
    }
    serde_json::from_value(value).map_err(|_| CommandError::Malformed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(json: &str) -> Result<RemoteCommand, CommandError> {
        parse_command(json.as_bytes())
    }

    #[test]
    fn command_parsing_and_validation() {
        assert_eq!(parse(r#"{"command":"next"}"#), Ok(RemoteCommand::Next));
        assert_eq!(
            parse(r#"{"command":"previous"}"#),
            Ok(RemoteCommand::Previous)
        );
        assert_eq!(parse(r#"{"command":"black"}"#), Ok(RemoteCommand::Black));
        assert_eq!(
            parse(r#"{"command":"clear_text"}"#),
            Ok(RemoteCommand::ClearText)
        );
        assert_eq!(
            parse(r#"{"command":"clear_background"}"#),
            Ok(RemoteCommand::ClearBackground)
        );
        assert_eq!(
            parse(r#"{"command":"stop_announcements"}"#),
            Ok(RemoteCommand::StopAnnouncements)
        );
        assert_eq!(
            parse(r#"{"command":"auto_toggle"}"#),
            Ok(RemoteCommand::AutoToggle)
        );
        assert_eq!(
            parse(r#"{"command":"goto","row":3}"#),
            Ok(RemoteCommand::Goto { row: 3 })
        );
        assert_eq!(
            parse(r#"{"command":"goto","row":0}"#),
            Ok(RemoteCommand::Goto { row: 0 })
        );
        assert_eq!(
            parse(r#"{"command":"section","section":1}"#),
            Ok(RemoteCommand::Section { section: 1 })
        );
        assert_eq!(
            parse(r#"{"command":"add_song","song":9}"#),
            Ok(RemoteCommand::AddSong { song: 9 })
        );
        assert_eq!(
            parse(r#"{"command":"go_live","item":4,"row":0}"#),
            Ok(RemoteCommand::GoLive { item: 4, row: 0 })
        );
        assert_eq!(
            parse(r#"{"command":"play_pause"}"#),
            Ok(RemoteCommand::PlayPause)
        );
        assert_eq!(
            parse(r#"{"command":"next","ignored":true}"#),
            Ok(RemoteCommand::Next)
        );

        assert_eq!(parse(""), Err(CommandError::Malformed));
        assert_eq!(parse("null"), Err(CommandError::Malformed));
        assert_eq!(parse("[]"), Err(CommandError::Malformed));
        assert_eq!(parse("{}"), Err(CommandError::Malformed));
        assert_eq!(parse(r#"{"command":1}"#), Err(CommandError::Malformed));
        assert_eq!(parse(r#"{"command":"goto"}"#), Err(CommandError::Malformed));
        assert_eq!(
            parse(r#"{"command":"goto","row":-1}"#),
            Err(CommandError::Malformed)
        );
        assert_eq!(
            parse(r#"{"command":"goto","row":"1"}"#),
            Err(CommandError::Malformed)
        );
        assert_eq!(
            parse(r#"{"command":"goto","row":1.5}"#),
            Err(CommandError::Malformed)
        );
        assert_eq!(
            parse(r#"{"command":"add_song"}"#),
            Err(CommandError::Malformed)
        );
        assert_eq!(
            parse(r#"{"command":"go_live","item":1}"#),
            Err(CommandError::Malformed)
        );
        assert_eq!(parse(r#"{"command":"fly"}"#), Err(CommandError::Unknown));
        assert_eq!(parse(r#"{"command":"NEXT"}"#), Err(CommandError::Unknown));
        assert_eq!(CommandError::Malformed.reason(), "malformed_json");
        assert_eq!(CommandError::Unknown.reason(), "unknown_command");
    }

    fn bare_live(video: Option<patmos_core::RemoteVideo>) -> patmos_core::RemoteLive {
        patmos_core::RemoteLive {
            item: 30,
            title: "Welcome".to_owned(),
            rows: Vec::new(),
            sections: Vec::new(),
            row: None,
            detour: None,
            black: false,
            clear_text: false,
            clear_background: false,
            auto_running: false,
            remaining_ms: None,
            video,
            kind: if video.is_some() {
                patmos_core::RemoteKind::Video
            } else {
                patmos_core::RemoteKind::Song
            },
            on_screen_text: None,
            media: None,
            next_media_id: None,
        }
    }

    fn state_with(live: Option<patmos_core::RemoteLive>) -> patmos_core::RemoteState {
        patmos_core::RemoteState {
            event_name: "Service".to_owned(),
            run_order: vec![
                patmos_core::RemoteItem {
                    id: 10,
                    kind: patmos_core::RemoteKind::Song,
                    title: "Opening".to_owned(),
                    artist: "Band".to_owned(),
                    live: false,
                },
                patmos_core::RemoteItem {
                    id: 30,
                    kind: patmos_core::RemoteKind::Video,
                    title: "Welcome".to_owned(),
                    artist: String::new(),
                    live: live.as_ref().is_some_and(|item| item.video.is_some()),
                },
            ],
            live,
            preview_mode: false,
            revision: 1,
            blocked: patmos_core::RemoteBlock::None,
        }
    }

    #[test]
    fn a_live_video_refuses_song_commands() {
        let video = state_with(Some(bare_live(Some(patmos_core::RemoteVideo {
            playing: true,
            position_ms: 1_000,
            duration_ms: 30_000,
        }))));
        let song = state_with(Some(bare_live(None)));
        let idle = state_with(None);
        let blocked = [
            r#"{"command":"next"}"#,
            r#"{"command":"previous"}"#,
            r#"{"command":"goto","row":1}"#,
            r#"{"command":"section","section":0}"#,
            r#"{"command":"clear_text"}"#,
            r#"{"command":"clear_background"}"#,
            r#"{"command":"auto_toggle"}"#,
        ];
        for body in blocked {
            let command = parse(body).unwrap();
            assert_eq!(
                command_refusal(&command, &video),
                Some(CommandRefusal {
                    status: 400,
                    reason: "not_applicable",
                }),
                "{body}"
            );
            assert_eq!(command_refusal(&command, &song), None, "{body}");
            assert_eq!(command_refusal(&command, &idle), None, "{body}");
        }

        let allowed = [
            r#"{"command":"black"}"#,
            r#"{"command":"play_pause"}"#,
            r#"{"command":"add_song","song":1}"#,
            r#"{"command":"go_live","item":30,"row":4}"#,
            r#"{"command":"go_live","item":10,"row":2}"#,
        ];
        for body in allowed {
            let command = parse(body).unwrap();
            assert_eq!(command_refusal(&command, &video), None, "{body}");
        }

        let missing = parse(r#"{"command":"go_live","item":99,"row":0}"#).unwrap();
        assert_eq!(
            command_refusal(&missing, &video),
            Some(CommandRefusal {
                status: 404,
                reason: "not_found",
            })
        );
        assert_eq!(
            command_refusal(&missing, &song),
            Some(CommandRefusal {
                status: 404,
                reason: "not_found",
            })
        );

        let deck = state_with(Some(bare_live(None)));
        let mut deck = deck;
        deck.run_order.push(patmos_core::RemoteItem {
            id: 40,
            kind: patmos_core::RemoteKind::Deck,
            title: "Announcements".to_owned(),
            artist: String::new(),
            live: true,
        });
        deck.live = Some(patmos_core::RemoteLive {
            item: 40,
            title: "Announcements".to_owned(),
            rows: vec![patmos_core::RemoteRow {
                text: "img2".to_owned(),
                section_label: None,
                step: 0,
                first_of_step: true,
            }],
            sections: Vec::new(),
            row: Some(0),
            detour: None,
            black: false,
            clear_text: false,
            clear_background: false,
            auto_running: false,
            remaining_ms: None,
            video: None,
            kind: patmos_core::RemoteKind::Deck,
            on_screen_text: None,
            media: None,
            next_media_id: None,
        });
        for body in [
            r#"{"command":"section","section":0}"#,
            r#"{"command":"clear_text"}"#,
            r#"{"command":"clear_background"}"#,
        ] {
            let command = parse(body).unwrap();
            assert_eq!(
                command_refusal(&command, &deck),
                Some(CommandRefusal {
                    status: 400,
                    reason: "not_applicable",
                }),
                "{body}"
            );
        }
        for body in [
            r#"{"command":"next"}"#,
            r#"{"command":"previous"}"#,
            r#"{"command":"goto","row":0}"#,
            r#"{"command":"black"}"#,
            r#"{"command":"auto_toggle"}"#,
        ] {
            let command = parse(body).unwrap();
            assert_eq!(command_refusal(&command, &deck), None, "{body}");
        }

        let wire = serde_json::to_value(&video).unwrap();
        assert_eq!(wire["run_order"][1]["kind"], "video");
        assert_eq!(wire["live"]["video"]["playing"], true);
        assert_eq!(wire["live"]["video"]["position_ms"], 1_000);
        assert_eq!(wire["live"]["rows"], serde_json::json!([]));
        assert!(wire["live"]["row"].is_null());
    }

    fn blocked_state(
        blocked: patmos_core::RemoteBlock,
        live: Option<patmos_core::RemoteLive>,
    ) -> patmos_core::RemoteState {
        let mut state = state_with(live);
        state.blocked = blocked;
        state
    }

    const REFUSED: Option<CommandRefusal> = Some(CommandRefusal {
        status: 400,
        reason: "not_applicable",
    });

    const EDITING: Option<CommandRefusal> = Some(CommandRefusal {
        status: 400,
        reason: "editing",
    });

    const RECORDING: Option<CommandRefusal> = Some(CommandRefusal {
        status: 400,
        reason: "recording",
    });

    /// Every row of the busy-centre table, with a song live (item 30 here stands for the live
    /// item, so `go_live` of 30 is a move inside it and 10 is another item).
    #[test]
    fn a_busy_centre_refuses_what_the_table_says() {
        use patmos_core::RemoteBlock;
        let song_live = || {
            let mut live = bare_live(None);
            live.item = 10;
            live.kind = patmos_core::RemoteKind::Song;
            Some(live)
        };
        let always = [
            r#"{"command":"black"}"#,
            r#"{"command":"clear_text"}"#,
            r#"{"command":"clear_background"}"#,
            r#"{"command":"add_song","song":1}"#,
        ];
        let moves_inside = [
            r#"{"command":"next"}"#,
            r#"{"command":"previous"}"#,
            r#"{"command":"goto","row":1}"#,
            r#"{"command":"section","section":0}"#,
            r#"{"command":"play_pause"}"#,
            r#"{"command":"auto_toggle"}"#,
            r#"{"command":"go_live","item":10,"row":2}"#,
        ];
        let other = r#"{"command":"go_live","item":30,"row":0}"#;

        let idle = blocked_state(RemoteBlock::None, song_live());
        let editing = blocked_state(RemoteBlock::Editing, song_live());
        let recording = blocked_state(RemoteBlock::Recording, song_live());
        for body in always {
            let command = parse(body).unwrap();
            for state in [&idle, &editing, &recording] {
                assert_eq!(command_refusal(&command, state), None, "{body}");
            }
        }
        for body in moves_inside {
            let command = parse(body).unwrap();
            assert_eq!(command_refusal(&command, &idle), None, "{body}");
            assert_eq!(command_refusal(&command, &editing), None, "{body}");
            assert_eq!(command_refusal(&command, &recording), RECORDING, "{body}");
        }
        let command = parse(other).unwrap();
        assert_eq!(command_refusal(&command, &idle), None);
        assert_eq!(command_refusal(&command, &editing), EDITING);
        assert_eq!(command_refusal(&command, &recording), RECORDING);
        // Nothing live: every go_live is "another item".
        let empty = blocked_state(RemoteBlock::Editing, None);
        assert_eq!(command_refusal(&command, &empty), EDITING);
        // An unknown id stays missing, not busy.
        let missing = parse(r#"{"command":"go_live","item":99,"row":0}"#).unwrap();
        assert_eq!(
            command_refusal(&missing, &recording),
            Some(CommandRefusal {
                status: 404,
                reason: "not_found",
            })
        );
    }

    #[test]
    fn a_live_video_and_a_live_deck_move_inside_themselves_while_editing() {
        use patmos_core::RemoteBlock;
        // The live video (item 30): a re-send is a move inside it.
        let mut video = state_with(Some(bare_live(Some(patmos_core::RemoteVideo {
            playing: true,
            position_ms: 0,
            duration_ms: 1_000,
        }))));
        video.blocked = RemoteBlock::Editing;
        let again = parse(r#"{"command":"go_live","item":30,"row":0}"#).unwrap();
        assert_eq!(command_refusal(&again, &video), None);
        let song = parse(r#"{"command":"go_live","item":10,"row":0}"#).unwrap();
        assert_eq!(command_refusal(&song, &video), EDITING);
        assert!(refused_while_blocked(&song, RemoteBlock::Editing, Some(30)));
        assert!(!refused_while_blocked(
            &again,
            RemoteBlock::Editing,
            Some(30)
        ));
        assert!(!refused_while_blocked(&song, RemoteBlock::None, Some(30)));
    }

    #[test]
    fn sections_and_announcements_never_go_live_and_an_image_is_a_deck() {
        use patmos_core::{RemoteItem, RemoteKind};
        let mut state = state_with(None);
        for (id, kind, title) in [
            (50, RemoteKind::Section, "Louvor"),
            (60, RemoteKind::Announcement, "Aviso"),
            (70, RemoteKind::Image, "Foto"),
        ] {
            state.run_order.push(RemoteItem {
                id,
                kind,
                title: title.to_owned(),
                artist: String::new(),
                live: false,
            });
        }
        for id in [50, 60] {
            let command =
                parse(&format!(r#"{{"command":"go_live","item":{id},"row":0}}"#)).unwrap();
            assert_eq!(command_refusal(&command, &state), REFUSED, "{id}");
        }
        let image = parse(r#"{"command":"go_live","item":70,"row":0}"#).unwrap();
        assert_eq!(command_refusal(&image, &state), None);

        // A live image refuses what a live deck refuses.
        let mut live = bare_live(None);
        live.item = 70;
        live.kind = RemoteKind::Deck;
        state.live = Some(live);
        for body in [
            r#"{"command":"section","section":0}"#,
            r#"{"command":"clear_text"}"#,
            r#"{"command":"clear_background"}"#,
        ] {
            let command = parse(body).unwrap();
            assert_eq!(command_refusal(&command, &state), REFUSED, "{body}");
        }
        let next = parse(r#"{"command":"next"}"#).unwrap();
        assert_eq!(command_refusal(&next, &state), None);

        let wire = serde_json::to_value(&state).unwrap();
        assert_eq!(wire["run_order"][2]["kind"], "section");
        assert_eq!(wire["run_order"][3]["kind"], "announcement");
        assert_eq!(wire["run_order"][4]["kind"], "image");
        assert!(
            wire.get("blocked").is_none(),
            "the busy flag is not sent to phones"
        );
    }
}
