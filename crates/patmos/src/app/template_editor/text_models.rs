//! The text models sheet of the new interface: what its view is given and what its intents do.
//!
//! The sheet works on the same [`TemplateEditor`] state as the old modal (the draft, the stored
//! text it is compared with, the rules of saving and leaving), kept in `PatmosApp::text_models`.
//! "Padrão" is shown but cannot change or be deleted. A save writes the library and calls
//! `reload_templates`, so the live output follows at once (K31).

use eframe::egui;
use patmos_core::{Rgba, Template};
use patmos_library::TemplateId;

use super::{
    Field, Selection, TemplateEditor, TemplateLeave, library_notice, name_message, template_problem,
};
use crate::app::view::{
    ModelConfirm, ModelEdit, ModelEntry, ModelField, ModelIntent, ModelMedia, ModelState, Sheet,
};

/// Everything the sheet shows, owned so the view can borrow it for one frame.
pub(in crate::app) struct TextModelsData {
    models: Vec<ModelEntry>,
    media: Vec<ModelMedia>,
    chosen: Option<i64>,
    new_name: Option<String>,
    draft: Template,
    outline: (f32, Rgba),
    shadow: ([f32; 2], f32, Rgba),
    locked: bool,
    can_save: bool,
    can_delete: bool,
    problem: Option<(ModelField, String)>,
    long_sample: bool,
    picture: Option<egui::TextureHandle>,
    picture_encaixe: patmos_core::Encaixe,
    picture_pixels: [u32; 2],
    output_size: Option<[u32; 2]>,
    confirm: Option<ModelConfirm>,
    focus_name: bool,
}

impl TextModelsData {
    pub(in crate::app) fn state(&self) -> ModelState<'_> {
        ModelState {
            models: &self.models,
            chosen: self.chosen,
            new_name: self.new_name.as_deref(),
            draft: &self.draft,
            outline: self.outline,
            shadow: self.shadow,
            locked: self.locked,
            can_save: self.can_save,
            can_delete: self.can_delete,
            problem: self.problem.clone(),
            media: &self.media,
            long_sample: self.long_sample,
            picture: self.picture.as_ref(),
            picture_encaixe: self.picture_encaixe,
            picture_pixels: self.picture_pixels,
            output_size: self.output_size,
            confirm: self.confirm.clone(),
            focus_name: self.focus_name,
        }
    }
}

fn model_field(field: Field) -> ModelField {
    match field {
        Field::Name => ModelField::Name,
        Field::Font => ModelField::Font,
        Field::Bold => ModelField::Bold,
        Field::Uppercase => ModelField::Uppercase,
        Field::Size => ModelField::Size,
        Field::Wrap => ModelField::Wrap,
        Field::Color => ModelField::Color,
        Field::Emphasis => ModelField::Emphasis,
        Field::Outline => ModelField::Outline,
        Field::Shadow => ModelField::Shadow,
        Field::Position => ModelField::Position,
        Field::Align => ModelField::Align,
        Field::Margins => ModelField::Margins,
        Field::LineHeight => ModelField::LineHeight,
        Field::MaxLines => ModelField::MaxLines,
        Field::Background => ModelField::Background,
        Field::Dim => ModelField::Dim,
    }
}

/// Applies one change of the view to the draft. "Padrão" ignores every change.
fn apply_edit(editor: &mut TemplateEditor, edit: ModelEdit) {
    if editor.selected_builtin() {
        return;
    }
    match edit {
        ModelEdit::Name(name) => editor.draft.name = name,
        ModelEdit::Font(font) => editor.draft.font = font,
        ModelEdit::Bold(on) => editor.draft.bold = on,
        ModelEdit::Uppercase(on) => editor.draft.uppercase = on,
        ModelEdit::Size(size) => editor.draft.size = size,
        ModelEdit::Wrap(chars) => editor.draft.wrap_chars = chars,
        ModelEdit::Lines(lines) => editor.draft.max_lines = lines,
        ModelEdit::LineHeight(height) => editor.draft.line_height = height,
        ModelEdit::Color(color) => editor.draft.color = color,
        ModelEdit::Emphasis(color) => editor.draft.emphasis_color = color,
        ModelEdit::Outline(on) => {
            editor.draft.outline = on.then_some((editor.outline_width, editor.outline_color));
        }
        ModelEdit::OutlineWidth(width) => {
            editor.outline_width = width;
            if editor.draft.outline.is_some() {
                editor.draft.outline = Some((width, editor.outline_color));
            }
        }
        ModelEdit::OutlineColor(color) => {
            editor.outline_color = color;
            if editor.draft.outline.is_some() {
                editor.draft.outline = Some((editor.outline_width, color));
            }
        }
        ModelEdit::Shadow(on) => {
            editor.draft.shadow = on.then_some((
                editor.shadow_offset,
                editor.shadow_blur,
                editor.shadow_color,
            ));
        }
        ModelEdit::ShadowX(x) => {
            editor.shadow_offset[0] = x;
            sync_shadow(editor);
        }
        ModelEdit::ShadowY(y) => {
            editor.shadow_offset[1] = y;
            sync_shadow(editor);
        }
        ModelEdit::ShadowBlur(blur) => {
            editor.shadow_blur = blur;
            sync_shadow(editor);
        }
        ModelEdit::ShadowColor(color) => {
            editor.shadow_color = color;
            sync_shadow(editor);
        }
        ModelEdit::Position(position) => editor.draft.position = position,
        ModelEdit::Align(align) => editor.draft.align = align,
        ModelEdit::Margin(index, value) => {
            if let Some(margin) = editor.draft.margins.get_mut(index) {
                *margin = value;
            }
        }
        ModelEdit::Background(media) => {
            editor.draft.background = media.map(patmos_core::MediaKey);
        }
        ModelEdit::Dim(dim) => editor.draft.dim = dim,
    }
}

/// While the shadow is on, the draft follows the kept values.
fn sync_shadow(editor: &mut TemplateEditor) {
    if editor.draft.shadow.is_some() {
        editor.draft.shadow = Some((
            editor.shadow_offset,
            editor.shadow_blur,
            editor.shadow_color,
        ));
    }
}

impl crate::app::PatmosApp {
    /// Opens the sheet's state when the sheet is open, and drops it when it is not. A sheet
    /// restored at startup has no state yet and gets it here.
    pub(in crate::app) fn sync_text_models(&mut self) {
        if self.floating.sheet() != Some(Sheet::TextModels) {
            self.text_models = None;
            return;
        }
        if self.text_models.is_some() {
            return;
        }
        let rows = match self.editor_rows() {
            Ok(rows) => rows,
            Err(err) => {
                self.notice = Some(library_notice(&self.tr, &err));
                self.floating.close_sheet();
                return;
            }
        };
        let mut editor = TemplateEditor::blank();
        editor.rows = rows;
        if let Some(id) = editor.rows.first().map(|row| row.id) {
            editor.load_saved(id);
        } else {
            let base = self.tr.t("template-new-name");
            editor.start_new(&base);
            editor.focus_name = false;
        }
        self.text_models = Some(editor);
    }

    /// What the sheet shows, when it is open.
    pub(in crate::app) fn text_models_data(
        &self,
        output_size: Option<[u32; 2]>,
    ) -> Option<TextModelsData> {
        if self.floating.sheet() != Some(Sheet::TextModels) {
            return None;
        }
        let editor = self.text_models.as_ref()?;
        let problem = match name_message(editor, &self.tr) {
            Some(message) => Some((ModelField::Name, message)),
            None => editor.draft.validate().err().map(|error| {
                let (field, id) = template_problem(error);
                (model_field(field), self.tr.t(id))
            }),
        };
        let confirm = if editor.confirm_delete {
            Some(ModelConfirm::Delete {
                name: editor.listed_name(),
            })
        } else {
            editor.leave.as_ref().map(|_| ModelConfirm::Discard {
                new: matches!(editor.selection, Selection::New),
            })
        };
        let picture = self
            .preview_texture(self.resolved_preview(&editor.draft))
            .cloned();
        Some(TextModelsData {
            models: editor
                .rows
                .iter()
                .map(|row| ModelEntry {
                    id: row.id.0,
                    name: row.template.name.clone(),
                })
                .collect(),
            media: self
                .media
                .iter()
                .map(|media| ModelMedia {
                    id: media.id.0,
                    name: media.name.clone(),
                })
                .collect(),
            chosen: match editor.selection {
                Selection::Saved(id) => Some(id.0),
                Selection::New => None,
            },
            new_name: matches!(editor.selection, Selection::New).then(|| editor.draft.name.clone()),
            draft: editor.draft.clone(),
            outline: (editor.outline_width, editor.outline_color),
            shadow: (
                editor.shadow_offset,
                editor.shadow_blur,
                editor.shadow_color,
            ),
            locked: editor.selected_builtin(),
            can_save: editor.can_save() && !editor.selected_builtin(),
            can_delete: editor.delete_enabled(),
            problem,
            long_sample: editor.long_sample,
            picture,
            picture_encaixe: self
                .preview_image(&editor.draft)
                .map(|id| self.encaixe_of_media(id).0)
                .unwrap_or(patmos_core::Encaixe::Fit),
            picture_pixels: self
                .preview_image(&editor.draft)
                .map(|id| self.encaixe_of_media(id).1)
                .unwrap_or([0, 0]),
            output_size,
            confirm,
            focus_name: editor.focus_name,
        })
    }

    /// Something asked the top panel to close (the red button, the dimmed area or Esc). While the
    /// sheet has a question open, that answers "no". A dirty draft asks before it is lost.
    /// Returns whether the request was taken.
    pub(in crate::app) fn text_models_guard_close(&mut self) -> bool {
        if self.floating.sheet() != Some(Sheet::TextModels) {
            return false;
        }
        let Some(editor) = self.text_models.as_mut() else {
            return false;
        };
        if editor.confirm_delete || editor.leave.is_some() {
            editor.confirm_delete = false;
            editor.leave = None;
            return true;
        }
        if editor.is_dirty() {
            editor.leave = Some(TemplateLeave::Close);
            return true;
        }
        false
    }

    /// Applies what the sheet asked for.
    pub(in crate::app) fn apply_text_model_intents(&mut self, intents: Vec<ModelIntent>) {
        if intents.is_empty() {
            return;
        }
        let Some(mut editor) = self.text_models.take() else {
            return;
        };
        let mut close = false;
        for intent in intents {
            match intent {
                ModelIntent::Choose(id) => {
                    let id = TemplateId(id);
                    if !matches!(editor.selection, Selection::Saved(current) if current == id) {
                        self.navigate(&mut editor, TemplateLeave::Select(id));
                    }
                }
                ModelIntent::Create => {
                    self.navigate(&mut editor, TemplateLeave::CopyLook);
                }
                ModelIntent::Duplicate => {
                    self.navigate(&mut editor, TemplateLeave::Duplicate);
                }
                ModelIntent::Save => self.save_editor(&mut editor),
                ModelIntent::Delete => {
                    if editor.delete_enabled() {
                        editor.confirm_delete = true;
                    }
                }
                ModelIntent::ConfirmYes => {
                    if editor.confirm_delete {
                        self.delete_selected(&mut editor);
                    } else if editor.leave.is_some() {
                        close = self.apply_leave(&mut editor);
                    }
                }
                ModelIntent::ConfirmNo => {
                    editor.confirm_delete = false;
                    editor.leave = None;
                }
                ModelIntent::Edit(edit) => apply_edit(&mut editor, edit),
                ModelIntent::LongSample(long) => editor.long_sample = long,
                ModelIntent::NameFocused => editor.focus_name = false,
            }
        }
        if close {
            self.floating.close_sheet();
        } else {
            self.text_models = Some(editor);
        }
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui;
    use patmos_core::{Align, Section, Song, Step, VerticalPosition};

    use super::*;
    use crate::app::tests::app_on;
    use crate::app::view;
    use crate::app::{PatmosApp, lock_library};

    fn open() -> PatmosApp {
        let library = patmos_library::Library::open_in_memory().expect("library");
        let (mut app, _) = app_on(library);
        app.floating.open_sheet(Sheet::TextModels);
        app.sync_text_models();
        app
    }

    fn data(app: &PatmosApp) -> TextModelsData {
        app.text_models_data(Some([1920, 1080])).expect("sheet")
    }

    fn edit(app: &mut PatmosApp, edits: Vec<ModelEdit>) {
        app.apply_text_model_intents(edits.into_iter().map(ModelIntent::Edit).collect());
    }

    fn send(app: &mut PatmosApp, intent: ModelIntent) {
        app.apply_text_model_intents(vec![intent]);
    }

    fn names(app: &PatmosApp) -> Vec<String> {
        data(app)
            .state()
            .models
            .iter()
            .map(|model| model.name.clone())
            .collect()
    }

    /// A saved copy of the look, named `name`.
    fn save_copy(app: &mut PatmosApp, name: &str) {
        send(app, ModelIntent::Create);
        edit(app, vec![ModelEdit::Name(name.to_owned())]);
        send(app, ModelIntent::Save);
    }

    #[test]
    fn the_sheet_opens_on_padrao_and_cannot_change_it() {
        let mut app = open();
        let before = data(&app).state().draft.clone();
        let shown = data(&app);
        let state = shown.state();
        assert!(state.locked && !state.can_delete && !state.can_save);
        assert_eq!(state.draft.name, "Padrão");
        edit(
            &mut app,
            vec![
                ModelEdit::Bold(!before.bold),
                ModelEdit::Size(0.2),
                ModelEdit::Name("Outro".to_owned()),
            ],
        );
        assert_eq!(data(&app).state().draft, &before);
        send(&mut app, ModelIntent::Delete);
        assert!(
            data(&app).state().confirm.is_none(),
            "Padrão cannot be deleted"
        );
    }

    #[test]
    fn create_copies_the_look_and_save_adds_a_model_the_app_knows() {
        let mut app = open();
        save_copy(&mut app, "Rodapé");
        assert_eq!(names(&app), vec!["Padrão".to_owned(), "Rodapé".to_owned()]);
        let shown = data(&app);
        let state = shown.state();
        assert_eq!(state.draft.name, "Rodapé");
        assert!(state.chosen.is_some() && state.new_name.is_none());
        assert!(!state.locked && state.can_delete);
        // The store the output reads has it (K31: the live output follows a save at once).
        assert!(
            app.templates
                .models()
                .iter()
                .any(|(_, name)| name == "Rodapé")
        );
        edit(
            &mut app,
            vec![
                ModelEdit::Size(0.1),
                ModelEdit::Position(VerticalPosition::Bottom),
            ],
        );
        assert!(data(&app).state().can_save);
        send(&mut app, ModelIntent::Save);
        let stored = lock_library(&app.library).templates().expect("templates");
        let saved = stored
            .iter()
            .find(|(_, template)| template.name == "Rodapé")
            .expect("the model");
        assert!((saved.1.size - 0.1).abs() < 1e-6);
        assert_eq!(saved.1.position, VerticalPosition::Bottom);
    }

    #[test]
    fn typed_values_outside_the_ranges_are_refused_as_validate_does() {
        let mut app = open();
        send(&mut app, ModelIntent::Create);
        edit(
            &mut app,
            vec![ModelEdit::Outline(true), ModelEdit::Shadow(true)],
        );
        assert!(data(&app).state().can_save);
        let refused: Vec<(ModelEdit, ModelField)> = vec![
            (ModelEdit::Size(0.5), ModelField::Size),
            (ModelEdit::Size(0.01), ModelField::Size),
            (ModelEdit::Wrap(5.0), ModelField::Wrap),
            (ModelEdit::Wrap(300.0), ModelField::Wrap),
            (ModelEdit::Lines(0), ModelField::MaxLines),
            (ModelEdit::Lines(13), ModelField::MaxLines),
            (ModelEdit::LineHeight(3.0), ModelField::LineHeight),
            (ModelEdit::LineHeight(0.5), ModelField::LineHeight),
            (ModelEdit::Dim(0.95), ModelField::Dim),
            (ModelEdit::Margin(0, 0.5), ModelField::Margins),
            (ModelEdit::Margin(3, -0.1), ModelField::Margins),
            (ModelEdit::OutlineWidth(0.3), ModelField::Outline),
            (ModelEdit::ShadowX(0.3), ModelField::Shadow),
            (ModelEdit::ShadowBlur(0.6), ModelField::Shadow),
            (ModelEdit::Name(String::new()), ModelField::Name),
            (ModelEdit::Name("x".repeat(41)), ModelField::Name),
        ];
        let good: Vec<ModelEdit> = vec![
            ModelEdit::Size(0.1),
            ModelEdit::Wrap(40.0),
            ModelEdit::Lines(2),
            ModelEdit::LineHeight(1.2),
            ModelEdit::Dim(0.0),
            ModelEdit::Margin(0, 0.05),
            ModelEdit::Margin(3, 0.05),
            ModelEdit::OutlineWidth(0.04),
            ModelEdit::ShadowX(0.04),
            ModelEdit::ShadowBlur(0.1),
            ModelEdit::Name("Copia".to_owned()),
        ];
        for (bad, field) in refused {
            edit(&mut app, vec![bad.clone()]);
            let shown = data(&app);
            let state = shown.state();
            assert!(!state.can_save, "{bad:?} was accepted");
            assert_eq!(
                state.problem.as_ref().map(|(at, _)| *at),
                Some(field),
                "{bad:?}"
            );
            edit(&mut app, good.clone());
            assert!(data(&app).state().can_save, "{bad:?} was not undone");
        }
        // The limits themselves are valid.
        edit(
            &mut app,
            vec![
                ModelEdit::Size(0.3),
                ModelEdit::Wrap(200.0),
                ModelEdit::Lines(12),
                ModelEdit::LineHeight(2.5),
                ModelEdit::Dim(0.9),
                ModelEdit::Margin(1, 0.4),
            ],
        );
        assert!(data(&app).state().can_save);
    }

    #[test]
    fn alpha_and_every_field_survive_a_save() {
        let mut app = open();
        send(&mut app, ModelIntent::Create);
        edit(
            &mut app,
            vec![
                ModelEdit::Name("Completo".to_owned()),
                ModelEdit::Color(Rgba([10, 20, 30, 40])),
                ModelEdit::Emphasis(Rgba([50, 60, 70, 80])),
                ModelEdit::Outline(true),
                ModelEdit::OutlineWidth(0.05),
                ModelEdit::OutlineColor(Rgba([1, 2, 3, 99])),
                ModelEdit::Shadow(true),
                ModelEdit::ShadowX(-0.1),
                ModelEdit::ShadowY(0.1),
                ModelEdit::ShadowBlur(0.3),
                ModelEdit::ShadowColor(Rgba([4, 5, 6, 77])),
                ModelEdit::Align(Align::Right),
                ModelEdit::Uppercase(true),
                ModelEdit::Margin(2, 0.2),
                ModelEdit::Dim(0.5),
            ],
        );
        send(&mut app, ModelIntent::Save);
        let stored = lock_library(&app.library).templates().expect("templates");
        let (_, saved) = stored
            .iter()
            .find(|(_, template)| template.name == "Completo")
            .expect("saved");
        assert_eq!(saved.color, Rgba([10, 20, 30, 40]));
        assert_eq!(saved.emphasis_color, Rgba([50, 60, 70, 80]));
        assert_eq!(saved.outline, Some((0.05, Rgba([1, 2, 3, 99]))));
        assert_eq!(saved.shadow, Some(([-0.1, 0.1], 0.3, Rgba([4, 5, 6, 77]))));
        assert_eq!(saved.align, Align::Right);
        assert!(saved.uppercase);
        assert!((saved.margins[2] - 0.2).abs() < 1e-6);
        assert!((saved.dim - 0.5).abs() < 1e-6);
        // Turning the outline off and on brings the last values back.
        edit(&mut app, vec![ModelEdit::Outline(false)]);
        assert!(data(&app).state().draft.outline.is_none());
        edit(&mut app, vec![ModelEdit::Outline(true)]);
        assert_eq!(
            data(&app).state().draft.outline,
            Some((0.05, Rgba([1, 2, 3, 99])))
        );
    }

    #[test]
    fn a_name_in_use_blocks_saving() {
        let mut app = open();
        send(&mut app, ModelIntent::Create);
        edit(&mut app, vec![ModelEdit::Name("Padrão".to_owned())]);
        let shown = data(&app);
        let state = shown.state();
        assert!(!state.can_save);
        assert_eq!(
            state.problem.as_ref().map(|(at, _)| *at),
            Some(ModelField::Name)
        );
    }

    #[test]
    fn duplicate_makes_a_numbered_copy_of_the_saved_model() {
        let mut app = open();
        send(&mut app, ModelIntent::Duplicate);
        let shown = data(&app);
        let state = shown.state();
        assert_eq!(state.new_name, Some("Padrão 2"));
        assert!(state.can_save, "a copy can be saved at once");
    }

    #[test]
    fn closing_a_dirty_draft_asks_and_discarding_closes() {
        let mut app = open();
        // Clean and saved: nothing to ask.
        assert!(!app.text_models_guard_close());
        send(&mut app, ModelIntent::Create);
        assert!(app.text_models_guard_close(), "an unsaved copy asks");
        assert_eq!(
            data(&app).state().confirm,
            Some(ModelConfirm::Discard { new: true })
        );
        // A second request while it asks answers "keep editing".
        assert!(app.text_models_guard_close());
        assert!(data(&app).state().confirm.is_none());
        assert!(app.floating.sheet().is_some());
        // Answer no through the dialog, then yes.
        assert!(app.text_models_guard_close());
        send(&mut app, ModelIntent::ConfirmNo);
        assert!(data(&app).state().confirm.is_none());
        assert!(app.text_models_guard_close());
        send(&mut app, ModelIntent::ConfirmYes);
        assert!(
            app.floating.sheet().is_none(),
            "discarding closes the sheet"
        );
        app.sync_text_models();
        assert!(app.text_models.is_none());
        let stored = lock_library(&app.library).templates().expect("templates");
        assert_eq!(stored.len(), 1, "the copy was not saved");
    }

    #[test]
    fn leaving_an_edited_saved_model_asks_before_choosing_another() {
        let mut app = open();
        save_copy(&mut app, "Rodapé");
        edit(&mut app, vec![ModelEdit::Size(0.2)]);
        let first = data(&app).state().models[0].id;
        send(&mut app, ModelIntent::Choose(first));
        assert_eq!(
            data(&app).state().confirm,
            Some(ModelConfirm::Discard { new: false })
        );
        send(&mut app, ModelIntent::ConfirmYes);
        assert_eq!(data(&app).state().draft.name, "Padrão");
        assert!(
            app.floating.sheet().is_some(),
            "a choice does not close the sheet"
        );
    }

    #[test]
    fn delete_asks_and_then_removes_the_model() {
        let mut app = open();
        save_copy(&mut app, "Rodapé");
        send(&mut app, ModelIntent::Delete);
        assert_eq!(
            data(&app).state().confirm,
            Some(ModelConfirm::Delete {
                name: "Rodapé".to_owned()
            })
        );
        send(&mut app, ModelIntent::ConfirmNo);
        assert_eq!(names(&app).len(), 2);
        send(&mut app, ModelIntent::Delete);
        send(&mut app, ModelIntent::ConfirmYes);
        assert_eq!(names(&app), vec!["Padrão".to_owned()]);
        assert!(
            !app.templates
                .models()
                .iter()
                .any(|(_, name)| name == "Rodapé"),
            "the store forgot it"
        );
    }

    // The picker above the song's preview ---------------------------------------------------

    fn app_with_song() -> PatmosApp {
        let dir = tempfile::tempdir().expect("temp dir");
        let mut library =
            patmos_library::Library::open(&dir.path().join("patmos.db")).expect("library");
        let song = Song {
            title: "Graça".to_owned(),
            artist: "Israel".to_owned(),
            key: String::new(),
            extra: Vec::new(),
            slide_rule: Default::default(),
            sections: vec![Section {
                label: "V".to_owned(),
                name: "Verso".to_owned(),
                lines: vec!["Graça que me alcançou".to_owned()],
            }],
            arrangement: vec![Step::Section(0)],
        };
        library.add_song(&song).expect("song");
        let (mut app, _) = app_on(library);
        let id = lock_library(&app.library).summaries().expect("songs")[0].id;
        let item = lock_library(&app.library)
            .add_item(app.event.id, id)
            .expect("item");
        app.reload_items().expect("items");
        app.select_item(item);
        std::mem::forget(dir);
        app
    }

    #[test]
    fn the_picker_changes_the_songs_model_and_the_preview() {
        let mut app = app_with_song();
        let ctx = egui::Context::default();
        // A model with its own look, saved through the sheet.
        app.floating.open_sheet(Sheet::TextModels);
        app.sync_text_models();
        save_copy(&mut app, "Rodapé");
        edit(
            &mut app,
            vec![
                ModelEdit::Position(VerticalPosition::Top),
                ModelEdit::Lines(4),
            ],
        );
        send(&mut app, ModelIntent::Save);
        app.floating.close_sheet();
        app.sync_text_models();
        let id = lock_library(&app.library)
            .templates()
            .expect("templates")
            .into_iter()
            .find(|(_, template)| template.name == "Rodapé")
            .expect("model")
            .0;
        let item = app.selection_item();
        let song = app.selected_song_id().expect("a song");
        assert_eq!(
            app.song_centre_data(None).expect("song").state().model,
            None
        );
        assert_eq!(app.templates.resolve(item).template.name, "Padrão");

        let mut actions = Vec::new();
        app.apply_song_intents(vec![view::SongIntent::Model(Some(id.0))], &mut actions);
        app.apply_actions(actions, &ctx);
        assert_eq!(
            lock_library(&app.library)
                .song_template(song)
                .expect("read"),
            Some(id)
        );
        let centre = app.song_centre_data(None).expect("song");
        assert_eq!(centre.state().model, Some(id.0));
        assert_eq!(centre.state().models.len(), 2);
        // The preview and the output read the model through the chain.
        assert_eq!(app.templates.resolve(item).template.name, "Rodapé");
        assert_eq!(
            app.selection_template().template.position,
            VerticalPosition::Top
        );
        assert_eq!(
            app.selection_max_lines(),
            4,
            "the model's lines per slide apply"
        );

        let mut actions = Vec::new();
        app.apply_song_intents(vec![view::SongIntent::Model(None)], &mut actions);
        app.apply_actions(actions, &ctx);
        assert_eq!(
            app.song_centre_data(None).expect("song").state().model,
            None
        );
        assert_eq!(app.templates.resolve(item).template.name, "Padrão");
    }

    #[test]
    fn a_deleted_model_leaves_the_picker_on_the_run_orders() {
        let mut app = app_with_song();
        let ctx = egui::Context::default();
        app.floating.open_sheet(Sheet::TextModels);
        app.sync_text_models();
        save_copy(&mut app, "Rodapé");
        let id = lock_library(&app.library)
            .templates()
            .expect("templates")
            .into_iter()
            .find(|(_, template)| template.name == "Rodapé")
            .expect("model")
            .0;
        let mut actions = Vec::new();
        app.apply_song_intents(vec![view::SongIntent::Model(Some(id.0))], &mut actions);
        app.apply_actions(actions, &ctx);
        send(&mut app, ModelIntent::Delete);
        send(&mut app, ModelIntent::ConfirmYes);
        let centre = app.song_centre_data(None).expect("song");
        assert_eq!(centre.state().model, None);
        assert_eq!(centre.state().models.len(), 1);
    }
}
