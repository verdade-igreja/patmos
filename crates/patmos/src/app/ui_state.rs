//! What the operator set on the screen, kept in the library so a restart finds it as it was.
//!
//! Each field of [`UiState`] is one `ui_*` settings key holding a small value (`"1"` or `"0"` for
//! the view toggles, JSON for the rest). [`UiStore`] loads every key on its own: a missing,
//! unreadable or older value falls back to the default of that field, logs one line and never
//! blocks start-up. [`UiStore::save`] runs after the actions of a frame and writes only the keys
//! whose stored text changed. The run order and what is live are not here: they stay in
//! `SessionState` (see `session::recovery`).
//!
//! A draft belongs to the feature that adds it. Its field holds the JSON value that feature
//! chooses, and this module does not look inside it.

use std::collections::HashMap;

use patmos_library::Library;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;

use super::view::{SizeChoice, Visibility};

const KEY_QUICK: &str = "ui_quick";
const KEY_OPEN: &str = "ui_open";
const KEY_DECK_ZOOM: &str = "ui_deck_zoom";
const KEY_BG_PLAYLIST: &str = "ui_bg_playlist";
const KEY_BG_FILTER: &str = "ui_bg_filter";
const KEY_BG_SORT: &str = "ui_bg_sort";
const KEY_FROZEN: &str = "ui_frozen";
const KEY_FLOATING: &str = "ui_floating";
const KEY_SHEET_DRAFT: &str = "ui_sheet_draft";
const KEY_DRAFT_ANNOUNCEMENT: &str = "ui_draft_announcement";
const KEY_DRAFT_RUN_TEMPLATE: &str = "ui_draft_run_template";
const KEY_LYRIC_FADE: &str = "ui_lyric_fade_ms";
const KEY_LYRIC_SMOOTH: &str = "ui_lyric_smooth";
const KEY_SIZE: &str = "ui_size";
const KEY_RESUME_LIVE: &str = "ui_resume_live";
const KEY_LIBRARY_LIST: &str = "ui_library_list";
const KEY_OPENED: &str = "opened_last";
const KEY_NEW_SONG_LINES: &str = "new_song_lines";
const KEY_START: &str = "ui_start";
const KEY_FUNDOS_ROWS: &str = "ui_fundos_rows";
const KEY_ONE_SECTION: &str = "ui_one_section";

/// Card width of the deck grid when nothing is saved.
pub(crate) const DEFAULT_DECK_ZOOM: u32 = 200;
/// A saved zoom outside this range is unreadable and falls back to the default.
const DECK_ZOOM_RANGE: std::ops::RangeInclusive<u32> = 40..=2000;

/// Length of one lyric-fade leg when nothing is saved. The outgoing line takes this long,
/// then the incoming line takes the same.
pub(crate) const DEFAULT_LYRIC_FADE_MS: u32 = 100;
/// A saved leg outside this range is unreadable and falls back to the default. Zero cuts.
const LYRIC_FADE_RANGE: std::ops::RangeInclusive<u32> = 0..=2000;

/// `text` as a lyric-fade leg, when it is a whole number of milliseconds from 0 to 2000.
pub(crate) fn lyric_fade_from_field(text: &str) -> Option<u32> {
    let ms = text.parse::<u32>().ok()?;
    LYRIC_FADE_RANGE.contains(&ms).then_some(ms)
}

/// What the centre has open: a run-order item or a library song, and the slide chosen in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct OpenRef {
    pub kind: OpenKind,
    /// Row id of the run-order item or of the song.
    pub id: i64,
    /// Row of the slide or deck image shown, when one was chosen.
    pub slide: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum OpenKind {
    Item,
    Song,
}

/// The first steps of a new install.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Start {
    /// Nothing stored: the application looks at the library and decides.
    #[default]
    Unknown,
    /// The steps show.
    Open,
    /// The steps show, and the test picture was seen on the wall.
    Seen,
    /// The run order has an item, or "Pular" was pressed. They never come back.
    Done,
}

/// What the backgrounds panel lists. No filter lists everything.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum BackgroundFilter {
    /// Pictures the church brought.
    Images,
    /// Every video, made in Patmos or not.
    Videos,
    /// "Criados": shipped stills, fundos animados, and videos exported from them.
    Made,
}

/// The order of the backgrounds panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum BackgroundSort {
    #[default]
    Name,
    /// Around the colour wheel, then white, grey and black.
    Colour,
}

/// Present while the output is frozen ("Congelar", F5). It is saved empty: the picture a
/// restart shows is the restored live item's, so the fields are kept only for what older
/// versions stored.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Frozen {
    pub text: String,
    pub background: Option<String>,
    pub model: Option<String>,
}

/// Floating panels that are open. Names are chosen by the features that add the panels.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FloatingOpen {
    pub topic: Option<String>,
    pub detail: bool,
    pub sheet: Option<String>,
}

/// Every saved value of the screen, one typed field per key.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct UiState {
    /// `ui_panel`, `ui_live_monitor`, `ui_strip`, `ui_graph` and `ui_fundos`. `preview` is the session's.
    pub visibility: Visibility,
    /// Quick mode: a click on a slide sends it live. Normal mode only shows it in the preview.
    pub quick: bool,
    pub open: Option<OpenRef>,
    pub deck_zoom: u32,
    /// Playlist open in the backgrounds panel (a `PlaylistId`), when one was chosen.
    pub bg_playlist: Option<i64>,
    pub bg_filter: Option<BackgroundFilter>,
    pub bg_sort: BackgroundSort,
    pub frozen: Option<Frozen>,
    pub floating: FloatingOpen,
    pub sheet_draft: Option<Value>,
    pub draft_announcement: Option<Value>,
    pub draft_run_template: Option<Value>,
    /// Milliseconds of one lyric-fade leg. The outgoing line fades out, then the incoming line
    /// fades in. Zero replaces the line on the same frame.
    pub lyric_fade_ms: u32,
    /// The lyric change fades. Off: the line is replaced on the same frame, whatever
    /// `lyric_fade_ms` says; the milliseconds are kept for when it is turned back on.
    pub lyric_smooth: bool,
    /// How large the operator window draws.
    pub size: SizeChoice,
    /// A start puts back on the output what was live at close. Off: the output starts empty.
    pub resume_live: bool,
    /// The kinds of the library shown as a list, not as a wall of tiles: one bit each.
    pub library_list: u8,
    pub start: Start,
    /// What was opened last, the newest first.
    pub opened: Vec<super::find_any::Opened>,
    /// Lines per slide last chosen in Nova música, 0 to 4; 0 is a stanza.
    pub new_song_lines: usize,
    /// "Manter só uma seção aberta": opening one folds the others. On until turned off.
    pub one_section: bool,
}

impl UiState {
    /// The lyric-fade leg the output uses: zero, a cut, while the smooth change is off.
    pub(crate) fn lyric_leg_ms(&self) -> u32 {
        if self.lyric_smooth {
            self.lyric_fade_ms
        } else {
            0
        }
    }

    fn defaults(preview: bool) -> Self {
        Self {
            visibility: Visibility {
                panel: true,
                live_monitor: true,
                strip: true,
                graph: false,
                fundos: true,
                fundos_rows: 1,
                preview,
            },
            quick: false,
            open: None,
            deck_zoom: DEFAULT_DECK_ZOOM,
            bg_playlist: None,
            bg_filter: None,
            bg_sort: BackgroundSort::default(),
            frozen: None,
            floating: FloatingOpen::default(),
            sheet_draft: None,
            draft_announcement: None,
            draft_run_template: None,
            lyric_fade_ms: DEFAULT_LYRIC_FADE_MS,
            lyric_smooth: true,
            size: SizeChoice::Auto,
            resume_live: false,
            // Letras opens as a list, the other kinds as tiles (design 16).
            library_list: 1 << super::view::RunLibrary::Songs as u8,
            start: Start::Unknown,
            opened: Vec::new(),
            new_song_lines: patmos_core::DEFAULT_MAX_LINES,
            one_section: true,
        }
    }

    /// Every key with the text that would be stored for it now.
    fn entries(&self) -> Vec<(&'static str, String)> {
        let mut out: Vec<(&'static str, String)> = self.visibility.entries().into();
        out.push((KEY_QUICK, bit(self.quick)));
        out.push((KEY_OPEN, json(&self.open)));
        out.push((KEY_DECK_ZOOM, json(&self.deck_zoom)));
        out.push((KEY_BG_PLAYLIST, json(&self.bg_playlist)));
        out.push((KEY_BG_FILTER, json(&self.bg_filter)));
        out.push((KEY_BG_SORT, json(&self.bg_sort)));
        out.push((KEY_FROZEN, json(&self.frozen)));
        out.push((KEY_FLOATING, json(&self.floating)));
        out.push((KEY_SHEET_DRAFT, json(&self.sheet_draft)));
        out.push((KEY_DRAFT_ANNOUNCEMENT, json(&self.draft_announcement)));
        out.push((KEY_DRAFT_RUN_TEMPLATE, json(&self.draft_run_template)));
        out.push((KEY_LYRIC_FADE, json(&self.lyric_fade_ms)));
        out.push((KEY_LYRIC_SMOOTH, bit(self.lyric_smooth)));
        out.push((KEY_SIZE, json(&self.size)));
        out.push((KEY_RESUME_LIVE, bit(self.resume_live)));
        out.push((KEY_LIBRARY_LIST, self.library_list.to_string()));
        out.push((KEY_START, json(&self.start)));
        out.push((KEY_OPENED, json(&self.opened)));
        out.push((KEY_NEW_SONG_LINES, json(&self.new_song_lines)));
        out.push((KEY_FUNDOS_ROWS, json(&self.visibility.fundos_rows)));
        out.push((KEY_ONE_SECTION, bit(self.one_section)));
        out
    }
}

fn bit(on: bool) -> String {
    String::from(if on { "1" } else { "0" })
}

fn json<T: Serialize>(value: &T) -> String {
    // These types hold strings, numbers and booleans: serialising cannot fail.
    serde_json::to_string(value).unwrap_or_else(|_| String::from("null"))
}

/// The state and the text last written for each key, so a frame that changed nothing writes nothing.
pub(crate) struct UiStore {
    pub state: UiState,
    written: HashMap<&'static str, String>,
    /// Keys that held a value which could not be read at start.
    unreadable: Vec<&'static str>,
    /// The operator folded or opened Fundos, now or before. Until then the window's height
    /// decides ([`Self::follow_height`]).
    pub fundos_chosen: bool,
}

/// A window lower than this starts with Fundos folded, so the slides get the room.
const FUNDOS_OPEN_FROM_H: f32 = 760.0;

impl UiStore {
    /// Reads every key on its own. `preview` is the session's preview mode.
    pub(crate) fn load(library: &Library, preview: bool) -> Self {
        let defaults = UiState::defaults(preview);
        let mut bad: Vec<&'static str> = Vec::new();
        let mut visibility = Visibility::load(library, preview);
        visibility.fundos_rows = read(library, &mut bad, KEY_FUNDOS_ROWS, |text| {
            serde_json::from_str::<u8>(text)
                .map_err(|err| err.to_string())
                .and_then(|rows| {
                    if (1..=4).contains(&rows) {
                        Ok(rows)
                    } else {
                        Err(format!("{rows} is outside 1..=4"))
                    }
                })
        })
        .unwrap_or(1);
        let state = UiState {
            visibility,
            quick: read(library, &mut bad, KEY_QUICK, decode_bit).unwrap_or(defaults.quick),
            open: read_json(library, &mut bad, KEY_OPEN, defaults.open),
            deck_zoom: read(library, &mut bad, KEY_DECK_ZOOM, |text| {
                serde_json::from_str::<u32>(text)
                    .map_err(|err| err.to_string())
                    .and_then(|zoom| {
                        if DECK_ZOOM_RANGE.contains(&zoom) {
                            Ok(zoom)
                        } else {
                            Err(format!("{zoom} is outside {DECK_ZOOM_RANGE:?}"))
                        }
                    })
            })
            .unwrap_or(defaults.deck_zoom),
            bg_playlist: read_json(library, &mut bad, KEY_BG_PLAYLIST, defaults.bg_playlist),
            bg_filter: read_json(library, &mut bad, KEY_BG_FILTER, defaults.bg_filter),
            bg_sort: read_json(library, &mut bad, KEY_BG_SORT, defaults.bg_sort),
            frozen: read_json(library, &mut bad, KEY_FROZEN, defaults.frozen),
            floating: read_json(library, &mut bad, KEY_FLOATING, defaults.floating),
            sheet_draft: read_json(library, &mut bad, KEY_SHEET_DRAFT, defaults.sheet_draft),
            draft_announcement: read_json(
                library,
                &mut bad,
                KEY_DRAFT_ANNOUNCEMENT,
                defaults.draft_announcement,
            ),
            draft_run_template: read_json(
                library,
                &mut bad,
                KEY_DRAFT_RUN_TEMPLATE,
                defaults.draft_run_template,
            ),
            lyric_fade_ms: read(library, &mut bad, KEY_LYRIC_FADE, |text| {
                serde_json::from_str::<u32>(text)
                    .map_err(|err| err.to_string())
                    .and_then(|ms| {
                        if LYRIC_FADE_RANGE.contains(&ms) {
                            Ok(ms)
                        } else {
                            Err(format!("{ms} is outside {LYRIC_FADE_RANGE:?}"))
                        }
                    })
            })
            .unwrap_or(defaults.lyric_fade_ms),
            lyric_smooth: read(library, &mut bad, KEY_LYRIC_SMOOTH, decode_bit)
                .unwrap_or(defaults.lyric_smooth),
            size: read_json(library, &mut bad, KEY_SIZE, defaults.size),
            start: read_json(library, &mut bad, KEY_START, defaults.start),
            opened: read_json(library, &mut bad, KEY_OPENED, defaults.opened),
            new_song_lines: read(library, &mut bad, KEY_NEW_SONG_LINES, |text| {
                text.parse::<usize>()
                    .ok()
                    .filter(|lines| *lines <= 4)
                    .ok_or_else(|| format!("{text:?} is not a number of lines"))
            })
            .unwrap_or(defaults.new_song_lines),
            resume_live: read(library, &mut bad, KEY_RESUME_LIVE, decode_bit)
                .unwrap_or(defaults.resume_live),
            library_list: read(library, &mut bad, KEY_LIBRARY_LIST, |text| {
                text.parse::<u8>().map_err(|err| err.to_string())
            })
            .unwrap_or(defaults.library_list),
            one_section: read(library, &mut bad, KEY_ONE_SECTION, decode_bit)
                .unwrap_or(defaults.one_section),
        };
        // What was read is taken as written: a key that fell back is rewritten only when the
        // operator changes it.
        let written = state.entries().into_iter().collect();
        let fundos_chosen = !matches!(library.setting(super::view::KEY_FUNDOS), Ok(None));
        Self {
            fundos_chosen,
            state,
            written,
            unreadable: bad,
        }
    }

    /// Folds Fundos in a low window and opens it in a tall one, until the operator chooses.
    /// It is not a choice, so nothing is written.
    pub(crate) fn follow_height(&mut self, height: f32) {
        if self.fundos_chosen {
            return;
        }
        self.state.visibility.fundos = height >= FUNDOS_OPEN_FROM_H;
        self.written
            .insert(super::view::KEY_FUNDOS, bit(self.state.visibility.fundos));
    }

    /// True when a saved draft existed and could not be read, so it came back as nothing.
    pub(crate) fn draft_unreadable(&self) -> bool {
        self.unreadable.iter().any(|key| {
            [
                KEY_SHEET_DRAFT,
                KEY_DRAFT_ANNOUNCEMENT,
                KEY_DRAFT_RUN_TEMPLATE,
            ]
            .contains(key)
        })
    }

    /// The keys whose text differs from the last write, counted as written from now on.
    ///
    /// The caller hands them to the library writer. One that fails comes back through
    /// [`Self::unwritten`], so the next frame sends it again.
    pub(crate) fn take_changes(&mut self) -> Vec<(&'static str, String)> {
        let mut changed = Vec::new();
        for (key, value) in self.state.entries() {
            if self.written.get(key) == Some(&value) {
                continue;
            }
            self.written.insert(key, value.clone());
            changed.push((key, value));
        }
        changed
    }

    /// A write of `key` failed: it counts as not written, so it is sent again.
    pub(crate) fn unwritten(&mut self, key: &str) {
        self.written.remove(key);
    }

    /// Writes the keys whose text differs from the last write, and returns how many.
    /// The app sends them to the writer thread instead ([`Self::take_changes`]).
    ///
    /// A failed write stays unwritten, so the next call tries it again.
    #[cfg(test)]
    pub(crate) fn save(
        &mut self,
        library: &mut Library,
    ) -> Result<usize, patmos_library::LibraryError> {
        let mut count = 0;
        for (key, value) in self.state.entries() {
            if self.written.get(key) == Some(&value) {
                continue;
            }
            library.set_setting(key, &value)?;
            self.written.insert(key, value);
            count += 1;
        }
        Ok(count)
    }
}

fn decode_bit(text: &str) -> Result<bool, String> {
    match text {
        "1" => Ok(true),
        "0" => Ok(false),
        other => Err(format!("expected 0 or 1, found {other:?}")),
    }
}

/// The decoded value of `key`, or `None` (with one log line when the key exists but fails).
fn read<T>(
    library: &Library,
    bad: &mut Vec<&'static str>,
    key: &'static str,
    decode: impl FnOnce(&str) -> Result<T, String>,
) -> Option<T> {
    match library.setting(key) {
        Ok(None) => None,
        Ok(Some(text)) => match decode(&text) {
            Ok(value) => Some(value),
            Err(err) => {
                log::warn!("{key}: {err}; using the default");
                bad.push(key);
                None
            }
        },
        Err(err) => {
            log::warn!("{key}: {err}; using the default");
            bad.push(key);
            None
        }
    }
}

fn read_json<T: DeserializeOwned>(
    library: &Library,
    bad: &mut Vec<&'static str>,
    key: &'static str,
    default: T,
) -> T {
    read(library, bad, key, |text| {
        serde_json::from_str::<T>(text).map_err(|err| err.to_string())
    })
    .unwrap_or(default)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn library() -> Library {
        Library::open_in_memory().expect("library")
    }

    fn every_field_set() -> UiState {
        UiState {
            visibility: Visibility {
                panel: false,
                live_monitor: false,
                strip: false,
                graph: true,
                fundos: false,
                fundos_rows: 3,
                preview: false,
            },
            quick: true,
            open: Some(OpenRef {
                kind: OpenKind::Item,
                id: 42,
                slide: Some(3),
            }),
            deck_zoom: 320,
            bg_playlist: Some(7),
            bg_filter: Some(BackgroundFilter::Videos),
            bg_sort: BackgroundSort::Colour,
            frozen: Some(Frozen {
                text: "Aleluia".into(),
                background: Some("blue.png".into()),
                model: None,
            }),
            floating: FloatingOpen {
                topic: Some("songs".into()),
                detail: true,
                sheet: Some("new-song".into()),
            },
            sheet_draft: Some(json!({"title": "Nova"})),
            draft_announcement: Some(json!({"text": "Aviso"})),
            draft_run_template: Some(json!({"name": "Domingo"})),
            lyric_fade_ms: 250,
            lyric_smooth: false,
            size: SizeChoice::P125,
            resume_live: true,
            library_list: 5,
            start: Start::Seen,
            opened: vec![
                super::super::find_any::Opened::Song(4),
                super::super::find_any::Opened::Page(super::super::find_any::PageName::Sound),
            ],
            new_song_lines: 4,
            one_section: false,
        }
    }

    #[test]
    fn a_low_window_starts_with_fundos_folded_until_the_operator_chooses() {
        let mut library = library();
        let mut store = UiStore::load(&library, false);
        store.follow_height(680.0);
        assert!(!store.state.visibility.fundos);
        assert!(store.take_changes().is_empty(), "it is not a choice");
        store.follow_height(1080.0);
        assert!(store.state.visibility.fundos);

        // The operator opens it on the laptop: it stays open there, and after a restart.
        store.follow_height(680.0);
        store.state.visibility.fundos = true;
        store.fundos_chosen = true;
        store.follow_height(680.0);
        assert!(store.state.visibility.fundos);
        store.save(&mut library).expect("save");
        let mut again = UiStore::load(&library, false);
        again.follow_height(680.0);
        assert!(again.state.visibility.fundos);
    }

    #[test]
    fn every_field_round_trips() {
        let mut library = library();
        let mut store = UiStore::load(&library, false);
        assert_eq!(store.state, UiState::defaults(false));
        store.state = every_field_set();
        store.save(&mut library).expect("save");
        let loaded = UiStore::load(&library, false);
        assert_eq!(loaded.state, every_field_set());
    }

    #[test]
    fn a_frozen_output_comes_back_frozen_and_thawing_is_saved() {
        let mut library = library();
        let mut store = UiStore::load(&library, false);
        assert!(store.state.frozen.is_none());
        store.state.frozen = Some(Frozen::default());
        store.save(&mut library).expect("save");
        assert_eq!(
            UiStore::load(&library, false).state.frozen,
            Some(Frozen::default())
        );
        store.state.frozen = None;
        assert_eq!(store.save(&mut library).unwrap(), 1);
        assert!(UiStore::load(&library, false).state.frozen.is_none());
    }

    #[test]
    fn a_corrupt_key_falls_back_alone() {
        let mut library = library();
        let mut store = UiStore::load(&library, false);
        store.state = every_field_set();
        store.save(&mut library).expect("save");
        library.set_setting(KEY_OPEN, "{not json").unwrap();
        library.set_setting(KEY_DECK_ZOOM, "9").unwrap();
        library.set_setting(KEY_QUICK, "yes").unwrap();
        library.set_setting(KEY_BG_FILTER, "\"sideways\"").unwrap();
        library.set_setting("ui_panel", "maybe").unwrap();
        library.set_setting(KEY_LYRIC_FADE, "9000").unwrap();
        let loaded = UiStore::load(&library, false).state;
        let expected = every_field_set();
        let defaults = UiState::defaults(false);
        assert_eq!(loaded.open, defaults.open);
        assert_eq!(loaded.deck_zoom, defaults.deck_zoom);
        assert_eq!(loaded.quick, defaults.quick);
        assert_eq!(loaded.bg_filter, defaults.bg_filter);
        assert_eq!(loaded.bg_sort, expected.bg_sort);
        assert_eq!(loaded.visibility.panel, defaults.visibility.panel);
        // The keys that are fine come back as saved.
        assert_eq!(loaded.visibility.graph, expected.visibility.graph);
        assert_eq!(loaded.bg_playlist, expected.bg_playlist);
        assert_eq!(loaded.frozen, expected.frozen);
        assert_eq!(loaded.floating, expected.floating);
        assert_eq!(loaded.sheet_draft, expected.sheet_draft);
        assert_eq!(loaded.draft_announcement, expected.draft_announcement);
        assert_eq!(loaded.draft_run_template, expected.draft_run_template);
        assert_eq!(loaded.lyric_fade_ms, defaults.lyric_fade_ms);
        assert_eq!(loaded.size, expected.size);
    }

    #[test]
    fn one_section_open_is_on_until_the_operator_turns_it_off() {
        let mut library = library();
        let mut store = UiStore::load(&library, false);
        assert!(store.state.one_section);
        store.state.one_section = false;
        assert_eq!(store.save(&mut library).unwrap(), 1);
        assert!(!UiStore::load(&library, false).state.one_section);
        library.set_setting(KEY_ONE_SECTION, "yes").unwrap();
        assert!(UiStore::load(&library, false).state.one_section);
    }

    #[test]
    fn resuming_the_projection_is_off_until_the_operator_turns_it_on() {
        let mut library = library();
        let mut store = UiStore::load(&library, false);
        assert!(!store.state.resume_live);
        store.state.resume_live = true;
        assert_eq!(store.save(&mut library).unwrap(), 1);
        assert!(UiStore::load(&library, false).state.resume_live);
        library.set_setting(KEY_RESUME_LIVE, "yes").unwrap();
        assert!(!UiStore::load(&library, false).state.resume_live);
    }

    #[test]
    fn a_lyric_fade_outside_the_range_or_unreadable_falls_back_to_100() {
        let mut saved = library();
        for stored in ["9000", "-1", "\"fast\"", "100.5", "nope", ""] {
            saved.set_setting(KEY_LYRIC_FADE, stored).unwrap();
            assert_eq!(
                UiStore::load(&saved, false).state.lyric_fade_ms,
                DEFAULT_LYRIC_FADE_MS,
                "{stored}"
            );
        }
        saved.set_setting(KEY_LYRIC_FADE, "0").unwrap();
        assert_eq!(UiStore::load(&saved, false).state.lyric_fade_ms, 0);
        saved.set_setting(KEY_LYRIC_FADE, "2000").unwrap();
        assert_eq!(UiStore::load(&saved, false).state.lyric_fade_ms, 2000);
        assert_eq!(
            UiStore::load(&library(), false).state.lyric_fade_ms,
            DEFAULT_LYRIC_FADE_MS
        );
    }

    #[test]
    fn an_older_shape_of_a_key_falls_back() {
        let mut library = library();
        // A value from a build that stored the open item as a bare number.
        library.set_setting(KEY_OPEN, "17").unwrap();
        library.set_setting(KEY_FLOATING, "\"songs\"").unwrap();
        let loaded = UiStore::load(&library, true).state;
        assert_eq!(loaded, UiState::defaults(true));
    }

    #[test]
    fn a_frame_writes_only_what_changed_and_nothing_when_nothing_changed() {
        let mut library = library();
        let mut store = UiStore::load(&library, false);
        assert_eq!(store.save(&mut library).unwrap(), 0);
        assert_eq!(library.setting(KEY_QUICK).unwrap(), None);

        store.state.quick = true;
        assert_eq!(store.save(&mut library).unwrap(), 1);
        assert_eq!(library.setting(KEY_QUICK).unwrap().as_deref(), Some("1"));
        assert_eq!(library.setting(KEY_DECK_ZOOM).unwrap(), None);
        assert_eq!(store.save(&mut library).unwrap(), 0);

        store.state.deck_zoom = 260;
        store.state.visibility.panel = false;
        assert_eq!(store.save(&mut library).unwrap(), 2);
        assert_eq!(store.save(&mut library).unwrap(), 0);

        // Back to the value on disk's previous text is still a change.
        store.state.quick = false;
        assert_eq!(store.save(&mut library).unwrap(), 1);
        assert_eq!(library.setting(KEY_QUICK).unwrap().as_deref(), Some("0"));
    }

    #[test]
    fn preview_is_the_sessions_and_never_a_ui_key() {
        let mut library = library();
        let mut store = UiStore::load(&library, true);
        assert!(store.state.visibility.preview);
        store.state.visibility.preview = false;
        assert_eq!(store.save(&mut library).unwrap(), 0);
        assert_eq!(library.setting("preview_mode").unwrap(), None);
    }

    #[test]
    fn fundos_rows_survive_a_restart_and_an_unreadable_value_falls_back_to_one() {
        let mut library = library();
        let mut store = UiStore::load(&library, false);
        assert_eq!(store.state.visibility.fundos_rows, 1);
        store.state.visibility.fundos_rows = 4;
        store.save(&mut library).expect("save");
        assert_eq!(
            UiStore::load(&library, false).state.visibility.fundos_rows,
            4
        );
        for stored in ["0", "5", "\"two\"", "nope", ""] {
            library.set_setting(KEY_FUNDOS_ROWS, stored).unwrap();
            assert_eq!(
                UiStore::load(&library, false).state.visibility.fundos_rows,
                1,
                "{stored}"
            );
        }
    }

    #[test]
    fn a_missing_key_leaves_the_default_without_a_write() {
        let library = library();
        let store = UiStore::load(&library, false);
        assert_eq!(store.state.deck_zoom, DEFAULT_DECK_ZOOM);
        assert_eq!(store.state.lyric_fade_ms, DEFAULT_LYRIC_FADE_MS);
        assert_eq!(store.state.bg_filter, None);
        assert!(store.state.open.is_none());
    }

    #[test]
    fn recovery_still_restores_the_session_beside_the_ui_keys() {
        use patmos_library::SessionState;
        let mut library = library();
        let event = library.create_event("2026-12-06", "Culto").expect("event");
        let mut store = UiStore::load(&library, false);
        store.state = every_field_set();
        store.save(&mut library).expect("save");
        let state = SessionState {
            event,
            live_item: None,
            position: patmos_core::Position::Row(0),
            clear: patmos_core::Clear::default(),
            preview_mode: true,
            background_override: None,
        };
        library.save_state(&state).expect("save state");
        let again = library.load_state().expect("load state");
        assert_eq!(again, Some(state));
        assert_eq!(
            UiStore::load(&library, true).state.open,
            every_field_set().open
        );
    }
}
