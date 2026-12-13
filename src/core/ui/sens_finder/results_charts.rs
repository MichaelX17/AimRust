//! Equal-height Skill Breakdown + Behavioral Analysis cards and interactive
//! Candidate Performance Curve chart (using AimRust's native `menu::chart` renderer).

use bevy_egui::egui::{
    self, Align, Align2, Color32, CornerRadius, Layout, Pos2, Rect, RichText, Sense, Stroke,
    StrokeKind, Vec2, pos2,
};

use crate::core::sens_finder::scoring::AssessmentReport;
use crate::core::ui::icons::{self, Icon};
use crate::core::ui::menu::chart;
use crate::core::ui::sens_finder::{paint_specular_rim, section_card};
use crate::core::ui::{fonts, theme, widgets};

const CARD_GAP: f32 = 16.0;

/// Renders Skill Breakdown and Behavioral Analysis side-by-side at equal height (>=760px)
/// or stacked full-width on narrower windows.
pub fn render_breakdown_and_insights(ui: &mut egui::Ui, width: f32, report: &AssessmentReport) {
    let Some(best) = report.best() else { return; };
    let base = report.baseline();
    let accent = widgets::accent_cyan();

    if width >= 760.0 {
        let col_w = ((width - CARD_GAP) * 0.5).floor();
        let right_w = width - CARD_GAP - col_w;
        // Compute a generous shared height so both cards align cleanly bottom-to-bottom.
        let est_insights_h = 108.0 + (report.insights.len() as f32) * 44.0;
        let row_h = est_insights_h.clamp(250.0, 340.0);

        let (row_rect, _) = ui.allocate_exact_size(Vec2::new(width, row_h), Sense::hover());
        let left_rect = Rect::from_min_size(row_rect.min, Vec2::new(col_w, row_h));
        let right_rect = Rect::from_min_size(pos2(left_rect.right() + CARD_GAP, row_rect.top()), Vec2::new(right_w, row_h));

        let mut left_ui = ui.new_child(egui::UiBuilder::new().max_rect(left_rect).layout(Layout::top_down(Align::Min)));
        fixed_section_card(
            &mut left_ui, Vec2::new(col_w, row_h), Icon::BarChart, accent,
            "Skill Breakdown", "Weighted drill performance (35% · 35% · 30%)",
            |ui| render_skill_bars(ui, best, base),
        );

        let mut right_ui = ui.new_child(egui::UiBuilder::new().max_rect(right_rect).layout(Layout::top_down(Align::Min)));
        fixed_section_card(
            &mut right_ui, Vec2::new(right_w, row_h), Icon::Sparkles, widgets::target_yellow(),
            "Behavioral Analysis", "Measured observations across tested candidates",
            |ui| render_insights_list(ui, &report.insights),
        );
    } else {
        section_card(
            ui, width, Icon::BarChart, accent, "Skill Breakdown",
            "Weighted drill performance (35% · 35% · 30%)",
            |ui| render_skill_bars(ui, best, base),
        );
        ui.add_space(CARD_GAP);
        section_card(
            ui, width, Icon::Sparkles, widgets::target_yellow(), "Behavioral Analysis",
            "Measured observations across tested candidates",
            |ui| render_insights_list(ui, &report.insights),
        );
    }
}

fn fixed_section_card(
    ui: &mut egui::Ui,
    size: Vec2,
    icon: Icon,
    icon_color: Color32,
    title: &str,
    subtitle: &str,
    body: impl FnOnce(&mut egui::Ui),
) {
    let pal = theme::palette();
    widgets::fixed_card(ui, size, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.horizontal(|ui| {
            let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
            let p = ui.painter_at(icon_rect);
            p.rect_filled(icon_rect, CornerRadius::same(pal.radius_sm), theme::with_alpha(icon_color, 26));
            icons::paint(&p, icon, icon_rect.center(), 15.0, icon_color);
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(RichText::new(title).font(fonts::bold(14.5)).color(pal.text));
                ui.label(RichText::new(subtitle).font(fonts::regular(11.5)).color(pal.text_subtle));
            });
        });
        ui.add_space(12.0);
        theme::divider(ui);
        ui.add_space(14.0);
        body(ui);
    });
    paint_specular_rim(ui.painter(), ui.min_rect(), pal.radius_panel as f32);
}

fn render_skill_bars(
    ui: &mut egui::Ui,
    best: &crate::core::sens_finder::scoring::CandidateScore,
    base: Option<&crate::core::sens_finder::scoring::CandidateScore>,
) {
    let accent = widgets::accent_cyan();
    score_bar(ui, "Flicking", "35%", best.flick_score, base.map(|b| b.flick_score), accent);
    ui.add_space(12.0);
    score_bar(ui, "Tracking", "35%", best.tracking_score, base.map(|b| b.tracking_score), widgets::positive());
    ui.add_space(12.0);
    score_bar(ui, "Micro-Adjustments", "30%", best.micro_score, base.map(|b| b.micro_score), widgets::target_yellow());
    ui.add_space(16.0);

    let delta = base.map_or(0.0, |b| best.total_score - b.total_score);
    let delta_col = if delta >= 0.0 { widgets::positive() } else { widgets::negative() };
    let pal = theme::palette();
    egui::Frame::new()
        .fill(widgets::surface_2())
        .stroke(Stroke::new(1.0, widgets::border()))
        .corner_radius(CornerRadius::same(pal.radius_sm))
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width((ui.available_width()).max(120.0));
            ui.horizontal(|ui| {
                ui.label(RichText::new("Composite Score").font(fonts::medium(12.5)).color(widgets::text_weak()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(format!("({delta:+.1} vs base)")).font(fonts::mono(11.5)).color(delta_col));
                    ui.add_space(6.0);
                    ui.label(RichText::new(format!("{:.1} / 100", best.total_score)).font(fonts::mono(13.5)).color(widgets::text()));
                });
            });
        });
}

fn score_bar(ui: &mut egui::Ui, label: &str, weight: &str, score: f32, baseline: Option<f32>, color: Color32) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).font(fonts::medium(13.0)).color(widgets::text()));
        ui.add_space(4.0);
        ui.label(RichText::new(weight).font(fonts::mono(10.5)).color(widgets::text_subtle()));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if let Some(b) = baseline {
                let d = score - b;
                let dc = if d >= 0.0 { widgets::positive() } else { widgets::negative() };
                ui.label(RichText::new(format!("{d:+.1}")).font(fonts::mono(11.5)).color(dc));
                ui.add_space(6.0);
            }
            ui.label(RichText::new(format!("{score:.1}")).font(fonts::mono(13.0)).color(color));
        });
    });
    ui.add_space(5.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 8.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(4), widgets::surface_2());
    let fill = Rect::from_min_max(
        rect.min,
        pos2(rect.left() + rect.width() * (score / 100.0).clamp(0.0, 1.0), rect.max.y),
    );
    ui.painter().rect_filled(fill, CornerRadius::same(4), color);
}

fn render_insights_list(ui: &mut egui::Ui, insights: &[String]) {
    let accent = widgets::accent_cyan();
    for (idx, line) in insights.iter().enumerate() {
        ui.horizontal_top(|ui| {
            let (dot_r, _) = ui.allocate_exact_size(Vec2::new(12.0, 16.0), Sense::hover());
            let dot_col = if idx == 0 { widgets::positive() } else { accent };
            ui.painter().circle_filled(pos2(dot_r.center().x, dot_r.top() + 8.0), 3.0, dot_col);
            ui.label(RichText::new(line).font(fonts::regular(12.5)).color(widgets::text()));
        });
        ui.add_space(8.0);
    }
}

/// Full-width Candidate Performance Curve card with smooth area fill, legend, and hover tooltips.
pub fn render_candidate_chart_card(ui: &mut egui::Ui, width: f32, report: &AssessmentReport) {
    let accent = widgets::accent_cyan();
    section_card(
        ui,
        width,
        Icon::TrendUp,
        accent,
        "Candidate Performance Curve",
        "Composite score across tested cm/360° values — hover any point for drill details",
        |ui| {
            // Legend strip.
            ui.horizontal_wrapped(|ui| {
                legend_item(ui, widgets::positive(), "Recommended");
                ui.add_space(12.0);
                legend_item(ui, widgets::target_yellow(), "Baseline");
                ui.add_space(12.0);
                legend_item(ui, accent, "Tested Candidate");
            });
            ui.add_space(10.0);

            let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 196.0), Sense::hover());
            let painter = ui.painter_at(rect);
            let plot = chart::plot_rect(rect, 38.0);

            let y_labels = chart::y_scale(100.0, 4, |v| format!("{v:.0}"));
            let x_labels: Vec<String> = report.candidates.iter().map(|c| format!("{:.1}", c.cm_per_360)).collect();
            let x_refs: Vec<&str> = x_labels.iter().map(String::as_str).collect();
            chart::grid(&painter, plot, &y_labels, &x_refs, true);

            let n = report.candidates.len();
            if n == 0 { return; }

            let pts: Vec<Pos2> = report
                .candidates
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    let x = if n == 1 {
                        plot.center().x
                    } else {
                        plot.left() + plot.width() * (i as f32 / (n - 1) as f32)
                    };
                    let y = plot.bottom() - plot.height() * (c.total_score / 100.0).clamp(0.0, 1.0);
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

            let hover_pos = resp.hover_pos();
            let mut hovered_idx: Option<usize> = None;
            for (i, pt) in pts.iter().enumerate() {
                if let Some(hp) = hover_pos
                    && hp.distance(*pt) <= 22.0
                {
                    hovered_idx = Some(i);
                }
                let is_best = i == report.best_idx;
                let is_base = i == report.baseline_idx;
                let dot_col = if is_best {
                    widgets::positive()
                } else if is_base {
                    widgets::target_yellow()
                } else {
                    accent
                };
                if is_best {
                    painter.circle_filled(*pt, 10.0, theme::with_alpha(dot_col, 42));
                }
                painter.circle_filled(*pt, if is_best { 5.5 } else { 4.2 }, dot_col);
                painter.circle_stroke(*pt, if is_best { 5.5 } else { 4.2 }, Stroke::new(1.5, widgets::surface()));
            }

            if let Some(hi) = hovered_idx
                && let Some(c) = report.candidates.get(hi)
            {
                let pt = pts[hi];
                let tip_w = 178.0;
                let tip_h = 56.0;
                let tx = (pt.x - tip_w * 0.5).clamp(rect.left() + 4.0, rect.right() - tip_w - 4.0);
                let ty = (pt.y - tip_h - 14.0).max(rect.top() + 4.0);
                let tip_rect = Rect::from_min_size(pos2(tx, ty), Vec2::new(tip_w, tip_h));
                painter.rect_filled(tip_rect, CornerRadius::same(8), widgets::surface());
                painter.rect_stroke(tip_rect, CornerRadius::same(8), Stroke::new(1.0, accent), StrokeKind::Inside);
                painter.text(
                    pos2(tip_rect.left() + 10.0, tip_rect.top() + 16.0),
                    Align2::LEFT_CENTER,
                    format!("{:.1} cm/360° · {:.1} pts", c.cm_per_360, c.total_score),
                    fonts::bold(11.5),
                    widgets::text(),
                );
                painter.text(
                    pos2(tip_rect.left() + 10.0, tip_rect.top() + 38.0),
                    Align2::LEFT_CENTER,
                    format!("F {:.0} · T {:.0} · M {:.0}", c.flick_score, c.tracking_score, c.micro_score),
                    fonts::mono(10.5),
                    widgets::text_weak(),
                );
            }
        },
    );
}

fn legend_item(ui: &mut egui::Ui, color: Color32, label: &str) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::new(10.0, 14.0), Sense::hover());
        ui.painter().circle_filled(r.center(), 4.0, color);
        ui.label(RichText::new(label).font(fonts::regular(11.5)).color(widgets::text_weak()));
    });
}
