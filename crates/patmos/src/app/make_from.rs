//! "Criar a partir deste": a still picture from a fundo animado. It is painted and written on a
//! thread of its own, then comes into the library as any file does, and "Desfazer" takes it away.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Duration;

use eframe::egui;

use super::imports::{After, Batch};

/// The picture being made: the path of its file, or why there is none.
pub(in crate::app) type Making = Receiver<Result<PathBuf, String>>;

/// The file name the library shows the picture by: the fundo's name, without what a path reads.
fn file_name(name: &str) -> String {
    let kept: String = name
        .chars()
        .map(|c| if r#"/\:*?"<>|"#.contains(c) { ' ' } else { c })
        .filter(|c| !c.is_control())
        .take(80)
        .collect();
    let kept = kept.trim_matches(|c| c == '.' || c == ' ');
    format!("{}.png", if kept.is_empty() { "fundo" } else { kept })
}

fn paint(recipe: &patmos_backdrop::Recipe, name: &str) -> Result<PathBuf, String> {
    let pixels = patmos_backdrop::full_still(recipe).map_err(|err| err.to_string())?;
    let dir = std::env::temp_dir().join(format!("patmos-made-{}", std::process::id()));
    // The library keeps its own copy, so the one of the last time goes.
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|err| err.to_string())?;
    let path = dir.join(file_name(name));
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
                self.notice.info(self.tr.t("lib-making-image"));
            }
            Err(err) => log::warn!("make image: {err}"),
        }
    }

    /// Sends a painted picture into the library.
    pub(in crate::app) fn poll_making(&mut self, ctx: &egui::Context) {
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
            Ok(path) => self.import_files(vec![Batch::files(vec![path])], None, After::Made),
            Err(err) => {
                log::warn!("make image: {err}");
                self.notice.problem(self.tr.t("lib-make-image-failed"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::file_name;

    #[test]
    fn the_file_is_named_after_the_fundo() {
        assert_eq!(file_name("Aurora 2"), "Aurora 2.png");
        assert_eq!(file_name("../Céu: noite"), "Céu  noite.png");
        assert_eq!(file_name(" "), "fundo.png");
    }
}
