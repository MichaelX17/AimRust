//! Reusable card building blocks: icon pill header, KPI block, pill CTA button.

use bevy_egui::egui::{self, Align, Color32, CornerRadius, Layout, RichText, Sense, Vec2};

use crate::core::ui::icons::{self, Icon};
use crate::core::ui::{fonts, theme, widgets};

#[derive(Clone, Copy)]
pub enum CardIcon {
    Trend,
    Target,
    Clipboard,
    Bars,
}

fn to_icon(icon: CardIcon) -> Icon {
    match icon {
        CardIcon::Trend => Icon::TrendUp,
        CardIcon::Target => Icon::Crosshair,
        CardIcon::Clipboard => Icon::List,
        CardIcon::Bars => Icon::BarChart,
    }
}

fn card_icon_pill(ui: &mut egui::Ui, icon: CardIcon, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, CornerRadius::same(8), theme::with_alpha(color, 26));
    icons::paint(&p, to_icon(icon), rect.center(), 15.0, color);
}

/// Card header: soft tinted icon pill + bold title/subtitle on left, `right` content on right.
pub fn card_header(
    ui: &mut egui::Ui,
    icon: CardIcon,
    icon_color: Color32,
    title: &str,
    subtitle: Option<&str>,
    right: impl FnOnce(&mut egui::Ui),
) {
    ui.horizontal(|ui| {
        card_icon_pill(ui, icon, icon_color);
        ui.add_space(4.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(
                RichText::new(title)
                    .font(fonts::bold(14.0))
                    .color(widgets::text()),
            );
            if let Some(sub) = subtitle {
                ui.label(
                    RichText::new(sub)
                        .font(fonts::regular(11.5))
                        .color(widgets::text_subtle()),
                );
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Center), right);
    });
}

/// Right-aligned headline metric with an optional ▲/▼ delta line beneath it.
pub fn kpi(ui: &mut egui::Ui, value: &str, delta: Option<(String, bool)>) {
    ui.with_layout(Layout::top_down(Align::Max), |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.label(
            RichText::new(value)
                .font(fonts::mono(19.5))
                .color(widgets::text()),
        );
        if let Some((text, positive)) = delta {
            let (arrow, color) = if positive {
                ("↑", widgets::positive())
            } else {
                ("↓", widgets::negative())
            };
            ui.label(
                RichText::new(format!("{arrow} {text}"))
                    .font(fonts::mono(10.5))
                    .color(color),
            );
        }
    });
}

/// Small colored dot + label, used for chart legends.
pub fn legend_item(ui: &mut egui::Ui, color: Color32, label: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 3.2, color);
    ui.label(
        RichText::new(label)
            .font(fonts::medium(11.0))
            .color(widgets::text_weak()),
    );
    ui.add_space(8.0);
}

/// High-contrast pill CTA button in saturated target yellow (#FFD60A) with
/// smooth animated hover and crisp play glyph.
pub fn cta_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    theme::pill_action(ui, Some(Icon::Play), label, theme::ButtonTone::Primary, 34.0)
}
