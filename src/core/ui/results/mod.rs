pub mod accuracy_chart_card;
pub mod components;
pub mod flick_anatomy;
pub mod flick_replay_card;
pub mod layout;
pub mod score_chart_card;
pub mod session_card;
pub mod stats_card;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, Window};
use bevy_egui::EguiContexts;
use bevy_egui::egui::{self, Align, Layout, Pos2, Rect, Vec2};

use crate::core::config::Settings;
use crate::core::flick::FlickSessionData;
use crate::core::round::RoundTimer;
use crate::core::score::{RoundScore, scoring_mode};
use crate::core::state::AppState;
use crate::core::storage::{LastOutcome, Scores};
use crate::core::task_api::{ScoringMode, SelectedTask, TaskRegistry};
use crate::core::ui::{theme, widgets};

use accuracy_chart_card::render_accuracy_chart_card;
use flick_replay_card::FlickReplayState;
use layout::{ACTIONS_HEIGHT, SECTION_GAP, render_actions, render_twin_row};
use score_chart_card::render_score_chart_card;
use session_card::{SessionCardParams, render_session_card};
use stats_card::render_stats_card;

const FADE_DURATION: f32 = 1.5;
const INPUT_LOCKOUT: f32 = 1.5;

/// Active tab on the Results screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResultsViewTab {
    #[default]
    Overview,
    FlickAnatomy,
}

/// Drives the smooth fade-out into the Results screen and brief input lockout
/// so click/key inertia from the finished round never accidentally restarts.
#[derive(Resource, Default)]
pub struct ResultsTransition {
    pub elapsed: f32,
    pub active_tab: ResultsViewTab,
    pub replay: FlickReplayState,
}

impl ResultsTransition {
    pub fn is_fading(&self) -> bool {
        self.elapsed < FADE_DURATION
    }
}

pub fn reset_results_transition(mut transition: ResMut<ResultsTransition>) {
    transition.elapsed = 0.0;
    transition.active_tab = ResultsViewTab::Overview;
    transition.replay = FlickReplayState::default();
}

pub fn tick_results_transition(time: Res<Time>, mut transition: ResMut<ResultsTransition>) {
    transition.elapsed = (transition.elapsed + time.delta_secs()).min(5.0);
}

#[derive(SystemParam)]
pub struct ResultsData<'w> {
    score: Res<'w, RoundScore>,
    timer: Res<'w, RoundTimer>,
    registry: Res<'w, TaskRegistry>,
    selected: Res<'w, SelectedTask>,
    scores: Res<'w, Scores>,
    last: Res<'w, LastOutcome>,
    settings: Res<'w, Settings>,
    flick_session: Res<'w, FlickSessionData>,
    transition: ResMut<'w, ResultsTransition>,
}

pub fn results_ui(
    mut contexts: EguiContexts,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut data: ResultsData,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let Ok(window) = windows.single() else {
        return;
    };

    let elapsed = data.transition.elapsed;
    let interactive = elapsed >= INPUT_LOCKOUT;

    // Keyboard shortcuts: Space/Enter -> Play Again, Esc -> Go Menu (after lockout)
    if interactive {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            next_state.set(AppState::Menu);
            return;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Space) || i.key_pressed(egui::Key::Enter)) {
            next_state.set(AppState::Countdown);
            return;
        }
    }

    let size = crate::core::ui::page_size(ctx, window);
    let ResultsData {
        score,
        timer,
        registry,
        selected,
        scores,
        last,
        settings,
        flick_session,
        transition,
    } = &mut data;
    let mode = scoring_mode(registry, selected);
    let has_flick_anatomy = mode == ScoringMode::Click && !flick_session.flicks.is_empty();
    if !has_flick_anatomy {
        transition.active_tab = ResultsViewTab::Overview;
    }
    let duration = timer.duration.round().max(0.0) as u32;
    let duration_key = duration.to_string();
    let task_name = registry
        .0
        .iter()
        .find(|task| task.id == selected.0)
        .map(|task| task.name)
        .unwrap_or("Round");
    let task_scores = scores.tasks.get(selected.0);
    let highest_score = task_scores
        .and_then(|task| {
            let dur_best = task.best.get(&duration_key).map(|b| b.score);
            let all_best = task.best.values().map(|b| b.score).max();
            dur_best.or(all_best)
        })
        .unwrap_or(last.best);

    let doa_failed = settings.doa_mode_enabled && timer.doa_failed;

    widgets::page(ctx, "results_screen", size, |ui| {
        let inner = widgets::page_inner(size);
        let content_width = inner.x.min(1080.0);
        let content_x = (inner.x - content_width) * 0.5;

        let (outer_rect, _) = ui.allocate_exact_size(inner, egui::Sense::hover());
        let bounds = Rect::from_min_size(
            Pos2::new(outer_rect.left() + content_x, outer_rect.top()),
            Vec2::new(content_width, outer_rect.height()),
        );

        let mut content_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(bounds)
                .layout(Layout::top_down(Align::Min)),
        );
        content_ui.set_clip_rect(outer_rect);

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(&mut content_ui, |ui| {
                ui.set_width(content_width);
                ui.spacing_mut().item_spacing.y = 0.0;

                let is_wide = content_width >= 680.0;
                let hero_h = 152.0;
                let chart_h = if is_wide { 216.0 } else { 196.0 };
                let resume_h = if content_width >= 560.0 { 150.0 } else { 226.0 };

                let total_h = if is_wide {
                    hero_h + chart_h + resume_h + ACTIONS_HEIGHT + SECTION_GAP * 4.0 + 12.0
                } else {
                    hero_h + chart_h * 2.0 + resume_h + ACTIONS_HEIGHT + SECTION_GAP * 5.0 + 12.0
                };
                let top_pad = ((inner.y - total_h) * 0.42).clamp(6.0, 40.0);
                ui.add_space(top_pad);

                if has_flick_anatomy {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let ov_tone = if transition.active_tab == ResultsViewTab::Overview {
                            theme::ButtonTone::Primary
                        } else {
                            theme::ButtonTone::Secondary
                        };
                        let fa_tone = if transition.active_tab == ResultsViewTab::FlickAnatomy {
                            theme::ButtonTone::Primary
                        } else {
                            theme::ButtonTone::Secondary
                        };
                        if theme::pill_action(ui, None, "Overview", ov_tone, 30.0).clicked() {
                            transition.active_tab = ResultsViewTab::Overview;
                        }
                        if theme::pill_action(ui, None, "Flick Anatomy", fa_tone, 30.0).clicked() {
                            transition.active_tab = ResultsViewTab::FlickAnatomy;
                        }
                    });
                    ui.add_space(SECTION_GAP);
                }

                if transition.active_tab == ResultsViewTab::FlickAnatomy && has_flick_anatomy {
                    flick_anatomy::render_flick_anatomy_tab(
                        ui,
                        content_width,
                        flick_session,
                        &mut transition.replay,
                        interactive,
                        settings.flick_assist.landing_zone_scale,
                    );
                    ui.add_space(SECTION_GAP + 6.0);
                } else {
                    // 1. Top Hero Card: Achieved Score & Highest Score
                    render_session_card(
                        ui,
                        Vec2::new(content_width, hero_h),
                        SessionCardParams {
                            task_name,
                            duration,
                            mode,
                            score,
                            timer,
                            highest_score,
                            new_best: last.new_best,
                            doa_failed,
                        },
                    );
                    ui.add_space(SECTION_GAP);

                    // 2. Two Point Graphs: Last 5 Scores & Last 5 Accuracy %
                    if is_wide {
                        render_twin_row(
                            ui,
                            content_width,
                            chart_h,
                            SECTION_GAP,
                            |ui, sz| render_score_chart_card(ui, sz, task_scores),
                            |ui, sz| render_accuracy_chart_card(ui, sz, task_scores),
                        );
                    } else {
                        render_score_chart_card(ui, Vec2::new(content_width, chart_h), task_scores);
                        ui.add_space(SECTION_GAP);
                        render_accuracy_chart_card(ui, Vec2::new(content_width, chart_h), task_scores);
                    }
                    ui.add_space(SECTION_GAP);

                    // 3. Stylized Resume: AVG Points (Last 5), AVG Accuracy (Last 5), Hits, Shots
                    render_stats_card(
                        ui,
                        Vec2::new(content_width, resume_h),
                        score,
                        task_scores,
                    );
                    if has_flick_anatomy {
                        ui.add_space(SECTION_GAP);
                        if flick_anatomy::render_overview_summary_strip(ui, content_width, flick_session) {
                            transition.active_tab = ResultsViewTab::FlickAnatomy;
                        }
                    }
                    ui.add_space(SECTION_GAP + 6.0);
                }

                // 4. Stylized Go Menu & Play Again Action Bar
                render_actions(ui, content_width, interactive, &mut next_state);
                ui.add_space(16.0);
            });
    });

    // Smooth fade-out scrim from the finished round into the Results screen
    if elapsed < FADE_DURATION {
        let progress = (elapsed / FADE_DURATION).clamp(0.0, 1.0);
        let alpha = ((1.0 - progress).powi(2) * 255.0).round() as u8;
        let [r, g, b, _] = widgets::bg().to_array();
        egui::Area::new(egui::Id::new("results_fade_overlay"))
            .order(egui::Order::Foreground)
            .interactable(false)
            .fixed_pos(Pos2::ZERO)
            .show(ctx, |ui| {
                let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                ui.painter().rect_filled(
                    rect,
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(r, g, b, alpha),
                );
            });
    }
}
