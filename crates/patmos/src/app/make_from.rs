//! "Criar a partir deste": a still picture from a fundo animado. It is painted and written on a
//! thread of its own, then comes into the library as any file does, and "Desfazer" takes it away.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Duration;

use eframe::egui;
use patmos_library::{MediaId, MediaKind};

use super::file_dialog::DialogRequest;
use super::imports::{After, Batch};
use super::library_panel::Pick;
use super::{library_notice, lock_library};

/// The picture being made: the path of its file, or why there is none.
pub(in crate::app) type Making = Receiver<Result<PathBuf, String>>;

/// A media file being copied out by "Exportar…".
pub(in crate::app) type CopyingOut = Receiver<std::io::Result<()>>;

/// The copy is written next to `to` and renamed, so a copy that fails leaves what was there.
fn copy_out(from: &Path, to: &Path) -> std::io::Result<()> {
    let mut part = to.as_os_str().to_owned();
    part.push(".part");
    let part = PathBuf::from(part);
    let copied = std::fs::copy(from, &part).and_then(|_| std::fs::rename(&part, to));
    if copied.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    copied
}

/// The file name the library shows the picture by: the fundo's name, without what a path reads.
fn file_name(name: &str, extension: &str) -> String {
    let kept: String = name
        .chars()
        .map(|c| if r#"/\:*?"<>|"#.contains(c) { ' ' } else { c })
        .filter(|c| !c.is_control())
        .take(80)
        .collect();
    let kept = kept.trim_matches(|c| c == '.' || c == ' ');
    let kept = if kept.is_empty() { "fundo" } else { kept };
    format!("{kept}.{extension}")
}

/// A folder of this run for one kind of made file. What was there the last time goes: the
/// library keeps its own copy.
fn made_dir(kind: &str) -> std::io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("patmos-made-{}-{kind}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn paint(recipe: &patmos_backdrop::Recipe, name: &str) -> Result<PathBuf, String> {
    let pixels = patmos_backdrop::full_still(recipe).map_err(|err| err.to_string())?;
    let dir = made_dir("image").map_err(|err| err.to_string())?;
    let path = dir.join(file_name(name, "png"));
    image::save_buffer(
        &path,
        &pixels,
        patmos_backdrop::WIDTH,
        patmos_backdrop::HEIGHT,
        image::ExtendedColorType::Rgba8,
    )
    .map_err(|err| err.to_string())?;
    Ok(path)
}

impl super::PatmosApp {
    /// "Exportar…" on a picture or a video: asks where.
    pub(in crate::app) fn export_media_file(&mut self, id: MediaId) {
        let Some(media) = self.media.iter().find(|media| media.id == id) else {
            return;
        };
        let extension = media
            .path
            .extension()
            .map(|extension| extension.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        // A name brought in from a file may already end in it.
        let name = media.name.strip_suffix(&format!(".{extension}"));
        let file_name = file_name(name.unwrap_or(&media.name), &extension);
        self.open_file_dialog(DialogRequest::ExportMedia {
            id,
            title: self.tr.t("lib-export-file"),
            file_name,
            extension,
        });
    }

    /// The copy of "Exportar…", on a thread of its own.
    pub(in crate::app) fn copy_media_out(&mut self, id: MediaId, to: PathBuf) {
        let Some(from) = self.media.iter().find(|media| media.id == id) else {
            return;
        };
        let from = from.path.clone();
        let (done, copying) = mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("patmos-export-media".to_owned())
            .spawn(move || {
                let _ = done.send(copy_out(&from, &to));
            });
        match spawned {
            Ok(_) => self.copying_out = Some(copying),
            Err(err) => log::warn!("export a file: {err}"),
        }
    }

    fn poll_copying_out(&mut self, ctx: &egui::Context) {
        let Some(copying) = &self.copying_out else {
            return;
        };
        let copied = match copying.try_recv() {
            Ok(copied) => copied,
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(50));
                return;
            }
            Err(TryRecvError::Disconnected) => Err(std::io::Error::other("the thread stopped")),
        };
        self.copying_out = None;
        match copied {
            Ok(()) => self.notice.info(self.tr.t("lib-exported")),
            Err(err) => {
                log::warn!("export a file: {err}");
                self.notice.problem(self.tr.t("plugins-export-failed"));
            }
        }
    }

    /// "Criar imagem" on the fundo animado `id`. One at a time.
    pub(in crate::app) fn make_image_from_look(&mut self, id: u64) {
        if self.making.is_some() {
            return;
        }
        let (Some(recipe), Some(stored)) = (
            self.backdrop.look_recipe(id),
            self.backdrop.look_stored_name(id),
        ) else {
            return;
        };
        let name = super::settings::display_name(&self.tr, &stored);
        let (done, making) = mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("patmos-make-image".to_owned())
            .spawn(move || {
                let _ = done.send(paint(&recipe, &name));
            });
        match spawned {
            Ok(_) => {
                self.making = Some(making);
                self.image_of = id;
                self.notice.info(self.tr.t("lib-making-image"));
            }
            Err(err) => log::warn!("make image: {err}"),
        }
    }

    /// "Vídeo" on the fundo animado `id`: the export of the editor, into the library. One at a
    /// time, with the sizes chosen for "Exportar".
    pub(in crate::app) fn make_video_from_look(&mut self, id: u64) {
        let Some(stored) = self.backdrop.look_stored_name(id) else {
            return;
        };
        if self.backdrop.exporting() || !self.backdrop.arm_export(Some(id)) {
            return;
        }
        let name = super::settings::display_name(&self.tr, &stored);
        match made_dir("video") {
            Ok(dir) => {
                // The export puts the extension of the chosen format.
                self.backdrop
                    .start_export(Some(dir.join(file_name(&name, "mp4"))), None);
                self.making_video = true;
                self.video_of = id;
                self.notice.info(self.tr.t("lib-making-video"));
            }
            Err(err) => {
                log::warn!("make video: {err}");
                self.notice.problem(self.tr.t("plugins-export-failed"));
            }
        }
    }

    /// Sends the video just encoded into the library.
    pub(in crate::app) fn poll_made_video(&mut self) {
        if !self.making_video || self.backdrop.exporting() {
            return;
        }
        self.making_video = false;
        // Not the offer of a folder: the file is in the library.
        self.backdrop.take_export_offer();
        match self.backdrop.take_export_reveal() {
            Some(path) => {
                let look = self.video_of;
                self.import_files(vec![Batch::files(vec![path])], None, After::Made(look));
            }
            None => {
                let why = match self.backdrop.export_failure() {
                    Some(key) => self.tr.t(key),
                    None => self.tr.t("plugins-export-failed"),
                };
                self.notice.problem(why);
            }
        }
    }

    /// "Slides" on a picture: slides of that one picture, under its name.
    pub(in crate::app) fn make_slides_from(&mut self, picture: MediaId) {
        let Some(media) = self.media.iter().find(|media| media.id == picture) else {
            return;
        };
        if media.kind != MediaKind::Image {
            return;
        }
        let name = media
            .name
            .rsplit_once('.')
            .map_or(&*media.name, |(name, _)| name);
        let name = name.to_owned();
        self.make_deck(&name, &[picture]);
    }

    /// "Letra" on a picture or a video: "Nova música", which keeps the file behind it.
    pub(in crate::app) fn make_lyrics_over(&mut self, file: MediaId) {
        if !self.media.iter().any(|media| media.id == file) {
            return;
        }
        self.open_new_song();
        if let Some(page) = &mut self.new_song {
            page.behind = Some(file);
        }
    }

    /// "Cópia" of the slides at `index` of the library's list.
    pub(in crate::app) fn copy_library_deck(&mut self, index: usize) {
        let Some(deck) = self.library_panel.decks.get(index).cloned() else {
            return;
        };
        let name = self.copy_name(&deck.name, |name| {
            self.library_panel.decks.iter().any(|d| d.name == name)
        });
        self.make_deck(&name, &deck.images);
    }

    /// "name (cópia)", numbered when that is taken too.
    fn copy_name(&self, name: &str, taken: impl Fn(&str) -> bool) -> String {
        let first = self
            .tr
            .t_args("lib-copy-name", &[("name", name.to_owned())]);
        let mut copy = first.clone();
        let mut at = 1;
        while taken(&copy) {
            at += 1;
            copy = format!("{first} {at}");
        }
        copy
    }

    /// "Cópia" of an announcement: its text under a name of its own.
    pub(in crate::app) fn copy_library_announcement(&mut self, id: i64) {
        let copied = {
            let mut library = lock_library(&self.library);
            library.announcements().and_then(|all| {
                let Some(from) = all.iter().find(|other| other.id == id) else {
                    return Ok(None);
                };
                let name = self.copy_name(&from.name, |name| all.iter().any(|a| a.name == name));
                let copy = library.add_announcement(&name)?;
                library.update_announcement(copy, &name, &from.text)?;
                Ok(Some((copy, name)))
            })
        };
        match copied {
            Ok(Some((copy, name))) => {
                self.reload_announcements();
                // The tab of announcements edits the one selected there.
                self.choose_announcement(copy);
                self.show_brought(vec![Pick::Announcement(copy)]);
                self.offer_made_announcement_undo(copy, name);
            }
            Ok(None) => {}
            Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
        }
    }

    fn make_deck(&mut self, name: &str, images: &[MediaId]) {
        let made = lock_library(&self.library).create_deck(name, images);
        match made {
            Ok(deck) => self.finish_made_deck(deck),
            Err(err) => self.notice.problem(library_notice(&self.tr, &err)),
        }
    }

    /// Sends a painted picture into the library.
    pub(in crate::app) fn poll_making(&mut self, ctx: &egui::Context) {
        self.poll_copying_out(ctx);
        let Some(making) = &self.making else {
            return;
        };
        let made = match making.try_recv() {
            Ok(made) => made,
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(50));
                return;
            }
            Err(TryRecvError::Disconnected) => Err("the thread stopped".to_owned()),
        };
        self.making = None;
        match made {
            Ok(path) => {
                let look = self.image_of;
                self.import_files(vec![Batch::files(vec![path])], None, After::Made(look));
            }
            Err(err) => {
                log::warn!("make image: {err}");
                self.notice.problem(self.tr.t("lib-make-image-failed"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{copy_out, file_name};

    #[test]
    fn a_copy_out_is_whole_or_leaves_what_was_there() {
        let dir = tempfile::tempdir().unwrap();
        let (from, to) = (dir.path().join("a.png"), dir.path().join("b.png"));
        std::fs::write(&from, b"new").unwrap();
        std::fs::write(&to, b"old").unwrap();
        assert!(copy_out(&dir.path().join("gone.png"), &to).is_err());
        assert_eq!(std::fs::read(&to).unwrap(), b"old");
        copy_out(&from, &to).unwrap();
        assert_eq!(std::fs::read(&to).unwrap(), b"new");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 2);
    }

    #[test]
    fn the_file_is_named_after_the_fundo() {
        assert_eq!(file_name("Aurora 2", "png"), "Aurora 2.png");
        assert_eq!(file_name("../Céu: noite", "png"), "Céu  noite.png");
        assert_eq!(file_name(" ", "mp4"), "fundo.mp4");
    }
}
