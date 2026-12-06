//! Numeric input boxes and slider rows for the Settings screen.

use std::sync::Arc;

use bevy_egui::egui::{self, Align, CornerRadius, FontId, Id, Layout, Stroke, Style};

use crate::core::ui::{theme, widgets};

use super::components::{ROW_HEIGHT, left_label};

#[derive(Clone)]
struct CachedNumericStyle {
    size_bits: (u32, u32),
    theme_gen: u64,
    style: Arc<Style>,
}

fn apply_numeric_input_style(ui: &mut egui::Ui, size: egui::Vec2) {
    let key = Id::new("aimrust_cached_numeric_input_style");
    let size_bits = (size.x.to_bits(), size.y.to_bits());
    let theme_gen = theme::palette().generation;

    let cached = ui.ctx().data(|d| d.get_temp::<CachedNumericStyle>(key));
    if let Some(entry) = cached
        && entry.size_bits == size_bits
        && entry.theme_gen == theme_gen
    {
        ui.set_style(Arc::clone(&entry.style));
        return;
    }

    let mut style = (**ui.style()).clone();
    style.override_font_id = Some(FontId::monospace(12.0));
    style.spacing.interact_size = size;
    style.spacing.button_padding = egui::vec2(4.0, 1.0);
    style.visuals.extreme_bg_color = widgets::surface_2();
    style.visuals.override_text_color = Some(widgets::text());

    let set_widget_style = |w: &mut egui::style::WidgetVisuals, border: egui::Color32| {
        w.bg_fill = widgets::surface_2();
        w.corner_radius = CornerRadius::same(6);
        w.bg_stroke = Stroke::new(1.0, border);
        w.fg_stroke = Stroke::new(1.0, widgets::text());
    };

    set_widget_style(&mut style.visuals.widgets.inactive, widgets::border());
    set_widget_style(&mut style.visuals.widgets.hovered, widgets::accent_cyan());
    set_widget_style(&mut style.visuals.widgets.active, widgets::accent_cyan());
    set_widget_style(&mut style.visuals.widgets.open, widgets::accent_cyan());

    style.visuals.selection.bg_fill = widgets::accent_cyan().gamma_multiply(0.4);
    style.visuals.selection.stroke = Stroke::new(1.0, widgets::accent_cyan());

    let arc = Arc::new(style);
    ui.ctx().data_mut(|d| {
        d.insert_temp(
            key,
            CachedNumericStyle {
                size_bits,
                theme_gen,
                style: Arc::clone(&arc),
            },
        );
    });
    ui.set_style(arc);
}

#[derive(Clone)]
struct CachedSliderStyle {
    theme_gen: u64,
    slider_w_bits: u32,
    style: Arc<Style>,
}

fn apply_slider_row_style(ui: &mut egui::Ui, slider_w: f32) {
    let key = Id::new("aimrust_cached_slider_row_style");
    let slider_w_bits = slider_w.to_bits();
    let theme_gen = theme::palette().generation;

    let cached = ui.ctx().data(|d| d.get_temp::<CachedSliderStyle>(key));
    if let Some(entry) = cached
        && entry.slider_w_bits == slider_w_bits
        && entry.theme_gen == theme_gen
    {
        ui.set_style(Arc::clone(&entry.style));
        return;
    }

    let mut style = (**ui.style()).clone();
    style.spacing.item_spacing.x = 8.0;
    style.spacing.slider_width = slider_w;
    style.visuals.selection.bg_fill = widgets::accent_cyan();
    style.visuals.widgets.inactive.bg_fill = widgets::surface_2();
    style.visuals.widgets.hovered.bg_fill = widgets::accent_cyan();
    style.visuals.widgets.active.bg_fill = widgets::accent_cyan();

    let arc = Arc::new(style);
    ui.ctx().data_mut(|d| {
        d.insert_temp(
            key,
            CachedSliderStyle {
                theme_gen,
                slider_w_bits,
                style: Arc::clone(&arc),
            },
        );
    });
    ui.set_style(arc);
}

/// Interactive numeric input box for f32 values supporting direct keyboard typing and dragging.
pub fn numeric_input_f32(
    ui: &mut egui::Ui,
    val: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    speed: f64,
    decimals: usize,
    size: egui::Vec2,
) -> egui::Response {
    numeric_input_f32_with_suffix(ui, val, range, speed, decimals, "", size)
}

/// Interactive numeric input box for f32 values with an optional display suffix (e.g. `"°"`).
pub fn numeric_input_f32_with_suffix(
    ui: &mut egui::Ui,
    val: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    speed: f64,
    decimals: usize,
    suffix: &str,
    size: egui::Vec2,
) -> egui::Response {
    ui.scope(|ui| {
        apply_numeric_input_style(ui, size);
        let mut drag = egui::DragValue::new(val)
            .range(range)
            .speed(speed)
            .min_decimals(decimals.min(1))
            .max_decimals(decimals.max(1));
        if !suffix.is_empty() {
            drag = drag.suffix(suffix);
        }
        ui.add_sized(size, drag)
    })
    .inner
}

/// Interactive numeric input box for u32 values supporting direct keyboard typing and dragging.
pub fn numeric_input_u32(
    ui: &mut egui::Ui,
    val: &mut u32,
    range: std::ops::RangeInclusive<u32>,
    size: egui::Vec2,
) -> egui::Response {
    numeric_input_u32_with_suffix(ui, val, range, "", None, size)
}

/// Interactive numeric input box for u32 values with optional suffix and custom `0` label.
pub fn numeric_input_u32_with_suffix(
    ui: &mut egui::Ui,
    val: &mut u32,
    range: std::ops::RangeInclusive<u32>,
    suffix: &str,
    zero_label: Option<&str>,
    size: egui::Vec2,
) -> egui::Response {
    ui.scope(|ui| {
        apply_numeric_input_style(ui, size);
        let mut drag = egui::DragValue::new(val).range(range).speed(1.0);
        if let Some(z_label) = zero_label {
            let z = z_label.to_owned();
            let suf = suffix.to_owned();
            drag = drag.custom_formatter(move |n, _| {
                if n.round() as u32 == 0 {
                    z.clone()
                } else {
                    format!("{}{}", n.round() as u32, suf)
                }
            });
        } else if !suffix.is_empty() {
            drag = drag.suffix(suffix);
        }
        ui.add_sized(size, drag)
    })
    .inner
}

/// Slider row with strictly left-aligned label, expanding cyan track, and flush-right value box.
pub fn slider_row(
    ui: &mut egui::Ui,
    label: &str,
    val: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    decimals: usize,
    fixed_slider_width: Option<f32>,
) {
    let row_w = ui.available_width();
    ui.allocate_ui_with_layout(
        egui::vec2(row_w, ROW_HEIGHT),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let label_w = if label.is_empty() {
                0.0
            } else {
                let w = (row_w * 0.28).clamp(74.0, 114.0);
                left_label(ui, label, w);
                w + 8.0
            };

            let input_w = 50.0;
            let slider_w =
                fixed_slider_width.unwrap_or_else(|| (row_w - label_w - input_w - 8.0).max(48.0));

            apply_slider_row_style(ui, slider_w);

            ui.add(egui::Slider::new(val, range.clone()).show_value(false));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                numeric_input_f32(ui, val, range, 0.1, decimals, egui::vec2(input_w, 22.0));
            });
        },
    );
}

/// Slider row for integer values with strictly left-aligned label, expanding track, and flush-right value box.
pub fn slider_row_u32(
    ui: &mut egui::Ui,
    label: &str,
    val: &mut u32,
    range: std::ops::RangeInclusive<u32>,
    fixed_slider_width: Option<f32>,
) {
    let row_w = ui.available_width();
    ui.allocate_ui_with_layout(
        egui::vec2(row_w, ROW_HEIGHT),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let label_w = if label.is_empty() {
                0.0
            } else {
                let w = (row_w * 0.28).clamp(74.0, 114.0);
                left_label(ui, label, w);
                w + 8.0
            };

            let input_w = 50.0;
            let slider_w =
                fixed_slider_width.unwrap_or_else(|| (row_w - label_w - input_w - 8.0).max(48.0));

            apply_slider_row_style(ui, slider_w);

            ui.add(egui::Slider::new(val, range.clone()).show_value(false));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                numeric_input_u32(ui, val, range, egui::vec2(input_w, 22.0));
            });
        },
    );
}
