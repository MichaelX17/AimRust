use bevy_egui::egui::{
    self, Align2, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};

use crate::core::ui::icons::{self, Icon};
use crate::core::ui::{fonts, theme, widgets};

#[derive(Clone, Copy)]
pub enum ResultsIcon {
    Crosshair,
    Activity,
    Summary,
}

fn to_icon(icon: ResultsIcon) -> Icon {
    match icon {
        ResultsIcon::Crosshair => Icon::Crosshair,
        ResultsIcon::Activity => Icon::TrendUp,
        ResultsIcon::Summary => Icon::BarChart,
    }
}

pub fn results_icon(ui: &mut egui::Ui, icon: ResultsIcon, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, CornerRadius::same(8), theme::with_alpha(color, 26));
    icons::paint(&p, to_icon(icon), rect.center(), 15.0, color);
}

pub fn card_header(
    ui: &mut egui::Ui,
    icon: ResultsIcon,
    icon_color: Color32,
    title: &str,
    subtitle: Option<&str>,
    right_metric: Option<(&str, Color32)>,
) {
    ui.horizontal(|ui| {
        results_icon(ui, icon, icon_color);
        ui.add_space(4.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(
                egui::RichText::new(title)
                    .font(fonts::bold(14.0))
                    .color(widgets::text()),
            );
            if let Some(sub) = subtitle {
                ui.label(
                    egui::RichText::new(sub)
                        .font(fonts::regular(11.0))
                        .color(widgets::text_subtle()),
                );
            }
        });
        if let Some((metric, color)) = right_metric {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(metric)
                        .font(fonts::mono(17.0))
                        .color(color),
                );
            });
        }
    });
}

/// Vertical accent-bar resume metric tile matching the Obsidian Studio design system.
pub fn accent_metric_tile(
    ui: &mut egui::Ui,
    label: &str,
    value: &str,
    sub: &str,
    accent: Color32,
    size: Vec2,
) {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter_at(rect);

    p.rect_filled(rect, CornerRadius::same(10), widgets::surface_2());
    p.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0, widgets::border()),
        StrokeKind::Inside,
    );

    let x = rect.left() + 12.0;
    p.text(
        Pos2::new(x, rect.top() + 15.0),
        Align2::LEFT_CENTER,
        label.to_uppercase(),
        fonts::bold(9.5),
        widgets::text_subtle(),
    );

    let bar = Rect::from_min_size(Pos2::new(x, rect.top() + 29.0), Vec2::new(3.0, 22.0));
    p.rect_filled(bar, CornerRadius::same(2), accent);

    p.text(
        Pos2::new(x + 10.0, rect.top() + 40.0),
        Align2::LEFT_CENTER,
        value,
        fonts::mono(20.0),
        widgets::text(),
    );

    p.text(
        Pos2::new(x, rect.bottom() - 12.0),
        Align2::LEFT_CENTER,
        sub,
        fonts::regular(10.5),
        widgets::text_subtle(),
    );
}
