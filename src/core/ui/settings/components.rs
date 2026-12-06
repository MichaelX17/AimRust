use bevy_egui::egui::{self, Align, CornerRadius, FontId, Layout, Pos2, Sense, Stroke, StrokeKind, Vec2};

use crate::core::ui::widgets;
pub use super::sliders::{slider_row, slider_row_u32};

pub const ROW_HEIGHT: f32 = 26.0;
pub const ROW_GAP: f32 = 8.0;

/// Strictly left-aligned fixed-width label cell (avoids both `add_sized` centering and shrink-to-fit drift).
pub fn left_label(ui: &mut egui::Ui, text: &str, width: f32) {
    ui.allocate_ui_with_layout(
        egui::vec2(width, ROW_HEIGHT),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.set_min_width(width);
            ui.set_max_width(width);
            ui.add(
                egui::Label::new(
                    egui::RichText::new(text)
                        .size(13.0)
                        .color(widgets::text_weak()),
                )
                .truncate(),
            );
        },
    );
}

/// Sleek pill toggle switch locked to AimRust's accent & surface tokens.
pub fn toggle_switch(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let desired_size = egui::vec2(38.0, 20.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, Sense::click());
    response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }

    let enabled = ui.is_enabled();
    let hovered = response.hovered() && enabled;
    let painter = ui.painter();

    let bg = if *on {
        if enabled {
            widgets::accent_cyan()
        } else {
            widgets::accent_cyan().gamma_multiply(0.35)
        }
    } else if hovered {
        widgets::surface_hover()
    } else {
        widgets::surface_2()
    };

    let border = if *on {
        widgets::accent_cyan()
    } else if hovered {
        widgets::accent_cyan().gamma_multiply(0.7)
    } else {
        widgets::border()
    };

    painter.rect_filled(rect, CornerRadius::same(10), bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );

    let thumb_x = if *on {
        rect.right() - 10.0
    } else {
        rect.left() + 10.0
    };
    let thumb_color = if enabled {
        egui::Color32::WHITE
    } else {
        widgets::text_subtle()
    };
    painter.circle_filled(Pos2::new(thumb_x, rect.center().y), 7.0, thumb_color);

    response
}

/// Full-width row with strictly left-aligned label and right-aligned toggle switch.
pub fn toggle_row(ui: &mut egui::Ui, label: &str, val: &mut bool) {
    let row_w = ui.available_width();
    ui.allocate_ui_with_layout(
        egui::vec2(row_w, ROW_HEIGHT),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(label)
                        .size(13.0)
                        .color(widgets::text_weak()),
                )
                .truncate(),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                toggle_switch(ui, val);
            });
        },
    );
}

/// Sleek color swatch button.
pub fn color_swatch(ui: &mut egui::Ui, color: &mut [u8; 3], width: f32, height: f32) {
    ui.spacing_mut().interact_size = egui::vec2(width, height);
    ui.color_edit_button_srgb(color);
}

/// Top-right AUTO-SAVE ON pill indicator.
pub fn render_autosave_pill(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(120.0, 28.0), Sense::hover());
    let painter = ui.painter();

    let bg_color = egui::Color32::from_rgba_unmultiplied(16, 185, 129, 20);
    let border_color = egui::Color32::from_rgba_unmultiplied(16, 185, 129, 60);

    painter.rect_filled(rect, CornerRadius::same(14), bg_color);
    painter.rect_stroke(
        rect,
        CornerRadius::same(14),
        Stroke::new(1.0, border_color),
        StrokeKind::Inside,
    );

    let dot_center = Pos2::new(rect.min.x + 14.0, rect.center().y);
    painter.circle_filled(
        dot_center,
        4.5,
        egui::Color32::from_rgba_unmultiplied(16, 185, 129, 70),
    );
    painter.circle_filled(dot_center, 3.0, widgets::positive());

    painter.text(
        Pos2::new(rect.min.x + 24.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        "AUTO-SAVE ON",
        FontId::proportional(11.0),
        widgets::positive(),
    );
}

/// Reset to defaults action pill button.
pub fn reset_defaults_button(ui: &mut egui::Ui) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(190.0, 36.0), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hovered = response.hovered();

    let painter = ui.painter();
    let bg = if hovered {
        widgets::surface_hover()
    } else {
        widgets::surface_2()
    };
    let border = if hovered {
        widgets::accent_cyan().gamma_multiply(0.8)
    } else {
        widgets::border()
    };

    painter.rect_filled(rect, CornerRadius::same(18), bg);
    painter.rect_stroke(rect, CornerRadius::same(18), Stroke::new(1.0, border), StrokeKind::Inside);

    let center_y = rect.center().y;
    let icon_c = Pos2::new(rect.min.x + 24.0, center_y);
    let text_pos = Pos2::new(rect.min.x + 40.0, center_y);

    let icon_col = if hovered { widgets::accent_cyan() } else { widgets::text_subtle() };
    draw_refresh_icon(painter, icon_c, 6.0, icon_col);

    let text_col = if hovered { widgets::text() } else { widgets::text_weak() };
    painter.text(
        text_pos,
        egui::Align2::LEFT_CENTER,
        "RESET TO DEFAULTS",
        FontId::proportional(11.5),
        text_col,
    );

    response
}

fn draw_refresh_icon(painter: &egui::Painter, c: Pos2, r: f32, col: egui::Color32) {
    let stroke = Stroke::new(1.5, col);
    let n = 12;
    for i in 0..n {
        let a0 = -std::f32::consts::FRAC_PI_2 + (i as f32 / n as f32) * (std::f32::consts::PI * 1.5);
        let a1 = -std::f32::consts::FRAC_PI_2 + ((i + 1) as f32 / n as f32) * (std::f32::consts::PI * 1.5);
        painter.line_segment(
            [
                c + Vec2::new(a0.cos() * r, a0.sin() * r),
                c + Vec2::new(a1.cos() * r, a1.sin() * r),
            ],
            stroke,
        );
    }
    let arrow_tip = c + Vec2::new(0.0, -r);
    painter.line_segment([arrow_tip, arrow_tip + Vec2::new(-3.0, -3.0)], stroke);
    painter.line_segment([arrow_tip, arrow_tip + Vec2::new(-3.0, 3.0)], stroke);
}
