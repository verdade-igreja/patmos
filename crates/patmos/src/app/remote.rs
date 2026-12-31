//! The phone remote's snapshot of the event, and a fan-out of that snapshot.
//!
//! [`remote_state`] copies the revision it is given. [`next_revision`] is what advances that
//! number, and only when the snapshot's contents differ. The operator loop publishes through
//! [`Broadcaster`].

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Mutex, MutexGuard};
use std::time::Instant;

use patmos_core::auto_mode::AutoMode;
use patmos_core::markup::plain;
use patmos_core::{
    OutputState, PatmosEvent, Playback, Position, RemoteBlock, RemoteItem, RemoteKind, RemoteLive,
    RemoteMedia, RemoteMediaKind, RemoteRow, RemoteSection, RemoteState, RemoteVideo, Row, Song,
    Timing,
};
use patmos_library::{DeckItem, Event, Item, ItemId, RunItem};

use super::live::DeckPlayback;

/// Fan-out of [`PatmosEvent`] over `std::sync::mpsc`.
///
/// [`Self::send`] removes a listener that has hung up. The channel is unbounded, so a slow
/// listener does not stall the sender.
#[derive(Default)]
pub(crate) struct Broadcaster {
    subscribers: Mutex<Vec<Sender<PatmosEvent>>>,
}

impl Broadcaster {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// A receiver for snapshots sent after this call.
    pub(crate) fn subscribe(&self) -> Receiver<PatmosEvent> {
        let (sender, receiver) = mpsc::channel();
        self.lock().push(sender);
        receiver
    }

    /// Sends `state` to every subscriber that is still listening.
    pub(crate) fn send(&self, state: &RemoteState) {
        let mut subscribers = self.lock();
        if subscribers.is_empty() {
            return;
        }
        let event = PatmosEvent::State(state.clone());
        subscribers.retain(|sender| sender.send(event.clone()).is_ok());
    }

    fn lock(&self) -> MutexGuard<'_, Vec<Sender<PatmosEvent>>> {
        self.subscribers
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    #[cfg(test)]
    fn receiver_count(&self) -> usize {
        self.lock().len()
    }
}

/// Title and artist of one run-order entry, whichever kind it is.
///
/// A video uses the media name and an empty artist. A deck uses the deck name and an empty artist.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::app) struct ItemSummary {
    pub title: String,
    pub artist: String,
}

/// Playhead copied off the live video handle for one snapshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) struct VideoStatus {
    pub playing: bool,
    pub position_ms: u64,
    pub duration_ms: u64,
}

/// What is on the output, as [`remote_state`] needs it.
pub(in crate::app) enum LiveView<'a> {
    Song {
        item: &'a Item,
        song: &'a Song,
        playback: &'a Playback,
    },
    Video {
        item: ItemId,
        title: &'a str,
        black: bool,
        status: VideoStatus,
        /// The file on the output. `None` when the library row is gone.
        media: Option<RemoteMedia>,
    },
    Deck {
        deck: &'a DeckItem,
        playback: &'a DeckPlayback,
        /// One media name per image, in deck order.
        names: &'a [String],
        /// One file per image, in the same order. A missing row is `None`.
        images: &'a [Option<RemoteMedia>],
    },
}

/// The publish stamp for a live video.
///
/// `anchor_ms` is the position last sent. While playback keeps running it stays put, so the
/// moving playhead does not publish a stream of clocks. The phone counts on from that anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) struct VideoStamp {
    pub item: ItemId,
    pub playing: bool,
    pub ended: bool,
    pub anchor_ms: u64,
    pub duration_ms: u64,
}

/// One sample of the live video handle, plus whether the item has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) struct VideoSample {
    pub item: ItemId,
    pub playing: bool,
    pub ended: bool,
    pub position_ms: u64,
    pub duration_ms: u64,
}

/// Anchor to store after `now`.
///
/// A playhead that is still moving keeps the previous anchor. Play, pause, seek (the position
/// while paused, or a jump once playback stops), the end, and a different item take `position_ms`.
pub(in crate::app) fn video_anchor(previous: Option<&VideoStamp>, now: &VideoSample) -> VideoStamp {
    let anchor_ms = match previous {
        Some(prev)
            if prev.item == now.item && prev.playing && now.playing && prev.ended == now.ended =>
        {
            prev.anchor_ms
        }
        _ => now.position_ms,
    };
    VideoStamp {
        item: now.item,
        playing: now.playing,
        ended: now.ended,
        anchor_ms,
        duration_ms: now.duration_ms,
    }
}

/// Builds the phone's snapshot.
///
/// `revision` is stored as given. `auto` is read for a live song or deck: the running flag and
/// the time left belong to that item. A deck uses its interval for every image and ignores
/// `Timing`. A video reports an empty row list and its playhead. Rows of a song are the
/// arrangement; a detour is reported beside them, not as a row index. A deck sends one row per
/// image, with the media name as the text.
pub(crate) fn remote_state(
    event: &Event,
    items: &[(RunItem, ItemSummary)],
    live: Option<LiveView<'_>>,
    auto: Option<(&AutoMode, &Timing)>,
    now: Instant,
    preview_mode: bool,
    revision: u64,
) -> RemoteState {
    let live_id = match &live {
        Some(LiveView::Song { item, .. }) => Some(item.id),
        Some(LiveView::Video { item, .. }) => Some(*item),
        Some(LiveView::Deck { deck, .. }) => Some(deck.id),
        None => None,
    };
    RemoteState {
        event_name: event.name.clone(),
        run_order: items
            .iter()
            .filter_map(|(item, summary)| remote_item(item, summary, live_id))
            .collect(),
        live: live.map(|view| {
            let auto = matches!(view, LiveView::Song { .. } | LiveView::Deck { .. })
                .then_some(auto)
                .flatten();
            remote_live(view, auto, now)
        }),
        preview_mode,
        revision,
        blocked: RemoteBlock::None,
    }
}

/// Revision to publish for `candidate`.
///
/// Unchanged content keeps the previous revision. A difference adds one to it. With no previous
/// snapshot, `candidate.revision` is kept (that is the number [`remote_state`] copied).
pub(crate) fn next_revision(previous: Option<&RemoteState>, candidate: &RemoteState) -> u64 {
    match previous {
        Some(previous) if same_except_revision(previous, candidate) => previous.revision,
        Some(previous) => previous.revision.saturating_add(1),
        None => candidate.revision,
    }
}

fn same_except_revision(previous: &RemoteState, candidate: &RemoteState) -> bool {
    let aligned = RemoteState {
        revision: previous.revision,
        ..candidate.clone()
    };
    previous == &aligned
}

/// One phone row for any run-order item. A section is a header, an image goes live like a
/// deck of one image, an announcement is listed and never goes live from the phone.
fn remote_item(
    item: &RunItem,
    summary: &ItemSummary,
    live_id: Option<ItemId>,
) -> Option<RemoteItem> {
    let kind = match item {
        RunItem::Song(_) => RemoteKind::Song,
        RunItem::Video(_) => RemoteKind::Video,
        RunItem::Deck(_) => RemoteKind::Deck,
        RunItem::Image(_) => RemoteKind::Image,
        RunItem::Section(_) => RemoteKind::Section,
        RunItem::Announcement(_) => RemoteKind::Announcement,
    };
    Some(RemoteItem {
        id: item.id().0,
        kind,
        title: summary.title.clone(),
        artist: summary.artist.clone(),
        live: live_id == Some(item.id()),
    })
}

fn remote_live(view: LiveView<'_>, auto: Option<(&AutoMode, &Timing)>, now: Instant) -> RemoteLive {
    match view {
        LiveView::Song {
            item,
            song,
            playback,
        } => song_live(item, song, playback, auto, now),
        LiveView::Video {
            item,
            title,
            black,
            status,
            media,
        } => video_live(item, title, black, status, media),
        LiveView::Deck {
            deck,
            playback,
            names,
            images,
        } => deck_live(deck, playback, names, images, auto, now),
    }
}

fn deck_live(
    deck: &DeckItem,
    playback: &DeckPlayback,
    names: &[String],
    images: &[Option<RemoteMedia>],
    auto: Option<(&AutoMode, &Timing)>,
    now: Instant,
) -> RemoteLive {
    let interval = deck
        .interval_ms
        .map(|ms| std::time::Duration::from_millis(u64::from(ms)));
    let (auto_running, remaining_ms) = match auto {
        Some((mode, _)) => (
            mode.is_running(),
            mode.remaining_fixed(now, interval)
                .map(|left| u64::try_from(left.as_millis()).unwrap_or(u64::MAX)),
        ),
        None => (false, None),
    };
    let index = playback.index;
    RemoteLive {
        item: deck.id.0,
        title: deck.name.clone(),
        rows: names
            .iter()
            .enumerate()
            .map(|(row, name)| RemoteRow {
                text: name.clone(),
                section_label: None,
                step: 0,
                first_of_step: row == 0,
            })
            .collect(),
        sections: Vec::new(),
        row: Some(index.min(names.len().saturating_sub(1))),
        detour: None,
        black: playback.black,
        clear_text: false,
        clear_background: false,
        auto_running,
        remaining_ms,
        video: None,
        kind: RemoteKind::Deck,
        on_screen_text: None,
        media: images.get(index).and_then(Clone::clone),
        next_media_id: next_deck_image_id(images, index, deck.looping),
    }
}

/// The id of the image after `index`, when that file is known.
///
/// The next row, or the first image when this one is last and the deck loops. `None` when
/// nothing follows or that slot has no image.
fn next_deck_image_id(images: &[Option<RemoteMedia>], index: usize, looping: bool) -> Option<i64> {
    let len = images.len();
    if len < 2 {
        return None;
    }
    let next = if index + 1 < len {
        index + 1
    } else if looping {
        0
    } else {
        return None;
    };
    let media = images.get(next)?.as_ref()?;
    (media.kind == RemoteMediaKind::Image).then_some(media.id)
}

fn video_live(
    item: ItemId,
    title: &str,
    black: bool,
    status: VideoStatus,
    media: Option<RemoteMedia>,
) -> RemoteLive {
    RemoteLive {
        item: item.0,
        title: title.to_owned(),
        rows: Vec::new(),
        sections: Vec::new(),
        row: None,
        detour: None,
        black,
        clear_text: false,
        clear_background: false,
        auto_running: false,
        remaining_ms: None,
        video: Some(RemoteVideo {
            playing: status.playing,
            position_ms: status.position_ms,
            duration_ms: status.duration_ms,
        }),
        kind: RemoteKind::Video,
        on_screen_text: None,
        media,
        next_media_id: None,
    }
}

fn song_live(
    item: &Item,
    song: &Song,
    playback: &Playback,
    auto: Option<(&AutoMode, &Timing)>,
    now: Instant,
) -> RemoteLive {
    let (row, detour) = match playback.position() {
        Position::Row(index) => (Some(index), None),
        Position::Detour { section, slide, .. } => (None, Some((section, slide))),
    };
    let clear = playback.clear();
    let (auto_running, remaining_ms) = match auto {
        Some((mode, timing)) => (
            mode.is_running(),
            mode.remaining(now, playback, timing)
                .map(|left| u64::try_from(left.as_millis()).unwrap_or(u64::MAX)),
        ),
        None => (false, None),
    };
    RemoteLive {
        item: item.id.0,
        title: song.title.clone(),
        rows: playback
            .rows()
            .iter()
            .map(|row| remote_row(song, row))
            .collect(),
        sections: song
            .sections
            .iter()
            .enumerate()
            .map(|(index, section)| RemoteSection {
                index,
                label: section.label.clone(),
                name: section.name.clone(),
            })
            .collect(),
        row,
        detour,
        black: clear.black,
        clear_text: clear.text,
        clear_background: clear.background,
        auto_running,
        remaining_ms,
        video: None,
        kind: RemoteKind::Song,
        on_screen_text: shown_text(playback),
        media: None,
        next_media_id: None,
    }
}

/// Plain text the output is drawing. Black and clear text draw none, and so does an
/// instrumental row.
fn shown_text(playback: &Playback) -> Option<String> {
    match playback.output() {
        OutputState::Show {
            text: Some(text), ..
        } => Some(plain(&text)),
        _ => None,
    }
}

fn remote_row(song: &Song, row: &Row) -> RemoteRow {
    RemoteRow {
        text: plain(&row.text),
        section_label: row
            .section
            .and_then(|index| song.sections.get(index))
            .map(|section| section.label.clone()),
        step: row.step,
        first_of_step: row.first_of_step,
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use patmos_core::auto_mode::AutoMode;
    use patmos_core::{
        Clear, Command, DEFAULT_MAX_LINES, PatmosEvent, Playback, RemoteBlock, RemoteItem,
        RemoteKind, RemoteLive, RemoteMedia, RemoteMediaKind, RemoteRow, RemoteSection,
        RemoteState, RemoteVideo, Section, Song, Step, Timing,
    };
    use patmos_library::{
        DeckItem, Event, EventId, Item, ItemId, MediaId, RunItem, SongId, VideoEnd, VideoItem,
    };

    use super::{
        Broadcaster, ItemSummary, LiveView, VideoSample, VideoStatus, next_revision, remote_state,
        video_anchor,
    };

    fn service() -> Event {
        Event {
            id: EventId(1),
            date: "2026-11-29".to_owned(),
            time: String::new(),
            name: "Service".to_owned(),
        }
    }

    fn song_entry(id: i64, song: i64, title: &str, artist: &str) -> (RunItem, ItemSummary) {
        (
            RunItem::Song(Item {
                id: ItemId(id),
                song: SongId(song),
                version: None,
                arrangement: None,
            }),
            ItemSummary {
                title: title.to_owned(),
                artist: artist.to_owned(),
            },
        )
    }

    fn run_order() -> Vec<(RunItem, ItemSummary)> {
        vec![
            song_entry(10, 1, "Opening", "Band"),
            song_entry(20, 2, "In the list", "Choir"),
        ]
    }

    fn with_media(songs: Vec<(RunItem, ItemSummary)>) -> Vec<(RunItem, ItemSummary)> {
        let mut items = songs;
        items.push((
            RunItem::Video(VideoItem {
                id: ItemId(30),
                media: MediaId(7),
                end: VideoEnd::Background,
                volume: 100,
            }),
            ItemSummary {
                title: "Welcome".to_owned(),
                artist: String::new(),
            },
        ));
        items.push((
            RunItem::Deck(DeckItem {
                id: ItemId(40),
                deck: patmos_library::DeckId(40),
                name: "Announcements".to_owned(),
                images: Vec::new(),
                fits: Vec::new(),
                interval_ms: None,
                looping: false,
            }),
            ItemSummary {
                title: "Announcements".to_owned(),
                artist: String::new(),
            },
        ));
        items
    }

    /// Verse has two slides, the first of them two marked lines. Then an instrumental and a chorus.
    fn lyric_song() -> Song {
        Song {
            title: "On stage".to_owned(),
            artist: "Choir".to_owned(),
            sections: vec![
                Section {
                    label: "V".to_owned(),
                    name: "Verse".to_owned(),
                    lines: vec![
                        "**one**".to_owned(),
                        "==two==".to_owned(),
                        "--".to_owned(),
                        "*three*".to_owned(),
                    ],
                },
                Section {
                    label: "C".to_owned(),
                    name: String::new(),
                    lines: vec!["*chorus*".to_owned()],
                },
            ],
            arrangement: vec![Step::Section(0), Step::Instrumental, Step::Section(1)],
            ..Song::default()
        }
    }

    fn started(song: &Song) -> Playback {
        Playback::new(song, &song.arrangement, DEFAULT_MAX_LINES).expect("rows")
    }

    fn listed(second_live: bool) -> Vec<RemoteItem> {
        vec![
            RemoteItem {
                id: 10,
                kind: RemoteKind::Song,
                title: "Opening".to_owned(),
                artist: "Band".to_owned(),
                live: false,
            },
            RemoteItem {
                id: 20,
                kind: RemoteKind::Song,
                title: "In the list".to_owned(),
                artist: "Choir".to_owned(),
                live: second_live,
            },
        ]
    }

    fn lyric_rows() -> Vec<RemoteRow> {
        vec![
            RemoteRow {
                text: "one\ntwo".to_owned(),
                section_label: Some("V".to_owned()),
                step: 0,
                first_of_step: true,
            },
            RemoteRow {
                text: "three".to_owned(),
                section_label: Some("V".to_owned()),
                step: 0,
                first_of_step: false,
            },
            RemoteRow {
                text: String::new(),
                section_label: None,
                step: 1,
                first_of_step: true,
            },
            RemoteRow {
                text: "chorus".to_owned(),
                section_label: Some("C".to_owned()),
                step: 2,
                first_of_step: true,
            },
        ]
    }

    fn clip_media() -> RemoteMedia {
        RemoteMedia {
            id: 7,
            kind: RemoteMediaKind::Video,
            name: "welcome.mp4".to_owned(),
            sha256: "ab".repeat(32),
        }
    }

    fn image_media(id: i64, name: &str) -> RemoteMedia {
        RemoteMedia {
            id,
            kind: RemoteMediaKind::Image,
            name: name.to_owned(),
            sha256: format!("{id:064x}"),
        }
    }

    fn deck_faces() -> Vec<Option<RemoteMedia>> {
        vec![
            Some(image_media(1, "One")),
            Some(image_media(2, "Two")),
            Some(image_media(3, "Three")),
        ]
    }

    fn lyric_sections() -> Vec<RemoteSection> {
        vec![
            RemoteSection {
                index: 0,
                label: "V".to_owned(),
                name: "Verse".to_owned(),
            },
            RemoteSection {
                index: 1,
                label: "C".to_owned(),
                name: String::new(),
            },
        ]
    }

    fn live_view(
        row: Option<usize>,
        detour: Option<(usize, usize)>,
        clear: Clear,
        auto_running: bool,
        remaining_ms: Option<u64>,
        on_screen_text: Option<&str>,
    ) -> RemoteLive {
        RemoteLive {
            item: 20,
            title: "On stage".to_owned(),
            rows: lyric_rows(),
            sections: lyric_sections(),
            row,
            detour,
            black: clear.black,
            clear_text: clear.text,
            clear_background: clear.background,
            auto_running,
            remaining_ms,
            video: None,
            kind: RemoteKind::Song,
            on_screen_text: on_screen_text.map(str::to_owned),
            media: None,
            next_media_id: None,
        }
    }

    fn snapshot(
        items: &[(RunItem, ItemSummary)],
        live: Option<LiveView<'_>>,
        auto: Option<(&AutoMode, &Timing)>,
        now: Instant,
        preview_mode: bool,
        revision: u64,
    ) -> RemoteState {
        remote_state(&service(), items, live, auto, now, preview_mode, revision)
    }

    fn song_of(items: &[(RunItem, ItemSummary)], index: usize) -> Item {
        items[index].0.as_song().expect("song").clone()
    }

    #[test]
    fn sections_and_new_kinds_appear_in_the_phone_state_and_plain_json_is_unchanged() {
        use patmos_library::{AnnouncementItem, ImageItem, SectionItem};
        let plain = run_order();
        let now = Instant::now();
        let without = snapshot(&plain, None, None, now, false, 1);
        // A run order with songs only: the JSON is exactly what it was before the new kinds.
        assert_eq!(
            serde_json::to_string(&without).unwrap(),
            concat!(
                r#"{"event_name":"Service","run_order":["#,
                r#"{"id":10,"kind":"song","title":"Opening","artist":"Band","live":false},"#,
                r#"{"id":20,"kind":"song","title":"In the list","artist":"Choir","live":false}],"#,
                r#""live":null,"preview_mode":false,"revision":1}"#
            )
        );

        let mut mixed = vec![(
            RunItem::Section(SectionItem {
                id: ItemId(5),
                name: "Louvor".to_owned(),
                auto: None,
                special: false,
                fixed: false,
            }),
            ItemSummary {
                title: "Louvor".to_owned(),
                artist: String::new(),
            },
        )];
        mixed.extend(run_order());
        for (item, title) in [
            (
                RunItem::Image(ImageItem {
                    id: ItemId(50),
                    media: MediaId(3),
                }),
                "Foto",
            ),
            (
                RunItem::Announcement(AnnouncementItem {
                    id: ItemId(60),
                    announcement: 1,
                }),
                "Aviso",
            ),
        ] {
            mixed.push((
                item,
                ItemSummary {
                    title: title.to_owned(),
                    artist: String::new(),
                },
            ));
        }
        let with = snapshot(&mixed, None, None, now, false, 1);
        let kinds: Vec<(i64, RemoteKind, &str)> = with
            .run_order
            .iter()
            .map(|item| (item.id, item.kind, item.title.as_str()))
            .collect();
        assert_eq!(
            kinds,
            [
                (5, RemoteKind::Section, "Louvor"),
                (10, RemoteKind::Song, "Opening"),
                (20, RemoteKind::Song, "In the list"),
                (50, RemoteKind::Image, "Foto"),
                (60, RemoteKind::Announcement, "Aviso"),
            ]
        );
        // The songs' own fields are as before: only entries were added.
        assert_eq!(&with.run_order[1..3], &without.run_order[..]);
        let wire = serde_json::to_value(&with).unwrap();
        assert_eq!(wire["run_order"][0]["kind"], "section");
        assert_eq!(wire["run_order"][3]["kind"], "image");
        assert_eq!(wire["run_order"][4]["kind"], "announcement");
    }

    #[test]
    fn the_busy_flag_is_not_in_the_json_but_is_a_new_snapshot() {
        let items = run_order();
        let now = Instant::now();
        let idle = snapshot(&items, None, None, now, false, 1);
        let mut editing = idle.clone();
        editing.blocked = RemoteBlock::Editing;
        assert_eq!(
            serde_json::to_string(&idle).unwrap(),
            serde_json::to_string(&editing).unwrap()
        );
        // The revision moves, so the phone-facing state is published at once.
        assert_eq!(next_revision(Some(&idle), &editing), 2);
        assert_eq!(next_revision(Some(&idle), &idle), 1);
    }

    #[test]
    fn remote_state_with_no_live_item() {
        let items = run_order();
        assert_eq!(
            snapshot(&items, None, None, Instant::now(), true, 4),
            RemoteState {
                event_name: "Service".to_owned(),
                run_order: listed(false),
                live: None,
                preview_mode: true,
                revision: 4,
                blocked: RemoteBlock::None,
            }
        );
    }

    #[test]
    fn remote_state_for_the_live_row() {
        let song = lyric_song();
        let mut playback = started(&song);
        assert!(playback.apply(Command::GoTo(1)));
        let items = run_order();
        let live = song_of(&items, 1);
        assert_eq!(
            snapshot(
                &items,
                Some(LiveView::Song {
                    item: &live,
                    song: &song,
                    playback: &playback,
                }),
                None,
                Instant::now(),
                false,
                8,
            ),
            RemoteState {
                event_name: "Service".to_owned(),
                run_order: listed(true),
                live: Some(live_view(
                    Some(1),
                    None,
                    Clear::default(),
                    false,
                    None,
                    Some("three")
                )),
                preview_mode: false,
                revision: 8,
                blocked: RemoteBlock::None,
            }
        );
    }

    #[test]
    fn remote_state_for_a_detour() {
        let song = lyric_song();
        let mut playback = started(&song);
        assert!(playback.apply(Command::GoTo(3)));
        assert!(playback.apply(Command::GoToSection(0)));
        assert!(playback.apply(Command::Next));
        let items = run_order();
        let live = song_of(&items, 1);
        assert_eq!(
            snapshot(
                &items,
                Some(LiveView::Song {
                    item: &live,
                    song: &song,
                    playback: &playback,
                }),
                None,
                Instant::now(),
                false,
                2,
            ),
            RemoteState {
                event_name: "Service".to_owned(),
                run_order: listed(true),
                live: Some(live_view(
                    None,
                    Some((0, 1)),
                    Clear::default(),
                    false,
                    None,
                    Some("three"),
                )),
                preview_mode: false,
                revision: 2,
                blocked: RemoteBlock::None,
            }
        );
    }

    #[test]
    fn remote_state_for_black_and_clear() {
        let song = lyric_song();
        let mut playback = started(&song);
        assert!(playback.apply(Command::ToggleBlack));
        assert!(playback.apply(Command::ToggleClearText));
        assert!(playback.apply(Command::ToggleClearBackground));
        let items = run_order();
        let live = song_of(&items, 1);
        assert_eq!(
            snapshot(
                &items,
                Some(LiveView::Song {
                    item: &live,
                    song: &song,
                    playback: &playback,
                }),
                None,
                Instant::now(),
                false,
                5,
            ),
            RemoteState {
                event_name: "Service".to_owned(),
                run_order: listed(true),
                live: Some(live_view(
                    Some(0),
                    None,
                    Clear {
                        black: true,
                        text: true,
                        background: true,
                    },
                    false,
                    None,
                    None,
                )),
                preview_mode: false,
                revision: 5,
                blocked: RemoteBlock::None,
            }
        );
    }

    #[test]
    fn on_screen_text_is_none_for_clear_text_and_for_black() {
        let song = lyric_song();
        let items = run_order();
        let live = song_of(&items, 1);
        let mut cleared = started(&song);
        assert!(cleared.apply(Command::ToggleClearText));
        let cleared = snapshot(
            &items,
            Some(LiveView::Song {
                item: &live,
                song: &song,
                playback: &cleared,
            }),
            None,
            Instant::now(),
            false,
            1,
        );
        let cleared = cleared.live.expect("song");
        assert!(cleared.clear_text);
        assert!(!cleared.black);
        assert_eq!(cleared.kind, RemoteKind::Song);
        assert!(cleared.on_screen_text.is_none());
        assert!(cleared.media.is_none());

        let mut black = started(&song);
        assert!(black.apply(Command::ToggleBlack));
        let black = snapshot(
            &items,
            Some(LiveView::Song {
                item: &live,
                song: &song,
                playback: &black,
            }),
            None,
            Instant::now(),
            false,
            1,
        );
        let black = black.live.expect("song");
        assert!(black.black);
        assert!(!black.clear_text);
        assert!(black.on_screen_text.is_none());
    }

    #[test]
    fn remote_state_while_auto_is_running() {
        let song = lyric_song();
        let playback = started(&song);
        let origin = Instant::now();
        let mut auto = AutoMode::new();
        auto.toggle(origin);
        let mut timing = Timing::default();
        timing.slides.insert((0, 0), 10_000);
        let items = run_order();
        let live = song_of(&items, 1);
        let now = origin + Duration::from_millis(2_500);
        assert_eq!(
            snapshot(
                &items,
                Some(LiveView::Song {
                    item: &live,
                    song: &song,
                    playback: &playback,
                }),
                Some((&auto, &timing)),
                now,
                false,
                6,
            ),
            RemoteState {
                event_name: "Service".to_owned(),
                run_order: listed(true),
                live: Some(live_view(
                    Some(0),
                    None,
                    Clear::default(),
                    true,
                    Some(7_500),
                    Some("one\ntwo"),
                )),
                preview_mode: false,
                revision: 6,
                blocked: RemoteBlock::None,
            }
        );
    }

    #[test]
    fn broadcaster_drops_dead_receivers() {
        let bus = Broadcaster::new();
        let first = RemoteState {
            event_name: "Service".to_owned(),
            run_order: Vec::new(),
            live: None,
            preview_mode: false,
            revision: 1,
            blocked: RemoteBlock::None,
        };
        bus.send(&first);

        let live = bus.subscribe();
        let dead = bus.subscribe();
        assert_eq!(bus.receiver_count(), 2);
        bus.send(&first);
        assert_eq!(live.try_recv(), Ok(PatmosEvent::State(first.clone())));
        assert_eq!(dead.try_recv(), Ok(PatmosEvent::State(first.clone())));

        drop(dead);
        assert_eq!(bus.receiver_count(), 2);
        let second = RemoteState {
            revision: 2,
            ..first
        };
        bus.send(&second);
        assert_eq!(bus.receiver_count(), 1);
        assert_eq!(live.try_recv(), Ok(PatmosEvent::State(second.clone())));
        assert!(live.try_recv().is_err());

        drop(live);
        bus.send(&second);
        assert_eq!(bus.receiver_count(), 0);
    }

    #[test]
    fn revision_increases_only_on_change() {
        let items = run_order();
        let now = Instant::now();
        let first = snapshot(&items, None, None, now, false, 4);
        assert_eq!(first.revision, 4);

        let same = snapshot(&items, None, None, now, false, 90);
        assert_eq!(same.revision, 90);
        assert_eq!(next_revision(Some(&first), &same), 4);
        assert_eq!(next_revision(None, &same), 90);

        let preview = snapshot(&items, None, None, now, true, 90);
        assert_eq!(next_revision(Some(&first), &preview), 5);

        let song = lyric_song();
        let playback = started(&song);
        let live_item = song_of(&items, 1);
        let on_stage = snapshot(
            &items,
            Some(LiveView::Song {
                item: &live_item,
                song: &song,
                playback: &playback,
            }),
            None,
            now,
            false,
            4,
        );
        assert_eq!(next_revision(Some(&first), &on_stage), 5);
        assert_eq!(next_revision(Some(&on_stage), &on_stage), 4);
    }

    #[test]
    fn remote_state_for_a_live_video() {
        let items = with_media(run_order());
        let origin = Instant::now();
        let mut auto = AutoMode::new();
        auto.toggle(origin);
        let mut timing = Timing::default();
        timing.slides.insert((0, 0), 10_000);
        let now = origin + Duration::from_millis(2_500);
        let status = VideoStatus {
            playing: false,
            position_ms: 12_500,
            duration_ms: 30_000,
        };
        let paused = snapshot(
            &items,
            Some(LiveView::Video {
                item: ItemId(30),
                title: "Welcome",
                black: true,
                status,
                media: Some(clip_media()),
            }),
            Some((&auto, &timing)),
            now,
            false,
            3,
        );
        assert_eq!(
            paused,
            RemoteState {
                event_name: "Service".to_owned(),
                run_order: vec![
                    listed(false)[0].clone(),
                    listed(false)[1].clone(),
                    RemoteItem {
                        id: 30,
                        kind: RemoteKind::Video,
                        title: "Welcome".to_owned(),
                        artist: String::new(),
                        live: true,
                    },
                    RemoteItem {
                        id: 40,
                        kind: RemoteKind::Deck,
                        title: "Announcements".to_owned(),
                        artist: String::new(),
                        live: false,
                    },
                ],
                live: Some(RemoteLive {
                    item: 30,
                    title: "Welcome".to_owned(),
                    rows: Vec::new(),
                    sections: Vec::new(),
                    row: None,
                    detour: None,
                    black: true,
                    clear_text: false,
                    clear_background: false,
                    auto_running: false,
                    remaining_ms: None,
                    video: Some(RemoteVideo {
                        playing: false,
                        position_ms: 12_500,
                        duration_ms: 30_000,
                    }),
                    kind: RemoteKind::Video,
                    on_screen_text: None,
                    media: Some(clip_media()),
                    next_media_id: None,
                }),
                preview_mode: false,
                revision: 3,
                blocked: RemoteBlock::None,
            }
        );

        let playing = snapshot(
            &items,
            Some(LiveView::Video {
                item: ItemId(30),
                title: "Welcome",
                black: false,
                status: VideoStatus {
                    playing: true,
                    position_ms: 1_000,
                    duration_ms: 30_000,
                },
                media: Some(clip_media()),
            }),
            Some((&auto, &timing)),
            now,
            true,
            4,
        );
        let live = playing.live.unwrap();
        assert_eq!(
            live.video,
            Some(RemoteVideo {
                playing: true,
                position_ms: 1_000,
                duration_ms: 30_000,
            })
        );
        assert!(!live.black);
        assert_eq!(live.kind, RemoteKind::Video);
        assert!(live.on_screen_text.is_none());
        assert_eq!(live.media, Some(clip_media()));
        assert!(live.rows.is_empty());
        assert!(!live.auto_running);
        assert!(live.remaining_ms.is_none());
        assert!(playing.preview_mode);
    }

    #[test]
    fn remote_state_for_a_live_deck() {
        let items = with_media(run_order());
        let deck = match &items[3].0 {
            RunItem::Deck(deck) => DeckItem {
                images: vec![MediaId(1), MediaId(2), MediaId(3)],
                interval_ms: Some(8_000),
                looping: true,
                ..deck.clone()
            },
            _ => panic!("deck row"),
        };
        let playback = super::super::live::DeckPlayback::at(
            deck.id,
            deck.images.clone(),
            1,
            false,
            true,
            deck.interval_ms,
        )
        .expect("images");
        let names = ["One".to_owned(), "Two".to_owned(), "Three".to_owned()];
        let faces = deck_faces();
        let origin = Instant::now();
        let mut auto = AutoMode::new();
        auto.toggle(origin);
        let now = origin + Duration::from_millis(3_000);
        let state = snapshot(
            &items,
            Some(LiveView::Deck {
                deck: &deck,
                playback: &playback,
                names: &names,
                images: &faces,
            }),
            Some((&auto, &Timing::default())),
            now,
            false,
            6,
        );
        let live = state.live.expect("deck");
        assert_eq!(live.item, 40);
        assert_eq!(live.kind, RemoteKind::Deck);
        assert!(live.on_screen_text.is_none());
        assert_eq!(live.media, faces.get(1).cloned().flatten());
        assert_eq!(live.next_media_id, Some(3));
        assert_eq!(live.title, "Announcements");
        assert!(live.sections.is_empty());
        assert!(live.video.is_none());
        assert!(!live.clear_text);
        assert!(!live.clear_background);
        assert!(!live.black);
        assert_eq!(live.row, Some(1));
        assert!(live.detour.is_none());
        assert!(live.auto_running);
        assert_eq!(live.remaining_ms, Some(5_000));
        assert_eq!(
            live.rows
                .iter()
                .map(|row| row.text.as_str())
                .collect::<Vec<_>>(),
            ["One", "Two", "Three"]
        );
        assert!(live.rows.iter().all(|row| row.section_label.is_none()));
        assert!(
            state
                .run_order
                .iter()
                .any(|item| item.kind == RemoteKind::Deck && item.live)
        );

        let idle = snapshot(
            &items,
            Some(LiveView::Deck {
                deck: &DeckItem {
                    interval_ms: None,
                    ..deck.clone()
                },
                playback: &playback,
                names: &names,
                images: &faces,
            }),
            Some((&auto, &Timing::default())),
            now,
            false,
            7,
        );
        let idle = idle.live.expect("deck");
        assert!(idle.auto_running);
        assert!(idle.remaining_ms.is_none());
        assert_eq!(idle.next_media_id, Some(3));
    }

    #[test]
    fn a_deck_names_the_next_image_so_obs_can_preload_it() {
        let items = with_media(run_order());
        let base = match &items[3].0 {
            RunItem::Deck(deck) => deck.clone(),
            _ => panic!("deck row"),
        };
        let names = ["One".to_owned(), "Two".to_owned(), "Three".to_owned()];
        let faces = deck_faces();
        let next_of = |index: usize, looping: bool, images: &[Option<RemoteMedia>]| {
            let deck = DeckItem {
                images: vec![MediaId(1), MediaId(2), MediaId(3)],
                looping,
                ..base.clone()
            };
            let playback = super::super::live::DeckPlayback::at(
                deck.id,
                deck.images.clone(),
                index,
                false,
                looping,
                None,
            )
            .expect("images");
            snapshot(
                &items,
                Some(LiveView::Deck {
                    deck: &deck,
                    playback: &playback,
                    names: &names,
                    images,
                }),
                None,
                Instant::now(),
                false,
                1,
            )
            .live
            .expect("deck")
            .next_media_id
        };

        assert_eq!(next_of(0, false, &faces), Some(2));
        assert_eq!(next_of(1, true, &faces), Some(3));
        assert_eq!(next_of(2, false, &faces), None);
        assert_eq!(next_of(2, true, &faces), Some(1));
        assert_eq!(next_of(0, true, &faces[..1]), None);

        let mut missing = faces.clone();
        missing[1] = None;
        assert_eq!(next_of(0, false, &missing), None);
    }

    #[test]
    fn video_anchor_holds_while_the_playhead_moves() {
        let item = ItemId(30);
        let started = video_anchor(None, &sample(item, true, false, 1_000, 10_000));
        assert_eq!(started.anchor_ms, 1_000);
        assert!(started.playing);

        let later = video_anchor(Some(&started), &sample(item, true, false, 4_000, 10_000));
        assert_eq!(later.anchor_ms, 1_000);
        assert_eq!(later.duration_ms, 10_000);

        let longer = video_anchor(Some(&later), &sample(item, true, false, 4_500, 12_000));
        assert_eq!(longer.anchor_ms, 1_000);
        assert_eq!(longer.duration_ms, 12_000);

        let paused = video_anchor(Some(&longer), &sample(item, false, false, 4_200, 12_000));
        assert_eq!(paused.anchor_ms, 4_200);
        assert!(!paused.playing);

        let sought = video_anchor(Some(&paused), &sample(item, false, false, 500, 12_000));
        assert_eq!(sought.anchor_ms, 500);

        let ended = video_anchor(Some(&started), &sample(item, true, true, 10_000, 10_000));
        assert_eq!(ended.anchor_ms, 10_000);
        assert!(ended.ended);
        assert!(ended.playing);

        let other = video_anchor(Some(&started), &sample(ItemId(31), true, false, 0, 8_000));
        assert_eq!(other.item, ItemId(31));
        assert_eq!(other.anchor_ms, 0);
    }

    fn sample(
        item: ItemId,
        playing: bool,
        ended: bool,
        position_ms: u64,
        duration_ms: u64,
    ) -> VideoSample {
        VideoSample {
            item,
            playing,
            ended,
            position_ms,
            duration_ms,
        }
    }
}
