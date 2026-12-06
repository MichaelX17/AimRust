use bevy_egui::egui::{self, Pos2, Sense, Stroke, Vec2};

use super::components::{ResultsIcon, card_header};
use crate::core::storage::TaskScores;
use crate::core::ui::menu::chart;
use crate::core::ui::{theme, widgets};

/// Point graph displaying the last 5 recorded accuracy percentages for the active task.
pub fn render_accuracy_chart_card(
    ui: &mut egui::Ui,
    size: Vec2,
    task_scores: Option<&TaskScores>,
) {
    widgets::fixed_card(ui, size, |ui| {
        let values: Vec<f32> = task_scores
            .map(|t| {
                let count = t.recent.len().min(5);
                t.recent[t.recent.len() - count..]
                    .iter()
                    .map(|r| {
                        let total = r.hits + r.misses;
                        if total > 0 {
                            (r.hits as f32 / total as f32 * 100.0).clamp(0.0, 100.0)
                        } else {
                            0.0
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();

        let latest = values.last().copied().unwrap_or(0.0);
        let latest_str = format!("{latest:.1}%");

        card_header(
            ui,
            ResultsIcon::Crosshair,
            widgets::target_yellow(),
            "Last 5 Accuracy %",
            Some("Hit ratio per round"),
            Some((&latest_str, widgets::target_yellow())),
        );
        ui.add_space(4.0);

        let area = Vec2::new(ui.available_width(), ui.available_height().max(70.0));
        let (rect, response) = ui.allocate_exact_size(area, Sense::hover());
        let painter = ui.painter_at(rect);

        if values.is_empty() {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "No accuracy history yet",
                egui::FontId::proportional(12.0),
                widgets::text_weak(),
            );
            return;
        }

        let n = values.len();
        let plot = chart::plot_rect(rect, 44.0);
        let max = 100.0;

        const ROUND_LABELS: [&str; 28] = [
            "R1", "R2", "R3", "R4", "R5", "R6", "R7", "R8", "R9", "R10", "R11", "R12", "R13",
            "R14", "R15", "R16", "R17", "R18", "R19", "R20", "R21", "R22", "R23", "R24", "R25",
            "R26", "R27", "R28",
        ];
        const Y_LABELS: [&str; 4] = ["100%", "67%", "33%", "0%"];
        let x_labels = &ROUND_LABELS[..n.min(ROUND_LABELS.len())];
        chart::grid(&painter, plot, &Y_LABELS, x_labels, true);

        let pts: Vec<Pos2> = values
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                let x = if n == 1 {
                    plot.center().x
                } else {
                    plot.left() + plot.width() * i as f32 / (n - 1) as f32
                };
                Pos2::new(x, plot.bottom() - plot.height() * (v / max).clamp(0.0, 1.0))
            })
            .collect();

        if n >= 2 {
            let mut curve = chart::smooth(&pts, 5);
            for p in &mut curve {
                p.y = p.y.clamp(plot.top(), plot.bottom());
            }
            let hi = widgets::target_yellow();
            chart::area_fill(
                &painter,
                &curve,
                plot.bottom(),
                theme::with_alpha(hi, if theme::palette().dark_mode { 64 } else { 48 }),
                theme::with_alpha(hi, 0),
            );
            chart::glow_line(&painter, curve, hi, 2.0);
        }

        for (i, p) in pts.iter().enumerate() {
            let is_last = i + 1 == n;
            let r = if is_last { 5.0 } else { 4.0 };
            painter.circle_filled(
                *p,
                r,
                if is_last { theme::chart_line() } else { widgets::target_yellow() },
            );
            painter.circle_stroke(*p, r, Stroke::new(1.5, widgets::target_yellow_dim()));
        }

        let focus = if n == 1 {
            0
        } else {
            match response.hover_pos() {
                Some(m) if plot.expand2(Vec2::new(10.0, 24.0)).contains(m) => {
                    let frac = ((m.x - plot.left()) / plot.width().max(1.0)).clamp(0.0, 1.0);
                    ((frac * (n - 1) as f32).round() as usize).min(n - 1)
                }
                _ => n - 1,
            }
        };

        let val = values[focus];
        let delta = (focus > 0).then(|| {
            let diff = val - values[focus - 1];
            (format!("{diff:+.1}%"), diff >= 0.0)
        });
        chart::node_with_tooltip(&painter, pts[focus], rect, &format!("{val:.1}%"), delta);
    });
}
