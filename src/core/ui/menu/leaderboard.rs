use std::borrow::Cow;
use std::sync::Arc;

use bevy::prelude::*;
use bevy_egui::egui::{
    self, Align2, Color32, CornerRadius, Rect, Sense, Stroke, Vec2, pos2, vec2,
};

use super::components::{self, CardIcon};
use super::task_roster::contains_ignore_ascii_case;
use crate::core::round::RoundDuration;
use crate::core::state::AppState;
use crate::core::storage::Scores;
use crate::core::task_api::{SelectedTask, TaskRegistry};
use crate::core::ui::icons::{self, Icon};
use crate::core::ui::{fonts, theme, widgets};

pub struct LeaderboardParams<'a> {
    pub registry: &'a TaskRegistry,
    pub selected: &'a mut SelectedTask,
    pub duration: &'a mut RoundDuration,
    pub scores: &'a Scores,
    pub scores_gen: u64,
    pub search_query: &'a str,
    pub featured_id: &'static str,
    pub featured_name: &'static str,
    pub cta_hovered: &'a mut bool,
    pub next_state: &'a mut NextState<AppState>,
}

type LeaderboardEntry = (&'static str, &'static str, &'static str, i32, usize);

#[derive(Clone)]
struct CachedLeaderboard {
    scores_gen: u64,
    query: String,
    entries: Arc<[LeaderboardEntry]>,
}

pub fn render_leaderboard_view(ui: &mut egui::Ui, params: LeaderboardParams) {
    let LeaderboardParams {
        registry,
        selected,
        duration,
        scores,
        scores_gen,
        search_query,
        featured_id,
        featured_name,
        cta_hovered,
        next_state,
    } = params;

    let size = Vec2::new(
        ui.available_width(),
        (ui.available_height() - 8.0).max(460.0),
    );
    let query = search_query.trim();
    let cache_id = egui::Id::new("aimrust_cached_leaderboard");
    let cached = ui
        .ctx()
        .data(|d| d.get_temp::<CachedLeaderboard>(cache_id));
    let entries: Arc<[LeaderboardEntry]> = match cached {
        Some(c) if c.scores_gen == scores_gen && c.query == query => c.entries,
        _ => {
            let mut list: Vec<LeaderboardEntry> = registry
                .0
                .iter()
                .filter(|t| {
                    query.is_empty()
                        || contains_ignore_ascii_case(t.name, query)
                        || contains_ignore_ascii_case(t.id, query)
                })
                .map(|t| {
                    let ts = scores.tasks.get(t.id);
                    let best = ts
                        .and_then(|s| s.best.values().map(|b| b.score).max())
                        .unwrap_or(0);
                    let runs = ts.map(|s| s.recent.len()).unwrap_or(0);
                    (t.id, t.name, t.description, best, runs)
                })
                .collect();
            list.sort_by(|a, b| b.3.cmp(&a.3).then_with(|| a.1.cmp(b.1)));
            let arc: Arc<[LeaderboardEntry]> = list.into();
            ui.ctx().data_mut(|d| {
                d.insert_temp(
                    cache_id,
                    CachedLeaderboard {
                        scores_gen,
                        query: query.to_owned(),
                        entries: Arc::clone(&arc),
                    },
                );
            });
            arc
        }
    };

    widgets::fixed_card(ui, size, |ui| {
        components::card_header(
            ui,
            CardIcon::Bars,
            widgets::target_yellow(),
            "Personal Best Leaderboard",
            Some("Local High Scores ranked across all scenarios"),
            |ui| {
                let label = format!("PLAY {}", featured_name.to_uppercase());
                let cta = components::cta_button(ui, &label);
                if cta.hovered() {
                    *cta_hovered = true;
                }
                if cta.clicked() {
                    selected.0 = featured_id;
                    duration.0 = 60;
                    next_state.set(AppState::Countdown);
                }
            },
        );
        ui.add_space(12.0);

        let mut launch_id: Option<&'static str> = None;
        egui::ScrollArea::vertical()
            .id_salt("dashboard_leaderboard_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                for (idx, &(id, name, desc, best, runs)) in entries.iter().enumerate() {
                    if leaderboard_row(ui, idx, name, desc, best, runs) {
                        launch_id = Some(id);
                    }
                }
            });

        if let Some(id) = launch_id {
            selected.0 = id;
            duration.0 = 60;
            next_state.set(AppState::Countdown);
        }
    });
}

fn leaderboard_row(
    ui: &mut egui::Ui,
    idx: usize,
    name: &str,
    desc: &str,
    best: i32,
    runs: usize,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = ui.ctx().animate_bool_responsive(resp.id, resp.hovered());
    let p = ui.painter_at(rect);

    let bg = theme::lerp_color(Color32::TRANSPARENT, widgets::surface_hover(), hover * 0.8);
    if bg.a() > 0 {
        p.rect_filled(rect, CornerRadius::same(theme::radius_md()), bg);
    } else {
        p.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, theme::divider_color()));
    }

    let rank_color = match idx {
        0 => widgets::target_yellow(),
        1 => Color32::from_rgb(203, 213, 225),
        2 => Color32::from_rgb(245, 158, 11),
        _ => widgets::text_subtle(),
    };
    let badge = Rect::from_center_size(pos2(rect.left() + 22.0, rect.center().y), vec2(30.0, 24.0));
    p.rect_filled(
        badge,
        CornerRadius::same(6),
        if idx < 3 {
            theme::with_alpha(rank_color, 26)
        } else {
            widgets::surface_2()
        },
    );
    p.text(
        badge.center(),
        Align2::CENTER_CENTER,
        format!("#{:02}", idx + 1),
        fonts::mono(11.0),
        rank_color,
    );

    let clip = Rect::from_min_max(pos2(rect.left() + 46.0, rect.top()), pos2(rect.right() - 220.0, rect.bottom()));
    let tp = ui.painter_at(clip);
    tp.text(
        pos2(rect.left() + 48.0, rect.center().y - 7.5),
        Align2::LEFT_CENTER,
        name,
        fonts::bold(13.5),
        widgets::text(),
    );
    tp.text(
        pos2(rect.left() + 48.0, rect.center().y + 8.5),
        Align2::LEFT_CENTER,
        desc,
        fonts::regular(11.0),
        widgets::text_subtle(),
    );

    p.text(
        pos2(rect.right() - 150.0, rect.center().y),
        Align2::RIGHT_CENTER,
        format!("{runs} runs"),
        fonts::mono(11.5),
        widgets::text_subtle(),
    );

    let score_text: Cow<'static, str> = if best > 0 {
        Cow::Owned(widgets::thousands(best as i64))
    } else {
        Cow::Borrowed("—")
    };
    p.text(
        pos2(rect.right() - 56.0, rect.center().y),
        Align2::RIGHT_CENTER,
        score_text.as_ref(),
        fonts::mono(14.0),
        if best > 0 { widgets::text() } else { widgets::text_subtle() },
    );

    let c = pos2(rect.right() - 22.0, rect.center().y);
    let disc = theme::lerp_color(widgets::surface_2(), theme::play_fill(), hover);
    let glyph = theme::lerp_color(widgets::accent_cyan(), theme::play_text(), hover);
    p.circle_filled(c, 13.0, disc);
    icons::paint(&p, Icon::Play, c + vec2(0.5, 0.0), 12.0, glyph);

    resp.clicked()
}
