//! The header of the fundos strip: search, filters, collection, colour, sort, where a click
//! goes, "Novo fundo", rows, expand.
//!
//! [`Plan`] places every control from the strip's width alone, so nothing moves with the filter,
//! the sort, the search or whose background is being chosen. A strip with less room puts the
//! colour and the rows into "⋯", then the sort too; the search and the filters always show.

use super::*;

/// From this strip width (design points) on, the colour and the rows are in the header.
const WIDE: f32 = 1300.0;
/// From here on the sort is in the header.
const NARROW: f32 = 1028.0;
/// Below this the heading goes.
const LABEL_FROM: f32 = 780.0;
/// The expanded panel, on two lines, shortens its filters below this.
const EXPANDED_ROOMY: f32 = 900.0;

/// "Fundos" / "Backgrounds".
const LABEL_W: f32 = 104.0;
const SEARCH_W: f32 = 296.0;
const SEARCH_NARROW: f32 = 192.0;
const FILTER_W: f32 = 80.0;
const FILTER_TIGHT: f32 = 72.0;
const PLAYLIST_W: f32 = 112.0;
const PLAYLIST_TIGHT: f32 = 88.0;
const COLOUR_W: f32 = 80.0;
const SORT_W: f32 = 100.0;
const ROWS_W: f32 = 96.0;
/// "Novo fundo" / "New background".
const NEW_W: f32 = 132.0;
/// The field that says where a click goes: the least that is worth drawing, and the most.
const GOES_MIN: f32 = 232.0;
const GOES_MAX: f32 = 320.0;
/// Wide enough for "Amarelo" / "Yellow".
const COLOUR_MENU_W: f32 = 112.0;
const SORT_MENU_W: f32 = 132.0;
const MORE_MENU_W: f32 = 168.0;

pub(super) const PLAYLIST_MENU: &str = "fundos-playlist-menu";
pub(super) const COLOUR_MENU: &str = "fundos-colour-menu";
pub(super) const ROWS_MENU: &str = "fundos-rows-menu";
pub(super) const SORT_MENU: &str = "fundos-sort-menu";
pub(super) const MORE_MENU: &str = "fundos-more-menu";
/// The menus that close with the strip.
pub(super) const MENUS: [&str; 5] = [PLAYLIST_MENU, COLOUR_MENU, ROWS_MENU, SORT_MENU, MORE_MENU];

const FILTERS: [Filter; 3] = [Filter::Images, Filter::Videos, Filter::Made];

fn filter_key(filter: Filter) -> &'static str {
    match filter {
        Filter::Images => "bg-filter-images",
        Filter::Videos => "bg-filter-videos",
        Filter::Made => "bg-filter-made",
    }
}

fn sort_key(sort: Sort) -> &'static str {
    match sort {
        Sort::Name => "bg-sort-name",
        Sort::Colour => "bg-sort-colour",
    }
}

/// Where each control is. `None`: it is in "⋯", or there is no room for it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Plan {
    pub fold: Rect,
    pub label: Option<Rect>,
    pub search: Rect,
    pub filters: [Rect; 3],
    pub playlist: Rect,
    pub colour: Option<Rect>,
    pub sort: Option<Rect>,
    pub goes: Option<Rect>,
    pub new: Rect,
    pub rows: Option<Rect>,
    pub more: Option<Rect>,
    pub expand: Rect,
    /// Without `goes`, the choice of a song's own background covers this until it ends.
    pub cover: Rect,
}

/// Takes slots of one line from the left and from the right. Sizes are at scale 1.
struct Line {
    rest: Rect,
    metrics: Metrics,
}

impl Line {
    fn left(&mut self, width: f32) -> Rect {
        let mut slot = self.rest;
        slot.max.x = slot.left() + self.metrics.px(width);
        self.rest.min.x = slot.right() + self.metrics.space(patmos_kit::space::SM);
        slot
    }

    fn right(&mut self, width: f32) -> Rect {
        let mut slot = self.rest;
        slot.min.x = slot.right() - self.metrics.px(width);
        self.rest.max.x = slot.left() - self.metrics.space(patmos_kit::space::SM);
        slot
    }

    /// What is left, at scale 1.
    fn room(&self) -> f32 {
        self.rest.width() / self.metrics.scale
    }
}

pub(super) fn plan(strip: Rect, metrics: Metrics, expanded: bool) -> Plan {
    let inner = strip.shrink(metrics.space(patmos_kit::space::MD));
    let gap = patmos_kit::space::SM;
    let icon = patmos_kit::size::CONTROL_SM;
    let line_of = |top: f32| Line {
        rest: Rect::from_min_size(
            Pos2::new(inner.left(), top),
            Vec2::new(inner.width(), metrics.px(patmos_kit::size::CONTROL)),
        ),
        metrics,
    };
    let width = strip.width() / metrics.scale;
    let mut line = line_of(inner.top());
    let fold = line.left(icon);
    let label = (expanded || width >= LABEL_FROM).then(|| line.left(LABEL_W));
    let expand = line.right(icon);
    if expanded {
        let new = line.right(NEW_W);
        let goes = (line.room() >= GOES_MIN).then(|| line.left(line.room().min(GOES_MAX)));
        let cover = new;
        let mut second = line_of(inner.top() + metrics.px(patmos_kit::size::CONTROL + gap));
        let roomy = width >= EXPANDED_ROOMY;
        let (filter, playlist) = if roomy {
            (FILTER_W, PLAYLIST_W)
        } else {
            (FILTER_TIGHT, PLAYLIST_TIGHT)
        };
        let others = filter * 3.0 + playlist + COLOUR_W + SORT_W + gap * 6.0;
        let search = second.left((second.room() - others).min(SEARCH_W));
        return Plan {
            fold,
            label,
            search,
            filters: std::array::from_fn(|_| second.left(filter)),
            playlist: second.left(playlist),
            colour: Some(second.left(COLOUR_W)),
            sort: Some(second.left(SORT_W)),
            goes,
            new,
            rows: None,
            more: None,
            expand,
            cover,
        };
    }
    let wide = width >= WIDE;
    let rows = wide.then(|| line.right(ROWS_W));
    let more = (!wide).then(|| line.right(icon));
    let new = line.right(NEW_W);
    let mut cover = rows.or(more).unwrap_or(new).union(new);
    let sorted = width >= NARROW;
    let (filter, playlist) = if sorted {
        (FILTER_W, PLAYLIST_W)
    } else {
        (FILTER_TIGHT, PLAYLIST_TIGHT)
    };
    let search = if wide {
        SEARCH_W
    } else if sorted {
        SEARCH_NARROW
    } else {
        let others = filter * 3.0 + playlist + gap * 4.0;
        (line.room() - others).min(SEARCH_NARROW)
    };
    let search = line.left(search);
    let filters = std::array::from_fn(|_| line.left(filter));
    let playlist = line.left(playlist);
    let colour = wide.then(|| line.left(COLOUR_W));
    let sort = sorted.then(|| line.left(SORT_W));
    let goes = (wide && line.room() >= GOES_MIN).then(|| line.left(line.room().min(GOES_MAX)));
    if !wide {
        // "Escolha o fundo só desta música" needs more than "Novo fundo" and "⋯".
        cover.min.x = sort.unwrap_or(playlist).left();
    }
    Plan {
        fold,
        label,
        search,
        filters,
        playlist,
        colour,
        sort,
        goes,
        new,
        rows,
        more,
        expand,
        cover,
    }
}

pub(super) fn header(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    folded: bool,
    out: &mut Out,
) {
    let plan = plan(rect, metrics, state.expanded);
    let heading = tr.t("bg-heading");
    // Down while the row is open, right while the strip is only the header.
    let caret = if folded {
        Icon::CaretRight
    } else {
        Icon::CaretDown
    };
    let mut slot = at(ui, plan.fold, "fundos-fold");
    let fold = IconButton::new(caret, &heading)
        .variant(Variant::Ghost)
        .size(Size::Sm)
        .enabled(state.enabled)
        .show(&mut slot, metrics, "fundos-fold");
    out.controls.push((Control::Fold, fold.rect));
    if fold.intent.is_some() {
        out.intents.push(Intent::ToggleFold);
    }
    if let Some(label) = plan.label {
        heading_text(ui, label, metrics, tr, state, folded || plan.goes.is_some());
    }
    expand_button(ui, plan.expand, metrics, tr, state, out);
    if folded {
        return;
    }
    search_field(ui, plan.search, metrics, tr, state, out);
    for (filter, slot) in FILTERS.into_iter().zip(plan.filters) {
        filter_button(ui, slot, metrics, tr, state, filter, out);
    }
    let choosing = matches!(state.scope.goes, Goes::Choosing | Goes::ChoosingSong);
    let cover = (choosing && plan.goes.is_none()).then_some(plan.cover);
    // What the choice covers is not drawn, so its menu closes.
    let shown = |slot: Option<Rect>, menu: &str| {
        let slot = slot.filter(|slot| cover.is_none_or(|cover| !cover.intersects(*slot)));
        if slot.is_none() {
            egui::Popup::close_id(ui.ctx(), egui::Id::unique(menu));
        }
        slot
    };
    let playlist = shown(Some(plan.playlist), PLAYLIST_MENU);
    let colour = shown(plan.colour, COLOUR_MENU);
    let sort = shown(plan.sort, SORT_MENU);
    let rows = shown(plan.rows, ROWS_MENU);
    let more = shown(plan.more, MORE_MENU);
    if let Some(slot) = playlist {
        playlist_button(ui, slot, metrics, state, out);
    }
    if let Some(slot) = colour {
        colour_button(ui, slot, metrics, tr, state, out);
    }
    if let Some(slot) = sort {
        sort_button(ui, slot, metrics, tr, state, out);
    }
    if let Some(slot) = plan.goes.or(cover) {
        goes_field(ui, slot, metrics, tr, state, out);
    }
    if cover.is_none() {
        let mut slot = at(ui, plan.new, "fundos-new");
        let button = Button::new(&tr.t("bg-new-look"))
            .size(Size::Sm)
            .width(Width::Fixed(plan.new.width() / metrics.scale))
            .icon(Icon::Plus)
            .variant(Variant::Default)
            .enabled(state.enabled)
            .show(&mut slot, metrics, "fundos-new-btn");
        out.controls.push((Control::NewLook, button.rect));
        if button.intent.is_some() {
            out.intents.push(Intent::NewLook);
        }
    }
    if let Some(slot) = rows {
        rows_button(ui, slot, metrics, tr, state, out);
    }
    if let Some(slot) = more {
        more_button(ui, slot, metrics, tr, state, plan.sort.is_none(), out);
    }
}

/// "Fundos". Without the field that says where a click goes, that is said under it.
fn heading_text(
    ui: &egui::Ui,
    mut rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    alone: bool,
) {
    let theme = ui.theme();
    if !alone {
        let (top, under) = rect.split_top_bottom_at_fraction(0.56);
        rect = top;
        patmos_kit::paint_text(
            ui,
            under,
            &tr.t(match goes_now(ui, state) {
                Goes::RunOrder => "bg-goes-run-short",
                Goes::Song | Goes::Choosing | Goes::ChoosingSong => "bg-goes-song-short",
            }),
            metrics.font(TextRole::Caption),
            theme.text.soft,
            Align2::LEFT_CENTER,
        );
    }
    patmos_kit::paint_text(
        ui,
        rect,
        &tr.t("bg-heading"),
        metrics.strong(TextRole::Body),
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
}

fn over_look_id() -> egui::Id {
    egui::Id::unique("fundos-over-look")
}

/// Whether the pointer is on a fundo animado, for the header of the next frame.
pub(super) fn note_over_look(ui: &egui::Ui, over: bool) {
    let was = ui.data_mut(|data| {
        std::mem::replace(data.get_temp_mut_or_default::<bool>(over_look_id()), over)
    });
    if was != over {
        ui.ctx().request_repaint();
    }
}

/// Where a click goes from where the pointer is: a fundo animado is never one song's own.
fn goes_now(ui: &egui::Ui, state: &State<'_>) -> Goes {
    let over = ui.data(|data| data.get_temp::<bool>(over_look_id()));
    if state.scope.goes == Goes::Song && over == Some(true) {
        Goes::RunOrder
    } else {
        state.scope.goes
    }
}

/// "Fundo de todo o roteiro", "Fundo só de <música>" with its way back to the run order's, or
/// the choice with its Esc key. While choosing, a click on it stops, for whoever does not use
/// the keyboard.
fn goes_field(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    let choosing = matches!(state.scope.goes, Goes::Choosing | Goes::ChoosingSong);
    let theme = ui.theme();
    let (fill, border, ink) = if choosing {
        (theme.accent.bg, theme.accent.base, theme.text.primary)
    } else {
        (theme.surface.card, theme.border.subtle, theme.text.soft)
    };
    let radius = metrics.radius(patmos_kit::radius::MD);
    ui.painter().rect_filled(rect, radius, fill);
    ui.painter()
        .rect_stroke(rect, radius, Stroke::new(1.0, border), StrokeKind::Inside);
    let gap = metrics.space(patmos_kit::space::SM);
    let mut inside = rect.shrink2(Vec2::new(metrics.space(patmos_kit::space::MD), 0.0));
    if choosing {
        let height = metrics.px(patmos_kit::size::CAPTION_H);
        let cap = Rect::from_min_size(
            Pos2::new(
                inside.right() - height * 1.4,
                rect.center().y - height * 0.5,
            ),
            Vec2::new(height * 1.4, height),
        );
        let radius = metrics.radius(patmos_kit::radius::SM);
        ui.painter().rect_filled(cap, radius, theme.surface.keycap);
        ui.painter().rect_stroke(
            cap,
            radius,
            Stroke::new(1.0, theme.border.control),
            StrokeKind::Inside,
        );
        patmos_kit::paint_text(
            ui,
            cap,
            "Esc",
            metrics.font(TextRole::Key),
            theme.text.soft,
            Align2::CENTER_CENTER,
        );
        inside.max.x = cap.left() - gap;
    } else if state.scope.goes == Goes::Song {
        let side = metrics.px(patmos_kit::size::CONTROL_SM);
        let slot = Rect::from_min_max(
            Pos2::new(rect.right() - gap - side, rect.top()),
            Pos2::new(rect.right() - gap, rect.bottom()),
        );
        let mut child = at(ui, slot, "fundos-reset");
        let button = IconButton::new(Icon::Undo, &tr.t("bg-use-run"))
            .variant(Variant::Ghost)
            .size(Size::Sm)
            .enabled(state.enabled)
            .show(&mut child, metrics, "fundos-reset-btn");
        out.controls.push((Control::Reset, button.rect));
        if button.intent.is_some() {
            out.intents.push(Intent::UseRunOrder);
        }
        inside.max.x = slot.left() - gap;
    }
    let text = match goes_now(ui, state) {
        Goes::RunOrder => tr.t("bg-goes-run"),
        Goes::Song => tr.t_args(
            "bg-goes-song",
            &[("name", state.scope.song.unwrap_or_default().to_owned())],
        ),
        Goes::Choosing => tr.t("bg-goes-choosing"),
        Goes::ChoosingSong => tr.t("bg-goes-choosing-song"),
    };
    let font = metrics.font(TextRole::Small);
    let shown = patmos_kit::ellipsize(ui, &text, font.clone(), inside.width());
    patmos_kit::paint_text(ui, inside, &shown, font, ink, Align2::LEFT_CENTER);
    out.controls.push((Control::Goes, rect));
    if !choosing {
        return;
    }
    let response = ui
        .interact(rect, egui::Id::unique("fundos-goes"), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &text));
    if response.clicked() {
        out.intents.push(Intent::StopChoosing);
    }
}

fn expand_button(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    let (icon, tip, salt) = if state.expanded {
        (Icon::ArrowsIn, tr.t("bg-collapse"), "fundos-collapse")
    } else {
        (Icon::ArrowsOut, tr.t("bg-expand"), "fundos-expand")
    };
    let mut slot = at(ui, rect, salt);
    let button = IconButton::new(icon, &tip)
        .variant(Variant::Ghost)
        .size(Size::Sm)
        .enabled(state.enabled)
        .show(&mut slot, metrics, salt);
    out.controls.push((Control::Expand, button.rect));
    if button.intent.is_some() {
        out.intents.push(Intent::ToggleExpand);
    }
}

fn search_field(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    let mut text = state.search.to_owned();
    let width = rect.width() / metrics.scale;
    // With a filter on, or with little room, it does not say "todos".
    let hint = tr.t(if state.filter.is_none() && width >= SEARCH_NARROW {
        "bg-search-all"
    } else {
        "bg-search"
    });
    // ↓ goes from the search to the first tile found. Taken before the field is drawn.
    if search_focused(ui.ctx())
        && !ui.ctx().any_popup_open()
        && ui.input_mut(|input| {
            input.count_and_consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown) > 0
        })
        && tile_count(state) > 0
    {
        arrows::enter(ui.ctx(), arrows_id());
    }
    let mut child = at(ui, rect, "fundos-search");
    let (response, edit) = patmos_kit::edit_raw(
        &mut child,
        metrics,
        rect,
        TextInput {
            text: &mut text,
            hint: &hint,
            enabled: state.enabled,
            on: !state.search.is_empty(),
            width,
            password: false,
            number: false,
            focus: false,
            select_all: false,
            invalid: false,
        },
    );
    out.controls.push((Control::Search, response.rect));
    if response.intent == Some(patmos_kit::TextIntent::Changed) {
        out.intents.push(Intent::Search(text));
    }
    let enter = ui.input(|input| input.key_pressed(egui::Key::Enter));
    let escape = ui.input(|input| input.key_pressed(egui::Key::Escape));
    if edit.has_focus() && (enter || escape) {
        edit.surrender_focus();
    }
    let focus = search_focus_id();
    if edit.has_focus() {
        ui.data_mut(|data| data.insert_temp(focus, edit.id));
    } else {
        ui.data_mut(|data| data.remove::<egui::Id>(focus));
    }
}

/// One filter. A click on the one that is on turns it off.
fn filter_button(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    filter: Filter,
    out: &mut Out,
) {
    let on = state.filter == Some(filter);
    let key = filter_key(filter);
    let mut slot = at(ui, rect, key);
    let button = Button::new(&tr.t(key))
        .size(Size::Sm)
        .width(Width::Fixed(rect.width() / metrics.scale))
        .purpose(Purpose::Plain)
        .on(on)
        .enabled(state.enabled)
        .show(&mut slot, metrics, key);
    out.controls.push((Control::Filter(filter), button.rect));
    if button.intent.is_some() {
        out.intents.push(Intent::Filter((!on).then_some(filter)));
    }
}

/// A header button that opens `menu`. The popup to fill, while it is open.
#[allow(clippy::too_many_arguments)]
fn menu_button(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    state: &State<'_>,
    menu: &'static str,
    label: &str,
    on: bool,
    control: Control,
    out: &mut Out,
) -> Option<egui::Popup<'static>> {
    let id = egui::Id::unique(menu);
    let open = egui::Popup::is_id_open(ui.ctx(), id);
    let mut slot = at(ui, rect, menu);
    let button = Button::new(label)
        .size(Size::Sm)
        .width(Width::Fixed(rect.width() / metrics.scale))
        .icon(Icon::CaretDown)
        .purpose(Purpose::Plain)
        .on(on || open)
        .enabled(state.enabled)
        .show(&mut slot, metrics, menu);
    out.controls.push((control, button.rect));
    let pressed = button.intent.is_some();
    open_popup(ui, button.rect, metrics, state, id, pressed)
}

fn open_popup(
    ui: &egui::Ui,
    from: Rect,
    metrics: Metrics,
    state: &State<'_>,
    id: egui::Id,
    pressed: bool,
) -> Option<egui::Popup<'static>> {
    if pressed {
        egui::Popup::toggle_id(ui.ctx(), id);
    }
    if !state.enabled {
        egui::Popup::close_id(ui.ctx(), id);
    }
    egui::Popup::is_id_open(ui.ctx(), id).then(|| {
        egui::Popup::new(id, ui.ctx().clone(), from, ui.layer_id())
            .gap(metrics.space(patmos_kit::space::XXS))
            .align(egui::RectAlign::BOTTOM_START)
            .open_memory(None)
    })
}

/// A list where one entry is chosen, inside a menu or a submenu.
struct Choices<T> {
    entries: Vec<(T, String, bool)>,
    chosen: Option<T>,
}

impl<T: Copy + PartialEq> Choices<T> {
    fn show(
        &self,
        body: &mut patmos_kit::MenuBody<'_>,
        placed: &mut Vec<(Control, Rect)>,
        control: impl Fn(T) -> Control,
    ) -> Option<T> {
        let mut picked = None;
        for (value, label, enabled) in &self.entries {
            let shown = body
                .item(label)
                .check(Some(self.chosen == Some(*value)))
                .enabled(*enabled)
                .show();
            placed.push((control(*value), shown.rect));
            if shown.intent.is_some() {
                picked = Some(*value);
                body.close();
            }
        }
        picked
    }

    /// The same list one level down: a row of the open menu that says what is chosen.
    fn nested(
        &self,
        body: &mut patmos_kit::MenuBody<'_>,
        (label, row_w, row): (&str, f32, Control),
        placed: &mut Vec<(Control, Rect)>,
        control: impl Fn(T) -> Control,
    ) -> Option<T> {
        let top = body.custom(|ui| ui.cursor().min);
        let picked = body.submenu(label, self.value(), |body| self.show(body, placed, control));
        let bottom = body.custom(|ui| ui.cursor().min.y);
        let rect = Rect::from_min_max(top, Pos2::new(top.x + row_w, bottom));
        placed.push((row, rect));
        picked.flatten()
    }

    fn value(&self) -> Option<&str> {
        self.entries
            .iter()
            .find(|(value, ..)| self.chosen == Some(*value))
            .map(|(_, label, _)| label.as_str())
    }
}

fn colour_choices(tr: &Tr, state: &State<'_>) -> Choices<Colour> {
    Choices {
        entries: Colour::SEARCH
            .iter()
            .map(|colour| (*colour, tr.t(colour_key(*colour)), true))
            .collect(),
        chosen: super::super::super::fundo_search::colour_of_query(state.search)
            .filter(|_| state.colour_on),
    }
}

fn sort_choices(tr: &Tr, state: &State<'_>) -> Choices<Sort> {
    Choices {
        entries: [Sort::Name, Sort::Colour]
            .map(|sort| (sort, tr.t(sort_key(sort)), true))
            .into(),
        chosen: Some(state.sort),
    }
}

fn rows_choices(ui: &egui::Ui, metrics: Metrics, tr: &Tr, state: &State<'_>) -> Choices<u8> {
    let fit = rows_that_fit(ui, metrics);
    Choices {
        entries: (1..=4u8)
            .map(|n| (n, tr.t_count("bg-rows", n as usize), n as usize <= fit))
            .collect(),
        chosen: Some(state.rows.clamp(1, 4)),
    }
}

pub(crate) fn colour_key(colour: Colour) -> &'static str {
    match colour {
        Colour::Blue => "bg-colour-blue",
        Colour::Green => "bg-colour-green",
        Colour::Yellow => "bg-colour-yellow",
        Colour::Orange => "bg-colour-orange",
        Colour::Red => "bg-colour-red",
        Colour::Purple => "bg-colour-purple",
        Colour::White => "bg-colour-white",
        Colour::Black => "bg-colour-black",
        Colour::Grey => "bg-colour-grey",
    }
}

fn colour_button(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    let label = tr.t("bg-colour");
    let on = state.colour_on;
    let control = Control::Colour;
    let popup = menu_button(
        ui,
        rect,
        metrics,
        state,
        COLOUR_MENU,
        &label,
        on,
        control,
        out,
    );
    let Some(popup) = popup else { return };
    let choices = colour_choices(tr, state);
    let shown = patmos_kit::Menu::new(COLOUR_MENU_W).show(popup, metrics, &ui.theme(), |body| {
        choices.show(body, &mut out.controls, Control::ColourChoice)
    });
    if let Some(colour) = shown.and_then(|shown| shown.inner) {
        out.intents.push(Intent::Colour(colour));
    }
}

fn sort_button(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    let label = tr.t(sort_key(state.sort));
    let control = Control::Sort;
    let popup = menu_button(
        ui, rect, metrics, state, SORT_MENU, &label, false, control, out,
    );
    let Some(popup) = popup else { return };
    let choices = sort_choices(tr, state);
    let shown = patmos_kit::Menu::new(SORT_MENU_W).show(popup, metrics, &ui.theme(), |body| {
        choices.show(body, &mut out.controls, Control::SortChoice)
    });
    push_sort(state, shown.and_then(|shown| shown.inner), out);
}

fn push_sort(state: &State<'_>, picked: Option<Sort>, out: &mut Out) {
    if let Some(sort) = picked.filter(|sort| *sort != state.sort) {
        out.intents.push(Intent::Sort(sort));
    }
}

fn rows_button(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    let label = tr.t_count("bg-rows", state.rows.clamp(1, 4) as usize);
    let control = Control::Rows;
    let popup = menu_button(
        ui, rect, metrics, state, ROWS_MENU, &label, false, control, out,
    );
    let Some(popup) = popup else { return };
    let choices = rows_choices(ui, metrics, tr, state);
    let shown = patmos_kit::Menu::new(ROWS_W).show(popup, metrics, &ui.theme(), |body| {
        choices.show(body, &mut out.controls, Control::RowsChoice)
    });
    push_rows(state, shown.and_then(|shown| shown.inner), out);
}

fn push_rows(state: &State<'_>, picked: Option<u8>, out: &mut Out) {
    if let Some(rows) = picked.filter(|rows| *rows != state.rows.clamp(1, 4)) {
        out.intents.push(Intent::Rows(rows));
    }
}

/// "⋯": what the header has no room for. Lit while a colour is chosen, which it hides.
fn more_button(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
    sort_too: bool,
    out: &mut Out,
) {
    let id = egui::Id::unique(MORE_MENU);
    let open = egui::Popup::is_id_open(ui.ctx(), id);
    let mut slot = at(ui, rect, MORE_MENU);
    let button = IconButton::new(Icon::Dots, &tr.t("bg-more"))
        .variant(Variant::Ghost)
        .size(Size::Sm)
        .on(open || state.colour_on)
        .enabled(state.enabled)
        .show(&mut slot, metrics, MORE_MENU);
    out.controls.push((Control::More, button.rect));
    let pressed = button.intent.is_some();
    let Some(popup) = open_popup(ui, button.rect, metrics, state, id, pressed) else {
        return;
    };
    let colours = colour_choices(tr, state);
    let sorts = sort_choices(tr, state);
    let rows = rows_choices(ui, metrics, tr, state);
    let labels = ["bg-colour-only", "bg-sort", "bg-rows-label"].map(|key| tr.t(key));
    let placed = &mut out.controls;
    let shown = patmos_kit::Menu::new(MORE_MENU_W).show(popup, metrics, &ui.theme(), |body| {
        let row_w = metrics.px(MORE_MENU_W);
        let colour = colours.nested(
            body,
            (&labels[0], row_w, Control::Colour),
            placed,
            Control::ColourChoice,
        );
        let sort = sort_too
            .then(|| {
                let row = (labels[1].as_str(), row_w, Control::Sort);
                sorts.nested(body, row, placed, Control::SortChoice)
            })
            .flatten();
        let row = (labels[2].as_str(), row_w, Control::Rows);
        let rows = rows.nested(body, row, placed, Control::RowsChoice);
        if colour.is_some() || sort.is_some() || rows.is_some() {
            body.close();
        }
        (colour, sort, rows)
    });
    if let Some((colour, sort, rows)) = shown.map(|shown| shown.inner) {
        if let Some(colour) = colour {
            out.intents.push(Intent::Colour(colour));
        }
        push_sort(state, sort, out);
        push_rows(state, rows, out);
    }
}

fn playlist_button(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    state: &State<'_>,
    out: &mut Out,
) {
    let current = state
        .playlists
        .get(state.playlist)
        .map(String::as_str)
        .unwrap_or("");
    let text_w = (rect.width()
        - metrics.space(patmos_kit::space::MD) * 2.0
        - patmos_kit::icon_size(metrics)
        - metrics.space(patmos_kit::space::SM))
    .max(0.0);
    let label = patmos_kit::ellipsize(ui, current, metrics.font(TextRole::Small), text_w);
    let control = Control::Playlist;
    let popup = menu_button(
        ui,
        rect,
        metrics,
        state,
        PLAYLIST_MENU,
        &label,
        false,
        control,
        out,
    );
    let Some(popup) = popup else { return };
    let theme = ui.theme();
    let font = metrics.font(TextRole::Body);
    let widest = state
        .playlists
        .iter()
        .map(|name| {
            ui.painter()
                .layout_no_wrap(name.clone(), font.clone(), theme.text.primary)
                .size()
                .x
        })
        .fold(0.0_f32, f32::max);
    let menu_w = (widest / metrics.scale
        + patmos_kit::space::MD * 2.0
        + patmos_kit::size::ICON
        + patmos_kit::space::SM)
        .max(rect.width() / metrics.scale);
    let mut picked = None;
    let _ = patmos_kit::Menu::new(menu_w).show(popup, metrics, &theme, |body| {
        for (index, name) in state.playlists.iter().enumerate() {
            let shown = body.item(name).check(Some(index == state.playlist)).show();
            if shown.intent.is_some() {
                picked = Some(index);
                body.close();
            }
        }
    });
    if let Some(index) = picked {
        out.intents.push(Intent::Playlist(index));
    }
}
