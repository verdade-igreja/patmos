//! Part 05 draft: one song page in the centre column, and the "Nova música" paste page
//! (owner's answers, `docs/design/05-song/session.md`). Drawn inside the approved frame
//! (`bars.rs`): the run order stays on the left and the monitors on the right.
//!
//! The lyrics, title and artist are invented.

use eframe::egui::{self, Align2, Pos2, Rect, Stroke, StrokeKind, Vec2};
use patmos_kit::{
    Button, Cut, Field, Icon, IconButton, Metrics, SegmentIntent, Segmented, TextInput, TextRole,
    ThemeExt, Variant, Width, place, radius, size, space,
};

use super::super::view::live_slot_height;
use super::Screen;
use super::bars::{Middle, in_frame};
use super::centre_today::FRAMES;
use super::main_screen::{LIVE_SLIDE, fixture_cards, fixture_song};
use crate::i18n::Tr;

pub(super) const SCREEN: Screen = Screen {
    name: "song",
    states: &["page", "new"],
    frames: FRAMES,
    draw,
};

/// The page header: back, title, versions.
const HEADER_H: f32 = 48.0;
/// The foot: what was saved, and the way out.
const FOOT_H: f32 = 52.0;
/// The lyrics column at most; the rest goes to the arrangement and the slides.
const LYRICS_MAX_W: f32 = 420.0;
const LYRICS_SHARE: f32 = 0.46;
/// The Tom field.
const KEY_W: f32 = 64.0;
/// A section chip.
const CHIP_H: f32 = 28.0;
/// A slide picture is 16:9; its caption sits over it.
const SLIDE_CAPTION_H: f32 = 18.0;
/// Under this width (design points) a slide row holds three; over it, four.
const FOUR_UP_W: f32 = 520.0;
const PRONTO_W: f32 = 132.0;
const LINE_H: f32 = 20.0;
/// An arrangement row, and its name column.
const ARR_ROW_H: f32 = 28.0;
const ARR_NAME_W: f32 = 64.0;
const FOUND_ROW_H: f32 = 30.0;
/// A live slide row in the right column: its section, then its lines.
const LIVE_ROW_PAD: f32 = 6.0;
const LIVE_LINE_H: f32 = 16.0;

fn l<'s>(en: bool, pt: &'s str, english: &'s str) -> &'s str {
    if en { english } else { pt }
}

/// A section: its name and its lines.
struct Section {
    name: &'static str,
    lines: [&'static str; 4],
    count: usize,
}

fn sections(en: bool) -> [Section; 4] {
    if en {
        [
            Section {
                name: "Verse 1",
                lines: [
                    "The wind opens the door",
                    "and the house is at peace",
                    "A light on the table",
                    "waits for who will come",
                ],
                count: 4,
            },
            Section {
                name: "Chorus",
                lines: [
                    "Sing, house, sing",
                    "the day has come",
                    "There is bread in the room",
                    "and a place for us two",
                ],
                count: 4,
            },
            Section {
                name: "Verse 2",
                lines: [
                    "The light comes down the stairs",
                    "and stops at every door",
                    "No one is left outside",
                    "when the table is laid",
                ],
                count: 4,
            },
            Section {
                name: "Bridge",
                lines: [
                    "Open the window, let in",
                    "the morning come to stay",
                    "",
                    "",
                ],
                count: 2,
            },
        ]
    } else {
        [
            Section {
                name: "Verso 1",
                lines: [
                    "O vento abre a porta",
                    "e a casa fica em paz",
                    "Uma luz na mesa",
                    "espera quem chegar",
                ],
                count: 4,
            },
            Section {
                name: "Refrão",
                lines: [
                    "Canta, casa, canta",
                    "o dia já chegou",
                    "Há pão no meio da sala",
                    "e lugar para os dois",
                ],
                count: 4,
            },
            Section {
                name: "Verso 2",
                lines: [
                    "A luz desce a escada",
                    "e para em cada porta",
                    "Ninguém fica de fora",
                    "quando a mesa é posta",
                ],
                count: 4,
            },
            Section {
                name: "Ponte",
                lines: [
                    "Abre a janela, deixa entrar",
                    "a manhã que veio ficar",
                    "",
                    "",
                ],
                count: 2,
            },
        ]
    }
}

/// The arrangement: indexes into [`sections`].
const ORDER: [usize; 6] = [0, 1, 2, 1, 3, 1];
/// The chip the volunteer clicked: the second verse.
const CHOSEN_CHIP: usize = 2;

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let new = match state {
        "page" => false,
        "new" => true,
        other => panic!("design screen song has no state {other}"),
    };
    in_frame(ui, lang, true, false, true, |ui, middle, tr| {
        live_list(ui, middle, tr);
        if new {
            paste_page(ui, middle, tr);
        } else {
            song_page(ui, middle, tr);
        }
    });
}

/// The page's ground, header and foot. Returns the header, the body and the foot.
fn page_parts(ui: &egui::Ui, middle: Middle) -> (Rect, Rect, Rect) {
    let theme = ui.theme();
    let m = middle.metrics;
    let rect = middle.rect;
    ui.painter().rect_filled(rect, 0, theme.surface.bg);
    let mut cut = Cut::new(rect);
    let header = cut.top(m.px(HEADER_H));
    let foot = cut.bottom(m.px(FOOT_H));
    let edge = Stroke::new(1.0, theme.border.subtle);
    ui.painter()
        .hline(header.x_range(), header.bottom() - 0.5, edge);
    ui.painter().hline(foot.x_range(), foot.top() + 0.5, edge);
    (header, cut.rest(), foot)
}

/// "← Voltar | <title>" at the left of the header. Returns where the title ends.
fn header_left(
    ui: &mut egui::Ui,
    header: Rect,
    m: Metrics,
    en: bool,
    title: &str,
    author: Option<&str>,
) {
    let theme = ui.theme();
    let pad = m.space(space::LG);
    let back_w = 96.0;
    let back = Rect::from_min_size(
        Pos2::new(
            header.left() + pad,
            header.center().y - m.px(size::CONTROL) / 2.0,
        ),
        Vec2::new(m.px(back_w), m.px(size::CONTROL)),
    );
    let mut at = place(ui, back, "back");
    let _ = Button::new(l(en, "Voltar", "Back"))
        .variant(Variant::Ghost)
        .icon(Icon::CaretLeft)
        .width(Width::Fixed(back_w))
        .show(&mut at, m, "back");
    let x = back.right() + m.space(space::MD);
    ui.painter().vline(
        x,
        header.center().y - m.px(12.0)..=header.center().y + m.px(12.0),
        Stroke::new(1.0, theme.border.subtle),
    );
    let x = x + m.space(space::LG);
    let title_font = m.strong(TextRole::Title);
    let title_w = ui
        .painter()
        .layout_no_wrap(title.to_owned(), title_font.clone(), theme.text.primary)
        .size()
        .x;
    patmos_kit::paint_text(
        ui,
        Rect::from_min_max(Pos2::new(x, header.top()), header.max),
        title,
        title_font,
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
    let Some(author) = author else {
        return;
    };
    // Both are edited in place: a click turns them into a text box.
    let x = x + title_w + m.space(space::MD);
    let author_font = m.font(TextRole::Body);
    let author_w = ui
        .painter()
        .layout_no_wrap(author.to_owned(), author_font.clone(), theme.text.soft)
        .size()
        .x;
    patmos_kit::paint_text(
        ui,
        Rect::from_min_max(Pos2::new(x, header.top()), header.max),
        author,
        author_font,
        theme.text.soft,
        Align2::LEFT_CENTER,
    );
    let edge = patmos_kit::icon_size(m);
    let pencil = Rect::from_min_size(
        Pos2::new(
            x + author_w + m.space(space::SM),
            header.center().y - edge / 2.0,
        ),
        Vec2::splat(edge),
    );
    patmos_kit::paint_icon(ui, pencil, Icon::Pencil, m, theme.text.muted);
}

fn caption(ui: &egui::Ui, rect: Rect, m: Metrics, text: &str) {
    patmos_kit::paint_text(
        ui,
        rect,
        text,
        m.strong(TextRole::Caption),
        ui.theme().text.muted,
        Align2::LEFT_CENTER,
    );
}

fn text_field(ui: &mut egui::Ui, rect: Rect, m: Metrics, label: &str, value: &str, id: &str) {
    let field = Field {
        label,
        no_help: true,
        ..Field::default()
    };
    let mut text = value.to_owned();
    let mut form = place(ui, rect, id);
    let _ = field.show(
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
    );
}

/// A box of plain text, as the text area paints it. `[Verso]` lines are muted.
fn text_box(ui: &egui::Ui, rect: Rect, m: Metrics, lines: &[String]) {
    let theme = ui.theme();
    ui.painter().rect(
        rect,
        m.radius(radius::MD),
        theme.surface.control,
        Stroke::new(1.0, theme.border.control),
        StrokeKind::Inside,
    );
    let inner = rect.shrink(m.space(space::LG));
    let painter = ui.painter().with_clip_rect(inner);
    let mut y = inner.top();
    for line in lines {
        let muted = line.starts_with('[');
        let cell = Rect::from_min_size(
            Pos2::new(inner.left(), y),
            Vec2::new(inner.width(), m.px(LINE_H)),
        );
        if cell.top() > inner.bottom() {
            break;
        }
        let galley = painter.layout_no_wrap(
            line.clone(),
            m.font(TextRole::Body),
            if muted {
                theme.text.muted
            } else {
                theme.text.primary
            },
        );
        painter.galley(
            Pos2::new(cell.left(), cell.center().y - galley.size().y / 2.0),
            galley,
            theme.text.primary,
        );
        y += m.px(LINE_H);
    }
}

/// One section chip. `chosen` is blue; `add` is the "+" chip.
fn chip_width(ui: &egui::Ui, m: Metrics, label: &str) -> f32 {
    let w = ui
        .painter()
        .layout_no_wrap(
            label.to_owned(),
            m.font(TextRole::Small),
            ui.theme().text.primary,
        )
        .size()
        .x;
    w + m.space(space::LG) * 2.0
}

fn chip(ui: &egui::Ui, rect: Rect, m: Metrics, label: &str, chosen: bool) {
    let theme = ui.theme();
    let (fill, border, ink, font) = if chosen {
        (
            theme.accent.bg,
            theme.accent.base,
            theme.text.primary,
            m.strong(TextRole::Small),
        )
    } else {
        (
            theme.surface.control,
            theme.border.control,
            theme.text.soft,
            m.font(TextRole::Small),
        )
    };
    ui.painter().rect(
        rect,
        m.radius(radius::FULL),
        fill,
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    patmos_kit::paint_text(ui, rect, label, font, ink, Align2::CENTER_CENTER);
}

/// The arrangement: one row per section in order, its name and its first line. Rows are
/// dragged to reorder, and out to remove. Returns the height used.
fn arrangement(
    ui: &egui::Ui,
    area: Rect,
    m: Metrics,
    en: bool,
    rows: &[(&str, &str)],
    chosen: usize,
) -> f32 {
    let theme = ui.theme();
    let h = m.px(ARR_ROW_H);
    let gap = m.space(space::XXS);
    let mut y = area.top();
    for (i, (name, first)) in rows.iter().enumerate() {
        let rect = Rect::from_min_size(Pos2::new(area.left(), y), Vec2::new(area.width(), h));
        let on = i == chosen;
        ui.painter().rect(
            rect,
            m.radius(radius::MD),
            if on {
                theme.accent.bg
            } else {
                theme.surface.control
            },
            Stroke::new(
                1.0,
                if on {
                    theme.accent.base
                } else {
                    theme.border.subtle
                },
            ),
            StrokeKind::Inside,
        );
        // The grip.
        let grip_x = rect.left() + m.space(space::MD);
        for row in 0..3 {
            for col in 0..2 {
                ui.painter().circle_filled(
                    Pos2::new(
                        grip_x + col as f32 * m.px(4.0),
                        rect.center().y + (row as f32 - 1.0) * m.px(4.0),
                    ),
                    m.px(1.0),
                    theme.text.muted,
                );
            }
        }
        let text = Rect::from_min_max(
            Pos2::new(grip_x + m.px(4.0) + m.space(space::MD), rect.top()),
            Pos2::new(rect.right() - m.space(space::MD), rect.bottom()),
        );
        let name_w = m.px(ARR_NAME_W);
        patmos_kit::paint_text(
            ui,
            Rect::from_min_size(text.min, Vec2::new(name_w, text.height())),
            name,
            m.strong(TextRole::Small),
            theme.text.primary,
            Align2::LEFT_CENTER,
        );
        let first_rect = Rect::from_min_max(Pos2::new(text.left() + name_w, text.top()), text.max);
        let first = patmos_kit::ellipsize(ui, first, m.font(TextRole::Small), first_rect.width());
        patmos_kit::paint_text(
            ui,
            first_rect,
            &first,
            m.font(TextRole::Small),
            if on {
                theme.text.soft
            } else {
                theme.text.muted
            },
            Align2::LEFT_CENTER,
        );
        y += h + gap;
    }
    let add = Rect::from_min_size(Pos2::new(area.left(), y), Vec2::new(area.width(), h));
    patmos_kit::paint_text(
        ui,
        add.shrink2(Vec2::new(m.space(space::MD), 0.0)),
        l(en, "+  Adicionar seção", "+  Add section"),
        m.font(TextRole::Small),
        theme.accent.light,
        Align2::LEFT_CENTER,
    );
    add.bottom() - area.top()
}

/// One slide as it will look, with "n · Section" over it.
fn slide(ui: &egui::Ui, rect: Rect, m: Metrics, caption_text: &str, text: &str, outlined: bool) {
    let theme = ui.theme();
    let cap = Rect::from_min_size(rect.min, Vec2::new(rect.width(), m.px(SLIDE_CAPTION_H)));
    patmos_kit::paint_text(
        ui,
        cap,
        caption_text,
        m.strong(TextRole::Caption),
        if outlined {
            theme.accent.light
        } else {
            theme.text.muted
        },
        Align2::LEFT_CENTER,
    );
    let pic = Rect::from_min_max(Pos2::new(rect.left(), cap.bottom()), rect.max);
    ui.painter().rect(
        pic,
        m.radius(radius::SM),
        theme.surface.backdrop,
        Stroke::new(
            if outlined { 2.0 } else { 1.0 },
            if outlined {
                theme.accent.base
            } else {
                theme.border.subtle
            },
        ),
        StrokeKind::Inside,
    );
    patmos_kit::paint_text(
        ui,
        pic.shrink(m.space(space::XS)),
        text,
        m.font(TextRole::Caption),
        theme.text.primary,
        Align2::CENTER_CENTER,
    );
}

/// A grid of slides from `rest` down, as many rows as fit. `slides` are (caption, text, lit).
fn slide_grid(ui: &egui::Ui, area: Rect, m: Metrics, slides: &[(String, String, bool)]) {
    let across = if area.width() / m.scale > FOUR_UP_W {
        4
    } else {
        3
    };
    let gap = m.space(space::MD);
    let w = (area.width() - gap * (across as f32 - 1.0)) / across as f32;
    let h = m.px(SLIDE_CAPTION_H) + w * 9.0 / 16.0;
    let clip = ui.painter().clip_rect();
    for (i, (cap, text, lit)) in slides.iter().enumerate() {
        let col = i % across;
        let row = i / across;
        let rect = Rect::from_min_size(
            Pos2::new(
                area.left() + col as f32 * (w + gap),
                area.top() + row as f32 * (h + gap),
            ),
            Vec2::new(w, h),
        );
        if rect.bottom() > area.bottom() || !clip.intersects(rect) {
            break;
        }
        slide(ui, rect, m, cap, text, *lit);
    }
}

fn song_page(ui: &mut egui::Ui, middle: Middle, tr: &Tr) {
    let en = tr.lang() == "en";
    let m = middle.metrics;
    let theme = ui.theme();
    let (header, body, foot) = page_parts(ui, middle);
    let title = l(en, "Casa aberta", "Open house");
    header_left(
        ui,
        header,
        m,
        en,
        title,
        Some(l(en, "Banda do Pátio", "The Yard Band")),
    );

    // Versions, then the page menu, at the right of the header.
    let pad = m.space(space::LG);
    let dots = Rect::from_min_size(
        Pos2::new(
            header.right() - pad - m.px(size::CONTROL),
            header.center().y - m.px(size::CONTROL) / 2.0,
        ),
        Vec2::splat(m.px(size::CONTROL)),
    );
    let mut at = place(ui, dots, "dots");
    let _ = IconButton::new(Icon::Dots, l(en, "Mais", "More"))
        .variant(Variant::Ghost)
        .show(&mut at, m, "dots");
    let versions = [l(en, "Original", "Original"), l(en, "Acústica", "Acoustic")];
    let mut x = dots.left() - m.space(space::LG);
    let plus = Rect::from_min_size(
        Pos2::new(x - m.px(CHIP_H), header.center().y - m.px(CHIP_H) / 2.0),
        Vec2::splat(m.px(CHIP_H)),
    );
    chip(ui, plus, m, "+", false);
    x = plus.left() - m.space(space::SM);
    for (i, v) in versions.iter().enumerate().rev() {
        let w = chip_width(ui, m, v);
        let r = Rect::from_min_size(
            Pos2::new(x - w, header.center().y - m.px(CHIP_H) / 2.0),
            Vec2::new(w, m.px(CHIP_H)),
        );
        chip(ui, r, m, v, i == 1);
        x = r.left() - m.space(space::SM);
    }

    // Foot: saved, and Pronto.
    let inner_foot = foot.shrink2(Vec2::new(pad, 0.0));
    patmos_kit::paint_text(
        ui,
        inner_foot,
        l(
            en,
            "Alterações salvas  ·  Ctrl+Z desfaz",
            "Changes saved  ·  Ctrl+Z undoes",
        ),
        m.font(TextRole::Small),
        theme.text.muted,
        Align2::LEFT_CENTER,
    );
    let pronto = Rect::from_min_size(
        Pos2::new(
            inner_foot.right() - m.px(PRONTO_W),
            foot.center().y - m.px(size::CONTROL) / 2.0,
        ),
        Vec2::new(m.px(PRONTO_W), m.px(size::CONTROL)),
    );
    let mut at = place(ui, pronto, "done");
    let _ = Button::new(l(en, "Pronto", "Done"))
        .variant(Variant::Default)
        .key("Esc")
        .width(Width::Fixed(PRONTO_W))
        .show(&mut at, m, "done");

    // Body: lyrics | arrangement and slides. Title and artist live in the header.
    let body = body.shrink2(Vec2::new(pad, m.space(space::LG)));
    let cut = Cut::new(body);
    let rest = cut.rest();
    let lyrics_w = (rest.width() * LYRICS_SHARE).min(m.px(LYRICS_MAX_W));
    let left = Rect::from_min_size(rest.min, Vec2::new(lyrics_w, rest.height()));
    let right = Rect::from_min_max(
        Pos2::new(left.right() + m.space(space::XL), rest.top()),
        rest.max,
    );

    // Lyrics, with "Estrofe · 2 linhas · 3 · 4" under them.
    let all = sections(en);
    let mut lines: Vec<String> = Vec::new();
    for (i, s) in all.iter().enumerate() {
        if i > 0 {
            lines.push(String::new());
        }
        lines.push(format!("[{}]", s.name));
        lines.extend(s.lines[..s.count].iter().map(|x| (*x).to_owned()));
    }
    let mut lc = Cut::new(left);
    let split = lc.bottom(m.px(size::CONTROL));
    let _ = lc.bottom(m.space(space::MD));
    text_box(ui, lc.rest(), m, &lines);
    let labels = [
        l(en, "Estrofe", "Stanza"),
        l(en, "2 linhas", "2 lines"),
        "3",
        "4",
    ];
    let mut at = place(ui, split, "split");
    let _: Option<SegmentIntent> = patmos_kit::segmented(
        &mut at,
        m,
        "split",
        Segmented {
            labels: &labels,
            selected: 1,
            enabled: true,
            width: split.width() / m.scale,
        },
    )
    .intent;

    // The arrangement chips, then the slides.
    let mut rc = Cut::new(right);
    caption(
        ui,
        rc.top(m.px(size::CAPTION_H)),
        m,
        l(
            en,
            "ARRANJO  ·  ARRASTE PARA MUDAR",
            "ARRANGEMENT  ·  DRAG TO CHANGE",
        ),
    );
    let _ = rc.top(m.space(space::XS));
    let rows: Vec<(&str, &str)> = ORDER
        .iter()
        .map(|&i| (all[i].name, all[i].lines[0]))
        .collect();
    let used = arrangement(ui, rc.rest(), m, en, &rows, CHOSEN_CHIP);
    let _ = rc.top(used + m.space(space::LG));
    let mut slides: Vec<(String, String, bool)> = Vec::new();
    for (chip_i, &si) in ORDER.iter().enumerate() {
        let s = &all[si];
        for pair in s.lines[..s.count].chunks(2) {
            let n = slides.len() + 1;
            slides.push((
                format!("{n} · {}", s.name),
                pair.join("\n"),
                chip_i == CHOSEN_CHIP,
            ));
        }
    }
    caption(
        ui,
        rc.top(m.px(size::CAPTION_H)),
        m,
        &format!("SLIDES  ·  {}", slides.len()),
    );
    let _ = rc.top(m.space(space::XS));
    slide_grid(ui, rc.rest(), m, &slides);
}

fn paste_page(ui: &mut egui::Ui, middle: Middle, tr: &Tr) {
    let en = tr.lang() == "en";
    let m = middle.metrics;
    let theme = ui.theme();
    let (header, body, foot) = page_parts(ui, middle);
    header_left(ui, header, m, en, l(en, "Nova música", "New song"), None);
    let pad = m.space(space::LG);

    // Where it goes: the section the run order's "Adicionar" came from.
    let target_w = 220.0;
    let target = Rect::from_min_size(
        Pos2::new(
            header.right() - pad - m.px(target_w),
            header.center().y - m.px(size::CONTROL) / 2.0,
        ),
        Vec2::new(m.px(target_w), m.px(size::CONTROL)),
    );
    let mut at = place(ui, target, "target");
    let _ = Button::new(l(en, "Adicionando em Louvor", "Adding to Worship"))
        .variant(Variant::Outline)
        .icon(Icon::CaretDown)
        .width(Width::Fixed(target_w))
        .show(&mut at, m, "target");

    // Foot: Esc discards; save only, or save and add.
    let inner_foot = foot.shrink2(Vec2::new(pad, 0.0));
    patmos_kit::paint_text(
        ui,
        inner_foot,
        l(en, "Esc descarta.", "Esc discards."),
        m.font(TextRole::Small),
        theme.text.muted,
        Align2::LEFT_CENTER,
    );
    let main_w = 260.0;
    let only_w = 112.0;
    let main = Rect::from_min_size(
        Pos2::new(
            inner_foot.right() - m.px(main_w),
            foot.center().y - m.px(size::CONTROL) / 2.0,
        ),
        Vec2::new(m.px(main_w), m.px(size::CONTROL)),
    );
    let only = Rect::from_min_size(
        Pos2::new(main.left() - m.space(space::MD) - m.px(only_w), main.top()),
        Vec2::new(m.px(only_w), main.height()),
    );
    let mut at = place(ui, only, "only");
    let _ = Button::new(l(en, "Só salvar", "Save only"))
        .width(Width::Fixed(only_w))
        .show(&mut at, m, "only");
    let mut at = place(ui, main, "main");
    let _ = Button::new(l(
        en,
        "Salvar e adicionar em Louvor",
        "Save and add to Worship",
    ))
    .variant(Variant::Default)
    .key("↵")
    .width(Width::Fixed(main_w))
    .show(&mut at, m, "main");

    // Body: 1 paste | 2 check.
    let body = body.shrink2(Vec2::new(pad, m.space(space::LG)));
    let lyrics_w = (body.width() * LYRICS_SHARE).min(m.px(LYRICS_MAX_W));
    let left = Rect::from_min_size(body.min, Vec2::new(lyrics_w, body.height()));
    let right = Rect::from_min_max(
        Pos2::new(left.right() + m.space(space::XL), body.top()),
        body.max,
    );
    let all = sections(en);

    let mut lc = Cut::new(left);
    caption(
        ui,
        lc.top(m.px(size::CAPTION_H)),
        m,
        l(en, "1   COLE A LETRA", "1   PASTE THE LYRICS"),
    );
    let _ = lc.top(m.space(space::XS));
    let mut pasted: Vec<String> =
        vec![l(en, "Casa aberta", "Open house").to_owned(), String::new()];
    pasted.extend(all[0].lines.iter().map(|x| (*x).to_owned()));
    pasted.push(String::new());
    pasted.push(l(en, "Refrão:", "Chorus:").to_owned());
    pasted.extend(all[1].lines.iter().map(|x| (*x).to_owned()));
    pasted.push(String::new());
    pasted.push(format!("{}…", all[0].lines[0]));
    text_box(ui, lc.rest(), m, &pasted);

    let mut rc = Cut::new(right);
    caption(
        ui,
        rc.top(m.px(size::CAPTION_H)),
        m,
        l(en, "2   CONFIRA", "2   CHECK"),
    );
    let _ = rc.top(m.space(space::XS));
    let fields_h = m.px(Field {
        no_help: true,
        ..Field::default()
    }
    .height(size::CONTROL));
    let row = rc.top(fields_h);
    let gap = m.space(space::LG);
    let r_title = Rect::from_min_size(
        row.min,
        Vec2::new(row.width() - m.px(KEY_W) - gap, row.height()),
    );
    let r_key = Rect::from_min_max(Pos2::new(r_title.right() + gap, row.top()), row.max);
    text_field(
        ui,
        r_title,
        m,
        l(en, "Título (da 1ª linha)", "Title (from line 1)"),
        l(en, "Casa aberta", "Open house"),
        "title",
    );
    text_field(ui, r_key, m, l(en, "Tom", "Key"), "", "key");
    let _ = rc.top(m.space(space::LG));
    caption(
        ui,
        rc.top(m.px(size::CAPTION_H)),
        m,
        l(en, "SEÇÕES ENCONTRADAS", "SECTIONS FOUND"),
    );
    let found = [
        (
            all[0].name.to_owned(),
            l(en, "4 linhas", "4 lines").to_owned(),
        ),
        (
            all[1].name.to_owned(),
            l(en, "4 linhas", "4 lines").to_owned(),
        ),
        (
            all[0].name.to_owned(),
            l(en, "repete o Verso 1", "repeats Verse 1").to_owned(),
        ),
    ];
    for (name, detail) in &found {
        let r = rc.top(m.px(FOUND_ROW_H));
        let inner = r.shrink2(Vec2::new(m.space(space::MD), 0.0));
        patmos_kit::paint_text(
            ui,
            inner,
            name,
            m.font(TextRole::Body),
            theme.text.primary,
            Align2::LEFT_CENTER,
        );
        patmos_kit::paint_text(
            ui,
            inner,
            detail,
            m.font(TextRole::Small),
            theme.text.muted,
            Align2::RIGHT_CENTER,
        );
        ui.painter().hline(
            r.x_range(),
            r.bottom() - 0.5,
            Stroke::new(1.0, theme.border.subtle),
        );
    }
    let _ = rc.top(m.space(space::LG));
    caption(
        ui,
        rc.top(m.px(size::CAPTION_H)),
        m,
        l(
            en,
            "FICA ASSIM  ·  2 LINHAS POR SLIDE",
            "IT WILL LOOK LIKE THIS  ·  2 LINES A SLIDE",
        ),
    );
    let _ = rc.top(m.space(space::XS));
    let mut slides = Vec::new();
    for &si in &[0usize, 1, 0] {
        let s = &all[si];
        for pair in s.lines[..s.count].chunks(2) {
            let n = slides.len() + 1;
            slides.push((format!("{n} · {}", s.name), pair.join("\n"), false));
        }
    }
    slide_grid(ui, rc.rest(), m, &slides);
}

/// Under Programa, the live song's slides as text rows instead of the Próximo picture (owner,
/// 2026-12-17): the one on the wall in amber, a click puts any other up. While a page covers
/// the centre this is how the song keeps running, with Alt + ↓ / Alt + ↑.
fn live_list(ui: &egui::Ui, middle: Middle, tr: &Tr) {
    let theme = ui.theme();
    let m = middle.inner;
    let side = middle.side;
    let en = tr.lang() == "en";
    let top = side.top() + live_slot_height(side.width(), m);
    let area = Rect::from_min_max(Pos2::new(side.left(), top), side.max);
    ui.painter().rect_filled(area, 0, theme.surface.bg);
    let pad = m.space(space::MD);
    let inner = area.shrink2(Vec2::new(pad, 0.0));
    let mut cut = Cut::new(inner);
    let _ = cut.top(m.space(space::SM));
    let song = fixture_song(en);
    let cards = fixture_cards(tr, &song, Some(LIVE_SLIDE));
    let head = cut.top(m.px(size::CAPTION_H));
    patmos_kit::paint_text(
        ui,
        head,
        &song.title,
        m.strong(TextRole::Small),
        theme.text.soft,
        Align2::LEFT_CENTER,
    );
    patmos_kit::paint_text(
        ui,
        head,
        &format!("{} / {}", LIVE_SLIDE + 1, cards.len()),
        m.font(TextRole::Small),
        theme.text.muted,
        Align2::RIGHT_CENTER,
    );
    let _ = cut.top(m.space(space::XS));
    for card in &cards {
        let lines: Vec<&str> = card.text.lines().collect();
        let h = m.px(LIVE_ROW_PAD) * 2.0
            + m.px(size::CAPTION_H)
            + m.px(LIVE_LINE_H) * lines.len() as f32;
        let row = cut.top(h);
        let (fill, border) = if card.live {
            (theme.warm_fill, theme.emphasis)
        } else {
            (theme.surface.card, theme.border.subtle)
        };
        ui.painter().rect(
            row,
            m.radius(radius::MD),
            fill,
            Stroke::new(if card.live { 2.0 } else { 1.0 }, border),
            StrokeKind::Inside,
        );
        let text = row.shrink2(Vec2::new(m.space(space::MD), m.px(LIVE_ROW_PAD)));
        let mut rc = Cut::new(text);
        patmos_kit::paint_text(
            ui,
            rc.top(m.px(size::CAPTION_H)),
            &card.heading,
            m.strong(TextRole::Caption),
            if card.live {
                theme.emphasis
            } else {
                theme.text.muted
            },
            Align2::LEFT_CENTER,
        );
        for line in lines {
            let r = rc.top(m.px(LIVE_LINE_H));
            let shown = patmos_kit::ellipsize(ui, line, m.font(TextRole::Small), r.width());
            patmos_kit::paint_text(
                ui,
                r,
                &shown,
                m.font(TextRole::Small),
                theme.text.primary,
                Align2::LEFT_CENTER,
            );
        }
        let _ = cut.top(m.space(space::XS));
    }
    let _ = en;
}
