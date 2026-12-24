//! A colour picker: shade square, hue strip and hex field, for one colour.
//!
//! The hue is kept while the colour is grey or black. A wrong hex shows the error in
//! reserved space and changes nothing. Shown colours go through [`color_from_rgba`];
//! every other colour comes from the theme.

use super::ThemeExt;
use std::fmt::Debug;
use std::hash::Hash;

use egui::{self, Align2, Pos2, Rect, Stroke, Vec2};

use super::draw;
use super::field::{Field, TextInput, edit_in};
use super::tokens::{TextRole, radius, size, space};
use super::{Card, Metrics, Response, color_from_rgba};

/// Card size at scale 1. Height is the design card plus the reserved error line.
pub const COLOUR_PICKER_W: f32 = 248.0;
pub const COLOUR_PICKER_H: f32 = 308.0;
/// Hue strip and shade square inside the picker.
pub const HUE_H: f32 = 16.0;
pub const SHADE: f32 = 160.0;
/// The ring that marks the chosen shade.
const MARK_R: f32 = 5.0;
const MARK_STROKE: f32 = 2.0;
/// Below this saturation or value the colour is grey or black, and hue is undefined.
const GREY: f32 = 0.001;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColourPickerIntent {
    Set([u8; 3]),
}

/// One colour: shade, hue and hex.
pub struct ColourPicker<'a> {
    pub title: &'a str,
    pub colour: [u8; 3],
    pub hex: &'a mut String,
    pub hex_label: &'a str,
    pub hex_hint: &'a str,
    /// Shown under the hex field when the text is not a colour.
    pub error: &'a str,
    pub shade_label: &'a str,
    pub hue_label: &'a str,
    pub enabled: bool,
}

#[derive(Clone, Copy, Debug)]
struct Memory {
    hue: f32,
    sat: f32,
    val: f32,
}

pub fn colour_picker(
    ui: &mut egui::Ui,
    metrics: Metrics,
    id: impl Hash + Debug,
    picker: ColourPicker<'_>,
) -> Response<ColourPickerIntent> {
    draw::in_id(ui, id, |ui| {
        let size = Vec2::new(metrics.px(COLOUR_PICKER_W), metrics.px(COLOUR_PICKER_H));
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::empty());
        let mem_id = ui.scope_id().with("hsv");
        let mut memory = load_memory(ui, mem_id, picker.colour);
        let parsed = parse_hex(picker.hex);
        let invalid = parsed.is_none();
        let mut intent = None;
        let inner = Card::inner(rect, metrics);
        let mut cut = super::Cut::new(inner);
        let title = cut.top(metrics.px(size::CAPTION_H));
        let shade = cut.top(metrics.px(SHADE));
        let _ = cut.top(metrics.space(space::SM));
        let hue = cut.top(metrics.px(HUE_H));
        let _ = cut.top(metrics.space(space::MD));
        let field = Field {
            label: picker.hex_label,
            error: invalid.then_some(picker.error),
            ..Field::default()
        };
        let field_rect = cut.top(metrics.px(field.height(size::CONTROL)));

        let shade_state = draw::interact_as(
            ui,
            shade,
            ui.scope_id().with("shade"),
            picker.enabled,
            picker.shade_label,
            egui::Sense::click_and_drag(),
            egui::Role::Slider,
        );
        let hue_state = draw::interact_as(
            ui,
            hue,
            ui.scope_id().with("hue"),
            picker.enabled,
            picker.hue_label,
            egui::Sense::click_and_drag(),
            egui::Role::Slider,
        );
        if picker.enabled {
            if shade_state.response.dragged() || shade_state.response.clicked() {
                if let Some(pos) = shade_state.response.interact_pointer_pos() {
                    memory.sat = ((pos.x - shade.left()) / shade.width()).clamp(0.0, 1.0);
                    memory.val = (1.0 - (pos.y - shade.top()) / shade.height()).clamp(0.0, 1.0);
                    intent = Some(ColourPickerIntent::Set(hsv_to_rgb(
                        memory.hue, memory.sat, memory.val,
                    )));
                }
            } else if shade_state.focused
                && let Some(next) = nudge_shade(ui, memory)
            {
                memory = next;
                intent = Some(ColourPickerIntent::Set(hsv_to_rgb(
                    memory.hue, memory.sat, memory.val,
                )));
            }
        }
        if picker.enabled && intent.is_none() {
            if hue_state.response.dragged() || hue_state.response.clicked() {
                if let Some(pos) = hue_state.response.interact_pointer_pos() {
                    memory.hue = ((pos.x - hue.left()) / hue.width()).clamp(0.0, 1.0);
                    if memory.sat < GREY {
                        memory.sat = 1.0;
                    }
                    if memory.val < GREY {
                        memory.val = 1.0;
                    }
                    intent = Some(ColourPickerIntent::Set(hsv_to_rgb(
                        memory.hue, memory.sat, memory.val,
                    )));
                }
            } else if hue_state.focused {
                let step = ui.input(|input| {
                    f32::from(i8::from(input.key_pressed(egui::Key::ArrowRight)))
                        - f32::from(i8::from(input.key_pressed(egui::Key::ArrowLeft)))
                });
                if step != 0.0 {
                    memory.hue = (memory.hue + step * 0.05).rem_euclid(1.0);
                    if memory.sat < GREY {
                        memory.sat = 1.0;
                    }
                    if memory.val < GREY {
                        memory.val = 1.0;
                    }
                    intent = Some(ColourPickerIntent::Set(hsv_to_rgb(
                        memory.hue, memory.sat, memory.val,
                    )));
                }
            }
        }

        Card::new().show(ui, metrics, rect, "card", |ui, _inner| {
            draw::paint_text(
                ui,
                title,
                picker.title,
                metrics.strong(TextRole::Caption),
                if picker.enabled {
                    ui.theme().text.soft
                } else {
                    ui.theme().text.disabled
                },
                Align2::LEFT_CENTER,
            );
            paint_shade(ui, shade, memory.hue);
            let mark = Pos2::new(
                shade.left() + shade.width() * memory.sat,
                shade.top() + shade.height() * (1.0 - memory.val),
            );
            ui.painter().circle_stroke(
                mark,
                metrics.px(MARK_R),
                Stroke::new(metrics.px(MARK_STROKE), ui.theme().text.primary),
            );
            paint_hue(ui, hue);
            let hx = hue.left() + hue.width() * memory.hue;
            ui.painter().vline(
                hx,
                hue.y_range(),
                Stroke::new(metrics.px(MARK_STROKE), ui.theme().text.primary),
            );
        });
        draw::focus_ring(ui, metrics, shade, metrics.radius(radius::SM), &shade_state);
        draw::focus_ring(ui, metrics, hue, metrics.radius(radius::SM), &hue_state);

        let field_w = COLOUR_PICKER_W - 2.0 * space::LG;
        let mut at = super::place(ui, field_rect, "hex-place");
        let _ = field.show(
            &mut at,
            metrics,
            "hex",
            field_w,
            size::CONTROL,
            |ui, control, invalid_field| {
                edit_in(
                    ui,
                    metrics,
                    control,
                    TextInput {
                        text: picker.hex,
                        hint: picker.hex_hint,
                        enabled: picker.enabled,
                        on: false,
                        width: field_w,
                        password: false,
                        number: false,
                        focus: false,
                        select_all: false,
                        invalid: invalid_field,
                    },
                )
            },
        );

        let parsed = parse_hex(picker.hex);
        if picker.enabled
            && intent.is_none()
            && let Some(rgb) = parsed.filter(|rgb| *rgb != picker.colour)
        {
            intent = Some(ColourPickerIntent::Set(rgb));
            memory = memory_from_rgb(rgb, memory.hue);
        }

        if let Some(ColourPickerIntent::Set(rgb)) = intent {
            *picker.hex = format_hex(rgb);
            memory = memory_from_rgb(rgb, memory.hue);
        } else if parsed == Some(picker.colour) {
            let formatted = format_hex(picker.colour);
            if picker.hex.as_str() != formatted {
                *picker.hex = formatted;
            }
        } else if picker.hex.is_empty() {
            *picker.hex = format_hex(picker.colour);
        }

        store_memory(ui, mem_id, memory);
        Response { rect, intent }
    })
}

fn load_memory(ui: &egui::Ui, id: egui::Id, colour: [u8; 3]) -> Memory {
    let stored = ui.ctx().data_mut(|data| data.get_persisted::<Memory>(id));
    match stored {
        Some(memory) => {
            let from = memory_from_rgb(colour, memory.hue);
            if from.sat < GREY || from.val < GREY {
                Memory {
                    hue: memory.hue,
                    sat: from.sat,
                    val: from.val,
                }
            } else {
                from
            }
        }
        None => memory_from_rgb(colour, 0.0),
    }
}

fn store_memory(ui: &egui::Ui, id: egui::Id, memory: Memory) {
    ui.ctx().data_mut(|data| data.insert_persisted(id, memory));
}

fn memory_from_rgb(colour: [u8; 3], keep_hue: f32) -> Memory {
    let (hue, sat, val) = rgb_to_hsv(colour);
    Memory {
        hue: if sat < GREY || val < GREY {
            keep_hue
        } else {
            hue
        },
        sat,
        val,
    }
}

fn nudge_shade(ui: &egui::Ui, memory: Memory) -> Option<Memory> {
    let (dx, dy) = ui.input(|input| {
        let dx = f32::from(i8::from(input.key_pressed(egui::Key::ArrowRight)))
            - f32::from(i8::from(input.key_pressed(egui::Key::ArrowLeft)));
        let dy = f32::from(i8::from(input.key_pressed(egui::Key::ArrowUp)))
            - f32::from(i8::from(input.key_pressed(egui::Key::ArrowDown)));
        (dx, dy)
    });
    if dx == 0.0 && dy == 0.0 {
        None
    } else {
        Some(Memory {
            hue: memory.hue,
            sat: (memory.sat + dx * 0.05).clamp(0.0, 1.0),
            val: (memory.val + dy * 0.05).clamp(0.0, 1.0),
        })
    }
}

fn paint_hue(ui: &egui::Ui, rect: Rect) {
    let steps = 24;
    let w = rect.width() / steps as f32;
    for i in 0..steps {
        let hue = i as f32 / steps as f32;
        let cell = Rect::from_min_size(
            Pos2::new(rect.left() + i as f32 * w, rect.top()),
            Vec2::new(w + 0.5, rect.height()),
        );
        ui.painter().rect_filled(cell, 0, hsv_color(hue, 1.0, 1.0));
    }
}

fn paint_shade(ui: &egui::Ui, rect: Rect, hue: f32) {
    let cols = 16;
    let rows = 16;
    let cw = rect.width() / cols as f32;
    let rh = rect.height() / rows as f32;
    for y in 0..rows {
        for x in 0..cols {
            let sat = x as f32 / (cols - 1) as f32;
            let val = 1.0 - y as f32 / (rows - 1) as f32;
            let cell = Rect::from_min_size(
                Pos2::new(rect.left() + x as f32 * cw, rect.top() + y as f32 * rh),
                Vec2::new(cw + 0.5, rh + 0.5),
            );
            ui.painter().rect_filled(cell, 0, hsv_color(hue, sat, val));
        }
    }
}

fn hsv_color(h: f32, s: f32, v: f32) -> egui::Color32 {
    let [r, g, b] = hsv_to_rgb(h, s, v);
    color_from_rgba([r, g, b, 255])
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let h = h.rem_euclid(1.0) * 6.0;
    let i = h.floor() as i32;
    let f = h.fract();
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    let (r, g, b) = match i.rem_euclid(6) {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    [
        (r * 255.0).round() as u8,
        (g * 255.0).round() as u8,
        (b * 255.0).round() as u8,
    ]
}

fn rgb_to_hsv([r, g, b]: [u8; 3]) -> (f32, f32, f32) {
    let r = f32::from(r) / 255.0;
    let g = f32::from(g) / 255.0;
    let b = f32::from(b) / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let val = max;
    let sat = if max <= GREY { 0.0 } else { delta / max };
    let hue = if delta <= GREY {
        0.0
    } else if (max - r).abs() < f32::EPSILON {
        ((g - b) / delta).rem_euclid(6.0) / 6.0
    } else if (max - g).abs() < f32::EPSILON {
        ((b - r) / delta + 2.0) / 6.0
    } else {
        ((r - g) / delta + 4.0) / 6.0
    };
    (hue, sat, val)
}

/// `#rgb`, `#rrggbb`, or the same without `#`. Case does not matter.
pub fn parse_hex(text: &str) -> Option<[u8; 3]> {
    let hex = text.trim().trim_start_matches('#');
    match hex.len() {
        3 => {
            let n = u16::from_str_radix(hex, 16).ok()?;
            let r = ((n >> 8) & 0xf) as u8;
            let g = ((n >> 4) & 0xf) as u8;
            let b = (n & 0xf) as u8;
            Some([r * 17, g * 17, b * 17])
        }
        6 => {
            let n = u32::from_str_radix(hex, 16).ok()?;
            Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
        }
        _ => None,
    }
}

pub fn format_hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}
