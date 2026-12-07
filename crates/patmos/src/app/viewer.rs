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
}

enum Content {
    Video {
        controls: view::VideoState,
        thumb: Swatch,
        frame: bool,
    },
    Image {
        picture: Swatch,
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
        cards: Vec<(Swatch, bool, bool)>,
        interval_ms: Option<u32>,
        looping: bool,
        presets: Vec<(u32, String)>,
        zoom: u32,
    },
}

impl ViewerData {
    pub(in crate::app) fn cards(&self) -> Vec<ViewerCard<'_>> {
        match &self.content {
            Content::Deck { cards, .. } => cards
                .iter()
                .map(|(swatch, live, previewed)| ViewerCard {
                    swatch: as_view(swatch),
                    live: *live,
                    previewed: *previewed,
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
                frame,
            } => ViewerContent::Video {
                controls: *controls,
                thumb: Some(as_view(thumb)),
                frame: *frame,
            },
            Content::Image {
                picture,
                live,
                previewed,
            } => ViewerContent::Image {
                picture: Some(as_view(picture)),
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
                ..
            } => ViewerContent::Deck(ViewerDeck {
                id: *id,
                cards,
                interval_ms: *interval_ms,
                looping: *looping,
                presets,
                zoom: *zoom,
            }),
        };
        ViewerState {
            name: &self.name,
            content,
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
            RunItem::Video(video) => Content::Video {
                frame: controls
                    .and_then(|state| state.target)
                    .is_some_and(|target| target.live && target.ready),
                controls: controls?,
                thumb: self.swatch_for(video.media),
            },
            RunItem::Image(image) => Content::Image {
                picture: self
                    .texture(crate::background::media_background_key(image.media))
                    .map(|texture| Swatch::Image(texture.clone()))
                    .unwrap_or_else(|| self.swatch_for(image.media)),
                live: self.selection_is_live(),
                previewed: self.preview_mode
                    && self
                        .preview
                        .as_ref()
                        .is_some_and(|slide| slide.row == Some(0)),
            },
            RunItem::Deck(deck) => {
                let live = self.selection_is_live();
                let cards = deck
                    .images
                    .iter()
                    .enumerate()
                    .map(|(index, media)| {
                        let on_air =
                            live && matches!(position, Some(Position::Row(row)) if row == index);
                        let previewed = self.preview_mode
                            && self
                                .preview
                                .as_ref()
                                .is_some_and(|slide| slide.row == Some(index));
                        (self.swatch_for(*media), on_air, previewed)
                    })
                    .collect();
                let presets = DECK_PRESETS_MS
                    .iter()
                    .map(|ms| (*ms, super::auto_mode::format_slide_duration(&self.tr, *ms)))
                    .collect();
                Content::Deck {
                    id: deck.id.0,
                    cards,
                    interval_ms: deck.interval_ms,
                    looping: deck.looping,
                    presets,
                    zoom: self.ui.state.deck_zoom,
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
        Some(ViewerData { name, content })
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
                    actions.push(Action::Row { index, double });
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
                ViewerIntent::DropOnDeck { id, paths } => {
                    self.append_dropped_to_deck(ItemId(id), &paths, ctx);
                }
            }
        }
        seeking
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
