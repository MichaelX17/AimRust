use std::f32::consts::{FRAC_PI_2, TAU};

use bevy_egui::egui::{self, Align2, Color32, Pos2, Rect, Sense, Stroke, Vec2};

use super::components::{self, CardIcon};
use super::stats::{DAILY_GOAL_HITS, DashStats};
use crate::core::ui::{fonts, theme, widgets};

const TILE_GAP: f32 = 8.0;

fn ring_colors() -> [Color32; 4] {
    [
        theme::chart_line(),
        widgets::target_yellow(),
        widgets::target_yellow_dim(),
        widgets::text_subtle(),
    ]
}

pub fn render_skill_breakdown(ui: &mut egui::Ui, size: Vec2, stats: &DashStats) {
    widgets::fixed_card(ui, size, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;

        components::card_header(
            ui,
            CardIcon::Bars,
            widgets::target_yellow(),
            "Skill Breakdown",
            None,
            |ui| {
                ui.label(
                    egui::RichText::new("Session Telemetry")
                        .font(fonts::regular(11.5))
                        .color(widgets::text_subtle()),
                );
            },
        );
        ui.add_space(6.0);

        // Allocate donut + 2x2 tile grid strictly inside remaining height so nothing ever clips.
        let avail_h = ui.available_height().max(120.0);
        let gap_below_donut = 10.0;
        let min_donut_h = 64.0;
        let max_tile_h = ((avail_h - min_donut_h - gap_below_donut - TILE_GAP) * 0.5).max(36.0);
        let tile_h = (avail_h * 0.23).clamp(40.0, 52.0).min(max_tile_h).floor();
        let tiles_h = tile_h * 2.0 + TILE_GAP;
        let donut_h = (avail_h - tiles_h - gap_below_donut).max(min_donut_h);

        let (donut, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), donut_h), Sense::hover());
        draw_donut(ui, donut, stats);
        ui.add_space(gap_below_donut);

        let (area, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), tiles_h), Sense::hover());
        let w = ((area.width() - TILE_GAP) * 0.5).max(40.0);
        let avg = stats
            .avg_ms_per_hit
            .map_or("—".to_string(), |ms| format!("{ms:.0} ms"));
        let goal_met = stats.hits_today >= DAILY_GOAL_HITS;
        let ring = ring_colors();
        let tiles = [
            ("Avg TTK", avg, ring[0], false),
            (
                "Hits vs. Misses",
                format!("{} / {}", stats.hits, stats.misses),
                widgets::target_yellow(),
                false,
            ),
            (
                "Best Streak",
                format!("{} hits", stats.best_round_hits),
                widgets::positive(),
                false,
            ),
            (
                "Daily Goal",
                format!(
                    "{}/{}",
                    stats.hits_today.min(DAILY_GOAL_HITS),
                    DAILY_GOAL_HITS
                ),
                widgets::accent_cyan(),
                goal_met,
            ),
        ];
        for (i, (label, value, color, check)) in tiles.iter().enumerate() {
            let (col, row) = ((i % 2) as f32, (i / 2) as f32);
            let rect = Rect::from_min_size(
                area.min + Vec2::new(col * (w + TILE_GAP), row * (tile_h + TILE_GAP)),
                Vec2::new(w, tile_h),
            );
            stat_tile(ui, rect, label, value, *color, *check);
        }
    });
}

fn draw_donut(ui: &egui::Ui, rect: Rect, stats: &DashStats) {
    let p = ui.painter_at(rect);
    let c = rect.center();
    let outer = (rect.height() * 0.5 - 2.0).min(rect.width() * 0.36).max(20.0);
    let thick = (outer * 0.24).clamp(7.0, 15.0);
    let radius = outer - thick * 0.5;
    let inner_r = (outer - thick).max(14.0);

    let weights: Vec<f32> = if stats.task_hits.is_empty() {
        vec![35.0, 28.0, 22.0, 15.0]
    } else {
        stats.task_hits.iter().map(|h| *h as f32).collect()
    };
    let total: f32 = weights.iter().sum::<f32>().max(1.0);
    let gap = if weights.len() > 1 { 0.04 } else { 0.0 };
    let mut start = -FRAC_PI_2;
    let ring = ring_colors();
    for (i, w) in weights.iter().enumerate() {
        let sweep = w / total * TAU;
        let (a0, a1) = (start + gap * 0.5, start + sweep - gap * 0.5);
        let steps = ((a1 - a0).abs() * 18.0).ceil().max(2.0) as usize;
        let pts: Vec<Pos2> = (0..=steps)
            .map(|s| {
                let a = a0 + (a1 - a0) * s as f32 / steps as f32;
                c + Vec2::new(a.cos(), a.sin()) * radius
            })
            .collect();
        p.add(egui::Shape::line(pts, Stroke::new(thick, ring[i % 4])));
        start += sweep;
    }

    let pct_size = (inner_r * 0.56).clamp(11.0, 19.0);
    let sub_size = (inner_r * 0.29).clamp(8.5, 10.5);
    p.text(
        c - Vec2::new(0.0, inner_r * 0.20),
        Align2::CENTER_CENTER,
        format!("{:.0}%", stats.accuracy_pct()),
        fonts::mono(pct_size),
        widgets::text(),
    );
    p.text(
        c + Vec2::new(0.0, inner_r * 0.32),
        Align2::CENTER_CENTER,
        "Accuracy",
        fonts::regular(sub_size),
        widgets::text_subtle(),
    );
}

/// Vertical accent-bar mini-stat tile sized proportionally so labels and values
/// remain crisp and centered at every responsive card height.
fn stat_tile(ui: &mut egui::Ui, rect: Rect, label: &str, value: &str, color: Color32, check: bool) {
    let p = ui.painter_at(rect);
    p.rect_filled(rect, egui::CornerRadius::same(8), widgets::surface_2());
    p.rect_stroke(
        rect,
        egui::CornerRadius::same(8),
        Stroke::new(1.0, widgets::border()),
        egui::StrokeKind::Inside,
    );

    let h = rect.height();
    let x = rect.left() + 11.0;
    let label_size = (h * 0.22).clamp(9.5, 11.0);
    let value_size = (h * 0.28).clamp(11.5, 14.5);
    let label_y = rect.top() + h * 0.30;
    let value_y = rect.top() + h * 0.69;

    p.text(
        Pos2::new(x, label_y),
        Align2::LEFT_CENTER,
        label,
        fonts::medium(label_size),
        widgets::text_weak(),
    );

    let bar_h = (h * 0.27).clamp(10.0, 14.0);
    let bar_rect = Rect::from_center_size(Pos2::new(x + 1.25, value_y), Vec2::new(2.5, bar_h));
    p.rect_filled(bar_rect, egui::CornerRadius::same(1), color);

    let value_x = x + 8.0;
    let galley = ui
        .painter()
        .layout_no_wrap(value.to_string(), fonts::mono(value_size), widgets::text());
    let width = galley.size().x;
    p.galley(
        Pos2::new(value_x, value_y - galley.size().y * 0.5),
        galley,
        widgets::text(),
    );

    if check && value_x + width + 20.0 <= rect.right() {
        let c = Pos2::new(value_x + width + 12.0, value_y);
        let s = Stroke::new(1.6, widgets::positive());
        p.circle_stroke(c, 6.0, Stroke::new(1.2, widgets::positive()));
        p.add(egui::Shape::line(
            vec![
                c + Vec2::new(-2.4, 0.0),
                c + Vec2::new(-0.5, 1.9),
                c + Vec2::new(2.6, -2.0),
            ],
            s,
        ));
    }
}
