//! "Nova música": paste the lyrics, check what they make, save (part 05, `song-new-*`).
//!
//! The header has "Adicionando em <seção>" on the right: where "Salvar e adicionar" puts the
//! song. The body has "1 COLE A LETRA" on the left and "2 CONFIRA" on the right: the title, the
//! sections found and the slides. The foot has "Esc descarta.", "Só salvar" and "Salvar e
//! adicionar em <seção>" (Enter).
//!
//! The view takes plain data ([`State`]) and returns [`Intent`]s. The paste is read by
//! `patmos_core::Song::from_new_paste`; saving and adding are the application's
//! (`app/new_song.rs`).

use eframe::egui::{self, Align2, Rect, Stroke, Vec2};
use patmos_kit::{
    Button, Confirm, Cut, Field, Icon, Metrics, TextArea, TextInput, TextIntent, TextRole,
    ThemeExt, Variant, Width, place, size, space,
};

use super::song_page::{LYRICS_MAX_W, LYRICS_SHARE, Slide, caption, slide_grid};
use crate::i18n::Tr;

/// "Adicionando em Louvor": wide enough for a section name of two words.
const TARGET_W: f32 = 220.0;
const ONLY_W: f32 = 112.0;
const MAIN_W: f32 = 260.0;
/// A row of "SEÇÕES ENCONTRADAS".
const FOUND_ROW_H: f32 = 30.0;
/// "SEÇÕES ENCONTRADAS" shows at most this many rows; more scroll with the slides below.
const FOUND_MAX: usize = 8;

/// One row of "SEÇÕES ENCONTRADAS": the name, then "4 linhas" or "repete o Verso 1".
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Found {
    pub name: String,
    pub detail: String,
}

pub(crate) struct State<'a> {
    pub text: &'a str,
    /// What the title field shows: the first line, or what was typed over it.
    pub title: &'a str,
    pub found: &'a [Found],
    pub slides: &'a [Slide],
    /// Lines a slide, for "FICA ASSIM · 2 LINHAS POR SLIDE"; 0 is a stanza a slide.
    pub lines: usize,
    /// The run order's sections, for "Adicionando em".
    pub targets: &'a [String],
    /// `None`: the end of the run order.
    pub target: Option<usize>,
    /// Something to save: a title and a lyric.
    pub can_save: bool,
    /// "Descartar a música?" is open.
    pub confirm_discard: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Intent {
    Text(String),
    Title(String),
    /// `None`: the end of the run order.
    Target(Option<usize>),
    SaveOnly,
    SaveAndAdd,
    DiscardYes,
    DiscardNo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Control {
    Target,
    Lyrics,
    Title,
    Found(usize),
    Slide(usize),
    SaveOnly,
    SaveAndAdd,
}

#[derive(Default)]
pub(crate) struct Out {
    pub intents: Vec<Intent>,
    pub controls: Vec<(Control, Rect)>,
}

/// Where the song goes, as the header and the main button say it.
fn target_name(tr: &Tr, state: &State<'_>) -> Option<String> {
    state
        .target
        .and_then(|index| state.targets.get(index))
        .cloned()
        .or_else(|| (!state.targets.is_empty()).then(|| tr.t("new-song-end")))
}

pub(super) fn show(
    ui: &mut egui::Ui,
    parts: super::page::Parts,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
) -> Out {
    let mut out = Out::default();
    header(ui, parts.header, metrics, tr, state, &mut out);
    foot(ui, parts.foot, metrics, tr, state, &mut out);
    body(ui, parts.body, metrics, tr, state, &mut out);
    if state.confirm_discard {
        confirm(ui, metrics, tr, &mut out);
    } else if state.can_save && {
        // Enter in the lyrics is a new line; out of the boxes, or with Ctrl, it saves.
        let typing = ui.ctx().text_edit_focused();
        ui.input_mut(|input| {
            input.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter)
                || (!typing && input.consume_key(egui::Modifiers::NONE, egui::Key::Enter))
        })
    } {
        out.intents.push(Intent::SaveAndAdd);
    }
    out
}

/// The whole page in `rect`, frame included: for the design screens.
#[cfg(feature = "design")]
pub(crate) fn design(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
) -> Out {
    let title = tr.t("new-song-title");
    let framed = super::page::frame(ui, rect, metrics, tr, super::page::Page::NewSong, &title);
    show(ui, framed.parts, metrics, tr, state)
}

fn header(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, state: &State<'_>, out: &mut Out) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 || state.targets.is_empty() {
        return;
    }
    let theme = ui.theme();
    let pad = m.space(space::LG);
    let control = m.px(size::CONTROL);
    let place_rect = Rect::from_min_size(
        egui::pos2(
            rect.right() - pad - m.px(TARGET_W),
            rect.center().y - control / 2.0,
        ),
        Vec2::new(m.px(TARGET_W), control),
    );
    let name = target_name(tr, state).unwrap_or_default();
    let label = tr.t_args("new-song-adding", &[("section", name)]);
    let mut at = place(ui, place_rect, "new-song-target");
    let clicked = Button::new(&label)
        .variant(Variant::Outline)
        .icon(Icon::CaretDown)
        .width(Width::Fixed(TARGET_W))
        .show(&mut at, m, "new-song-target")
        .intent
        .is_some();
    out.controls.push((Control::Target, place_rect));
    let popup = egui::Popup::new(
        ui.scope_id().with("new-song-target-menu"),
        ui.ctx().clone(),
        place_rect,
        ui.layer_id(),
    )
    .align(egui::RectAlign::BOTTOM_END)
    .gap(m.space(space::XS))
    .open_memory(clicked.then_some(egui::SetOpenCommand::Toggle))
    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    let mut picked = None;
    let end = tr.t("new-song-end");
    let _ = patmos_kit::Menu::new(TARGET_W).show(popup, m, &theme, |body| {
        for (index, name) in state.targets.iter().enumerate() {
            if body.item(name).show().intent.is_some() {
                picked = Some(Intent::Target(Some(index)));
                body.close();
            }
        }
        if body.item(&end).show().intent.is_some() {
            picked = Some(Intent::Target(None));
            body.close();
        }
    });
    out.intents.extend(picked);
}

fn foot(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, state: &State<'_>, out: &mut Out) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let theme = ui.theme();
    let pad = m.space(space::LG);
    let inner = rect.shrink2(Vec2::new(pad, 0.0));
    let control = m.px(size::CONTROL);
    let main = Rect::from_min_size(
        egui::pos2(
            inner.right() - m.px(MAIN_W),
            rect.center().y - control / 2.0,
        ),
        Vec2::new(m.px(MAIN_W), control),
    );
    let only = Rect::from_min_size(
        egui::pos2(main.left() - m.space(space::MD) - m.px(ONLY_W), main.top()),
        Vec2::new(m.px(ONLY_W), control),
    );
    let note = Rect::from_min_max(inner.min, egui::pos2(only.left() - pad, inner.bottom()));
    let font = m.font(TextRole::Small);
    let line = patmos_kit::ellipsize(ui, &tr.t("new-song-esc"), font.clone(), note.width());
    patmos_kit::paint_text(ui, note, &line, font, theme.text.muted, Align2::LEFT_CENTER);

    let only_label = tr.t("new-song-save-only");
    let mut at = place(ui, only, "new-song-only");
    if Button::new(&only_label)
        .enabled(state.can_save)
        .width(Width::Fixed(ONLY_W))
        .show(&mut at, m, "new-song-only")
        .intent
        .is_some()
    {
        out.intents.push(Intent::SaveOnly);
    }
    out.controls.push((Control::SaveOnly, only));
    let main_label = match target_name(tr, state) {
        Some(section) if state.target.is_some() => {
            tr.t_args("new-song-save-add-in", &[("section", section)])
        }
        _ => tr.t("new-song-save-add"),
    };
    let mut at = place(ui, main, "new-song-main");
    if Button::new(&main_label)
        .variant(Variant::Default)
        .key("↵")
        .enabled(state.can_save)
        .width(Width::Fixed(MAIN_W))
        .show(&mut at, m, "new-song-main")
        .intent
        .is_some()
    {
        out.intents.push(Intent::SaveAndAdd);
    }
    out.controls.push((Control::SaveAndAdd, main));
}

fn body(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, state: &State<'_>, out: &mut Out) {
    let pad = m.space(space::LG);
    let rest = rect.shrink2(Vec2::new(pad, pad));
    if rest.width() <= 0.0 || rest.height() <= 0.0 {
        return;
    }
    let lyrics_w = (rest.width() * LYRICS_SHARE).min(m.px(LYRICS_MAX_W));
    let left = Rect::from_min_size(rest.min, Vec2::new(lyrics_w, rest.height()));
    let right = Rect::from_min_max(
        egui::pos2(left.right() + m.space(space::XL), rest.top()),
        rest.max,
    );
    paste(ui, left, m, tr, state, out);
    if right.width() > 0.0 {
        check(ui, right, m, tr, state, out);
    }
}

fn paste(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, state: &State<'_>, out: &mut Out) {
    let mut cut = Cut::new(rect);
    caption(
        ui,
        cut.top(m.px(size::CAPTION_H)),
        m,
        &tr.t("new-song-paste"),
    );
    let _ = cut.top(m.space(space::XS));
    let area = cut.rest();
    let mut text = state.text.to_owned();
    let hint = tr.t("new-song-paste-hint");
    let mut child = place(ui, area, "new-song-lyrics");
    let response = patmos_kit::area_in(
        &mut child,
        m,
        area,
        TextArea {
            text: &mut text,
            hint: &hint,
            enabled: true,
            min_rows: 1,
            focus: state.text.is_empty() && !state.confirm_discard,
            invalid: false,
            muted_line: Some(|_| false),
        },
    );
    if response.intent == Some(TextIntent::Changed) {
        out.intents.push(Intent::Text(text));
    }
    out.controls.push((Control::Lyrics, area));
}

fn check(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, state: &State<'_>, out: &mut Out) {
    let theme = ui.theme();
    let mut cut = Cut::new(rect);
    caption(
        ui,
        cut.top(m.px(size::CAPTION_H)),
        m,
        &tr.t("new-song-check"),
    );
    let _ = cut.top(m.space(space::XS));

    // The title, from the first line. No Tom: the owner removed the key (2026-12-17).
    let field = Field {
        label: &tr.t("new-song-title-field"),
        no_help: true,
        ..Field::default()
    };
    let title_rect = cut.top(m.px(field.height(size::CONTROL)));
    let mut title = state.title.to_owned();
    let mut form = place(ui, title_rect, "new-song-title");
    let typed = field
        .show(
            &mut form,
            m,
            "new-song-title",
            title_rect.width() / m.scale,
            size::CONTROL,
            |ui, control, invalid| {
                patmos_kit::edit_in(
                    ui,
                    m,
                    control,
                    TextInput {
                        text: &mut title,
                        hint: "",
                        enabled: true,
                        on: false,
                        width: control.width() / m.scale,
                        password: false,
                        number: false,
                        focus: false,
                        select_all: false,
                        invalid,
                    },
                )
            },
        )
        .inner
        .intent;
    if typed == Some(TextIntent::Changed) {
        out.intents.push(Intent::Title(title));
    }
    out.controls.push((Control::Title, title_rect));
    let _ = cut.top(m.space(space::LG));

    caption(
        ui,
        cut.top(m.px(size::CAPTION_H)),
        m,
        &tr.t("new-song-found"),
    );
    for (index, found) in state.found.iter().take(FOUND_MAX).enumerate() {
        let row = cut.top(m.px(FOUND_ROW_H));
        let inner = row.shrink2(Vec2::new(m.space(space::MD), 0.0));
        let detail_font = m.font(TextRole::Small);
        let detail_w = ui
            .painter()
            .layout_no_wrap(found.detail.clone(), detail_font.clone(), theme.text.muted)
            .size()
            .x;
        patmos_kit::paint_text(
            ui,
            inner,
            &found.detail,
            detail_font,
            theme.text.muted,
            Align2::RIGHT_CENTER,
        );
        let name_room = (inner.width() - detail_w - m.space(space::MD)).max(0.0);
        let name = patmos_kit::ellipsize(ui, &found.name, m.font(TextRole::Body), name_room);
        patmos_kit::paint_text(
            ui,
            inner,
            &name,
            m.font(TextRole::Body),
            theme.text.primary,
            Align2::LEFT_CENTER,
        );
        ui.painter().hline(
            row.x_range(),
            row.bottom() - 0.5,
            Stroke::new(1.0, theme.border.subtle),
        );
        out.controls.push((Control::Found(index), row));
    }
    let _ = cut.top(m.space(space::LG));

    let rule = if state.lines == 0 {
        tr.t("new-song-look-stanza")
    } else {
        tr.t_args("new-song-look", &[("n", state.lines.to_string())])
    };
    caption(ui, cut.top(m.px(size::CAPTION_H)), m, &rule);
    let _ = cut.top(m.space(space::XS));
    let placed = slide_grid(ui, cut.rest(), m, "new-song-slides", state.slides, None, 4);
    out.controls.extend(
        placed
            .into_iter()
            .enumerate()
            .map(|(index, rect)| (Control::Slide(index), rect)),
    );
}

/// "Descartar a música?" over the whole window: the button discards, Esc keeps typing.
fn confirm(ui: &mut egui::Ui, m: Metrics, tr: &Tr, out: &mut Out) {
    let title = tr.t("new-song-discard-title");
    let body = tr.t("new-song-discard-body");
    let yes = tr.t("discard-confirm");
    let no = tr.t("template-keep-editing");
    let ctx = ui.ctx().clone();
    let response = patmos_kit::confirm(
        &ctx,
        m,
        "new-song-discard",
        Confirm {
            title: &title,
            body: &body,
            confirm_label: &yes,
            cancel_label: &no,
            danger: true,
        },
    );
    match response.intent {
        Some(patmos_kit::ConfirmIntent::Confirm) => out.intents.push(Intent::DiscardYes),
        Some(patmos_kit::ConfirmIntent::Cancel) => out.intents.push(Intent::DiscardNo),
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Pos2, Vec2};

    use super::*;

    /// Two frames; the second gets `events`.
    fn run(state: &State<'_>, events: Vec<egui::Event>) -> Out {
        let ctx = egui::Context::default();
        let tr = Tr::new("pt-BR");
        let screen = Vec2::new(1920.0, 1080.0);
        let rect = Rect::from_min_size(Pos2::new(320.0, 36.0), Vec2::new(1216.0, 1010.0));
        let mut out = None;
        for events in [Vec::new(), events] {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, screen)),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let metrics =
                        super::super::window_metrics(screen, super::super::SizeChoice::Auto);
                    let parts = super::super::page::parts(rect, metrics, true);
                    out = Some(show(ui, parts, metrics, &tr, state));
                },
            )
            .drop_without_applying_deltas();
        }
        out.expect("a frame")
    }

    fn render(state: &State<'_>) -> Vec<(Control, Rect)> {
        run(state, Vec::new()).controls
    }

    fn enter(modifiers: egui::Modifiers) -> egui::Event {
        egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    #[test]
    fn enter_saves_and_adds_and_only_when_there_is_a_song() {
        let targets = ["Louvor".to_owned()];
        let ready = State {
            text: "Casa aberta\n\nO vento abre a porta",
            title: "Casa aberta",
            found: &[],
            slides: &[],
            lines: 2,
            targets: &targets,
            target: Some(0),
            can_save: true,
            confirm_discard: false,
        };
        let pressed = run(&ready, vec![enter(egui::Modifiers::NONE)]);
        assert_eq!(pressed.intents, [Intent::SaveAndAdd]);
        let ctrl = run(&ready, vec![enter(egui::Modifiers::COMMAND)]);
        assert_eq!(ctrl.intents, [Intent::SaveAndAdd]);
        let empty = State {
            can_save: false,
            ..ready
        };
        assert!(
            run(&empty, vec![enter(egui::Modifiers::NONE)])
                .intents
                .is_empty()
        );
    }

    #[test]
    fn what_was_pasted_never_moves_the_buttons_or_the_boxes() {
        let targets = ["Louvor".to_owned(), "Palavra".to_owned()];
        let empty = State {
            text: "",
            title: "",
            found: &[],
            slides: &[],
            lines: 2,
            targets: &targets,
            target: Some(0),
            can_save: false,
            confirm_discard: false,
        };
        let found = [Found {
            name: "Verso 1".into(),
            detail: "4 linhas".into(),
        }];
        let full = State {
            text: "Casa aberta\n\nO vento abre a porta",
            title: "Casa aberta",
            found: &found,
            target: None,
            can_save: true,
            ..empty
        };
        let fixed = |controls: Vec<(Control, Rect)>| -> Vec<(Control, Rect)> {
            controls
                .into_iter()
                .filter(|(control, _)| !matches!(control, Control::Found(_) | Control::Slide(_)))
                .collect()
        };
        assert_eq!(fixed(render(&empty)), fixed(render(&full)));
    }
}
