use bevy_egui::egui::{self, Align, Layout, Pos2, Rect, Vec2};

use super::accuracy_card::render_accuracy_card;
use super::stats::DashStats;
use super::targets_card::render_targets_card;

/// Bottom-left pair: accuracy trend and targets destroyed, split 50/50
/// (or stacked cleanly when narrow).
pub fn render_twin_cards(ui: &mut egui::Ui, size: Vec2, gap: f32, stats: &DashStats) {
    if size.x < 460.0 {
        let half_h = ((size.y - gap) * 0.5).max(120.0);
        let row_size = Vec2::new(size.x, half_h);
        let (area, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        let top = Rect::from_min_size(area.min, row_size);
        let bot = Rect::from_min_size(Pos2::new(area.left(), top.bottom() + gap), row_size);
        let mut top_ui = ui.new_child(
            egui::UiBuilder::new().max_rect(top).layout(Layout::top_down(Align::Min)),
        );
        render_accuracy_card(&mut top_ui, row_size, stats);
        let mut bot_ui = ui.new_child(
            egui::UiBuilder::new().max_rect(bot).layout(Layout::top_down(Align::Min)),
        );
        render_targets_card(&mut bot_ui, row_size, stats);
        return;
    }

    let half = Vec2::new(((size.x - gap) * 0.5).max(10.0), size.y);
    let (area, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let left = Rect::from_min_size(area.min, half);
    let right = Rect::from_min_size(Pos2::new(left.right() + gap, area.top()), half);

    let mut left_ui = ui.new_child(
        egui::UiBuilder::new().max_rect(left).layout(Layout::top_down(Align::Min)),
    );
    render_accuracy_card(&mut left_ui, half, stats);
    let mut right_ui = ui.new_child(
        egui::UiBuilder::new().max_rect(right).layout(Layout::top_down(Align::Min)),
    );
    render_targets_card(&mut right_ui, half, stats);
}
