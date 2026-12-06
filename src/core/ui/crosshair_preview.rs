//! Live crosshair preview box rendered inside the Settings Crosshair card.

use bevy_egui::egui;

use crate::core::config::CrosshairCfg;
use crate::core::ui::crosshair::draw_crosshair;
use crate::core::ui::widgets;

pub fn render_crosshair_preview_box_sized(ui: &mut egui::Ui, cfg: &CrosshairCfg, side: f32) {
    let box_size = egui::vec2(side, side);
    let (rect, _) = ui.allocate_exact_size(box_size, egui::Sense::hover());
    let painter = ui.painter();

    // Dark inset preview box with subtle border
    painter.rect_filled(rect, egui::CornerRadius::same(8), widgets::surface_2());
    painter.rect_stroke(
        rect,
        egui::CornerRadius::same(8),
        egui::Stroke::new(1.0, widgets::border()),
        egui::StrokeKind::Inside,
    );

    // Clip crosshair drawing to the inner bounds so large size/gap values never bleed out
    let clipped = ui.painter_at(rect.shrink(2.0));
    draw_crosshair(&clipped, rect.center(), cfg);
}
