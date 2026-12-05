//! Component gallery: every kit widget in every state, one section per component and one
//! column per state, in both languages and at both ends of the scale.
//!
//! Opened by the hidden `--kit-gallery` flag and checked headless by the fit test. The
//! widgets are the real ones; only the sample words live here. Intents are dropped: this is a
//! showcase, so nothing a click would do is wired up, except the three toggles at the top.

use eframe::egui::{self, Align2, Rect, Vec2};

use super::draw::paint_text;
use super::icon::paint_icon;
use super::modal::{Card, card, paint_body};
use super::tokens::{
    self, BUTTON_W, COMMAND_H, DIALOG_H, DIALOG_W, Elevation, ICON_CELL_W, ICON_COLUMNS, RADIUS,
    TextRole, size, space,
};
use super::{
    Button, ButtonRole, Chip, ChoiceGrid, CommandButton, Icon, IconButton, MenuButton, MenuItem,
    MenuRoot, Metrics, Notice, NoticeTone, RoleButton, SegmentIntent, Segmented, ShortcutButton,
    Size, Slider, Switch, TextField, Tone, ViewToggle, Width, chip, choice_grid, close_button,
    command_button, menu_button, menu_item, menu_root, notice, role_button, segmented,
    shortcut_button, slider, switch, text_field, view_toggle,
};

/// Width of one state column at scale 1.
const CELL_W: f32 = BUTTON_W;
/// Width of the column that names the component. Wide enough for the longest section name.
const NAME_W: f32 = BUTTON_W + space::XXL;
/// Window edge to first widget.
const MARGIN: f32 = space::XXL;

/// Interface language of the sample words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    PtBr,
    En,
}

/// A sample word in both languages.
#[derive(Clone, Copy)]
struct Word(&'static str, &'static str);

impl Word {
    fn get(self, language: Language) -> &'static str {
        match language {
            Language::PtBr => self.0,
            Language::En => self.1,
        }
    }
}

// States, as captions under a column.
const IDLE: Word = Word("repouso", "idle");
const ON: Word = Word("ligado", "on");
const WARM: Word = Word("quente", "warm");
const DISABLED: Word = Word("desativado", "disabled");
const LONG: Word = Word("longo", "long");
const OPEN: Word = Word("aberto", "open");
const STRONG: Word = Word("forte", "strong");
const CHECKED: Word = Word("marcado", "checked");
const UNCHECKED: Word = Word("desmarcado", "unchecked");
const SEPARATOR: Word = Word("separador", "separator");
const KEY: Word = Word("atalho", "shortcut");
const NONE: Word = Word("nenhum", "none");
const CHOSEN: Word = Word("escolhido", "chosen");
const EMPTY: Word = Word("vazio", "empty");
const FILLED: Word = Word("preenchido", "filled");
const PASSWORD: Word = Word("senha", "password");
const START: Word = Word("início", "start");
const MIDDLE: Word = Word("meio", "middle");
const END: Word = Word("fim", "end");
const WARNING: Word = Word("aviso", "warning");
const BLUE_CONFIRM: Word = Word("confirmar azul", "blue confirm");

// Labels worn by the widgets.
const LABEL: Word = Word("Ok", "Ok");
const LONG_LABEL: Word = Word(
    "Uma frase longa demais para caber neste controle sem reticências",
    "A sentence far too long to fit this control without an ellipsis",
);
const CLOSE_LABEL: Word = Word("Fechar", "Close");
const CHOICE_LABEL: Word = Word("Escolha", "Choice");
const SAVE_LABEL: Word = Word("Salvar", "Save");
const ADD_LABEL: Word = Word("Adicionar", "Add");
const MENU_LABEL: Word = Word("Arquivo", "File");
const ITEM_LABEL: Word = Word("Abrir…", "Open…");
const HINT: Word = Word("Digite aqui", "Type here");
const SAMPLE: Word = Word("Cântico novo", "New song");
const NOTICE_TEXT: Word = Word("Atualização disponível", "Update available");
const NOTICE_WARNING: Word = Word("Sem conexão com o OBS", "OBS is not connected");
const DIALOG_TITLE: Word = Word("Apagar a música?", "Delete the song?");
const DIALOG_BODY: Word = Word(
    "Ela sai da biblioteca e dos roteiros que a usam.",
    "It leaves the library and every run order that uses it.",
);
const CONFIRM_LABEL: Word = Word("Apagar", "Delete");
const CANCEL_LABEL: Word = Word("Cancelar", "Cancel");
const KEY_LABEL: Word = Word("Preto", "Black");

// Sections.
const SECTION_COMMAND: Word = Word("Botão de comando", "Command button");
const SECTION_VIEW: Word = Word("Alternância", "View toggle");
const SECTION_CHIP: Word = Word("Etiqueta", "Chip");
const SECTION_ROLE: Word = Word("Botão de papel", "Role button");
const SECTION_SHORTCUT: Word = Word("Atalho", "Shortcut");
const SECTION_MENU_BUTTON: Word = Word("Botão de menu", "Menu button");
const SECTION_MENU_ROOT: Word = Word("Raiz de menu", "Menu root");
const SECTION_MENU_ITEM: Word = Word("Item de menu", "Menu item");
const SECTION_GRID: Word = Word("Grade de escolha", "Choice grid");
const SECTION_SEGMENTED: Word = Word("Segmentos", "Segmented");
const SECTION_TEXT: Word = Word("Campo de texto", "Text field");
const SECTION_SLIDER: Word = Word("Controle deslizante", "Slider");
const SECTION_SWITCH: Word = Word("Interruptor", "Switch");
const SECTION_NOTICE: Word = Word("Aviso", "Notice");
const NOTICE_SAVED: Word = Word("Salvo", "Saved");
const NOTICE_ACTION: Word = Word("Desfazer", "Undo");
const CARD_HEADER: Word = Word("Seção", "Section");
const SUCCESS: Word = Word("sucesso", "success");
const SECTION_DIALOG: Word = Word("Confirmação", "Confirm dialog");
const SHORT: Word = Word("pequeno", "small");
const ICONIC: Word = Word("ícone", "icon");
const KEYED: Word = Word("com tecla", "keyed");
const SHORT_DISABLED: Word = Word("pequeno inativo", "small disabled");
const ICON_TIP: Word = Word("Apagar", "Delete");
const SECTION_CLOSE: Word = Word("Botão de fechar", "Close button");
const SECTION_ICONS: Word = Word("Ícones", "Icons");
const SECTION_DIALOG_OFF: Word = Word("Confirmação inerte", "Inert confirm");

/// One screen of the gallery. Each fits the design window without a scrollbar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Buttons,
    Tones,
    Menus,
    Fields,
    Chrome,
    Icons,
}

impl Page {
    pub const ALL: [Self; 6] = [
        Self::Buttons,
        Self::Tones,
        Self::Menus,
        Self::Fields,
        Self::Chrome,
        Self::Icons,
    ];

    fn title(self) -> Word {
        match self {
            Self::Buttons => Word("Botões", "Buttons"),
            Self::Tones => Word("Tons de botão", "Button tones"),
            Self::Menus => Word("Menus e escolhas", "Menus and choices"),
            Self::Fields => Word("Campos", "Fields"),
            Self::Chrome => Word("Avisos e diálogos", "Notices and dialogs"),
            Self::Icons => Word("Ícones", "Icons"),
        }
    }
}

/// The two ends of the interface scale the gallery is shown at.
pub const SCALES: [f32; 2] = [Metrics::MAX_SCALE, Metrics::MIN_SCALE];

/// What the gallery shows, and the text its fields hold.
#[derive(Debug)]
pub struct Gallery {
    pub page: Page,
    /// Index into [`SCALES`].
    pub scale: usize,
    pub language: Language,
    empty: String,
    filled: String,
    secret: String,
}

impl Gallery {
    pub fn new(language: Language) -> Self {
        Self {
            page: Page::Buttons,
            scale: 0,
            language,
            empty: String::new(),
            filled: SAMPLE.get(language).to_owned(),
            secret: SAMPLE.get(language).to_owned(),
        }
    }

    pub fn metrics(&self) -> Metrics {
        Metrics::new(SCALES[self.scale.min(SCALES.len() - 1)])
    }

    /// Draws the toggles and the current page into `ui`.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let metrics = self.metrics();
        ui.painter().rect_filled(ui.max_rect(), 0, tokens::BG);
        ui.spacing_mut().item_spacing = Vec2::splat(metrics.space(space::SM));
        ui.add_space(metrics.px(MARGIN));
        ui.horizontal_top(|ui| {
            ui.add_space(metrics.px(MARGIN));
            ui.vertical(|ui| {
                self.toggles(ui, metrics);
                ui.add_space(metrics.space(space::XL));
                let cx = Cx {
                    metrics,
                    language: self.language,
                };
                match self.page {
                    Page::Buttons => buttons(ui, cx),
                    Page::Tones => tones(ui, cx),
                    Page::Menus => menus(ui, cx),
                    Page::Fields => self.fields(ui, cx),
                    Page::Chrome => chrome(ui, cx),
                    Page::Icons => icons(ui, cx),
                }
            });
        });
    }

    fn toggles(&mut self, ui: &mut egui::Ui, metrics: Metrics) {
        let language = self.language;
        ui.horizontal(|ui| {
            let pages = Page::ALL.map(|page| page.title().get(language));
            let picked = segmented(
                ui,
                metrics,
                "page",
                Segmented {
                    labels: &pages,
                    selected: Page::ALL.iter().position(|p| *p == self.page).unwrap_or(0),
                    enabled: true,
                    width: CELL_W * Page::ALL.len() as f32,
                },
            );
            if let Some(SegmentIntent::Select(index)) = picked.intent {
                self.page = Page::ALL[index];
            }
            ui.add_space(metrics.space(space::XL));
            let scales = ["1", "0,75"];
            let picked = segmented(
                ui,
                metrics,
                "scale",
                Segmented {
                    labels: &scales,
                    selected: self.scale,
                    enabled: true,
                    width: CELL_W,
                },
            );
            if let Some(SegmentIntent::Select(index)) = picked.intent {
                self.scale = index;
            }
            ui.add_space(metrics.space(space::XL));
            let picked = segmented(
                ui,
                metrics,
                "language",
                Segmented {
                    labels: &["pt-BR", "en"],
                    selected: usize::from(self.language == Language::En),
                    enabled: true,
                    width: CELL_W,
                },
            );
            if let Some(SegmentIntent::Select(index)) = picked.intent {
                self.language = if index == 0 {
                    Language::PtBr
                } else {
                    Language::En
                };
            }
        });
    }

    fn fields(&mut self, ui: &mut egui::Ui, cx: Cx) {
        let Cx { metrics, language } = cx;
        let hint = HINT.get(language);
        fn field<'a>(
            text: &'a mut String,
            hint: &'a str,
            (on, enabled, password): (bool, bool, bool),
        ) -> TextField<'a> {
            TextField {
                text,
                hint,
                enabled,
                on,
                width: CELL_W,
                password,
            }
        }
        let mut disabled = SAMPLE.get(language).to_owned();
        cx.row(ui, SECTION_TEXT, |ui| {
            cx.cell(ui, EMPTY, |ui| {
                text_field(
                    ui,
                    metrics,
                    "w",
                    field(&mut self.empty, hint, (false, true, false)),
                );
            });
            cx.cell(ui, FILLED, |ui| {
                text_field(
                    ui,
                    metrics,
                    "w",
                    field(&mut self.filled, hint, (false, true, false)),
                );
            });
            cx.cell(ui, ON, |ui| {
                let mut text = SAMPLE.get(language).to_owned();
                text_field(
                    ui,
                    metrics,
                    "w",
                    field(&mut text, hint, (true, true, false)),
                );
            });
            cx.cell(ui, DISABLED, |ui| {
                text_field(
                    ui,
                    metrics,
                    "w",
                    field(&mut disabled, hint, (false, false, false)),
                );
            });
            cx.cell(ui, PASSWORD, |ui| {
                text_field(
                    ui,
                    metrics,
                    "w",
                    field(&mut self.secret, hint, (false, true, true)),
                );
            });
        });
        cx.row(ui, SECTION_SLIDER, |ui| {
            let sample = |value, enabled| Slider {
                label: "Slider",
                value,
                enabled,
                width: CELL_W,
            };
            cx.cell(ui, START, |ui| {
                slider(ui, metrics, "w", sample(0.0, true));
            });
            cx.cell(ui, MIDDLE, |ui| {
                slider(ui, metrics, "w", sample(0.5, true));
            });
            cx.cell(ui, END, |ui| {
                slider(ui, metrics, "w", sample(1.0, true));
            });
            cx.cell(ui, DISABLED, |ui| {
                slider(ui, metrics, "w", sample(0.5, false));
            });
        });
        cx.row(ui, SECTION_SWITCH, |ui| {
            let sample = |label, on, enabled| Switch {
                label,
                on,
                enabled,
                width: CELL_W,
            };
            let label = LABEL.get(language);
            cx.cell(ui, IDLE, |ui| {
                switch(ui, metrics, "w", sample(label, false, true));
            });
            cx.cell(ui, ON, |ui| {
                switch(ui, metrics, "w", sample(label, true, true));
            });
            cx.cell(ui, DISABLED, |ui| {
                switch(ui, metrics, "w", sample(label, true, false));
            });
            cx.cell(ui, LONG, |ui| {
                switch(
                    ui,
                    metrics,
                    "w",
                    sample(LONG_LABEL.get(language), false, true),
                );
            });
        });
    }
}

/// What every section needs to draw itself.
#[derive(Clone, Copy)]
struct Cx {
    metrics: Metrics,
    language: Language,
}

impl Cx {
    /// A section: the component's name, then one column per state.
    fn row(self, ui: &mut egui::Ui, name: Word, columns: impl FnOnce(&mut egui::Ui)) {
        ui.push_id(name.0, |ui| {
            ui.horizontal_top(|ui| {
                let label = ui
                    .allocate_exact_size(
                        Vec2::new(self.metrics.px(NAME_W), self.metrics.px(COMMAND_H)),
                        egui::Sense::hover(),
                    )
                    .0;
                paint_text(
                    ui,
                    label,
                    name.get(self.language),
                    self.metrics.font(TextRole::Small),
                    tokens::TEXT_SOFT,
                    Align2::LEFT_CENTER,
                );
                columns(ui);
            });
        });
    }

    /// One state: the widget, and under it the state's name.
    fn cell(self, ui: &mut egui::Ui, state: Word, widget: impl FnOnce(&mut egui::Ui)) {
        self.wide_cell(ui, CELL_W, state, widget);
    }

    fn wide_cell(
        self,
        ui: &mut egui::Ui,
        width: f32,
        state: Word,
        widget: impl FnOnce(&mut egui::Ui),
    ) {
        ui.push_id(state.0, |ui| {
            ui.vertical(|ui| {
                ui.set_max_width(self.metrics.px(width));
                widget(ui);
                let caption = ui
                    .allocate_exact_size(
                        Vec2::new(self.metrics.px(width), self.metrics.px(size::CAPTION_H)),
                        egui::Sense::hover(),
                    )
                    .0;
                paint_text(
                    ui,
                    caption,
                    state.get(self.language),
                    self.metrics.font(TextRole::Caption),
                    tokens::MUTED,
                    Align2::LEFT_CENTER,
                );
            });
        });
    }
}

fn buttons(ui: &mut egui::Ui, cx: Cx) {
    let Cx { metrics, language } = cx;
    let label = LABEL.get(language);
    let long = LONG_LABEL.get(language);

    cx.row(ui, SECTION_COMMAND, |ui| {
        let sample = |label, key, on, warm, enabled| CommandButton {
            label,
            key,
            on,
            enabled,
            warm,
            toggle: true,
            width: CELL_W,
        };
        cx.cell(ui, IDLE, |ui| {
            command_button(
                ui,
                metrics,
                "w",
                sample(label, Some("F1"), false, false, true),
            );
        });
        cx.cell(ui, ON, |ui| {
            command_button(ui, metrics, "w", sample(label, None, true, false, true));
        });
        cx.cell(ui, WARM, |ui| {
            command_button(
                ui,
                metrics,
                "w",
                sample(KEY_LABEL.get(language), None, true, true, true),
            );
        });
        cx.cell(ui, DISABLED, |ui| {
            command_button(ui, metrics, "w", sample(label, None, false, false, false));
        });
        cx.cell(ui, LONG, |ui| {
            command_button(ui, metrics, "w", sample(long, None, false, false, true));
        });
    });

    cx.row(ui, SECTION_VIEW, |ui| {
        let sample = |label, on, enabled| ViewToggle {
            label,
            on,
            enabled,
            width: CELL_W,
        };
        cx.cell(ui, IDLE, |ui| {
            view_toggle(ui, metrics, "w", sample(label, false, true));
        });
        cx.cell(ui, ON, |ui| {
            view_toggle(ui, metrics, "w", sample(label, true, true));
        });
        cx.cell(ui, DISABLED, |ui| {
            view_toggle(ui, metrics, "w", sample(label, false, false));
        });
        cx.cell(ui, LONG, |ui| {
            view_toggle(ui, metrics, "w", sample(long, false, true));
        });
    });

    cx.row(ui, SECTION_CHIP, |ui| {
        let sample = |label, on, enabled| Chip {
            label,
            on,
            enabled,
            width: CELL_W,
        };
        cx.cell(ui, IDLE, |ui| {
            chip(ui, metrics, "w", sample(label, false, true));
        });
        cx.cell(ui, ON, |ui| {
            chip(ui, metrics, "w", sample(label, true, true));
        });
        cx.cell(ui, DISABLED, |ui| {
            chip(ui, metrics, "w", sample(label, false, false));
        });
        cx.cell(ui, LONG, |ui| {
            chip(ui, metrics, "w", sample(long, false, true));
        });
    });

    cx.row(ui, SECTION_ROLE, |ui| {
        let sample = |label, role, enabled| RoleButton {
            label,
            role,
            enabled,
            width: CELL_W,
        };
        let close = CLOSE_LABEL.get(language);
        let choice = CHOICE_LABEL.get(language);
        let save = SAVE_LABEL.get(language);
        cx.cell(ui, CLOSE_LABEL, |ui| {
            role_button(ui, metrics, "w", sample(close, ButtonRole::Close, true));
        });
        cx.cell(ui, CHOICE_LABEL, |ui| {
            role_button(
                ui,
                metrics,
                "w",
                sample(choice, ButtonRole::Choice { on: false }, true),
            );
        });
        cx.cell(ui, CHOSEN, |ui| {
            role_button(
                ui,
                metrics,
                "w",
                sample(choice, ButtonRole::Choice { on: true }, true),
            );
        });
        cx.cell(ui, SAVE_LABEL, |ui| {
            role_button(ui, metrics, "w", sample(save, ButtonRole::Save, true));
        });
        cx.cell(ui, ADD_LABEL, |ui| {
            role_button(
                ui,
                metrics,
                "w",
                sample(ADD_LABEL.get(language), ButtonRole::Add, true),
            );
        });
        cx.cell(ui, DISABLED, |ui| {
            role_button(ui, metrics, "w", sample(save, ButtonRole::Save, false));
        });
    });

    cx.row(ui, SECTION_SHORTCUT, |ui| {
        let sample = |on, warm, enabled, strong| ShortcutButton {
            key: "F2",
            label,
            on,
            enabled,
            warm,
            width: CELL_W,
            strong,
        };
        cx.cell(ui, IDLE, |ui| {
            shortcut_button(ui, metrics, "w", sample(false, false, true, false));
        });
        cx.cell(ui, ON, |ui| {
            shortcut_button(ui, metrics, "w", sample(true, false, true, false));
        });
        cx.cell(ui, WARM, |ui| {
            shortcut_button(ui, metrics, "w", sample(true, true, true, false));
        });
        cx.cell(ui, STRONG, |ui| {
            shortcut_button(ui, metrics, "w", sample(false, false, true, true));
        });
        cx.cell(ui, DISABLED, |ui| {
            shortcut_button(ui, metrics, "w", sample(false, false, false, false));
        });
    });

    cx.row(ui, SECTION_MENU_BUTTON, |ui| {
        let sample = |on, enabled| MenuButton {
            label: "Menu",
            enabled,
            on,
        };
        cx.cell(ui, IDLE, |ui| {
            menu_button(ui, metrics, "w", sample(false, true));
        });
        cx.cell(ui, ON, |ui| {
            menu_button(ui, metrics, "w", sample(true, true));
        });
        cx.cell(ui, DISABLED, |ui| {
            menu_button(ui, metrics, "w", sample(false, false));
        });
    });
}

fn tone_name(tone: Tone) -> Word {
    match tone {
        Tone::Neutral => Word("Neutro", "Neutral"),
        Tone::Accent => Word("Destaque", "Accent"),
        Tone::Live => Word("Aceso", "Live"),
        Tone::Warm => Word("Quente", "Warm"),
        Tone::Save => Word("Salvar", "Save"),
        Tone::Add => Word("Adicionar", "Add"),
        Tone::Danger => Word("Perigo", "Danger"),
        Tone::Close => Word("Fechar", "Close"),
    }
}

/// Every tone at both sizes, with an icon and key, disabled and with a long label.
fn tones(ui: &mut egui::Ui, cx: Cx) {
    let Cx { metrics, language } = cx;
    let label = LABEL.get(language);
    let long = LONG_LABEL.get(language);
    for tone in Tone::ALL {
        let fixed = Width::Fixed(CELL_W);
        cx.row(ui, tone_name(tone), |ui| {
            cx.cell(ui, IDLE, |ui| {
                Button::new(label)
                    .tone(tone)
                    .width(fixed)
                    .show(ui, metrics, "w");
            });
            cx.cell(ui, SHORT, |ui| {
                Button::new(label)
                    .tone(tone)
                    .size(Size::Sm)
                    .width(fixed)
                    .show(ui, metrics, "w");
            });
            cx.cell(ui, DISABLED, |ui| {
                Button::new(label)
                    .tone(tone)
                    .width(fixed)
                    .enabled(false)
                    .show(ui, metrics, "w");
            });
            cx.cell(ui, SHORT_DISABLED, |ui| {
                Button::new(label)
                    .tone(tone)
                    .size(Size::Sm)
                    .width(fixed)
                    .enabled(false)
                    .show(ui, metrics, "w");
            });
            cx.cell(ui, KEYED, |ui| {
                Button::new(label)
                    .tone(tone)
                    .icon(Icon::Check)
                    .key("F1")
                    .on(true)
                    .width(fixed)
                    .show(ui, metrics, "w");
            });
            cx.cell(ui, LONG, |ui| {
                Button::new(long)
                    .tone(tone)
                    .width(Width::Fill)
                    .show(ui, metrics, "w");
            });
            cx.cell(ui, ICONIC, |ui| {
                ui.horizontal(|ui| {
                    let tip = ICON_TIP.get(language);
                    IconButton::new(Icon::Trash, tip)
                        .tone(tone)
                        .on(true)
                        .show(ui, metrics, "md");
                    IconButton::new(Icon::Trash, tip)
                        .tone(tone)
                        .size(Size::Sm)
                        .enabled(false)
                        .show(ui, metrics, "sm");
                });
            });
        });
    }
    cx.row(ui, SECTION_CLOSE, |ui| {
        cx.cell(ui, CLOSE_LABEL, |ui| {
            close_button(ui, metrics, "w", CLOSE_LABEL.get(language));
        });
    });
}

fn menus(ui: &mut egui::Ui, cx: Cx) {
    let Cx { metrics, language } = cx;

    cx.row(ui, SECTION_MENU_ROOT, |ui| {
        let sample = |open, on| MenuRoot {
            label: MENU_LABEL.get(language),
            open,
            on,
            width: CELL_W,
            height: COMMAND_H,
            radius: RADIUS,
        };
        cx.cell(ui, IDLE, |ui| {
            menu_root(ui, metrics, "w", sample(false, false));
        });
        cx.cell(ui, CHOSEN, |ui| {
            menu_root(ui, metrics, "w", sample(false, true));
        });
        cx.cell(ui, OPEN, |ui| {
            menu_root(ui, metrics, "w", sample(true, true));
        });
    });

    cx.row(ui, SECTION_MENU_ITEM, |ui| {
        let sample = |check, enabled, separator| MenuItem {
            label: ITEM_LABEL.get(language),
            key: None,
            check,
            enabled,
            width: CELL_W,
            separator,
        };
        cx.cell(ui, IDLE, |ui| {
            menu_item(ui, metrics, "w", sample(None, true, false));
        });
        cx.cell(ui, UNCHECKED, |ui| {
            menu_item(ui, metrics, "w", sample(Some(false), true, false));
        });
        cx.cell(ui, CHECKED, |ui| {
            menu_item(ui, metrics, "w", sample(Some(true), true, false));
        });
        cx.cell(ui, DISABLED, |ui| {
            menu_item(ui, metrics, "w", sample(None, false, false));
        });
        cx.cell(ui, SEPARATOR, |ui| {
            menu_item(ui, metrics, "w", sample(None, true, true));
        });
        cx.cell(ui, KEY, |ui| {
            let item = MenuItem {
                key: Some("Ctrl+N"),
                ..sample(None, true, false)
            };
            menu_item(ui, metrics, "w", item);
        });
    });

    cx.row(ui, SECTION_GRID, |ui| {
        let labels = ["1", "2", "3", "4"];
        let sample = |selected, enabled| ChoiceGrid {
            labels: &labels,
            selected,
            columns: 2,
            enabled,
            width: CELL_W,
        };
        cx.cell(ui, NONE, |ui| {
            choice_grid(ui, metrics, "w", sample(None, true));
        });
        cx.cell(ui, CHOSEN, |ui| {
            choice_grid(ui, metrics, "w", sample(Some(2), true));
        });
        cx.cell(ui, DISABLED, |ui| {
            choice_grid(ui, metrics, "w", sample(Some(2), false));
        });
    });

    cx.row(ui, SECTION_SEGMENTED, |ui| {
        let labels = ["1", "2", "3"];
        let sample = |selected, enabled| Segmented {
            labels: &labels,
            selected,
            enabled,
            width: CELL_W,
        };
        cx.cell(ui, START, |ui| {
            segmented(ui, metrics, "w", sample(0, true));
        });
        cx.cell(ui, END, |ui| {
            segmented(ui, metrics, "w", sample(2, true));
        });
        cx.cell(ui, DISABLED, |ui| {
            segmented(ui, metrics, "w", sample(1, false));
        });
    });
}

/// Every icon of the font, in a grid, over the text colour.
fn icons(ui: &mut egui::Ui, cx: Cx) {
    let metrics = cx.metrics;
    cx.row(ui, SECTION_ICONS, |ui| {
        ui.vertical(|ui| {
            for line in Icon::ALL.chunks(ICON_COLUMNS) {
                ui.horizontal_top(|ui| {
                    for icon in line {
                        let name = Word(icon.name(), icon.name());
                        cx.wide_cell(ui, ICON_CELL_W, name, |ui| {
                            let size = Vec2::new(metrics.px(ICON_CELL_W), metrics.px(COMMAND_H));
                            let rect = ui.allocate_exact_size(size, egui::Sense::hover()).0;
                            paint_icon(ui, rect, *icon, metrics, tokens::TEXT);
                        });
                    }
                });
            }
        });
    });
}

fn chrome(ui: &mut egui::Ui, cx: Cx) {
    let Cx { metrics, language } = cx;

    cx.row(ui, SECTION_NOTICE, |ui| {
        let sample = |text, warning, enabled| Notice {
            text,
            close_label: CLOSE_LABEL.get(language),
            enabled,
            tone: if warning {
                NoticeTone::Warning
            } else {
                NoticeTone::Info
            },
            action: None,
        };
        let text = NOTICE_TEXT.get(language);
        let warning = NOTICE_WARNING.get(language);
        cx.wide_cell(ui, CELL_W * 2.0, IDLE, |ui| {
            notice(ui, metrics, "w", sample(text, false, true));
        });
        cx.wide_cell(ui, CELL_W * 2.0, WARNING, |ui| {
            notice(ui, metrics, "w", sample(warning, true, true));
        });
        cx.wide_cell(ui, CELL_W * 2.0, DISABLED, |ui| {
            notice(ui, metrics, "w", sample(text, false, false));
        });
        cx.wide_cell(ui, CELL_W * 1.5, SUCCESS, |ui| {
            notice(
                ui,
                metrics,
                "success",
                Notice {
                    text: NOTICE_SAVED.get(language),
                    close_label: CLOSE_LABEL.get(language),
                    enabled: true,
                    tone: NoticeTone::Success,
                    action: Some(NOTICE_ACTION.get(language)),
                },
            );
        });
    });

    // The card inside the frame a modal gives it, without the backdrop.
    let place = |ui: &mut egui::Ui, confirm_on, enabled| {
        let size = Vec2::new(metrics.px(DIALOG_W), metrics.px(DIALOG_H));
        let bounds = Rect::from_min_size(ui.cursor().min, size);
        ui.scope_builder(egui::UiBuilder::new().max_rect(bounds), |ui| {
            Elevation::Overlay.frame(metrics).show(ui, |ui| {
                let spec = Card {
                    title: DIALOG_TITLE.get(language),
                    confirm_label: CONFIRM_LABEL.get(language),
                    cancel_label: CANCEL_LABEL.get(language),
                    tone: if confirm_on {
                        Tone::Accent
                    } else {
                        Tone::Neutral
                    },
                    enabled,
                    confirm_enabled: true,
                };
                card(ui, metrics, spec, false, |ui, room| {
                    paint_body(ui, metrics, room, DIALOG_BODY.get(language));
                });
            });
        });
    };
    cx.row(ui, SECTION_DIALOG, |ui| {
        cx.wide_cell(ui, DIALOG_W, IDLE, |ui| place(ui, false, true));
        cx.wide_cell(ui, DIALOG_W, BLUE_CONFIRM, |ui| place(ui, true, true));
    });
    cx.row(ui, SECTION_DIALOG_OFF, |ui| {
        cx.wide_cell(ui, DIALOG_W, DISABLED, |ui| place(ui, false, false));
        cx.wide_cell(ui, CELL_W * 1.5, IDLE, |ui| {
            let rect = Rect::from_min_size(
                ui.cursor().min,
                Vec2::new(
                    metrics.px(CELL_W * 1.5),
                    metrics.px(size::ROW) + metrics.px(2.0),
                ),
            );
            ui.allocate_rect(rect, egui::Sense::hover());
            super::sheet::Card::new().show(ui, metrics, rect, "card", |ui, room| {
                let mut cut = super::Cut::new(room);
                let header = cut.top(metrics.px(size::CAPTION_H));
                ui.scope_builder(egui::UiBuilder::new().max_rect(header), |ui| {
                    super::section_header(ui, metrics, "header", CARD_HEADER.get(language));
                });
            });
        });
    });
}

/// The window behind `--kit-gallery`.
pub struct GalleryApp {
    gallery: Gallery,
}

impl GalleryApp {
    pub fn new(language: Language) -> Self {
        Self {
            gallery: Gallery::new(language),
        }
    }
}

impl eframe::App for GalleryApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.gallery.show(ui);
    }
}

#[cfg(test)]
mod tests;
