//! Historical Adaptive Sensitivity Finder progression panel (full-width Heronite layout).

use bevy_egui::egui::{
    self, Align, CornerRadius, Layout, Margin, Pos2, RichText, Sense, Stroke, Vec2, pos2,
};

use crate::core::sens_finder::history::SensFinderHistory;
use crate::core::ui::icons::Icon;
use crate::core::ui::menu::chart;
use crate::core::ui::sens_finder::{section_card, status_pill};
use crate::core::ui::{fonts, theme, widgets};

pub fn render_history_view(ui: &mut egui::Ui, width: f32, history: &SensFinderHistory) {
    let accent = widgets::accent_cyan();
    section_card(
        ui,
        width,
        Icon::TrendUp,
        accent,
        "Assessment Progression",
        "Track how your recommended cm/360° and composite score evolve across sessions",
        |ui| {
            if history.records.is_empty() {
                ui.label(
                    RichText::new("No completed assessments saved yet.")
                        .font(fonts::regular(13.0))
                        .color(widgets::text_weak()),
                );
                return;
            }

            let inner_w = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(Vec2::new(inner_w, 150.0), Sense::hover());
            let painter = ui.painter_at(rect);
            let plot = chart::plot_rect(rect, 38.0);

            let y_labels = chart::y_scale(100.0, 4, |v| format!("{v:.0}"));
            let x_labels: Vec<String> = history
                .records
                .iter()
                .map(|r| format!("{:.1}cm", r.recommended_cm360))
                .collect();
            let x_refs: Vec<&str> = x_labels.iter().map(String::as_str).collect();
            chart::grid(&painter, plot, &y_labels, &x_refs, true);

            let n = history.records.len();
            let pts: Vec<Pos2> = history
                .records
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    let x = if n == 1 {
                        plot.center().x
                    } else {
                        plot.left() + plot.width() * (i as f32 / (n - 1) as f32)
                    };
                    let y = plot.bottom() - plot.height() * (r.total_score / 100.0).clamp(0.0, 1.0);
                    pos2(x, y)
                })
                .collect();

            if n >= 2 {
                let mut curve = chart::smooth(&pts, 5);
                for p in &mut curve { p.y = p.y.clamp(plot.top(), plot.bottom()); }
                chart::area_fill(
                    &painter,
                    &curve,
                    plot.bottom(),
                    theme::with_alpha(accent, if theme::palette().dark_mode { 64 } else { 44 }),
                    theme::with_alpha(accent, 0),
                );
                for seg in curve.windows(2) {
                    painter.line_segment([seg[0], seg[1]], Stroke::new(2.2, accent));
                }
            }
            for pt in &pts {
                painter.circle_filled(*pt, 4.5, widgets::positive());
                painter.circle_stroke(*pt, 4.5, Stroke::new(1.5, widgets::surface()));
            }

            ui.add_space(16.0);
            ui.label(
                RichText::new("SAVED ASSESSMENTS (MOST RECENT FIRST)")
                    .font(fonts::bold(10.0))
                    .color(widgets::text_subtle()),
            );
            ui.add_space(8.0);

            let pal = theme::palette();
            for rec in history.records.iter().rev().take(15) {
                egui::Frame::new()
                    .fill(widgets::surface_2())
                    .stroke(if pal.border_enabled {
                        Stroke::new(1.0, widgets::border())
                    } else {
                        Stroke::NONE
                    })
                    .corner_radius(CornerRadius::same(pal.radius_sm))
                    .inner_margin(Margin::symmetric(12, 9))
                    .show(ui, |ui| {
                        ui.set_width((inner_w - 24.0).max(160.0));
                        ui.horizontal_wrapped(|ui| {
                            status_pill(ui, rec.game.profile().short_name, accent);
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(format!("{:.1} cm/360°", rec.recommended_cm360))
                                    .font(fonts::mono(13.5))
                                    .color(widgets::text()),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "({:.3} @ {:.0} DPI · {})",
                                    rec.recommended_game_sens,
                                    rec.dpi,
                                    rec.duration_mode.short_label()
                                ))
                                .font(fonts::regular(12.0))
                                .color(widgets::text_weak()),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "{:.1} pts · F {:.0} / T {:.0} / M {:.0}",
                                        rec.total_score,
                                        rec.flick_score,
                                        rec.tracking_score,
                                        rec.micro_score
                                    ))
                                    .font(fonts::mono(11.5))
                                    .color(widgets::positive()),
                                );
                            });
                        });
                    });
                ui.add_space(6.0);
            }
        },
    );
}
