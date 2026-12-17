//! Part 11 draft: the Emet page and the Fundo animado page (today "Plugins"), drawn from a
//! fixture for the design screen `plugins`. It paints one still frame and pushes no intents.
//!
//! What changes from today (`settings.rs` `emet` and `plugins`), per the critique
//! (`docs/design/11-plugins/critique.md`) and the owner's answers of 2026-12-17:
//! - Emet has two states. Not connected: the address, an access key and one blue "Conectar".
//!   Connected: "Conectado a <igreja>" with "Desconectar"; no key field, no church field (the
//!   key says which church it is). The services are rows, and one blue "Usar este culto" brings
//!   the lyrics, the media and the run order together. "Só as letras" stays as a quiet button.
//!   The status line and the action bar are always reserved; buttons disable, never vanish.
//! - Fundo animado is a grid of ready backgrounds with their picture, and a quick panel on the
//!   right. A click selects a tile (blue outline); the panel shows it large with its two colours
//!   as swatches. "Usar agora" puts it live at once; if a colour changed, it first saves a
//!   variation ("Raios de luz · roxo") and leaves the original alone. Three clicks in a service:
//!   tile, colour, Usar agora. The live tile has the amber outline. "Desligar" turns the
//!   generated background off. Each tile's menu holds Editar…, Favorito, Exportar vídeo… and
//!   Apagar; "Todos os ajustes…" in the panel opens the editor with every control.
//! - The editor is its own view behind "Editar…": a large preview, the scene, colour swatches
//!   (no hex codes), Brilho, Movimento and the name. "Usar agora" is the one blue action.
//!
//! The design screen paints a stand-in for each background: a gradient from its field colour
//! to its accent. The app paints the real picture in the same rectangle.

use eframe::egui::{self, Align2, Color32, CornerRadius, Pos2, Rect, Stroke, StrokeKind, Vec2};
use patmos_kit::{
    Button, Cut, Field, Icon, IconButton, Metrics, SegmentIntent, Segmented, Size, Slider,
    TextInput, TextRole, ThemeExt, Variant, Width, place, size, space,
};

use super::centre_design::{Entry, menu_at};

/// The widest a form column gets, at scale 1. Wider panels leave the rest empty on the right.
pub(crate) const FORM_W: f32 = 720.0;
/// A service row.
pub(crate) const SERVICE_H: f32 = size::ROW;
/// The status line over the action bar, and under a form.
pub(crate) const STATUS_H: f32 = 22.0;
/// The bar at the bottom of the Emet page: status and the two actions.
pub(crate) const BAR_H: f32 = size::CONTROL + 2.0 * space::MD;
/// The connected summary card.
pub(crate) const SUMMARY_H: f32 = 64.0;
/// How many coming services the Emet list has room for.
pub(crate) const SERVICE_ROWS: usize = 6;
/// The Connect button.
pub(crate) const CONNECT_W: f32 = 160.0;
/// The Disconnect button in the summary card.
pub(crate) const DISCONNECT_W: f32 = 132.0;
/// The date column of a service row.
pub(crate) const WHEN_W: f32 = 180.0;
/// A pill's width.
pub(crate) const PILL_W: f32 = 64.0;
/// The progress bar, and the ring around a chosen swatch.
pub(crate) const THIN: f32 = 3.0;
/// The live dot in the background page's head.
pub(crate) const DOT: f32 = 8.0;
/// The "Other…" button after the swatches.
pub(crate) const OTHER_W: f32 = 72.0;
/// The words at the ends of a slider.
pub(crate) const END_W: f32 = 56.0;
/// The filter row: All, Favourites and the six families, 92 each.
pub(crate) const FILTER_W: f32 = 736.0;
/// Background tiles per row, and the name row under a tile's picture.
pub(crate) const TILE_COLUMNS: usize = 4;
pub(crate) const TILE_NAME_H: f32 = 28.0;
/// The live outline, as on Programa.
pub(crate) const LIVE_STROKE: f32 = 2.0;
/// A small pill ("Ao vivo", "próximo").
pub(crate) const PILL_H: f32 = 18.0;
/// The editor's right column.
pub(crate) const EDIT_W: f32 = 380.0;
/// A colour swatch.
pub(crate) const SWATCH: f32 = 28.0;

/// One page of the draft.
pub(crate) enum Draft {
    Emet(EmetDraft),
    Fundo(FundoDraft),
    Edit(EditDraft),
}

pub(crate) enum Connection {
    /// The address as typed, whether a key is typed, and the failure of the last try.
    Not {
        address: String,
        key: bool,
        busy: bool,
    },
    /// The church the key belongs to and the host, without "https://".
    Yes { church: String, host: String },
}

#[derive(Clone)]
pub(crate) enum Status {
    None,
    Quiet(String),
    /// What runs, and how far it got (0 to 1).
    Working(String, f32),
    Done(String),
    Failed(String),
}

pub(crate) struct Service {
    pub name: String,
    pub when: String,
    /// The next service from now.
    pub next: bool,
}

pub(crate) struct EmetDraft {
    pub connection: Connection,
    pub services: Vec<Service>,
    pub chosen: Option<usize>,
    pub status: Status,
}

pub(crate) struct Look {
    pub name: String,
    pub field: Color32,
    pub accent: Color32,
    pub favorite: bool,
}

pub(crate) struct FundoDraft {
    pub looks: Vec<Look>,
    /// The tile on the output, when the generated background is on.
    pub live: Option<usize>,
    /// The filter: 0 all, 1 favourites, then the colour families.
    pub filter: usize,
    /// The tile whose menu is open.
    pub menu: Option<usize>,
    /// The tile the quick panel works on.
    pub selected: usize,
    /// The quick panel's swatches and which are chosen. A choice that differs from the tile's
    /// own colours makes "Usar agora" save a variation.
    pub fields: Vec<Color32>,
    pub field: usize,
    pub accents: Vec<Color32>,
    pub accent: usize,
    pub changed: bool,
}

pub(crate) struct EditDraft {
    pub look: Look,
    pub scene: String,
    pub fields: Vec<Color32>,
    pub field: usize,
    pub accents: Vec<Color32>,
    pub accent: usize,
    pub brightness: f32,
    pub motion: f32,
    pub live: bool,
}

/// Draws `draft` in `rect`, the body of the topic panel.
pub(crate) fn body(ui: &mut egui::Ui, rect: Rect, metrics: Metrics, en: bool, draft: &Draft) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let mut child = place(ui, rect, "settings-draft");
    child.set_clip_rect(rect);
    let l = |pt: &'static str, e: &'static str| if en { e } else { pt };
    match draft {
        Draft::Emet(page) => emet(&mut child, rect, metrics, &l, page),
        Draft::Fundo(page) => fundo(&mut child, rect, metrics, &l, page),
        Draft::Edit(page) => edit(&mut child, rect, metrics, &l, page),
    }
}

type Words<'a> = dyn Fn(&'static str, &'static str) -> &'static str + 'a;

// ---------------------------------------------------------------------------------------------
// Emet

fn emet(ui: &mut egui::Ui, rect: Rect, metrics: Metrics, l: &Words<'_>, page: &EmetDraft) {
    let width = rect.width().min(metrics.px(FORM_W));
    let column = Rect::from_min_size(rect.min, Vec2::new(width, rect.height()));
    match &page.connection {
        Connection::Not { address, key, busy } => {
            emet_connect(ui, column, metrics, l, address, *key, *busy, &page.status);
        }
        Connection::Yes { church, host } => {
            emet_connected(ui, column, metrics, l, church, host, page);
        }
    }
}

#[allow(
    clippy::too_many_arguments,
    reason = "a draft: one call site, plain values"
)]
fn emet_connect(
    ui: &mut egui::Ui,
    column: Rect,
    metrics: Metrics,
    l: &Words<'_>,
    address: &str,
    key: bool,
    busy: bool,
    status: &Status,
) {
    let theme = ui.theme();
    let mut cut = Cut::new(column);
    let intro = cut.top(metrics.px(size::ROW));
    patmos_kit::paint_text(
        ui,
        intro,
        l(
            "Ligue o Patmos ao Emet para trazer os cultos, as letras e a mídia.",
            "Connect Patmos to Emet to bring in the services, lyrics and media.",
        ),
        metrics.font(TextRole::Body),
        theme.text.soft,
        Align2::LEFT_CENTER,
    );
    let field = Field {
        label: l("Endereço do Emet", "Emet address"),
        help: Some(l(
            "Quem cuida do Emet sabe o endereço.",
            "Whoever looks after Emet knows the address.",
        )),
        ..Field::default()
    };
    let at = cut.top(metrics.px(field.height(size::CONTROL)));
    let mut text = address.to_owned();
    let mut form = place(ui, at, "address");
    let _ = field.show(
        &mut form,
        metrics,
        "address",
        at.width() / metrics.scale,
        size::CONTROL,
        |ui, control, invalid| {
            patmos_kit::edit_in(
                ui,
                metrics,
                control,
                TextInput {
                    text: &mut text,
                    hint: "https://emet.example.org",
                    enabled: !busy,
                    on: false,
                    width: control.width() / metrics.scale,
                    password: false,
                    number: false,
                    focus: false,
                    select_all: false,
                    invalid,
                },
            )
        },
    );
    let _ = cut.top(metrics.space(space::MD));
    let field = Field {
        label: l("Chave de acesso", "Access key"),
        help: Some(l(
            "No Emet: Perfil > Chaves de acesso. A chave já diz qual é a igreja.",
            "In Emet: Profile > Access keys. The key already says which church it is.",
        )),
        ..Field::default()
    };
    let at = cut.top(metrics.px(field.height(size::CONTROL)));
    let mut text = if key {
        "invented-key-0000".to_owned()
    } else {
        String::new()
    };
    let mut form = place(ui, at, "key");
    let _ = field.show(
        &mut form,
        metrics,
        "key",
        at.width() / metrics.scale,
        size::CONTROL,
        |ui, control, invalid| {
            patmos_kit::edit_in(
                ui,
                metrics,
                control,
                TextInput {
                    text: &mut text,
                    hint: l("Cole a chave aqui", "Paste the key here"),
                    enabled: !busy,
                    on: false,
                    width: control.width() / metrics.scale,
                    password: true,
                    number: false,
                    focus: false,
                    select_all: false,
                    invalid,
                },
            )
        },
    );
    let _ = cut.top(metrics.space(space::MD));
    let line = cut.top(metrics.px(STATUS_H));
    status_line(ui, line, metrics, status);
    let _ = cut.top(metrics.space(space::SM));
    let row = cut.top(metrics.px(size::CONTROL));
    let button = Rect::from_min_size(row.min, Vec2::new(metrics.px(CONNECT_W), row.height()));
    let mut at = place(ui, button, "connect");
    let _ = Button::new(l("Conectar", "Connect"))
        .variant(Variant::Default)
        .width(Width::Fixed(CONNECT_W))
        .enabled(!busy && key && !address.is_empty())
        .show(&mut at, metrics, "connect");
}

fn emet_connected(
    ui: &mut egui::Ui,
    column: Rect,
    metrics: Metrics,
    l: &Words<'_>,
    church: &str,
    host: &str,
    page: &EmetDraft,
) {
    let theme = ui.theme();
    let mut cut = Cut::new(column);
    // The summary: who Patmos talks to, and the way out.
    let summary = cut.top(metrics.px(SUMMARY_H));
    let _ = patmos_kit::Card::new().show(ui, metrics, summary, "summary", |ui, inner| {
        let icon_w = metrics.px(size::ICON);
        let icon = Rect::from_center_size(
            Pos2::new(inner.left() + icon_w * 0.5, inner.center().y),
            Vec2::splat(icon_w),
        );
        patmos_kit::paint_icon(ui, icon, Icon::CheckCircle, metrics, theme.status.good);
        let button_w = metrics.px(DISCONNECT_W);
        let text = Rect::from_min_max(
            Pos2::new(icon.right() + metrics.space(space::MD), inner.top()),
            Pos2::new(
                inner.right() - button_w - metrics.space(space::MD),
                inner.bottom(),
            ),
        );
        let (top, bottom) = split_h(text, 0.5);
        let connected = if l("pt", "en") == "en" {
            format!("Connected to {church}")
        } else {
            format!("Conectado a {church}")
        };
        patmos_kit::paint_text(
            ui,
            top,
            &connected,
            metrics.strong(TextRole::Body),
            theme.text.primary,
            Align2::LEFT_CENTER,
        );
        let detail = format!(
            "{host} · {}",
            l("O Patmos só lê do Emet.", "Patmos only reads from Emet.")
        );
        patmos_kit::paint_text(
            ui,
            bottom,
            &detail,
            metrics.font(TextRole::Small),
            theme.text.muted,
            Align2::LEFT_CENTER,
        );
        let button = Rect::from_min_size(
            Pos2::new(
                inner.right() - button_w,
                inner.center().y - metrics.px(size::CONTROL_SM) * 0.5,
            ),
            Vec2::new(button_w, metrics.px(size::CONTROL_SM)),
        );
        let mut at = place(ui, button, "disconnect");
        let _ = Button::new(l("Desconectar", "Disconnect"))
            .variant(Variant::Outline)
            .size(Size::Sm)
            .width(Width::Fixed(132.0))
            .show(&mut at, metrics, "disconnect");
    });
    let _ = cut.top(metrics.space(space::LG));
    let heading = cut.top(metrics.px(size::CAPTION_H));
    patmos_kit::paint_text(
        ui,
        heading,
        l("Próximos cultos", "Coming services"),
        metrics.strong(TextRole::Caption),
        theme.text.soft,
        Align2::LEFT_CENTER,
    );
    let _ = cut.top(metrics.space(space::XS));
    // The list has room for a fixed number of services and the bar sits right under it,
    // so the actions stay in one place whatever the list holds.
    let list = cut.top(
        SERVICE_ROWS as f32 * metrics.px(SERVICE_H)
            + (SERVICE_ROWS as f32 - 1.0) * metrics.space(space::XS),
    );
    let _ = cut.top(metrics.space(space::MD));
    let bar = cut.top(metrics.px(BAR_H + STATUS_H));
    if page.services.is_empty() {
        patmos_kit::paint_text(
            ui,
            Rect::from_min_size(list.min, Vec2::new(list.width(), metrics.px(SERVICE_H))),
            l(
                "Nenhum culto nas próximas semanas no Emet.",
                "No services in the coming weeks in Emet.",
            ),
            metrics.font(TextRole::Body),
            theme.text.muted,
            Align2::LEFT_CENTER,
        );
    }
    let row_h = metrics.px(SERVICE_H);
    let gap = metrics.space(space::XS);
    for (index, service) in page.services.iter().enumerate() {
        let top = list.top() + index as f32 * (row_h + gap);
        if top + row_h > list.bottom() {
            break;
        }
        let row = Rect::from_min_size(Pos2::new(list.left(), top), Vec2::new(list.width(), row_h));
        service_row(ui, row, metrics, l, service, page.chosen == Some(index));
    }
    // The bar: the status over the two actions.
    let (line, actions) = (
        Rect::from_min_size(bar.min, Vec2::new(bar.width(), metrics.px(STATUS_H))),
        Rect::from_min_max(
            Pos2::new(bar.left(), bar.top() + metrics.px(STATUS_H)),
            bar.max,
        ),
    );
    status_line(ui, line, metrics, &page.status);
    let busy = matches!(page.status, Status::Working(..));
    let row = Rect::from_min_max(
        Pos2::new(
            actions.left(),
            actions.center().y - metrics.px(size::CONTROL) * 0.5,
        ),
        Pos2::new(
            actions.right(),
            actions.center().y + metrics.px(size::CONTROL) * 0.5,
        ),
    );
    let use_w = 200.0;
    let lyrics_w = 160.0;
    let use_rect = Rect::from_min_size(
        Pos2::new(row.right() - metrics.px(use_w), row.top()),
        Vec2::new(metrics.px(use_w), row.height()),
    );
    let lyrics_rect = Rect::from_min_size(
        Pos2::new(
            use_rect.left() - metrics.space(space::MD) - metrics.px(lyrics_w),
            row.top(),
        ),
        Vec2::new(metrics.px(lyrics_w), row.height()),
    );
    let mut at = place(ui, lyrics_rect, "lyrics-only");
    let _ = Button::new(l("Só as letras", "Lyrics only"))
        .variant(Variant::Outline)
        .width(Width::Fixed(lyrics_w))
        .enabled(!busy)
        .show(&mut at, metrics, "lyrics-only");
    let mut at = place(ui, use_rect, "use-service");
    let _ = Button::new(l("Usar este culto", "Use this service"))
        .variant(Variant::Default)
        .width(Width::Fixed(use_w))
        .enabled(!busy && page.chosen.is_some())
        .show(&mut at, metrics, "use-service");
    let hint = Rect::from_min_max(
        Pos2::new(row.left(), row.top()),
        Pos2::new(lyrics_rect.left() - metrics.space(space::MD), row.bottom()),
    );
    patmos_kit::paint_text(
        ui,
        hint,
        l(
            "Traz as letras, a mídia e o roteiro deste culto.",
            "Brings this service's lyrics, media and run order.",
        ),
        metrics.font(TextRole::Small),
        theme.text.muted,
        Align2::LEFT_CENTER,
    );
}

fn service_row(
    ui: &mut egui::Ui,
    row: Rect,
    metrics: Metrics,
    l: &Words<'_>,
    service: &Service,
    chosen: bool,
) {
    let theme = ui.theme();
    let corner = CornerRadius::same(metrics.radius(patmos_kit::radius::MD));
    let (fill, border) = if chosen {
        (theme.accent.wash, theme.accent.base)
    } else {
        (theme.surface.card, theme.border.subtle)
    };
    ui.painter().rect(
        row,
        corner,
        fill,
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    let pad = metrics.space(space::LG);
    let inner = row.shrink2(Vec2::new(pad, 0.0));
    let when_w = metrics.px(WHEN_W);
    let when = Rect::from_min_max(Pos2::new(inner.right() - when_w, inner.top()), inner.max);
    patmos_kit::paint_text(
        ui,
        when,
        &service.when,
        metrics.font(TextRole::Body),
        theme.text.soft,
        Align2::RIGHT_CENTER,
    );
    let mut name = Rect::from_min_max(inner.min, Pos2::new(when.left(), inner.bottom()));
    if service.next {
        let label = l("próximo", "next");
        let pill_w = metrics.px(PILL_W);
        let pill = Rect::from_min_size(
            Pos2::new(
                name.right() - pill_w,
                row.center().y - metrics.px(PILL_H) * 0.5,
            ),
            Vec2::new(pill_w, metrics.px(PILL_H)),
        );
        pill_paint(
            ui,
            pill,
            metrics,
            label,
            theme.surface.control,
            theme.text.soft,
        );
        name.max.x = pill.left() - metrics.space(space::MD);
    }
    patmos_kit::paint_text(
        ui,
        name,
        &service.name,
        if chosen {
            metrics.strong(TextRole::Body)
        } else {
            metrics.font(TextRole::Body)
        },
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
}

/// One line that says how things stand. Failures are red with a warning icon and always say
/// what to do; work in progress has a thin bar under its words.
fn status_line(ui: &egui::Ui, line: Rect, metrics: Metrics, status: &Status) {
    let theme = ui.theme();
    let icon_w = metrics.px(size::ICON);
    let (icon, text, color) = match status {
        Status::None => return,
        Status::Quiet(text) => (None, text.as_str(), theme.text.muted),
        Status::Working(text, _) => (None, text.as_str(), theme.text.soft),
        Status::Done(text) => (Some(Icon::CheckCircle), text.as_str(), theme.text.soft),
        Status::Failed(text) => (Some(Icon::Warning), text.as_str(), theme.tones.danger.fill),
    };
    let mut words = line;
    if let Some(icon) = icon {
        let cell = Rect::from_center_size(
            Pos2::new(line.left() + icon_w * 0.5, line.center().y),
            Vec2::splat(icon_w),
        );
        let tint = if matches!(status, Status::Done(_)) {
            theme.status.good
        } else {
            color
        };
        patmos_kit::paint_icon(ui, cell, icon, metrics, tint);
        words.min.x = cell.right() + metrics.space(space::SM);
    }
    patmos_kit::paint_text(
        ui,
        words,
        text,
        metrics.font(TextRole::Small),
        color,
        Align2::LEFT_CENTER,
    );
    if let Status::Working(_, done) = status {
        let track = Rect::from_min_size(
            Pos2::new(line.left(), line.bottom() - metrics.px(THIN)),
            Vec2::new(line.width(), metrics.px(THIN)),
        );
        ui.painter()
            .rect_filled(track, metrics.radius(2), theme.border.control);
        let filled = Rect::from_min_size(
            track.min,
            Vec2::new(track.width() * done.clamp(0.0, 1.0), track.height()),
        );
        ui.painter()
            .rect_filled(filled, metrics.radius(2), theme.accent.base);
    }
}

// ---------------------------------------------------------------------------------------------
// Fundo animado: the grid

fn fundo(ui: &mut egui::Ui, rect: Rect, metrics: Metrics, l: &Words<'_>, page: &FundoDraft) {
    let theme = ui.theme();
    let mut cut = Cut::new(rect);
    // What is live, and the way to turn it off.
    let head = cut.top(metrics.px(size::CONTROL));
    let off_w = 132.0;
    let off = Rect::from_min_size(
        Pos2::new(head.right() - metrics.px(off_w), head.top()),
        Vec2::new(metrics.px(off_w), head.height()),
    );
    let state = Rect::from_min_max(
        head.min,
        Pos2::new(off.left() - metrics.space(space::MD), head.bottom()),
    );
    match page.live {
        Some(index) => {
            let dot = metrics.px(DOT);
            let center = Pos2::new(state.left() + dot * 0.5, state.center().y);
            ui.painter()
                .circle_filled(center, dot * 0.5, theme.emphasis);
            let words = if l("pt", "en") == "en" {
                format!("Live behind the lyrics: {}", page.looks[index].name)
            } else {
                format!("Ao vivo atrás das letras: {}", page.looks[index].name)
            };
            patmos_kit::paint_text(
                ui,
                Rect::from_min_max(Pos2::new(center.x + dot, state.top()), state.max),
                &words,
                metrics.strong(TextRole::Body),
                theme.text.primary,
                Align2::LEFT_CENTER,
            );
        }
        None => patmos_kit::paint_text(
            ui,
            state,
            l(
                "Desligado. Clique num fundo para usá-lo atrás das letras.",
                "Off. Click a background to use it behind the lyrics.",
            ),
            metrics.font(TextRole::Body),
            theme.text.soft,
            Align2::LEFT_CENTER,
        ),
    }
    let mut at = place(ui, off, "off");
    let _ = Button::new(l("Desligar", "Turn off"))
        .variant(Variant::Outline)
        .width(Width::Fixed(off_w))
        .enabled(page.live.is_some())
        .show(&mut at, metrics, "off");
    let help = cut.top(metrics.px(STATUS_H));
    patmos_kit::paint_text(
        ui,
        help,
        l(
            "Um vídeo ou uma imagem do culto tem prioridade, e F4 esconde o fundo.",
            "A video or image in the service comes first, and F4 hides the background.",
        ),
        metrics.font(TextRole::Small),
        theme.text.muted,
        Align2::LEFT_CENTER,
    );
    let _ = cut.top(metrics.space(space::MD));
    // The filter and "Novo fundo…".
    let filters = cut.top(metrics.px(size::CONTROL));
    let labels = [
        l("Todos", "All"),
        l("Favoritos", "Favourites"),
        l("Marinho", "Navy"),
        l("Azul", "Blue"),
        l("Dourado", "Gold"),
        l("Verde", "Green"),
        l("Violeta", "Violet"),
        l("Neutro", "Neutral"),
    ];
    let filter_w = FILTER_W;
    let mut at = place(
        ui,
        Rect::from_min_size(
            filters.min,
            Vec2::new(metrics.px(filter_w), filters.height()),
        ),
        "filter",
    );
    let _: Option<SegmentIntent> = patmos_kit::segmented(
        &mut at,
        metrics,
        "filter",
        Segmented {
            labels: &labels,
            selected: page.filter,
            enabled: true,
            width: filter_w,
        },
    )
    .intent;
    let new_w = 160.0;
    let mut at = place(
        ui,
        Rect::from_min_size(
            Pos2::new(filters.right() - metrics.px(new_w), filters.top()),
            Vec2::new(metrics.px(new_w), filters.height()),
        ),
        "new",
    );
    let _ = Button::new(l("Novo fundo…", "New background…"))
        .variant(Variant::Outline)
        .icon(Icon::Plus)
        .width(Width::Fixed(new_w))
        .show(&mut at, metrics, "new");
    let _ = cut.top(metrics.space(space::LG));
    // The grid on the left, the quick panel on the right.
    let rest = cut.rest();
    let panel_w = metrics.px(EDIT_W);
    let panel = Rect::from_min_max(Pos2::new(rest.right() - panel_w, rest.top()), rest.max);
    let grid = Rect::from_min_max(
        rest.min,
        Pos2::new(panel.left() - metrics.space(space::XXL), rest.bottom()),
    );
    quick(ui, panel, metrics, l, page);
    let gap = metrics.space(space::LG);
    let tile_w = (grid.width() - gap * (TILE_COLUMNS as f32 - 1.0)) / TILE_COLUMNS as f32;
    let picture_h = tile_w * 9.0 / 16.0;
    let tile_h = picture_h + metrics.px(TILE_NAME_H);
    let shown: Vec<(usize, &Look)> = page
        .looks
        .iter()
        .enumerate()
        .filter(|(_, look)| page.filter != 1 || look.favorite)
        .collect();
    let mut menu_at_pos = None;
    for (slot, (index, look)) in shown.iter().enumerate() {
        let column = slot % TILE_COLUMNS;
        let line = slot / TILE_COLUMNS;
        let min = Pos2::new(
            grid.left() + column as f32 * (tile_w + gap),
            grid.top() + line as f32 * (tile_h + gap),
        );
        if min.y + tile_h > grid.bottom() {
            break;
        }
        let tile = Rect::from_min_size(min, Vec2::new(tile_w, tile_h));
        let dots = look_tile(
            ui,
            tile,
            picture_h,
            metrics,
            l,
            look,
            page.live == Some(*index),
            page.selected == *index,
        );
        if page.menu == Some(*index) {
            menu_at_pos = Some(Pos2::new(
                dots.left(),
                dots.bottom() + metrics.space(space::XS),
            ));
        }
    }
    if let (Some(pos), Some(index)) = (menu_at_pos, page.menu) {
        let entries = [
            Entry::Item(l("Editar…", "Edit…"), None, false),
            Entry::Check(l("Favorito", "Favourite"), page.looks[index].favorite),
            Entry::Item(l("Exportar vídeo…", "Export video…"), None, false),
            Entry::Separator,
            Entry::Danger(l("Apagar", "Delete")),
        ];
        menu_at(ui, pos, metrics, &entries);
    }
}

/// A background tile: its picture, then its name and its menu button. Returns the menu
/// button's rectangle. Live wins over selected: amber, else blue, else the hairline.
#[allow(
    clippy::too_many_arguments,
    reason = "a draft: one call site, plain values"
)]
fn look_tile(
    ui: &mut egui::Ui,
    tile: Rect,
    picture_h: f32,
    metrics: Metrics,
    l: &Words<'_>,
    look: &Look,
    live: bool,
    selected: bool,
) -> Rect {
    let theme = ui.theme();
    let picture = Rect::from_min_size(tile.min, Vec2::new(tile.width(), picture_h));
    paint_look(ui, picture, metrics, look.field, look.accent);
    let corner = CornerRadius::same(metrics.radius(patmos_kit::radius::MD));
    let (stroke, width) = if live {
        (theme.emphasis, metrics.px(LIVE_STROKE))
    } else if selected {
        (theme.accent.base, metrics.px(LIVE_STROKE))
    } else {
        (theme.border.subtle, 1.0)
    };
    ui.painter().rect_stroke(
        picture,
        corner,
        Stroke::new(width, stroke),
        StrokeKind::Inside,
    );
    if live {
        let pill = Rect::from_min_size(
            picture.min + Vec2::splat(metrics.space(space::MD)),
            Vec2::new(metrics.px(PILL_W), metrics.px(PILL_H)),
        );
        pill_paint(
            ui,
            pill,
            metrics,
            l("Ao vivo", "Live"),
            theme.warm_fill,
            theme.black_text,
        );
    }
    let name_row = Rect::from_min_max(Pos2::new(tile.left(), picture.bottom()), tile.max);
    let dots_side = metrics.px(size::CONTROL_SM);
    let dots = Rect::from_min_size(
        Pos2::new(
            name_row.right() - dots_side,
            name_row.center().y - dots_side * 0.5,
        ),
        Vec2::splat(dots_side),
    );
    let mut text = Rect::from_min_max(
        name_row.min,
        Pos2::new(dots.left() - metrics.space(space::SM), name_row.bottom()),
    );
    if look.favorite {
        let star = Rect::from_center_size(
            Pos2::new(
                text.left() + metrics.px(size::ICON_SM) * 0.5,
                name_row.center().y,
            ),
            Vec2::splat(metrics.px(size::ICON_SM)),
        );
        patmos_kit::paint_icon(ui, star, Icon::Star, metrics, theme.text.soft);
        text.min.x = star.right() + metrics.space(space::SM);
    }
    patmos_kit::paint_text(
        ui,
        text,
        &look.name,
        if live {
            metrics.strong(TextRole::Body)
        } else {
            metrics.font(TextRole::Body)
        },
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
    let mut at = place(ui, dots, ("dots", &look.name));
    let _ = IconButton::new(Icon::Dots, l("Mais", "More"))
        .variant(Variant::Ghost)
        .size(Size::Sm)
        .show(&mut at, metrics, "dots");
    dots
}

/// The quick panel: the selected tile large, its two colours, and "Usar agora".
fn quick(ui: &mut egui::Ui, panel: Rect, metrics: Metrics, l: &Words<'_>, page: &FundoDraft) {
    let theme = ui.theme();
    let look = &page.looks[page.selected];
    let mut col = Cut::new(panel);
    // The controls under the preview always fit: the preview gives up height first.
    let below = metrics.px(size::ROW
        + 2.0 * (size::CAPTION_H + SWATCH)
        + Size::Lg.height()
        + STATUS_H
        + size::CONTROL)
        + metrics.space(space::LG)
        + metrics.space(space::XL)
        + metrics.space(space::MD);
    let preview = col.top((panel.width() * 9.0 / 16.0).min(panel.height() - below));
    paint_look(
        ui,
        preview,
        metrics,
        page.fields[page.field],
        page.accents[page.accent],
    );
    ui.painter().rect_stroke(
        preview,
        CornerRadius::same(metrics.radius(patmos_kit::radius::MD)),
        Stroke::new(1.0, theme.border.subtle),
        StrokeKind::Inside,
    );
    let name = col.top(metrics.px(size::ROW));
    let title = if page.changed {
        format!("{} · {}", look.name, l("roxo", "purple"))
    } else {
        look.name.clone()
    };
    patmos_kit::paint_text(
        ui,
        name,
        &title,
        metrics.strong(TextRole::Title),
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
    let caption = |ui: &egui::Ui, rect: Rect, text: &str| {
        patmos_kit::paint_text(
            ui,
            rect,
            text,
            metrics.strong(TextRole::Caption),
            theme.text.soft,
            Align2::LEFT_CENTER,
        );
    };
    caption(
        ui,
        col.top(metrics.px(size::CAPTION_H)),
        l("Cor do fundo", "Field colour"),
    );
    swatches(
        ui,
        col.top(metrics.px(SWATCH)),
        metrics,
        &page.fields,
        page.field,
        "q-fields",
        l("Outra…", "Other…"),
    );
    let _ = col.top(metrics.space(space::LG));
    caption(
        ui,
        col.top(metrics.px(size::CAPTION_H)),
        l("Cor da luz", "Light colour"),
    );
    swatches(
        ui,
        col.top(metrics.px(SWATCH)),
        metrics,
        &page.accents,
        page.accent,
        "q-accents",
        l("Outra…", "Other…"),
    );
    let _ = col.top(metrics.space(space::XL));
    let use_row = col.top(metrics.px(Size::Lg.height()));
    let mut at = place(ui, use_row, "q-use");
    let _ = Button::new(l("Usar agora", "Use now"))
        .variant(Variant::Default)
        .size(Size::Lg)
        .width(Width::Fixed(EDIT_W))
        .enabled(page.live != Some(page.selected) || page.changed)
        .show(&mut at, metrics, "q-use");
    let note = col.top(metrics.px(STATUS_H));
    patmos_kit::paint_text(
        ui,
        note,
        if page.changed {
            l(
                "Salva como variação. O original fica como está.",
                "Saved as a variation. The original stays as it is.",
            )
        } else if page.live == Some(page.selected) {
            l(
                "Este fundo já está ao vivo.",
                "This background is already live.",
            )
        } else {
            l(
                "A prévia não muda o projetor.",
                "The preview does not change the projector.",
            )
        },
        metrics.font(TextRole::Small),
        theme.text.muted,
        Align2::LEFT_CENTER,
    );
    let _ = col.top(metrics.space(space::MD));
    let more = col.top(metrics.px(size::CONTROL));
    let mut at = place(ui, more, "q-more");
    let _ = Button::new(l("Todos os ajustes…", "All settings…"))
        .variant(Variant::Outline)
        .width(Width::Fixed(EDIT_W))
        .show(&mut at, metrics, "q-more");
}

// ---------------------------------------------------------------------------------------------
// Fundo animado: the editor

fn edit(ui: &mut egui::Ui, rect: Rect, metrics: Metrics, l: &Words<'_>, page: &EditDraft) {
    let theme = ui.theme();
    let mut cut = Cut::new(rect);
    let head = cut.top(metrics.px(size::CONTROL));
    let back_w = 120.0;
    let mut at = place(
        ui,
        Rect::from_min_size(head.min, Vec2::new(metrics.px(back_w), head.height())),
        "back",
    );
    let _ = Button::new(l("Fundos", "Backgrounds"))
        .variant(Variant::Ghost)
        .icon(Icon::CaretLeft)
        .width(Width::Fixed(back_w))
        .show(&mut at, metrics, "back");
    let title = if l("pt", "en") == "en" {
        format!("All settings: {}", page.look.name)
    } else {
        format!("Todos os ajustes: {}", page.look.name)
    };
    patmos_kit::paint_text(
        ui,
        Rect::from_min_max(
            Pos2::new(
                head.left() + metrics.px(back_w) + metrics.space(space::LG),
                head.top(),
            ),
            head.max,
        ),
        &title,
        metrics.strong(TextRole::Title),
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
    let _ = cut.top(metrics.space(space::LG));
    let actions = cut.bottom(metrics.px(size::CONTROL));
    let _ = cut.bottom(metrics.space(space::LG));
    let body = cut.rest();
    let right_w = metrics.px(EDIT_W);
    let gap = metrics.space(space::XXL);
    let left = Rect::from_min_max(
        body.min,
        Pos2::new(body.right() - right_w - gap, body.bottom()),
    );
    let right = Rect::from_min_max(Pos2::new(body.right() - right_w, body.top()), body.max);
    // The preview, as large as the left column allows at 16:9, and its caption.
    let caption_h = metrics.px(STATUS_H);
    let preview_w = left.width().min((left.height() - caption_h) * 16.0 / 9.0);
    let preview = Rect::from_min_size(left.min, Vec2::new(preview_w, preview_w * 9.0 / 16.0));
    paint_look(
        ui,
        preview,
        metrics,
        page.fields[page.field],
        page.accents[page.accent],
    );
    ui.painter().rect_stroke(
        preview,
        CornerRadius::same(metrics.radius(patmos_kit::radius::MD)),
        Stroke::new(1.0, theme.border.subtle),
        StrokeKind::Inside,
    );
    patmos_kit::paint_text(
        ui,
        Rect::from_min_size(
            Pos2::new(preview.left(), preview.bottom() + metrics.space(space::XS)),
            Vec2::new(preview.width(), caption_h),
        ),
        if page.live {
            l(
                "Prévia. O projetor mostra a versão de antes até você clicar em Usar agora.",
                "Preview. The projector keeps the earlier version until you click Use now.",
            )
        } else {
            l(
                "Prévia. O projetor não muda até você clicar em Usar agora.",
                "Preview. The projector does not change until you click Use now.",
            )
        },
        metrics.font(TextRole::Small),
        theme.text.muted,
        Align2::LEFT_CENTER,
    );
    // The right column: scene, colours, brightness, motion, name.
    let mut col = Cut::new(right);
    let caption = |ui: &egui::Ui, rect: Rect, text: &str| {
        patmos_kit::paint_text(
            ui,
            rect,
            text,
            metrics.strong(TextRole::Caption),
            theme.text.soft,
            Align2::LEFT_CENTER,
        );
    };
    caption(
        ui,
        col.top(metrics.px(size::CAPTION_H)),
        l("Movimento de fundo", "Motion"),
    );
    let scene = col.top(metrics.px(size::CONTROL));
    let mut at = place(ui, scene, "scene");
    let _ = Button::new(&page.scene)
        .variant(Variant::Secondary)
        .icon(Icon::CaretDown)
        .width(Width::Fixed(EDIT_W))
        .show(&mut at, metrics, "scene");
    let _ = col.top(metrics.space(space::LG));
    caption(
        ui,
        col.top(metrics.px(size::CAPTION_H)),
        l("Cor do fundo", "Field colour"),
    );
    swatches(
        ui,
        col.top(metrics.px(SWATCH)),
        metrics,
        &page.fields,
        page.field,
        "fields",
        l("Outra…", "Other…"),
    );
    let _ = col.top(metrics.space(space::LG));
    caption(
        ui,
        col.top(metrics.px(size::CAPTION_H)),
        l("Cor da luz", "Light colour"),
    );
    swatches(
        ui,
        col.top(metrics.px(SWATCH)),
        metrics,
        &page.accents,
        page.accent,
        "accents",
        l("Outra…", "Other…"),
    );
    let _ = col.top(metrics.space(space::LG));
    caption(
        ui,
        col.top(metrics.px(size::CAPTION_H)),
        l("Brilho", "Brightness"),
    );
    ends(
        ui,
        col.top(metrics.px(size::CONTROL)),
        metrics,
        l("Escuro", "Dark"),
        l("Claro", "Bright"),
        page.brightness,
        "brightness",
    );
    let _ = col.top(metrics.space(space::MD));
    caption(
        ui,
        col.top(metrics.px(size::CAPTION_H)),
        l("Velocidade", "Speed"),
    );
    ends(
        ui,
        col.top(metrics.px(size::CONTROL)),
        metrics,
        l("Calma", "Calm"),
        l("Rápida", "Fast"),
        page.motion,
        "motion",
    );
    let _ = col.top(metrics.space(space::LG));
    let field = Field {
        label: l("Nome", "Name"),
        no_help: true,
        ..Field::default()
    };
    let at_rect = col.top(metrics.px(field.height(size::CONTROL)));
    let mut name = page.look.name.clone();
    let mut at = place(ui, at_rect, "name");
    let _ = field.show(
        &mut at,
        metrics,
        "name",
        EDIT_W,
        size::CONTROL,
        |ui, control, invalid| {
            patmos_kit::edit_in(
                ui,
                metrics,
                control,
                TextInput {
                    text: &mut name,
                    hint: "",
                    enabled: true,
                    on: false,
                    width: EDIT_W,
                    password: false,
                    number: false,
                    focus: false,
                    select_all: false,
                    invalid,
                },
            )
        },
    );
    // The actions: export on the left, save and use on the right.
    let export_w = 180.0;
    let mut at = place(
        ui,
        Rect::from_min_size(
            actions.min,
            Vec2::new(metrics.px(export_w), actions.height()),
        ),
        "export",
    );
    let _ = Button::new(l("Exportar vídeo…", "Export video…"))
        .variant(Variant::Ghost)
        .width(Width::Fixed(export_w))
        .show(&mut at, metrics, "export");
    let use_w = 160.0;
    let save_w = 120.0;
    let use_rect = Rect::from_min_size(
        Pos2::new(actions.right() - metrics.px(use_w), actions.top()),
        Vec2::new(metrics.px(use_w), actions.height()),
    );
    let save_rect = Rect::from_min_size(
        Pos2::new(
            use_rect.left() - metrics.space(space::MD) - metrics.px(save_w),
            actions.top(),
        ),
        Vec2::new(metrics.px(save_w), actions.height()),
    );
    let mut at = place(ui, save_rect, "save");
    let _ = Button::new(l("Salvar", "Save"))
        .variant(Variant::Secondary)
        .width(Width::Fixed(save_w))
        .show(&mut at, metrics, "save");
    let mut at = place(ui, use_rect, "use");
    let _ = Button::new(l("Usar agora", "Use now"))
        .variant(Variant::Default)
        .width(Width::Fixed(use_w))
        .show(&mut at, metrics, "use");
}

fn swatches(
    ui: &mut egui::Ui,
    row: Rect,
    metrics: Metrics,
    colors: &[Color32],
    chosen: usize,
    salt: &str,
    other_label: &str,
) {
    let theme = ui.theme();
    let side = metrics.px(SWATCH);
    let gap = metrics.space(space::MD);
    for (index, color) in colors.iter().enumerate() {
        let cell = Rect::from_min_size(
            Pos2::new(row.left() + index as f32 * (side + gap), row.top()),
            Vec2::splat(side),
        );
        let corner = CornerRadius::same(metrics.radius(patmos_kit::radius::SM));
        ui.painter().rect(
            cell,
            corner,
            *color,
            Stroke::new(1.0, theme.border.control),
            StrokeKind::Inside,
        );
        if index == chosen {
            ui.painter().rect_stroke(
                cell.expand(metrics.px(THIN)),
                corner,
                Stroke::new(metrics.px(size::FOCUS_RING), theme.border.focus),
                StrokeKind::Inside,
            );
        }
        let _ = ui.interact(
            cell,
            ui.scope_id().with((salt, index)),
            egui::Sense::click(),
        );
    }
    // "Outra…": any colour, for whoever needs it.
    let other = Rect::from_min_size(
        Pos2::new(row.left() + colors.len() as f32 * (side + gap), row.top()),
        Vec2::new(metrics.px(OTHER_W), side),
    );
    let mut at = place(ui, other, (salt, "other"));
    let _ = Button::new(other_label)
        .variant(Variant::Outline)
        .size(Size::Sm)
        .width(Width::Fixed(72.0))
        .show(&mut at, metrics, "other");
}

/// A slider with a word at each end.
fn ends(
    ui: &mut egui::Ui,
    row: Rect,
    metrics: Metrics,
    low: &str,
    high: &str,
    value: f32,
    salt: &str,
) {
    let theme = ui.theme();
    let word_w = metrics.px(END_W);
    let left = Rect::from_min_size(row.min, Vec2::new(word_w, row.height()));
    let right = Rect::from_min_max(Pos2::new(row.right() - word_w, row.top()), row.max);
    for (rect, text, align) in [
        (left, low, Align2::LEFT_CENTER),
        (right, high, Align2::RIGHT_CENTER),
    ] {
        patmos_kit::paint_text(
            ui,
            rect,
            text,
            metrics.font(TextRole::Small),
            theme.text.muted,
            align,
        );
    }
    let track = Rect::from_min_max(
        Pos2::new(left.right(), row.top()),
        Pos2::new(right.left(), row.bottom()),
    );
    let mut at = place(ui, track, salt);
    let _ = patmos_kit::slider(
        &mut at,
        metrics,
        salt,
        Slider {
            label: salt,
            value,
            enabled: true,
            width: track.width() / metrics.scale,
        },
    );
}

// ---------------------------------------------------------------------------------------------
// Shared paint

/// The stand-in for a background's picture: its field colour, with its accent light rising
/// from the bottom.
fn paint_look(ui: &egui::Ui, rect: Rect, metrics: Metrics, field: Color32, accent: Color32) {
    let corner = CornerRadius::same(metrics.radius(patmos_kit::radius::MD));
    ui.painter().rect_filled(rect, corner, field);
    let glow = Rect::from_min_max(
        Pos2::new(rect.left(), rect.top() + rect.height() * 0.35),
        rect.max - Vec2::new(0.0, metrics.px(f32::from(patmos_kit::radius::MD))),
    );
    let mut mesh = egui::Mesh::default();
    let clear = patmos_kit::color_from_rgba([accent.r(), accent.g(), accent.b(), 0]);
    let lit = patmos_kit::color_from_rgba([accent.r(), accent.g(), accent.b(), 150]);
    mesh.colored_vertex(glow.left_top(), clear);
    mesh.colored_vertex(glow.right_top(), clear);
    mesh.colored_vertex(glow.right_bottom(), lit);
    mesh.colored_vertex(glow.left_bottom(), lit);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
}

fn pill_paint(
    ui: &egui::Ui,
    pill: Rect,
    metrics: Metrics,
    label: &str,
    fill: Color32,
    text: Color32,
) {
    ui.painter().rect_filled(
        pill,
        CornerRadius::same(metrics.radius(patmos_kit::radius::FULL)),
        fill,
    );
    patmos_kit::paint_text(
        ui,
        pill,
        label,
        metrics.strong(TextRole::Small),
        text,
        Align2::CENTER_CENTER,
    );
}

fn split_h(rect: Rect, at: f32) -> (Rect, Rect) {
    let y = rect.top() + rect.height() * at;
    (
        Rect::from_min_max(rect.min, Pos2::new(rect.right(), y)),
        Rect::from_min_max(Pos2::new(rect.left(), y), rect.max),
    )
}
