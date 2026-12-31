//! "Nova música": paste the lyrics, check what they make, save (part 05, `song-new-*`).
//!
//! The header has "Adicionando em <seção>" on the right: where "Salvar e adicionar" puts the
//! song. The body has "1 COLE A LETRA" on the left and "2 CONFIRA" on the right: what the
//! first lines are, the title and the author, the lines per slide and the slides. The foot has "Esc descarta.", "Só salvar" and "Salvar e
//! adicionar em <seção>" (Enter).
//!
//! The view takes plain data ([`State`]) and returns [`Intent`]s. The paste is read by
//! `patmos_core::Song::from_new_paste`; saving and adding are the application's
//! (`app/new_song.rs`).

use eframe::egui::{self, Align2, Rect, Vec2};
use patmos_kit::{
    Button, Confirm, Cut, Field, Icon, Metrics, SegmentIntent, Segmented, Size, Switch,
    SwitchIntent, TextArea, TextInput, TextIntent, TextRole, ThemeExt, Variant, Width, place, size,
    space,
};

use super::song_page::{
    LYRICS_MAX_W, LYRICS_SHARE, SPLITS, Slide, SlideLook, caption, slide_grid, split_labels,
    split_of,
};
use crate::i18n::Tr;

/// "Adicionando em Louvor": wide enough for a section name of two words.
const TARGET_W: f32 = 220.0;
const ONLY_W: f32 = 112.0;
const MAIN_W: f32 = 260.0;
const USE_W: f32 = 96.0;
const VERSION_W: f32 = 156.0;
/// A preview narrower than this has two slides across, so a line of lyrics fits in one.
const THREE_UP_W: f32 = 480.0;

pub(crate) struct State<'a> {
    pub text: &'a str,
    /// What the title field shows: the first line, or what was typed over it.
    pub title: &'a str,
    /// Who wrote it: the second line, or what was typed.
    pub artist: &'a str,
    /// "Título na 1ª linha" and "Autor na 2ª linha". The second is off while the first is.
    pub title_line: bool,
    pub author_line: bool,
    /// What the lines of the paste were taken as: the number of the line, and "Título" or
    /// "Autor".
    pub tags: &'a [(usize, String)],
    pub slides: &'a [Slide],
    pub look: &'a SlideLook,
    /// Lines a slide; 0 is a stanza a slide.
    pub lines: usize,
    /// The run order's sections, for "Adicionando em".
    pub targets: &'a [String],
    /// `None`: the end of the run order.
    pub target: Option<usize>,
    /// Something to save: a title and a lyric.
    pub can_save: bool,
    /// "Descartar a música?" is open.
    pub confirm_discard: bool,
    /// "Title · Author" of a library song with this title.
    pub existing: Option<&'a str>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Intent {
    Text(String),
    Title(String),
    Artist(String),
    TitleLine(bool),
    AuthorLine(bool),
    /// Lines per slide; 0 is a stanza.
    Lines(usize),
    /// `None`: the end of the run order.
    Target(Option<usize>),
    SaveOnly,
    SaveAndAdd,
    DiscardYes,
    DiscardNo,
    /// "Usar essa": the library's song instead of this paste.
    UseExisting,
    /// The paste as another version of that song.
    SaveAsVersion,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Control {
    Target,
    Lyrics,
    Title,
    Artist,
    TitleLine,
    AuthorLine,
    Split,
    Slide(usize),
    SaveOnly,
    SaveAndAdd,
    UseExisting,
    SaveAsVersion,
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
    let label = match state.target.and_then(|index| state.targets.get(index)) {
        Some(section) => tr.t_args("new-song-adding", &[("section", section.clone())]),
        None => tr.t("new-song-adding-end"),
    };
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
    let hint = tr.t(match (state.title_line, state.author_line) {
        (true, true) => "new-song-paste-hint-author",
        (true, false) => "new-song-paste-hint",
        (false, _) => "new-song-paste-hint-lyrics",
    });
    let tags: Vec<(usize, &str)> = state
        .tags
        .iter()
        .map(|(line, word)| (*line, word.as_str()))
        .collect();
    let mut child = place(ui, area, "new-song-lyrics");
    let written = text.clone();
    let response = super::text_find::show(
        &mut child,
        super::page::Page::NewSong,
        area,
        m,
        tr,
        &written,
        |ui, found| {
            patmos_kit::area_in(
                ui,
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
                    tags: &tags,
                    found,
                },
            )
        },
    );
    if response.intent == Some(TextIntent::Changed) {
        out.intents.push(Intent::Text(text));
    }
    out.controls.push((Control::Lyrics, area));
}

fn check(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, state: &State<'_>, out: &mut Out) {
    let mut cut = Cut::new(rect);
    caption(
        ui,
        cut.top(m.px(size::CAPTION_H)),
        m,
        &tr.t("new-song-check"),
    );
    let _ = cut.top(m.space(space::XS));

    // What the first lines of the paste are. The author needs a title above it.
    let gap = m.space(space::MD);
    let halves = |row: Rect| {
        let width = ((row.width() - gap) * 0.5).max(0.0);
        [
            Rect::from_min_size(row.min, Vec2::new(width, row.height())),
            Rect::from_min_size(
                egui::pos2(row.right() - width, row.top()),
                Vec2::new(width, row.height()),
            ),
        ]
    };
    let toggles = halves(cut.top(m.px(size::CONTROL)));
    for (at, control, label, on, enabled) in [
        (
            toggles[0],
            Control::TitleLine,
            tr.t("new-song-title-line"),
            state.title_line,
            true,
        ),
        (
            toggles[1],
            Control::AuthorLine,
            tr.t("new-song-author-line"),
            state.author_line,
            state.title_line,
        ),
    ] {
        let mut child = place(ui, at, ("new-song-line", control));
        let pressed = patmos_kit::switch(
            &mut child,
            m,
            ("new-song-line", control),
            Switch {
                label: &label,
                on,
                enabled,
                width: at.width() / m.scale,
            },
        );
        if pressed.intent == Some(SwitchIntent::Toggle) {
            out.intents.push(if control == Control::TitleLine {
                Intent::TitleLine(!on)
            } else {
                Intent::AuthorLine(!on)
            });
        }
        out.controls.push((control, at));
    }
    let _ = cut.top(m.space(space::XS));

    // No Tom: the owner removed the key (2026-12-17).
    let optional = tr.t("new-song-artist-hint");
    let label = tr.t("new-song-title-field");
    let field = Field {
        label: &label,
        no_help: true,
        ..Field::default()
    };
    let boxes = halves(cut.top(m.px(field.height(size::CONTROL))));
    if let Some(title) = line_field(ui, boxes[0], m, "new-song-title", &label, "", state.title) {
        out.intents.push(Intent::Title(title));
    }
    out.controls.push((Control::Title, boxes[0]));
    let label = tr.t("new-song-artist-field");
    if let Some(artist) = line_field(
        ui,
        boxes[1],
        m,
        "new-song-artist",
        &label,
        &optional,
        state.artist,
    ) {
        out.intents.push(Intent::Artist(artist));
    }
    out.controls.push((Control::Artist, boxes[1]));
    let _ = cut.top(m.space(space::XS));
    let same = m.px(size::CAPTION_H) + m.space(space::XS) + m.px(size::CONTROL_SM);
    same_song(ui, cut.top(same), m, tr, state, out);
    let _ = cut.top(m.space(space::MD));

    caption(
        ui,
        cut.top(m.px(size::CAPTION_H)),
        m,
        &tr.t("new-song-split"),
    );
    let _ = cut.top(m.space(space::XS));
    let split = cut.top(m.px(size::CONTROL));
    let labels = split_labels(tr);
    let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
    let mut at = place(ui, split, "new-song-split");
    let chosen = patmos_kit::segmented(
        &mut at,
        m,
        "new-song-split",
        Segmented {
            labels: &labels,
            selected: split_of(state.lines),
            enabled: true,
            width: split.width() / m.scale,
        },
    )
    .intent;
    if let Some(SegmentIntent::Select(index)) = chosen
        && let Some(&lines) = SPLITS.get(index)
        && lines != state.lines
    {
        out.intents.push(Intent::Lines(lines));
    }
    out.controls.push((Control::Split, split));
    let _ = cut.top(m.space(space::LG));

    caption(
        ui,
        cut.top(m.px(size::CAPTION_H)),
        m,
        &tr.t_count("new-song-look", state.slides.len()),
    );
    let _ = cut.top(m.space(space::XS));
    let area = cut.rest();
    let most = if area.width() > m.px(THREE_UP_W) {
        4
    } else {
        2
    };
    let too_long = tr.t("slide-too-long");
    let placed = slide_grid(
        ui,
        area,
        m,
        "new-song-slides",
        state.slides,
        state.look,
        &too_long,
        None,
        None,
        most,
    );
    out.controls.extend(
        placed
            .into_iter()
            .enumerate()
            .map(|(index, rect)| (Control::Slide(index), rect)),
    );
}

/// The line that says the title is already in the library. Its room is kept when it is not, so
/// nothing below it moves.
fn same_song(ui: &mut egui::Ui, row: Rect, m: Metrics, tr: &Tr, state: &State<'_>, out: &mut Out) {
    let Some(existing) = state.existing else {
        return;
    };
    // The sentence on its own row, so a narrow page still shows the title and the author.
    let mut cut = Cut::new(row);
    let note = cut.top(m.px(size::CAPTION_H));
    let _ = cut.top(m.space(space::XS));
    let buttons = cut.rest();
    let used = Rect::from_min_size(buttons.min, Vec2::new(m.px(USE_W), buttons.height()));
    let version = Rect::from_min_size(
        egui::pos2(used.right() + m.space(space::SM), buttons.top()),
        Vec2::new(m.px(VERSION_W), buttons.height()),
    );
    let font = m.font(TextRole::Small);
    let line = tr.t_args("new-song-exists", &[("song", existing.to_owned())]);
    let line = patmos_kit::ellipsize(ui, &line, font.clone(), note.width());
    let theme = ui.theme();
    patmos_kit::paint_text(
        ui,
        note,
        &line,
        font,
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
    for (rect, control, id, key, width, intent) in [
        (
            used,
            Control::UseExisting,
            "new-song-use",
            "new-song-use",
            USE_W,
            Intent::UseExisting,
        ),
        (
            version,
            Control::SaveAsVersion,
            "new-song-version",
            "new-song-as-version",
            VERSION_W,
            Intent::SaveAsVersion,
        ),
    ] {
        let label = tr.t(key);
        let mut at = place(ui, rect, id);
        let pressed = Button::new(&label)
            .variant(Variant::Secondary)
            .size(Size::Sm)
            .width(Width::Fixed(width))
            .enabled(control != Control::SaveAsVersion || state.can_save)
            .show(&mut at, m, id);
        if pressed.intent.is_some() {
            out.intents.push(intent);
        }
        out.controls.push((control, rect));
    }
}

/// A labelled field of one line. `Some`: what was typed.
fn line_field(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    id: &str,
    label: &str,
    hint: &str,
    value: &str,
) -> Option<String> {
    let field = Field {
        label,
        no_help: true,
        ..Field::default()
    };
    let mut text = value.to_owned();
    let mut form = place(ui, rect, id);
    let typed = field
        .show(
            &mut form,
            m,
            id,
            rect.width() / m.scale,
            size::CONTROL,
            |ui, control, invalid| {
                patmos_kit::edit_in(
                    ui,
                    m,
                    control,
                    TextInput {
                        text: &mut text,
                        hint,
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
    (typed == Some(TextIntent::Changed)).then_some(text)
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
            look: super::super::song_page::SlideLook::sample(),
            text: "Casa aberta\n\nO vento abre a porta",
            title: "Casa aberta",
            artist: "",
            title_line: true,
            author_line: false,
            tags: &[],
            slides: &[],
            lines: 2,
            targets: &targets,
            target: Some(0),
            can_save: true,
            confirm_discard: false,
            existing: None,
        };
        let pressed = run(&ready, vec![enter(egui::Modifiers::NONE)]);
        assert_eq!(pressed.intents, [Intent::SaveAndAdd]);
        let ctrl = run(&ready, vec![enter(egui::Modifiers::COMMAND)]);
        assert_eq!(ctrl.intents, [Intent::SaveAndAdd]);
        let empty = State {
            look: super::super::song_page::SlideLook::sample(),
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
            look: super::super::song_page::SlideLook::sample(),
            text: "",
            title: "",
            artist: "",
            title_line: true,
            author_line: false,
            tags: &[],
            slides: &[],
            lines: 2,
            targets: &targets,
            target: Some(0),
            can_save: false,
            confirm_discard: false,
            existing: None,
        };
        let tags = [(0, "Título".to_owned()), (1, "Autor".to_owned())];
        let full = State {
            look: super::super::song_page::SlideLook::sample(),
            text: "Casa aberta\n\nO vento abre a porta",
            title: "Casa aberta",
            artist: "Banda do Pátio",
            author_line: true,
            tags: &tags,
            target: None,
            can_save: true,
            existing: Some("Casa aberta · Banda do Pátio"),
            ..empty
        };
        let fixed = |controls: Vec<(Control, Rect)>| -> Vec<(Control, Rect)> {
            controls
                .into_iter()
                .filter(|(control, _)| {
                    !matches!(
                        control,
                        Control::Slide(_) | Control::UseExisting | Control::SaveAsVersion
                    )
                })
                .collect()
        };
        assert_eq!(fixed(render(&empty)), fixed(render(&full)));
    }
}
