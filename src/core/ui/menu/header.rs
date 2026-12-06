use bevy_egui::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Stroke, vec2};

use crate::core::ui::icons::{self, Icon};
use crate::core::ui::{fonts, theme, widgets};

/// Clean Studio top header bar: bold view title & subtitle on the left;
/// pill search input on the right.
pub fn render_header(ui: &mut egui::Ui, title: &str, search_query: &mut String) {
    let subtitle = if title == "Leaderboard" {
        "Personal bests ranked across every scenario"
    } else {
        "Performance overview, trends, and instant play"
    };

    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), 44.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(
                    RichText::new(title)
                        .font(fonts::bold(23.0))
                        .color(widgets::text()),
                );
                ui.label(
                    RichText::new(subtitle)
                        .font(fonts::regular(12.0))
                        .color(widgets::text_subtle()),
                );
            });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let search_w = if ui.available_width() > 360.0 {
                    220.0
                } else {
                    150.0
                };
                render_search_bar(ui, search_query, search_w);
            });
        },
    );
}

fn render_search_bar(ui: &mut egui::Ui, query: &mut String, width: f32) {
    egui::Frame::new()
        .fill(widgets::surface())
        .stroke(Stroke::new(1.0, widgets::border()))
        .corner_radius(CornerRadius::same(theme::RADIUS_PILL))
        .inner_margin(Margin::symmetric(12, 5))
        .show(ui, |ui| {
            ui.set_width(width);
            ui.set_height(22.0);
            ui.horizontal(|ui| {
                icons::widget(ui, Icon::Search, 14.0, widgets::text_subtle());
                let text_w = (ui.available_width() - if query.is_empty() { 4.0 } else { 20.0 })
                    .max(40.0);
                ui.add_sized(
                    vec2(text_w, 20.0),
                    egui::TextEdit::singleline(query)
                        .frame(egui::Frame::NONE)
                        .hint_text(
                            RichText::new("Filter scenarios…")
                                .font(fonts::regular(12.5))
                                .color(widgets::text_subtle()),
                        )
                        .font(fonts::regular(12.5)),
                );
                if !query.is_empty() {
                    let clear = ui.add(
                        egui::Button::new(
                            RichText::new("×")
                                .font(fonts::medium(13.0))
                                .color(widgets::text_weak()),
                        )
                        .frame(false),
                    );
                    if clear.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        query.clear();
                    }
                }
            });
        });
}
