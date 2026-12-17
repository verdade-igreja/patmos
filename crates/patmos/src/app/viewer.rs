//! The media viewer of the new interface: what a video, an image or a deck shows in the centre,
//! and what its intents do.
//!
//! The view (`view::viewer`) takes plain data and returns intents. Everything that reads the
//! application or changes it happens here. A click on a slide, a rename, the time per image and
//! the end of a video go through the shared [`Action`]s.

use eframe::egui;
use patmos_core::Position;
use patmos_library::{ItemId, RunItem};

use super::sidebar::run_item_label;
use super::view::{self, ViewerCard, ViewerContent, ViewerDeck, ViewerIntent, ViewerState};
use super::{Action, Swatch, live_video};

/// Seconds per image offered next to a deck, in milliseconds.
const DECK_PRESETS_MS: [u32; 4] = [5_000, 8_000, 10_000, 15_000];

/// The open media row, copied out of the application so the view can borrow it.
pub(in crate::app) struct ViewerData {
    name: String,
    content: Content,
    output_aspect: f32,
    frame_px: [u32; 2],
    /// The selection is non-empty, so the bar shows its shared mode.
    selection_active: bool,
    /// Shared mode of the selection. Nothing when those files disagree.
    selection_mode: Option<patmos_core::Encaixe>,
}

struct DeckCard {
    swatch: Swatch,
    live: bool,
    previewed: bool,
    selected: bool,
    encaixe: patmos_core::Encaixe,
    pixels: Option<[u32; 2]>,
}

enum Content {
    Video {
        controls: view::VideoState,
        thumb: Swatch,
        encaixe: patmos_core::Encaixe,
        pixels: [u32; 2],
        frame: bool,
    },
    Image {
        picture: Swatch,
        encaixe: patmos_core::Encaixe,
        pixels: [u32; 2],
        live: bool,
        previewed: bool,
    },
    Announcement {
        id: i64,
        text: String,
        air: Option<u64>,
    },
    Deck {
        id: i64,
        cards: Vec<DeckCard>,
        interval_ms: Option<u32>,
        looping: bool,
        presets: Vec<(u32, String)>,
        zoom: u32,
        open: usize,
    },
}

impl ViewerData {
    /// The announcement row the centre shows, with its key while it is on air.
    #[cfg(test)]
    pub(in crate::app) fn announcement(&self) -> Option<(i64, Option<u64>)> {
        match &self.content {
            Content::Announcement { id, air, .. } => Some((*id, *air)),
            _ => None,
        }
    }

    pub(in crate::app) fn cards(&self) -> Vec<ViewerCard<'_>> {
        match &self.content {
            Content::Deck { cards, .. } => cards
                .iter()
                .map(|card| ViewerCard {
                    swatch: as_view(&card.swatch),
                    live: card.live,
                    previewed: card.previewed,
                    selected: card.selected,
                    encaixe: card.encaixe,
                    pixels: card.pixels,
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    pub(in crate::app) fn state<'a>(&'a self, cards: &'a [ViewerCard<'a>]) -> ViewerState<'a> {
        let content = match &self.content {
            Content::Video {
                controls,
                thumb,
                encaixe,
                pixels,
                frame,
            } => ViewerContent::Video {
                controls: *controls,
                thumb: Some(as_view(thumb)),
                encaixe: *encaixe,
                pixels: *pixels,
                frame: *frame,
            },
            Content::Image {
                picture,
                encaixe,
                pixels,
                live,
                previewed,
            } => ViewerContent::Image {
                picture: Some(as_view(picture)),
                encaixe: *encaixe,
                pixels: *pixels,
                live: *live,
                previewed: *previewed,
            },
            Content::Announcement { id, text, air } => ViewerContent::Announcement {
                id: *id,
                text,
                air: *air,
            },
            Content::Deck {
                id,
                interval_ms,
                looping,
                presets,
                zoom,
                open,
                ..
            } => ViewerContent::Deck(ViewerDeck {
                id: *id,
                cards,
                interval_ms: *interval_ms,
                looping: *looping,
                presets,
                zoom: *zoom,
                open: *open,
            }),
        };
        let file_mode = match &self.content {
            Content::Video { encaixe, .. } | Content::Image { encaixe, .. } => Some(*encaixe),
            Content::Deck { cards, open, .. } => cards.get(*open).map(|card| card.encaixe),
            Content::Announcement { .. } => None,
        };
        let encaixe = if self.selection_active {
            self.selection_mode
        } else {
            file_mode
        };
        let on_air = match &self.content {
            Content::Image { live, .. } => *live,
            Content::Video { frame, .. } => *frame,
            Content::Deck { cards, open, .. } => cards.get(*open).is_some_and(|card| card.live),
            Content::Announcement { .. } => false,
        };
        ViewerState {
            name: &self.name,
            content,
            output_aspect: self.output_aspect,
            frame_px: self.frame_px,
            encaixe,
            can_publish: !on_air,
            can_unpublish: on_air,
        }
    }
}

fn as_view(swatch: &Swatch) -> view::RunSwatch<'_> {
    match swatch {
        Swatch::Image(texture) => view::RunSwatch::Image(texture),
        Swatch::Film => view::RunSwatch::Film,
        Swatch::Pending => view::RunSwatch::Pending,
    }
}

impl super::PatmosApp {
    /// What the centre shows for the selected media row. Nothing for a song or no selection.
    pub(in crate::app) fn viewer_data(
        &self,
        controls: Option<view::VideoState>,
        position: Option<Position>,
    ) -> Option<ViewerData> {
        let id = self.selection_item()?;
        let item = self.items.iter().find(|item| item.id() == id)?;
        let (name, _) = run_item_label(self, item);
        let content = match item {
            RunItem::Video(video) => {
                let (encaixe, pixels) = self.encaixe_of_media(video.media);
                Content::Video {
                    frame: controls
                        .and_then(|state| state.target)
                        .is_some_and(|target| target.live && target.ready),
                    controls: controls?,
                    thumb: self.swatch_for(video.media),
                    encaixe,
                    pixels,
                }
            }
            RunItem::Image(image) => {
                let (encaixe, pixels) = self.encaixe_of_media(image.media);
                Content::Image {
                    picture: self
                        .texture(crate::background::media_background_key(image.media))
                        .map(|texture| Swatch::Image(texture.clone()))
                        .unwrap_or_else(|| self.swatch_for(image.media)),
                    encaixe,
                    pixels,
                    live: self.selection_is_live(),
                    previewed: self.preview_mode
                        && self
                            .preview
                            .as_ref()
                            .is_some_and(|slide| slide.row == Some(0)),
                }
            }
            RunItem::Deck(deck) => {
                let on_air = self.selection_is_live();
                let live_row = if on_air {
                    match position {
                        Some(Position::Row(row)) => Some(row),
                        _ => None,
                    }
                } else {
                    None
                };
                let preview = self.preview.as_ref().and_then(|slide| slide.row);
                let chosen = super::song_centre::chosen_row(self.preview_mode, live_row, preview);
                let cards: Vec<_> = deck
                    .images
                    .iter()
                    .enumerate()
                    .map(|(index, media)| {
                        let (encaixe, pixels) = self.encaixe_of_media(*media);
                        DeckCard {
                            swatch: self.swatch_for(*media),
                            live: live_row == Some(index),
                            previewed: chosen == Some(index),
                            selected: self.media_pick.ids.contains(media),
                            encaixe,
                            pixels: (pixels[0] > 0 && pixels[1] > 0).then_some(pixels),
                        }
                    })
                    .collect();
                let presets = DECK_PRESETS_MS
                    .iter()
                    .map(|ms| (*ms, super::auto_mode::format_slide_duration(&self.tr, *ms)))
                    .collect();
                let open = cards
                    .iter()
                    .position(|card| card.previewed)
                    .or_else(|| cards.iter().position(|card| card.live))
                    .unwrap_or(0);
                Content::Deck {
                    id: deck.id.0,
                    cards,
                    interval_ms: deck.interval_ms,
                    looping: deck.looping,
                    presets,
                    zoom: self.ui.state.deck_zoom,
                    open,
                }
            }
            RunItem::Announcement(row) => {
                let air = self
                    .on_air_keys()
                    .into_iter()
                    .find(|(id, _)| *id == row.announcement)
                    .map(|(_, key)| key);
                let text = self
                    .announce
                    .text_of(row.announcement)
                    .filter(|text| !text.is_empty())
                    .unwrap_or(name.as_str())
                    .to_owned();
                Content::Announcement {
                    id: row.id.0,
                    text,
                    air,
                }
            }
            RunItem::Song(_) | RunItem::Section(_) => return None,
        };
        Some(ViewerData {
            name,
            content,
            output_aspect: self.output_aspect(),
            frame_px: self.output_frame_px(),
            selection_active: !self.media_pick.ids.is_empty(),
            selection_mode: super::backgrounds_panel::shared_encaixe(self),
        })
    }

    /// Applies what the viewer asked for. Video controls call the same paths as the old bar;
    /// deck edits go through [`Action`].
    pub(in crate::app) fn apply_viewer_intents(
        &mut self,
        intents: Vec<ViewerIntent>,
        controls: Option<&live_video::VideoControls>,
        actions: &mut Vec<Action>,
        ctx: &egui::Context,
    ) -> bool {
        let mut seeking = false;
        for intent in intents {
            match intent {
                ViewerIntent::Video(video) => {
                    seeking |= self.apply_video_intent(video, controls, actions);
                }
                ViewerIntent::Zoom(zoom) => self.ui.state.deck_zoom = zoom,
                ViewerIntent::RenameDeck(id) => actions.push(Action::RenameDeck(ItemId(id))),
                ViewerIntent::Rename => self.begin_viewer_rename(),
                ViewerIntent::SetInterval { id, interval_ms } => {
                    actions.push(Action::SetDeckInterval {
                        item: ItemId(id),
                        interval_ms,
                    });
                }
                ViewerIntent::PromptInterval(id) => {
                    actions.push(Action::PromptDeckInterval(ItemId(id)));
                }
                ViewerIntent::ToggleLoop(id) => actions.push(Action::ToggleDeckLoop(ItemId(id))),
                ViewerIntent::Slide { index, double } => {
                    if matches!(self.centre_open(), view::OpenItem::Deck) {
                        let gesture = if double {
                            view::Gesture::DoubleClick
                        } else {
                            view::Gesture::Click
                        };
                        let live = self.deck_live_index() == Some(index);
                        if let Some(act) = view::on_air(gesture, !self.preview_mode, live) {
                            let go_live = matches!(act, view::Act::GoLive);
                            // Select and on air both leave one file chosen. A Ctrl/Cmd set
                            // does not stay blue beside the card this click named. While a
                            // recording is open, a click that would go on air changes neither.
                            if super::recording::pointer_allowed(
                                self.recording.is_some(),
                                self.preview_mode,
                                go_live,
                            ) {
                                self.pick_deck_slide(index, patmos_core::Gesture::Click(index));
                                actions.push(Action::Row {
                                    index,
                                    double: go_live,
                                });
                            }
                        }
                    } else {
                        if !double {
                            self.pick_deck_slide(index, patmos_core::Gesture::Click(index));
                        }
                        actions.push(Action::Row { index, double });
                    }
                }
                ViewerIntent::AddImages { id } => {
                    self.add_deck_images(ItemId(id));
                    // macOS and Linux return the choice inside `open_file_dialog`.
                    self.flush_pending_deck_append(ctx);
                }
                ViewerIntent::Remove { id, index } => {
                    actions.push(Action::RemoveDeckImage {
                        item: ItemId(id),
                        index,
                    });
                }
                ViewerIntent::Reorder { id, from, to } => {
                    actions.push(Action::ReorderDeck {
                        item: ItemId(id),
                        from,
                        to,
                    });
                }
                ViewerIntent::PublishAnnouncement(id) => {
                    if let Some(announcement) = self.announcement_of_item(ItemId(id)) {
                        self.publish_announcement(announcement, ctx);
                    }
                }
                ViewerIntent::StopAnnouncement(key) => self.stop_announcement(key, ctx),
                ViewerIntent::ClearLive => {
                    if self.selection_is_live() {
                        self.end_live(ctx);
                    }
                }
                ViewerIntent::Publish => self.publish_open(actions),
                ViewerIntent::SetEncaixe(mode) => self.write_encaixe(mode, ctx),
                ViewerIntent::Pick { index, gesture } => self.pick_deck_slide(index, gesture),
                ViewerIntent::DropOnDeck { id, paths } => {
                    self.append_dropped_to_deck(ItemId(id), &paths, ctx);
                }
            }
        }
        seeking
    }

    fn publish_open(&self, actions: &mut Vec<Action>) {
        let Some(item) = self
            .selection_item()
            .and_then(|id| self.items.iter().find(|item| item.id() == id))
        else {
            return;
        };
        match item {
            RunItem::Video(video) => actions.push(Action::SendVideoLive(video.id)),
            RunItem::Image(_) => actions.push(Action::Row {
                index: 0,
                double: true,
            }),
            RunItem::Deck(deck) => {
                let index = deck_open_index(self, deck);
                actions.push(Action::Row {
                    index,
                    double: true,
                });
            }
            _ => {}
        }
    }

    pub(in crate::app) fn write_encaixe(
        &mut self,
        mode: patmos_core::Encaixe,
        ctx: &egui::Context,
    ) {
        let ids = if self.media_pick.ids.is_empty() {
            self.open_media_id().into_iter().collect::<Vec<_>>()
        } else {
            self.media_pick.ids.clone()
        };
        if ids.is_empty() {
            return;
        }
        {
            let mut library = super::lock_library(&self.library);
            for id in ids {
                let _ = library.set_encaixe(id, mode.as_str());
            }
        }
        let _ = self.refresh_media();
        ctx.request_repaint_of(self.output_id);
    }

    fn open_media_id(&self) -> Option<patmos_library::MediaId> {
        let item = self
            .selection_item()
            .and_then(|id| self.items.iter().find(|item| item.id() == id))?;
        match item {
            RunItem::Image(image) => Some(image.media),
            RunItem::Video(video) => Some(video.media),
            RunItem::Deck(deck) => deck.images.get(deck_open_index(self, deck)).copied(),
            _ => None,
        }
    }

    /// Enter on the deck grid. Nothing selected picks the card after the live one, or the
    /// first, and does not go on air. A selected card goes through [`view::on_air`].
    pub(in crate::app) fn enter_on_deck(&mut self, ctx: &egui::Context) {
        if self.recording.is_some() {
            return;
        }
        if !matches!(self.centre_open(), view::OpenItem::Deck) {
            return;
        }
        let Some(deck) = self.selected_deck() else {
            return;
        };
        let count = deck.images.len();
        if count == 0 {
            return;
        }
        let live = self.deck_live_index();
        let preview = self.preview.as_ref().and_then(|slide| slide.row);
        match super::song_centre::chosen_row(self.preview_mode, live, preview) {
            None => {
                if let Some(index) = view::after_live(live, count) {
                    self.pick_deck_slide(index, patmos_core::Gesture::Click(index));
                    self.preview_row(index);
                }
            }
            Some(index) => {
                if let Some(act) = view::on_air(
                    view::Gesture::Enter,
                    !self.preview_mode,
                    live == Some(index),
                ) {
                    self.pick_deck_slide(index, patmos_core::Gesture::Click(index));
                    match act {
                        view::Act::GoLive => self.activate_row(index, true, ctx),
                        view::Act::Select => self.preview_row(index),
                    }
                }
            }
        }
    }

    /// The live deck row, when this deck is on air.
    fn deck_live_index(&self) -> Option<usize> {
        if !self.selection_is_live() {
            return None;
        }
        super::with_shared(&self.shared, |shared| {
            let super::live::Live::Deck(playback) = shared.live.as_ref()? else {
                return None;
            };
            match playback.position() {
                Position::Row(index) => Some(index),
                _ => None,
            }
        })
    }

    fn pick_deck_slide(&mut self, index: usize, gesture: patmos_core::Gesture<usize>) {
        let Some(item_id) = self.selection_item() else {
            return;
        };
        let Some(RunItem::Deck(deck)) = self.items.iter().find(|item| item.id() == item_id) else {
            return;
        };
        let list = deck.images.clone();
        let Some(id) = list.get(index).copied() else {
            return;
        };
        let gesture = match gesture {
            patmos_core::Gesture::Click(_) => patmos_core::Gesture::Click(id),
            patmos_core::Gesture::Toggle(_) => patmos_core::Gesture::Toggle(id),
            patmos_core::Gesture::Range(_) => patmos_core::Gesture::Range(id),
            patmos_core::Gesture::Right(_) => patmos_core::Gesture::Right(id),
            patmos_core::Gesture::All => patmos_core::Gesture::All,
        };
        self.choose_media(&list, gesture, super::MediaList::Deck(item_id.0));
    }

    /// Returns true while the seek bar is being dragged.
    fn apply_video_intent(
        &mut self,
        intent: view::VideoIntent,
        controls: Option<&live_video::VideoControls>,
        actions: &mut Vec<Action>,
    ) -> bool {
        match intent {
            view::VideoIntent::GoLive(id) => actions.push(Action::SendVideoLive(id)),
            view::VideoIntent::PlayPause => {
                actions.push(Action::Video(super::live::VideoCommand::PlayPause));
            }
            view::VideoIntent::Restart => {
                actions.push(Action::Video(super::live::VideoCommand::Restart));
            }
            view::VideoIntent::Seek(fraction) => {
                if let Some(controls) = controls.filter(|controls| controls.duration_ms > 0) {
                    let ms =
                        (fraction.clamp(0.0, 1.0) * controls.duration_ms as f32).round() as u64;
                    let ms = ms.min(controls.duration_ms);
                    self.video_seek = Some((controls.item, ms));
                    actions.push(Action::Video(super::live::VideoCommand::SeekTo(ms)));
                    return true;
                }
            }
            view::VideoIntent::Volume { item, fraction } => {
                let percent = (fraction.clamp(0.0, 1.0) * 100.0).round() as u8;
                self.set_item_video_volume(item, percent);
            }
            view::VideoIntent::End { item, end } => {
                actions.push(Action::SetVideoEnd { item, end });
            }
        }
        false
    }
}

/// A slider is held. A video volume that changed is written once it is let go.
pub(in crate::app) fn pointer_is_down(ctx: &egui::Context) -> bool {
    ctx.input(|input| input.pointer.any_down())
}

fn deck_open_index(app: &super::PatmosApp, deck: &patmos_library::DeckItem) -> usize {
    let len = deck.images.len();
    if app.preview_mode
        && let Some(row) = app.preview.as_ref().and_then(|slide| slide.row)
        && row < len
    {
        return row;
    }
    let live_row = super::with_shared(&app.shared, |shared| match &shared.live {
        Some(super::live::Live::Deck(playing)) => match playing.position() {
            Position::Row(row) => Some(row),
            _ => None,
        },
        _ => None,
    });
    if app.selection_is_live() && live_row.is_some_and(|row| row < len) {
        return live_row.unwrap_or(0);
    }
    0
}
