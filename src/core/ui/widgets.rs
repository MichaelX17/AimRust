//! Shared visual language for the dashboard-style UI.

use bevy_egui::egui;
use egui::{Color32, CornerRadius, Margin, RichText, Stroke};

use crate::core::ui::{fonts, theme, theme_palette};

pub const PAGE_MARGIN: f32 = 24.0;

#[inline]
pub fn bg() -> Color32 {
    theme_palette::current().bg
}
#[inline]
pub fn surface() -> Color32 {
    theme_palette::current().surface
}
#[inline]
pub fn surface_2() -> Color32 {
    theme_palette::current().surface_2
}
#[inline]
pub fn surface_hover() -> Color32 {
    theme_palette::current().surface_hover
}
#[inline]
pub fn border() -> Color32 {
    theme_palette::current().border
}
#[inline]
pub fn text() -> Color32 {
    theme_palette::current().text
}
#[inline]
pub fn text_weak() -> Color32 {
    theme_palette::current().text_weak
}
#[inline]
pub fn text_subtle() -> Color32 {
    theme_palette::current().text_subtle
}
#[inline]
pub fn grid() -> Color32 {
    theme_palette::current().grid
}
#[inline]
pub fn positive() -> Color32 {
    theme_palette::current().positive
}
#[inline]
pub fn negative() -> Color32 {
    theme_palette::current().negative
}
#[inline]
pub fn target_yellow() -> Color32 {
    theme_palette::current().highlight
}
#[inline]
pub fn target_yellow_dim() -> Color32 {
    theme_palette::current().highlight_dim
}
#[inline]
pub fn accent_cyan() -> Color32 {
    theme_palette::current().accent
}
#[inline]
pub fn accent_cyan_glow() -> Color32 {
    theme_palette::current().accent_glow
}
#[inline]
#[allow(dead_code)]
pub fn accent_violet() -> Color32 {
    theme_palette::current().accent_violet
}

/// Full-page dark background sized by the real window size.
pub fn page_inner(size: egui::Vec2) -> egui::Vec2 {
    egui::vec2(
        (size.x - PAGE_MARGIN * 2.0).max(200.0),
        (size.y - PAGE_MARGIN * 2.0).max(200.0),
    )
}

pub fn page(
    ctx: &egui::Context,
    id: &'static str,
    size: egui::Vec2,
    add: impl FnOnce(&mut egui::Ui),
) {
    egui::Area::new(egui::Id::new(theme::SHELL_AREA_ID))
        .fixed_pos(egui::Pos2::ZERO)
        .fade_in(false)
        .show(ctx, |ui| {
            egui::Frame::new().fill(bg()).show(ui, |ui| {
                let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                theme::paint_canvas_background(ctx, ui.painter(), rect);
                let page_order = if id == "time_select_modal" { 10 } else { 20 };
                let entrance = theme::content_entrance(
                    ctx,
                    theme::SHELL_ENTRANCE_SLOT,
                    egui::Id::new(("page", id)),
                    page_order,
                    true,
                );
                let inner_rect = egui::Rect::from_min_size(
                    rect.min + egui::vec2(PAGE_MARGIN + entrance.slide_x, PAGE_MARGIN),
                    page_inner(size),
                );
                let mut child = ui.new_child(
                    egui::UiBuilder::new()
                        .id_salt(id)
                        .max_rect(inner_rect)
                        .layout(egui::Layout::top_down(egui::Align::Min)),
                );
                child.set_clip_rect(rect);
                if entrance.opacity < 0.999 {
                    child.multiply_opacity(entrance.opacity);
                }
                add(&mut child);
            });
        });
}

/// Card painted at an exact size with top specular highlight and hairline border; content is clipped to it.
pub fn fixed_card(ui: &mut egui::Ui, size: egui::Vec2, add: impl FnOnce(&mut egui::Ui)) {
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    theme::paint_bento_card(ui.painter(), rect, 0.0, None);

    let mut content = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink(18.0))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    // Keep the card's own clipping but never paint outside the parent's
    // viewport (e.g. when a column of cards is scrolled).
    content.set_clip_rect(ui.clip_rect().intersect(rect));
    add(&mut content);
}

/// Rounded card using active theme surface, border, and corner radius.
pub fn card() -> egui::Frame {
    let p = theme_palette::current();
    egui::Frame::new()
        .fill(p.surface)
        .stroke(if p.border_enabled {
            Stroke::new(1.0, p.border)
        } else {
            Stroke::NONE
        })
        .corner_radius(CornerRadius::same(p.radius_lg))
        .inner_margin(Margin::same(16))
}

/// Smaller inset tile, used for stats inside cards.
#[allow(dead_code)]
pub fn tile() -> egui::Frame {
    let p = theme_palette::current();
    egui::Frame::new()
        .fill(p.surface_2)
        .corner_radius(CornerRadius::same(p.radius_md))
        .inner_margin(Margin::same(10))
}

pub fn small_label(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.label(
        RichText::new(text.into().to_uppercase())
            .font(fonts::bold(10.5))
            .color(text_subtle()),
    );
}

pub fn muted(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.label(
        RichText::new(text.into())
            .font(fonts::regular(12.5))
            .color(text_weak()),
    );
}

#[allow(dead_code)]
pub fn big_value(ui: &mut egui::Ui, text: impl Into<String>, size: f32) {
    ui.label(
        RichText::new(text.into())
            .size(size)
            .strong()
            .color(self::text()),
    );
}

#[allow(dead_code)]
pub fn chip(ui: &mut egui::Ui, text: &str, color: Color32) {
    egui::Frame::new()
        .fill(color.gamma_multiply(0.16))
        .stroke(Stroke::new(1.0, color.gamma_multiply(0.45)))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.0).strong().color(color));
        });
}

#[allow(dead_code)]
fn text_on(fill: Color32) -> Color32 {
    let [r, g, b, _] = fill.to_array();
    if (r as u16 + g as u16 + b as u16) / 3 > 170 {
        Color32::BLACK
    } else {
        Color32::WHITE
    }
}

#[allow(dead_code)]
pub fn primary_button(ui: &mut egui::Ui, text: &str, accent: Color32) -> egui::Response {
    ui.add(
        egui::Button::new(
            RichText::new(text)
                .size(14.0)
                .strong()
                .color(text_on(accent)),
        )
        .fill(accent)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(10))
        .min_size(egui::vec2(0.0, 38.0)),
    )
}

#[allow(dead_code)]
pub fn ghost_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let p = theme_palette::current();
    ui.add(
        egui::Button::new(RichText::new(text).size(13.0).color(p.text))
            .fill(p.surface_2)
            .stroke(if p.border_enabled {
                Stroke::new(1.0, p.border)
            } else {
                Stroke::NONE
            })
            .corner_radius(CornerRadius::same(p.radius_md))
            .min_size(egui::vec2(0.0, 34.0)),
    )
}

/// Minimal bar chart drawn with the painter.
#[allow(dead_code)]
pub fn bar_chart(
    ui: &mut egui::Ui,
    values: &[f32],
    accent: Color32,
    height: f32,
) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    if values.is_empty() {
        return;
    }
    let painter = ui.painter_at(rect);
    let max = values.iter().copied().fold(0.0f32, f32::max).max(1.0);
    let gap = 4.0;
    let count = values.len() as f32;
    let bar_width = ((rect.width() - gap * (count - 1.0)) / count).clamp(2.0, 26.0);
    let total_width = count * bar_width + gap * (count - 1.0);
    let start_x = rect.left() + ((rect.width() - total_width) * 0.5).max(0.0);

    for (index, value) in values.iter().enumerate() {
        let ratio = (value / max).clamp(0.03, 1.0);
        let bar_height = (rect.height() - 6.0) * ratio;
        let x = start_x + index as f32 * (bar_width + gap);
        let bar = egui::Rect::from_min_max(
            egui::pos2(x, rect.bottom() - bar_height),
            egui::pos2(x + bar_width, rect.bottom()),
        );
        let last = index + 1 == values.len();
        let color = if last {
            accent
        } else {
            accent.gamma_multiply(0.55)
        };
        painter.rect_filled(bar, CornerRadius::same(3), color);
    }
}

/// Formats an integer with thousands separators using a single stack pass (1 allocation).
pub fn thousands(value: i64) -> String {
    let mut n = value.unsigned_abs();
    let mut buf = [0u8; 27];
    let mut i = buf.len();
    let mut group = 0u8;

    loop {
        if group == 3 {
            i -= 1;
            buf[i] = b',';
            group = 0;
        }
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
        group += 1;
        if n == 0 {
            break;
        }
    }
    if value < 0 {
        i -= 1;
        buf[i] = b'-';
    }
    String::from_utf8(buf[i..].to_vec()).unwrap_or_default()
}
