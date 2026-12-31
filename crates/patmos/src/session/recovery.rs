//! Which event opens, and whether the saved slide comes back.
//!
//! [`recover`] is pure: the caller does the lookups.

use std::path::{Path, PathBuf};

use chrono::NaiveDate;
use patmos_core::{Clear, DEFAULT_MAX_LINES, Encaixe, Playback, Position, Song, Step};
use patmos_library::{
    Event, EventId, Item, ItemId, Library, LibraryError, MediaId, RunItem, SessionState,
    SongSummary, VersionId, VideoEnd,
};

use crate::templates::{CachedTemplate, effective_lines, resolve_chain};

use crate::i18n::Tr;

use super::iso_date;

/// Why start-up did not put the saved item back on the output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecoveryNotice {
    /// The saved event id is not in the library. Start-up creates today's event.
    EventGone,
    /// `live_item` is not in that event's run order.
    ItemGone,
    /// The item's song did not load.
    SongUnreadable,
    /// The song loaded, and [`Playback::new`] returned `None`.
    EmptyArrangement,
}

impl RecoveryNotice {
    /// Fluent id in both catalogs. The status line shows this sentence.
    pub fn fluent_id(self) -> &'static str {
        match self {
            Self::EventGone => "recovery-event-gone",
            Self::ItemGone => "recovery-item-gone",
            Self::SongUnreadable => "recovery-song-unreadable",
            Self::EmptyArrangement => "recovery-empty-arrangement",
        }
    }
}

/// Which event start-up opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventPlan {
    /// The saved event is still in the library.
    Open(EventId),
    /// No saved session, and the library already has events. Open the newest.
    Newest,
    /// First launch, or the saved event is gone. Create today's event.
    Create,
}

/// The saved live item, as the library reported it.
///
/// Pass [`LiveLookup::Missing`] when `SessionState::live_item` is `Some` and that id is not in
/// the event. `None` as the lookup argument means the same thing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LiveLookup {
    /// No run-order row with the saved id.
    Missing,
    /// The row exists and the song text did not load.
    Unreadable,
    /// The row is a deck. `images` is its run order. Empty is not restored.
    Deck {
        images: Vec<MediaId>,
        fits: Vec<Encaixe>,
        looping: bool,
        interval_ms: Option<u32>,
    },
    /// The row exists. `arrangement` is the item's own, or the song's when the item has none.
    Song { song: Song, arrangement: Vec<Step> },
    /// The row is a video and the media file is still on disk.
    Video { media: MediaId, end: VideoEnd },
    /// The row is a video and the media file is gone.
    MediaMissing,
}

/// A live item start-up can put straight onto the output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RestoredLive {
    Song {
        item: ItemId,
        song: Song,
        arrangement: Vec<Step>,
        position: Position,
        clear: Clear,
    },
    /// The saved image. `index` may sit past the end; the window clamps it.
    Deck {
        item: ItemId,
        images: Vec<MediaId>,
        fits: Vec<Encaixe>,
        index: usize,
        black: bool,
        looping: bool,
        interval_ms: Option<u32>,
    },
}

impl RestoredLive {
    pub fn item(&self) -> ItemId {
        match self {
            Self::Song { item, .. } | Self::Deck { item, .. } => *item,
        }
    }
}

/// What start-up does with a saved session. [`recover`] is pure: the caller does the lookups.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recovery {
    pub event: EventPlan,
    pub live: Option<RestoredLive>,
    pub notice: Option<RecoveryNotice>,
    pub preview_mode: bool,
}

/// Decides the event, the live item and the status-line reason.
///
/// `event_exists` is whether `state.event` is still stored. `any_event` matters only when
/// `state` is `None`: the newest event stays on screen, and the first launch (no events yet)
/// creates one. `live` is the saved item when the event still exists. An invalid position is
/// kept as stored; [`Playback::restore`] clamps it. `max_lines` is the live item's resolved
/// template, and it is what the empty-arrangement check counts with.
pub fn recover(
    state: Option<&SessionState>,
    event_exists: bool,
    any_event: bool,
    live: Option<&LiveLookup>,
    max_lines: usize,
) -> Recovery {
    let Some(state) = state else {
        return Recovery {
            event: if any_event {
                EventPlan::Newest
            } else {
                EventPlan::Create
            },
            live: None,
            notice: None,
            preview_mode: false,
        };
    };
    if !event_exists {
        return Recovery {
            event: EventPlan::Create,
            live: None,
            notice: Some(RecoveryNotice::EventGone),
            preview_mode: state.preview_mode,
        };
    }
    let open = Recovery {
        event: EventPlan::Open(state.event),
        live: None,
        notice: None,
        preview_mode: state.preview_mode,
    };
    let Some(item_id) = state.live_item else {
        return open;
    };
    match live {
        None | Some(LiveLookup::Missing) => Recovery {
            notice: Some(RecoveryNotice::ItemGone),
            ..open
        },
        Some(LiveLookup::Unreadable) => Recovery {
            notice: Some(RecoveryNotice::SongUnreadable),
            ..open
        },
        Some(LiveLookup::Deck {
            images,
            fits,
            looping,
            interval_ms,
        }) => {
            if images.is_empty() {
                open
            } else {
                let index = match state.position {
                    Position::Row(index) => index,
                    Position::Detour { left, .. } => left,
                };
                Recovery {
                    live: Some(RestoredLive::Deck {
                        item: item_id,
                        images: images.clone(),
                        fits: fits.clone(),
                        index,
                        black: state.clear.black,
                        looping: *looping,
                        interval_ms: *interval_ms,
                    }),
                    ..open
                }
            }
        }
        // A video does not come back on the output. The next open starts with nothing live.
        Some(LiveLookup::MediaMissing) | Some(LiveLookup::Video { .. }) => open,
        Some(LiveLookup::Song { song, arrangement }) => {
            if Playback::new(song, arrangement, max_lines).is_none() {
                Recovery {
                    notice: Some(RecoveryNotice::EmptyArrangement),
                    ..open
                }
            } else {
                Recovery {
                    live: Some(RestoredLive::Song {
                        item: item_id,
                        song: song.clone(),
                        arrangement: arrangement.clone(),
                        position: state.position,
                        clear: state.clear,
                    }),
                    ..open
                }
            }
        }
    }
}

/// The library, the event on screen, and the lists the window keeps in memory.
pub struct Session {
    pub library: Library,
    pub event: Event,
    pub items: Vec<RunItem>,
    pub summaries: Vec<SongSummary>,
    /// The saved item, when its song has slides. The first frame shows this with no fade.
    pub restored: Option<RestoredLive>,
    /// Why `restored` is `None` after a saved session. `None` on a clean open.
    pub notice: Option<RecoveryNotice>,
    pub preview_mode: bool,
    /// Saved with the event. `None` when this start created or replaced the event.
    pub background_override: Option<MediaId>,
    /// The last run wrote the clean-close mark.
    pub clean_close: bool,
    /// A run-order item that was live when the last run stopped without that mark.
    pub crash: Option<CrashOffer>,
}

/// What the notice bar offers after a crash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrashOffer {
    pub item: ItemId,
    pub name: String,
    /// 1-based slide or image, when the item has one.
    pub slide: Option<usize>,
    pub live: CrashLive,
}

/// How the click puts the crashed item back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CrashLive {
    /// A song, a deck or one image: the slide that was on air, and what was cleared.
    Slides {
        position: Position,
        clear: Clear,
    },
    Video,
}

/// The event [`prepare`] chose, plus the recovery the window applies.
struct Prepared {
    event: Event,
    recovery: Recovery,
    background_override: Option<MediaId>,
}

/// `patmos.db` inside `--data-dir`, or [`Library::default_path`] when the flag is absent.
pub fn database_path(data_dir: Option<&Path>) -> Option<PathBuf> {
    match data_dir {
        Some(dir) => Some(dir.join("patmos.db")),
        None => Library::default_path(),
    }
}

/// The sentence printed before any window opens.
///
/// [`LibraryError::Locked`] is the spec's "Patmos já está aberto" in pt-BR. Other errors get a
/// plain sentence, and their technical text goes to the log.
pub fn startup_message(tr: &Tr, error: &LibraryError) -> String {
    match error {
        LibraryError::Locked => tr.t("startup-locked"),
        other => {
            log::error!("start-up: {other}");
            tr.t("startup-error")
        }
    }
}

/// Opens the library on the event start-up chooses, and restores the live item when it can.
///
/// No saved session and no events yet: create `name` on `today` and save that empty session.
/// That is the first launch. No saved session, but events already stored: the newest one, so a
/// restart still shows the run order when nothing was saved. A saved session opens its event.
/// A missing id creates `name` on `today` and saves that, so the next start does not create
/// another one. [`recover`] decides the live item and the status-line reason.
pub fn load_session(
    mut library: Library,
    today: NaiveDate,
    name: &str,
) -> Result<Session, LibraryError> {
    library.forget_backgrounds()?;
    let start = prepare(&mut library, today, name)?;
    let items = library.run_order(start.event.id)?;
    let summaries = library.summaries()?;
    let mark = library.setting("clean_close")?;
    let clean_close = mark.as_deref() != Some("0");
    let crash = crash_offer(&library, start.event.id, &items, &summaries)?;
    Ok(Session {
        library,
        event: start.event,
        items,
        summaries,
        restored: start.recovery.live,
        notice: start.recovery.notice,
        preview_mode: start.recovery.preview_mode,
        background_override: start.background_override,
        clean_close,
        crash,
    })
}

/// The saved live item, when it is still a run-order song, deck, image or video.
fn crash_offer(
    library: &Library,
    event: EventId,
    items: &[RunItem],
    summaries: &[SongSummary],
) -> Result<Option<CrashOffer>, LibraryError> {
    let Some(state) = library.load_state()? else {
        return Ok(None);
    };
    if state.event != event {
        return Ok(None);
    }
    let Some(item_id) = state.live_item else {
        return Ok(None);
    };
    let outside = outside_item(library, item_id)?;
    let Some(item) = items
        .iter()
        .find(|item| item.id() == item_id)
        .or(outside.as_ref())
    else {
        return Ok(None);
    };
    match item {
        RunItem::Song(song) => {
            let Ok(text) = library.get_song_at(song.song, song.version) else {
                return Ok(None);
            };
            let arrangement = song
                .arrangement
                .clone()
                .unwrap_or_else(|| text.arrangement.clone());
            if Playback::new(&text, &arrangement, DEFAULT_MAX_LINES).is_none() {
                return Ok(None);
            }
            let name = summaries
                .iter()
                .find(|row| row.id == song.song)
                .map(|row| row.title.clone())
                .unwrap_or_else(|| text.title.clone());
            let slide = match state.position {
                Position::Row(row) => Some(row + 1),
                Position::Detour { .. } => None,
            };
            Ok(Some(CrashOffer {
                item: item_id,
                name,
                slide,
                live: CrashLive::Slides {
                    position: state.position,
                    clear: state.clear,
                },
            }))
        }
        RunItem::Deck(deck) if !deck.images.is_empty() => {
            let index = match state.position {
                Position::Row(index) => index,
                Position::Detour { left, .. } => left,
            };
            Ok(Some(CrashOffer {
                item: item_id,
                name: if deck.name.is_empty() {
                    String::new()
                } else {
                    deck.name.clone()
                },
                slide: Some(index + 1),
                live: CrashLive::Slides {
                    position: Position::Row(index),
                    clear: state.clear,
                },
            }))
        }
        RunItem::Image(_) => Ok(Some(CrashOffer {
            item: item_id,
            name: String::new(),
            slide: None,
            live: CrashLive::Slides {
                position: Position::Row(0),
                clear: state.clear,
            },
        })),
        RunItem::Video(video) => {
            let found = library
                .media()?
                .into_iter()
                .find(|media| media.id == video.media);
            let Some(media) = found.filter(|media| media.path.is_file()) else {
                return Ok(None);
            };
            Ok(Some(CrashOffer {
                item: item_id,
                name: media.name,
                slide: None,
                live: CrashLive::Video,
            }))
        }
        _ => Ok(None),
    }
}

/// Reads the saved session once, decides with [`recover`], and creates today's event when needed.
fn prepare(library: &mut Library, today: NaiveDate, name: &str) -> Result<Prepared, LibraryError> {
    let loaded = library.load_state()?;
    if let Some(state) = &loaded {
        log::info!("session loaded: {state:?}");
    }
    let event_exists = event_still_there(library, loaded.as_ref())?;
    let any_event = !library.events()?.is_empty();
    let lookup = live_lookup(library, loaded.as_ref(), event_exists)?;
    let max_lines = live_max_lines(library, loaded.as_ref(), event_exists, lookup.as_ref())?;
    let recovery = recover(
        loaded.as_ref(),
        event_exists,
        any_event,
        lookup.as_ref(),
        max_lines,
    );
    if let Some(notice) = recovery.notice {
        log::info!("session restore: {}", notice.fluent_id());
    } else if let Some(live) = &recovery.live {
        match live {
            RestoredLive::Song { item, position, .. } => {
                log::info!("session restore: item {} at {position:?}", item.0);
            }
            RestoredLive::Deck { item, index, .. } => {
                log::info!("session restore: deck {} image {index}", item.0);
            }
        }
    }
    let background_override = match recovery.event {
        EventPlan::Open(_) => loaded.as_ref().and_then(|state| state.background_override),
        EventPlan::Newest | EventPlan::Create => None,
    };
    let event = match recovery.event {
        EventPlan::Open(id) => library.event(id)?,
        EventPlan::Newest => match library.events()?.into_iter().next() {
            Some(event) => event,
            None => create_today(library, today, name, recovery.preview_mode)?,
        },
        EventPlan::Create => create_today(library, today, name, recovery.preview_mode)?,
    };
    Ok(Prepared {
        event,
        recovery,
        background_override,
    })
}

/// Lines per slide for the saved live item: its template, else the event's, else "Padrão".
///
/// Any other start-up uses [`DEFAULT_MAX_LINES`]. [`recover`] counts slides with this, and the
/// window builds playback with the same count.
fn live_max_lines(
    library: &Library,
    state: Option<&SessionState>,
    event_exists: bool,
    live: Option<&LiveLookup>,
) -> Result<usize, LibraryError> {
    let Some(state) = state else {
        return Ok(DEFAULT_MAX_LINES);
    };
    if !event_exists || !matches!(live, Some(LiveLookup::Song { .. })) {
        return Ok(DEFAULT_MAX_LINES);
    }
    let known = library
        .templates()?
        .into_iter()
        .map(|(id, template)| CachedTemplate {
            id,
            template,
            revision: 0,
        })
        .collect::<Vec<_>>();
    let event_template = library.event_template(state.event)?;
    let (item_template, song_template, own_rule) = match state.live_item {
        Some(id) => match id.outside_song() {
            Some(song) => (None, library.song_template(song)?, None),
            None => {
                let song = library.song_of_item(id)?;
                (
                    library.item_template(id)?,
                    library.song_template(song)?,
                    library.item_own_rule(id)?,
                )
            }
        },
        None => (None, None, None),
    };
    let resolved = resolve_chain(item_template, song_template, event_template, &known);
    Ok(effective_lines(resolved.template.max_lines, own_rule))
}

fn event_still_there(
    library: &Library,
    state: Option<&SessionState>,
) -> Result<bool, LibraryError> {
    let Some(state) = state else {
        return Ok(false);
    };
    match library.event(state.event) {
        Ok(_) => Ok(true),
        Err(LibraryError::NotFound) => Ok(false),
        Err(err) => Err(err),
    }
}

fn live_lookup(
    library: &Library,
    state: Option<&SessionState>,
    event_exists: bool,
) -> Result<Option<LiveLookup>, LibraryError> {
    let Some(state) = state else {
        return Ok(None);
    };
    if !event_exists {
        return Ok(None);
    }
    let Some(item_id) = state.live_item else {
        return Ok(None);
    };
    let items = library.run_order(state.event)?;
    let found = items.into_iter().find(|item| item.id() == item_id);
    let Some(item) = found.map_or_else(|| outside_item(library, item_id), |item| Ok(Some(item)))?
    else {
        return Ok(Some(LiveLookup::Missing));
    };
    let item = match item {
        RunItem::Song(item) => item,
        RunItem::Deck(deck) => {
            return Ok(Some(LiveLookup::Deck {
                images: deck.images,
                fits: deck.fits,
                looping: deck.looping,
                interval_ms: deck.interval_ms,
            }));
        }
        RunItem::Video(video) => return video_lookup(library, &video),
        // An image restores like a deck of one image.
        RunItem::Image(image) => {
            let fit = library
                .media()?
                .into_iter()
                .find(|file| file.id == image.media)
                .map(|file| file.encaixe)
                .unwrap_or_default();
            return Ok(Some(LiveLookup::Deck {
                images: vec![image.media],
                fits: vec![fit],
                looping: false,
                interval_ms: None,
            }));
        }
        // A section is never live, and an announcement does not go live from the run order yet.
        RunItem::Section(_) | RunItem::Announcement(_) => {
            return Ok(Some(LiveLookup::Missing));
        }
    };
    match library.get_song_at(item.song, item.version) {
        Ok(song) => {
            let arrangement = item.arrangement.unwrap_or_else(|| song.arrangement.clone());
            Ok(Some(LiveLookup::Song { song, arrangement }))
        }
        Err(LibraryError::SongFile(_) | LibraryError::Invalid(_) | LibraryError::NotFound) => {
            Ok(Some(LiveLookup::Unreadable))
        }
        Err(err) => Err(err),
    }
}

/// Setting with the version of the song on air outside the run order. Empty: its first one.
pub(crate) const OUTSIDE_VERSION: &str = "outside_version";

/// The song that was on air outside the run order, as the item it would be.
pub(crate) fn outside_item(library: &Library, id: ItemId) -> Result<Option<RunItem>, LibraryError> {
    let Some(song) = id.outside_song() else {
        return Ok(None);
    };
    let version = library
        .setting(OUTSIDE_VERSION)?
        .and_then(|text| text.parse().ok())
        .map(VersionId);
    // A version deleted since, or one of another song, is the song's first one.
    let version = match version {
        Some(version) if library.versions(song)?.iter().any(|row| row.id == version) => {
            Some(version)
        }
        _ => None,
    };
    Ok(Some(RunItem::Song(Item {
        id,
        song,
        version,
        arrangement: None,
    })))
}

/// A video whose file is still there, or [`LiveLookup::MediaMissing`] when it is not.
fn video_lookup(
    library: &Library,
    video: &patmos_library::VideoItem,
) -> Result<Option<LiveLookup>, LibraryError> {
    let found = library
        .media()?
        .into_iter()
        .find(|media| media.id == video.media);
    let Some(media) = found else {
        return Ok(Some(LiveLookup::MediaMissing));
    };
    if !media.path.is_file() {
        return Ok(Some(LiveLookup::MediaMissing));
    }
    Ok(Some(LiveLookup::Video {
        media: video.media,
        end: video.end,
    }))
}

/// Today's event, and a session with nothing live, so the next start opens this id.
fn create_today(
    library: &mut Library,
    today: NaiveDate,
    name: &str,
    preview_mode: bool,
) -> Result<Event, LibraryError> {
    let id = library.create_event(&iso_date(today), name)?;
    library.save_state(&SessionState {
        event: id,
        live_item: None,
        position: Position::Row(0),
        clear: Clear::default(),
        preview_mode,
        background_override: None,
    })?;
    library.event(id)
}

#[cfg(test)]
mod tests {
    use patmos_library::{ItemId, Library, SessionState};

    use super::{LiveLookup, live_lookup};
    use patmos_core::{Clear, Encaixe, Position};

    #[test]
    fn a_saved_section_is_never_restored_live_and_an_image_restores_like_a_deck() {
        let root = tempfile::tempdir().unwrap();
        let mut library = Library::open(&root.path().join("patmos.db")).unwrap();
        let event = library.create_event("2026-12-04", "Culto").unwrap();
        let section = library.add_section(event, "Louvor", None).unwrap();
        let png = root.path().join("slide.png");
        image::RgbImage::from_pixel(2, 2, image::Rgb([1, 2, 3]))
            .save(&png)
            .unwrap();
        let media = library.import_media(&png).unwrap();
        let image = library.add_image_item(event, media).unwrap();
        let announcement = library.add_announcement_item(event, 9).unwrap();

        let state = |item: ItemId| SessionState {
            event,
            live_item: Some(item),
            position: Position::Row(0),
            clear: Clear::default(),
            preview_mode: false,
            background_override: None,
        };
        let lookup = |item: ItemId| live_lookup(&library, Some(&state(item)), true).unwrap();
        assert_eq!(lookup(section), Some(LiveLookup::Missing));
        assert_eq!(lookup(announcement), Some(LiveLookup::Missing));
        assert_eq!(
            lookup(image),
            Some(LiveLookup::Deck {
                images: vec![media],
                fits: vec![Encaixe::Fill],
                looping: false,
                interval_ms: None,
            })
        );
    }
}
