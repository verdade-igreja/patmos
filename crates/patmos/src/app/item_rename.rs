//! Rename of a roteiro item: the name the row already shows.
//!
//! A song writes its library title. A video or image writes the media row's display name.
//! An announcement writes its library name and keeps the text. A deck keeps its own prompt.
//! The prompt is not saved.

use eframe::egui;
use patmos_core::SongError;
use patmos_library::{LibraryError, MediaId, PlaylistId, RunItem, SongId, VersionId};

use super::sidebar::run_item_label;
use super::undo::UndoStep;
use super::view::window_metrics;
use super::{ItemId, PatmosApp, library_notice, lock_library};

/// Why the typed name was refused. The prompt stays open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum NameFault {
    Empty,
    Duplicate,
}

/// The open rename prompt. One at a time, separate from a deck's prompt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::app) enum NamePrompt {
    Song {
        id: SongId,
        name: String,
        fault: Option<NameFault>,
    },
    Media {
        id: MediaId,
        name: String,
        fault: Option<NameFault>,
    },
    Announcement {
        id: i64,
        name: String,
        fault: Option<NameFault>,
    },
    /// A media collection.
    Collection {
        id: PlaylistId,
        name: String,
        fault: Option<NameFault>,
    },
    /// "+ Nova" on a file's page: a collection that starts with that file.
    NewCollection {
        file: MediaId,
        name: String,
        fault: Option<NameFault>,
    },
    /// A saved fundo animado.
    Look {
        id: u64,
        name: String,
        fault: Option<NameFault>,
    },
    /// A version of the song page.
    Version {
        id: VersionId,
        name: String,
        fault: Option<NameFault>,
    },
}

impl NamePrompt {
    fn name(&self) -> &str {
        match self {
            Self::Song { name, .. }
            | Self::Media { name, .. }
            | Self::Announcement { name, .. }
            | Self::Collection { name, .. }
            | Self::NewCollection { name, .. }
            | Self::Look { name, .. }
            | Self::Version { name, .. } => name,
        }
    }

    fn name_mut(&mut self) -> &mut String {
        match self {
            Self::Song { name, .. }
            | Self::Media { name, .. }
            | Self::Announcement { name, .. }
            | Self::Collection { name, .. }
            | Self::NewCollection { name, .. }
            | Self::Look { name, .. }
            | Self::Version { name, .. } => name,
        }
    }

    fn fault(&self) -> Option<NameFault> {
        match self {
            Self::Song { fault, .. }
            | Self::Media { fault, .. }
            | Self::Announcement { fault, .. }
            | Self::Collection { fault, .. }
            | Self::NewCollection { fault, .. }
            | Self::Look { fault, .. }
            | Self::Version { fault, .. } => *fault,
        }
    }

    fn set_fault(&mut self, fault: Option<NameFault>) {
        match self {
            Self::Song { fault: slot, .. }
            | Self::Media { fault: slot, .. }
            | Self::Announcement { fault: slot, .. }
            | Self::Collection { fault: slot, .. }
            | Self::NewCollection { fault: slot, .. }
            | Self::Look { fault: slot, .. }
            | Self::Version { fault: slot, .. } => *slot = fault,
        }
    }
}

/// What the operator answered. The modal calls [`PatmosApp::apply_name_prompt`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum NameChoice {
    Confirm,
    Cancel,
}

impl PatmosApp {
    /// Opens the prompt for this run-order row. A missing row, a section or a deck does nothing.
    pub(in crate::app) fn begin_item_rename(&mut self, id: ItemId) {
        let Some(item) = self.items.iter().find(|item| item.id() == id).cloned() else {
            return;
        };
        let (name, _) = run_item_label(self, &item);
        let prompt = match item {
            RunItem::Song(song) => NamePrompt::Song {
                id: song.song,
                name,
                fault: None,
            },
            RunItem::Video(video) => NamePrompt::Media {
                id: video.media,
                name,
                fault: None,
            },
            RunItem::Image(image) => NamePrompt::Media {
                id: image.media,
                name,
                fault: None,
            },
            RunItem::Announcement(row) => NamePrompt::Announcement {
                id: row.announcement,
                name,
                fault: None,
            },
            RunItem::Deck(_) | RunItem::Section(_) => return,
        };
        self.name_prompt = Some(prompt);
    }

    /// The version the song page shows.
    pub(in crate::app) fn begin_version_rename(&mut self) {
        if let Some((_, id, name)) = self.song_page_version() {
            self.name_prompt = Some(NamePrompt::Version {
                id,
                name,
                fault: None,
            });
        }
    }

    /// The song open in the centre. Nothing when no song is selected.
    pub(in crate::app) fn begin_song_rename(&mut self) {
        let Some(id) = self.selected_song_id() else {
            return;
        };
        let name = self
            .shown
            .as_ref()
            .map(|shown| shown.song.title.clone())
            .unwrap_or_else(|| {
                self.summaries
                    .iter()
                    .find(|summary| summary.id == id)
                    .map(|summary| summary.title.clone())
                    .unwrap_or_default()
            });
        self.name_prompt = Some(NamePrompt::Song {
            id,
            name,
            fault: None,
        });
    }

    pub(in crate::app) fn name_prompt_modal(&mut self, ctx: &egui::Context) {
        let Some(prompt) = self.name_prompt.clone() else {
            return;
        };
        let mut name = prompt.name().to_owned();
        let before = name.clone();
        let empty = self.tr.t("run-rename-empty");
        let version = matches!(prompt, NamePrompt::Version { .. });
        let new_list = matches!(prompt, NamePrompt::NewCollection { .. });
        let duplicate = if new_list || matches!(prompt, NamePrompt::Collection { .. }) {
            self.tr.t("lib-collection-taken")
        } else if version {
            self.tr.t("song-editor-version-taken")
        } else {
            self.tr.t("run-rename-duplicate")
        };
        let error = match prompt.fault() {
            Some(NameFault::Empty) => Some(empty.as_str()),
            Some(NameFault::Duplicate) => Some(duplicate.as_str()),
            None => None,
        };
        let title = if new_list {
            self.tr.t("edit-file-new-collection-title")
        } else if version {
            self.tr.t("song-page-rename-title")
        } else {
            self.tr.t("run-rename-title")
        };
        let label = self.tr.t(if new_list {
            "lib-collection-name"
        } else {
            "run-rename"
        });
        let save = self.tr.t("save");
        let cancel = self.tr.t("cancel");
        let metrics = window_metrics(ctx.content_rect().size(), self.ui.state.size);
        let answer = patmos_kit::prompt(
            ctx,
            metrics,
            "item-rename",
            &mut name,
            patmos_kit::Prompt {
                title: &title,
                label: &label,
                hint: "",
                confirm_label: &save,
                cancel_label: &cancel,
                error,
            },
        );
        if let Some(stored) = self.name_prompt.as_mut() {
            *stored.name_mut() = name.clone();
            if name != before {
                stored.set_fault(None);
            }
        }
        match answer.intent {
            Some(patmos_kit::ConfirmIntent::Confirm) => {
                self.apply_name_prompt(NameChoice::Confirm, ctx);
            }
            Some(patmos_kit::ConfirmIntent::Cancel) => {
                self.apply_name_prompt(NameChoice::Cancel, ctx);
            }
            None => {}
        }
    }

    /// Writes a confirmed name, or closes on cancel. An empty name or a duplicate announcement
    /// leaves the prompt open.
    pub(in crate::app) fn apply_name_prompt(&mut self, choice: NameChoice, ctx: &egui::Context) {
        if choice == NameChoice::Cancel {
            self.name_prompt = None;
            return;
        }
        let Some(prompt) = self.name_prompt.clone() else {
            return;
        };
        let name = prompt.name().trim().to_owned();
        if name.is_empty() {
            self.mark_name(NameFault::Empty);
            return;
        }
        match prompt {
            NamePrompt::Song { id, .. } => self.write_song_title(id, &name, ctx),
            NamePrompt::Media { id, .. } => self.write_media_name(id, &name),
            NamePrompt::Announcement { id, .. } => self.write_announcement_name(id, &name),
            NamePrompt::Collection { id, .. } => self.write_collection_name(id, &name),
            NamePrompt::NewCollection { file, .. } => self.write_new_collection(file, &name),
            NamePrompt::Look { id, .. } => self.write_look_name(id, &name),
            NamePrompt::Version { id, .. } => self.write_version_name(id, &name, ctx),
        }
    }

    fn write_look_name(&mut self, id: u64, name: &str) {
        let taken = self.backdrop.all_tiles().iter().any(|tile| {
            tile.id != id && super::settings::display_name(&self.tr, &tile.stored_name) == name
        });
        if taken {
            self.mark_name(NameFault::Duplicate);
            return;
        }
        self.backdrop.rename(id, name);
        self.store_backdrop();
        self.name_prompt = None;
    }

    fn mark_name(&mut self, fault: NameFault) {
        if let Some(prompt) = self.name_prompt.as_mut() {
            prompt.set_fault(Some(fault));
        }
    }

    fn finish_rename(&mut self, err: LibraryError) {
        match &err {
            LibraryError::EmptyName | LibraryError::Invalid(SongError::EmptyTitle) => {
                self.mark_name(NameFault::Empty);
            }
            LibraryError::Duplicate(_) => self.mark_name(NameFault::Duplicate),
            _ => {
                self.notice.problem(library_notice(&self.tr, &err));
                self.name_prompt = None;
            }
        }
    }

    fn write_song_title(&mut self, id: SongId, name: &str, ctx: &egui::Context) {
        let loaded = lock_library(&self.library).get_song(id);
        let mut song = match loaded {
            Ok(song) => song,
            Err(err) => {
                self.finish_rename(err);
                return;
            }
        };
        song.title = name.to_owned();
        let unsynced = self.unsynced_of(id);
        let written = lock_library(&self.library).update_song(id, &song, unsynced);
        match written {
            Ok(()) => {
                self.name_prompt = None;
                self.reload_after_library_write(ctx, id);
            }
            Err(err) => self.finish_rename(err),
        }
    }

    fn write_version_name(&mut self, id: VersionId, name: &str, ctx: &egui::Context) {
        let written = lock_library(&self.library).rename_version(id, name);
        match written {
            Ok(()) => {
                self.name_prompt = None;
                self.library_panel.cache = None;
                self.refresh_song_page_versions();
                let song = lock_library(&self.library).song_of_version(id);
                if let Ok(song) = song {
                    self.reload_after_library_write(ctx, song);
                }
            }
            Err(err) => self.finish_rename(err),
        }
    }

    fn write_media_name(&mut self, id: MediaId, name: &str) {
        let written = lock_library(&self.library).rename_media(id, name);
        match written {
            Ok(()) => {
                self.name_prompt = None;
                if let Err(err) = self.refresh_media() {
                    self.notice.problem(library_notice(&self.tr, &err));
                }
            }
            Err(err) => self.finish_rename(err),
        }
    }

    fn write_collection_name(&mut self, id: PlaylistId, name: &str) {
        let written = lock_library(&self.library).rename_playlist(id, name);
        match written {
            Ok(()) => {
                self.name_prompt = None;
                self.refresh_library_lists();
            }
            Err(err) => self.finish_rename(err),
        }
    }

    fn write_new_collection(&mut self, file: MediaId, name: &str) {
        let written = {
            let mut library = lock_library(&self.library);
            library
                .add_playlist(name)
                .and_then(|list| library.add_to_playlist(list, file).map(|()| list))
        };
        match written {
            Ok(list) => {
                self.name_prompt = None;
                self.refresh_library_lists();
                self.push_undo(UndoStep::Listed(file, list));
            }
            Err(err) => self.finish_rename(err),
        }
    }

    /// "Renomear" on a tile of Mídia or Fundos.
    pub(in crate::app) fn begin_media_rename(&mut self, id: MediaId) {
        let Some(media) = self.media.iter().find(|media| media.id == id) else {
            return;
        };
        self.name_prompt = Some(NamePrompt::Media {
            id,
            name: media.name.clone(),
            fault: None,
        });
    }

    fn write_announcement_name(&mut self, id: i64, name: &str) {
        let current = lock_library(&self.library).announcement(id);
        let current = match current {
            Ok(row) => row,
            Err(err) => {
                self.finish_rename(err);
                return;
            }
        };
        let written = lock_library(&self.library).update_announcement(id, name, &current.text);
        match written {
            Ok(()) => {
                self.name_prompt = None;
                self.reload_announcements();
            }
            Err(err) => self.finish_rename(err),
        }
    }
}
