use std::sync::Arc;

use bevy_egui::egui::{self, Pos2, Sense, Vec2};

use super::chart;
use super::components::{self, CardIcon};
use super::stats::{DashStats, date_label};
use crate::core::storage::Scores;
use crate::core::ui::{fonts, theme, widgets};

pub struct HeroChartParams<'a> {
    pub scores: &'a Scores,
    pub scores_gen: u64,
    pub stats: &'a DashStats,
    pub featured_id: &'static str,
    pub featured_name: &'static str,
}

#[derive(Clone)]
struct CachedHeroSeries {
    scores_gen: u64,
    featured_id: &'static str,
    sample: bool,
    headline_str: Arc<str>,
    subtitle: Arc<str>,
    series: Arc<[(u64, f32)]>,
    max_y: f32,
    y_labels: Arc<[String]>,
    x_labels: Arc<[String]>,
}

pub fn render_hero_chart(ui: &mut egui::Ui, size: Vec2, params: HeroChartParams) {
    let HeroChartParams {
        scores,
        scores_gen,
        stats,
        featured_id,
        featured_name,
    } = params;

    let cache_id = egui::Id::new("aimrust_cached_hero_series");
    let cached = ui
        .ctx()
        .data(|d| d.get_temp::<CachedHeroSeries>(cache_id));
    let data = match cached {
        Some(c)
            if c.scores_gen == scores_gen
                && c.featured_id == featured_id
                && c.sample == stats.sample =>
        {
            c
        }
        _ => {
            let built = build_hero_series(scores, scores_gen, stats, featured_id, featured_name);
            ui.ctx().data_mut(|d| d.insert_temp(cache_id, built.clone()));
            built
        }
    };

    widgets::fixed_card(ui, size, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        components::card_header(
            ui,
            CardIcon::Trend,
            widgets::accent_cyan(),
            "Score Progression",
            Some(&data.subtitle),
            |ui| {
                ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.label(
                        egui::RichText::new("AIM RATING")
                            .font(fonts::bold(9.5))
                            .color(widgets::text_subtle()),
                    );
                    ui.label(
                        egui::RichText::new(data.headline_str.as_ref())
                            .font(fonts::mono(19.0))
                            .color(widgets::text()),
                    );
                });
            },
        );
        ui.add_space(6.0);

        let area = Vec2::new(ui.available_width(), ui.available_height().max(60.0));
        let (rect, response) = ui.allocate_exact_size(area, Sense::hover());
        draw_chart(ui, rect, &response, &data);
    });
}

fn build_hero_series(
    scores: &Scores,
    scores_gen: u64,
    stats: &DashStats,
    featured_id: &'static str,
    featured_name: &'static str,
) -> CachedHeroSeries {
    let task_scores = scores.tasks.get(featured_id);
    let task_series: Vec<(u64, f32)> = match task_scores {
        Some(ts) => {
            let count = ts.recent.len().min(28);
            ts.recent[ts.recent.len() - count..]
                .iter()
                .map(|r| (r.unix_secs, r.score.max(0) as f32))
                .collect()
        }
        None => Vec::new(),
    };

    let series_vec: Vec<(u64, f32)> = if task_series.len() >= 2 {
        task_series
    } else {
        stats.series.clone()
    };

    let headline_score = task_scores
        .and_then(|ts| {
            let from_best = ts.best.values().map(|b| b.score).max();
            let from_recent = ts.recent.iter().map(|r| r.score).max();
            from_best.max(from_recent)
        })
        .unwrap_or_else(|| {
            series_vec
                .last()
                .map(|(_, v)| v.round() as i32)
                .unwrap_or(0)
        });

    let subtitle = if stats.sample {
        format!("{featured_name} · Last 28 Sessions (Sample)")
    } else {
        format!("{featured_name} · Last 28 Sessions")
    };

    let peak = series_vec.iter().map(|s| s.1).fold(0.0, f32::max);
    let max_y = chart::nice_max(peak * 1.12);
    let y_labels: Arc<[String]> = chart::y_scale(max_y, 5, chart::axis_value).into();

    let n = series_vec.len();
    let x_labels: Arc<[String]> = if n == 0 {
        Arc::from([])
    } else {
        let tick_count = 5.min(n).max(1);
        (0..tick_count)
            .map(|k| {
                let idx = if tick_count == 1 {
                    0
                } else {
                    k * (n - 1) / (tick_count - 1)
                };
                let time = series_vec[idx].0;
                if time > 0 {
                    date_label(time)
                } else {
                    format!("#{}", idx + 1)
                }
            })
            .collect::<Vec<_>>()
            .into()
    };

    CachedHeroSeries {
        scores_gen,
        featured_id,
        sample: stats.sample,
        headline_str: widgets::thousands(headline_score as i64).into(),
        subtitle: subtitle.into(),
        series: series_vec.into(),
        max_y,
        y_labels,
        x_labels,
    }
}

fn draw_chart(ui: &egui::Ui, rect: egui::Rect, response: &egui::Response, data: &CachedHeroSeries) {
    let painter = ui.painter_at(rect);
    let series = data.series.as_ref();
    let n = series.len();
    if n == 0 {
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "Finish a run to chart your Score Progression",
            fonts::regular(12.0),
            widgets::text_weak(),
        );
        return;
    }

    let plot = chart::plot_rect(rect, 44.0);
    let max = data.max_y;
    chart::grid(&painter, plot, &data.y_labels, &data.x_labels, false);

    let pts: Vec<Pos2> = series
        .iter()
        .enumerate()
        .map(|(i, (_, v))| {
            let x = if n == 1 {
                plot.center().x
            } else {
                plot.left() + plot.width() * i as f32 / (n - 1) as f32
            };
            Pos2::new(x, plot.bottom() - plot.height() * (v / max).clamp(0.0, 1.0))
        })
        .collect();

    if n >= 2 {
        let curve: Vec<Pos2> = chart::smooth(&pts, 8)
            .into_iter()
            .map(|p| Pos2::new(p.x, p.y.clamp(plot.top(), plot.bottom())))
            .collect();

        let accent = widgets::accent_cyan();
        chart::area_fill(
            &painter,
            &curve,
            plot.bottom(),
            theme::with_alpha(accent, if theme::palette().dark_mode { 68 } else { 52 }),
            theme::with_alpha(accent, 0),
        );
        chart::glow_line(&painter, curve, widgets::accent_cyan_glow(), 2.2);
    }

    let focus = if n == 1 {
        0
    } else {
        match response.hover_pos() {
            Some(m) if plot.expand2(Vec2::new(0.0, 40.0)).contains(m) => {
                let f = ((m.x - plot.left()) / plot.width()).clamp(0.0, 1.0);
                (f * (n - 1) as f32).round() as usize
            }
            _ => (n / 2).min(n - 1),
        }
    };
    let value = series[focus].1;
    let first = series[0].1;
    let delta = (n >= 2 && first > 0.0).then(|| {
        let pct = (value / first - 1.0) * 100.0;
        (
            format!("{} {:.1}%", if pct >= 0.0 { "↑" } else { "↓" }, pct.abs()),
            pct >= 0.0,
        )
    });
    chart::node_with_tooltip(
        &painter,
        pts[focus],
        rect,
        &widgets::thousands(value as i64),
        delta,
    );
}
