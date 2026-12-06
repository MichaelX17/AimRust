pub mod accuracy_card;
pub mod chart;
pub mod components;
pub mod header;
pub mod hero_chart;
pub mod hero_stage;
pub mod leaderboard;
pub mod sidebar;
pub mod skill_breakdown;
pub mod stats;
pub mod targets_card;
pub mod task_roster;
pub mod twin_cards;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, Window};
use bevy_egui::EguiContexts;
use bevy_egui::egui::{self, Align, Layout, Pos2, Rect, Vec2};

use crate::core::round::RoundDuration;
use crate::core::state::AppState;
use crate::core::storage::Scores;
use crate::core::task_api::{SelectedTask, TaskRegistry};
use crate::core::ui::theme;
use sidebar::NavTab;
use stats::DashStats;

const CARD_GAP: f32 = 16.0;
const STACK_BREAKPOINT: f32 = 820.0;
const TWIN_STACK_BREAKPOINT: f32 = 560.0;
const FEATURED_ROTATE_SECS: f32 = 12.0;

/// Rotates the Overview hero across playable scenarios on each Menu visit and
/// periodically while idle (pausing while the user hovers the hero actions).
#[derive(Resource)]
pub struct FeaturedTaskRotation {
    pub index: usize,
    pub timer: f32,
    pub cta_hovered: bool,
}

impl Default for FeaturedTaskRotation {
    fn default() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as usize)
            .unwrap_or(0);
        Self {
            index: seed,
            timer: 0.0,
            cta_hovered: false,
        }
    }
}

pub fn advance_featured_task(mut rot: ResMut<FeaturedTaskRotation>) {
    rot.index = rot.index.wrapping_add(1);
    rot.timer = 0.0;
    rot.cta_hovered = false;
}

pub fn tick_featured_task(time: Res<Time>, mut rot: ResMut<FeaturedTaskRotation>) {
    if rot.cta_hovered {
        return;
    }
    rot.timer += time.delta_secs();
    if rot.timer >= FEATURED_ROTATE_SECS {
        rot.timer = 0.0;
        rot.index = rot.index.wrapping_add(1);
    }
}

fn current_featured_task(
    registry: &TaskRegistry,
    index: usize,
) -> (&'static str, &'static str, &'static str) {
    let playable_count = registry.0.iter().filter(|t| t.id != "sandbox").count();
    let picked = if playable_count > 0 {
        registry
            .0
            .iter()
            .filter(|t| t.id != "sandbox")
            .nth(index % playable_count)
    } else {
        registry.0.get(index % registry.0.len().max(1))
    };
    picked
        .map(|t| (t.id, t.name, t.description))
        .unwrap_or((
            "multishot_ultimate",
            "Multishot Ultimate",
            "Rapid target switching against dynamic shrinking targets",
        ))
}

#[derive(SystemParam)]
pub struct HomeData<'w, 's> {
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    registry: Res<'w, TaskRegistry>,
    selected: ResMut<'w, SelectedTask>,
    duration: ResMut<'w, RoundDuration>,
    scores: Res<'w, Scores>,
    featured: ResMut<'w, FeaturedTaskRotation>,
}

pub fn menu_ui(
    mut contexts: EguiContexts,
    data: HomeData,
    mut next_state: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
    mut search_query: Local<String>,
    mut cached_stats: Local<Option<DashStats>>,
    mut scores_gen: Local<u64>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let HomeData {
        windows,
        registry,
        mut selected,
        mut duration,
        scores,
        mut featured,
    } = data;
    let Ok(window) = windows.single() else {
        return;
    };

    let (featured_id, featured_name, featured_desc) = current_featured_task(&registry, featured.index);
    featured.cta_hovered = false;

    let size = crate::core::ui::page_size(ctx, window);
    let active_tab = sidebar::active_dashboard_tab(ctx);

    if cached_stats.is_none() || scores.is_changed() {
        *cached_stats = Some(DashStats::from_scores(&scores));
        *scores_gen = scores_gen.wrapping_add(1);
    }
    let current_scores_gen = *scores_gen;
    let Some(stats) = cached_stats.as_ref() else {
        return;
    };

    theme::launcher_shell(
        ctx,
        "home_dashboard",
        size,
        active_tab,
        &mut next_state,
        &mut exit,
        |content_ui, content_width, next_state| {
            egui::ScrollArea::vertical()
                .max_width(content_width)
                .auto_shrink([false, false])
                .show(content_ui, |ui| {
                    ui.set_width(content_width);
                    if active_tab == NavTab::Leaderboard {
                        header::render_header(ui, "Leaderboard", &mut search_query);
                        ui.add_space(16.0);
                        leaderboard::render_leaderboard_view(
                            ui,
                            leaderboard::LeaderboardParams {
                                registry: &registry,
                                selected: &mut selected,
                                duration: &mut duration,
                                scores: &scores,
                                scores_gen: current_scores_gen,
                                search_query: &search_query,
                                featured_id,
                                featured_name,
                                cta_hovered: &mut featured.cta_hovered,
                                next_state,
                            },
                        );
                    } else {
                        // 1. Heronite Atmospheric Hero Stage
                        hero_stage::render_hero_stage(
                            ui,
                            content_width,
                            hero_stage::HeroStageParams {
                                featured_id,
                                featured_name,
                                featured_desc,
                                selected: &mut selected,
                                duration: &mut duration,
                                scores: &scores,
                                stats,
                                rotation: &mut featured,
                                next_state,
                            },
                        );
                        ui.add_space(CARD_GAP);

                        // 2. Nord Glass Telemetry & Scenarios Bento Grid
                        render_bento_grid(
                            ui,
                            &registry,
                            &mut selected,
                            &mut duration,
                            &scores,
                            current_scores_gen,
                            stats,
                            &search_query,
                            featured_id,
                            featured_name,
                            next_state,
                        );
                        ui.add_space(16.0);
                    }
                });
        },
    );
}

#[allow(clippy::too_many_arguments)]
fn render_bento_grid(
    ui: &mut egui::Ui,
    registry: &TaskRegistry,
    selected: &mut SelectedTask,
    duration: &mut RoundDuration,
    scores: &Scores,
    scores_gen: u64,
    stats: &DashStats,
    search_query: &str,
    featured_id: &'static str,
    featured_name: &'static str,
    next_state: &mut NextState<AppState>,
) {
    let total_width = ui.available_width();
    if total_width < 32.0 {
        return;
    }

    let avail_h = (ui.available_height() - 16.0).max(540.0);
    let grid_h = avail_h.clamp(544.0, 740.0);
    let top_height = ((grid_h - CARD_GAP) * 0.47).clamp(248.0, 340.0).floor();
    let bottom_height = (grid_h - CARD_GAP - top_height).clamp(276.0, 384.0).floor();

    if total_width < STACK_BREAKPOINT {
        let wide = |h: f32| Vec2::new(total_width, h);
        hero_chart::render_hero_chart(
            ui,
            wide(258.0),
            hero_chart::HeroChartParams {
                scores,
                scores_gen,
                stats,
                featured_id,
                featured_name,
            },
        );
        ui.add_space(CARD_GAP);
        task_roster::render_task_roster(
            ui,
            wide(264.0),
            task_roster::TaskRosterParams {
                registry,
                selected,
                duration,
                scores,
                search_query,
                next_state,
            },
        );
        ui.add_space(CARD_GAP);
        if total_width < TWIN_STACK_BREAKPOINT {
            accuracy_card::render_accuracy_card(ui, wide(244.0), stats);
            ui.add_space(CARD_GAP);
            targets_card::render_targets_card(ui, wide(258.0), stats);
        } else {
            twin_cards::render_twin_cards(ui, wide(262.0), CARD_GAP, stats);
        }
        ui.add_space(CARD_GAP);
        skill_breakdown::render_skill_breakdown(ui, wide(286.0), stats);
        return;
    }

    let inner_w = total_width - CARD_GAP;
    let right_width = (inner_w * 0.365).clamp(340.0, (inner_w * 0.46).max(340.0)).min(inner_w - 200.0);
    let left_width = (inner_w - right_width).max(200.0);
    let (grid, _) = ui.allocate_exact_size(
        Vec2::new(total_width, top_height + CARD_GAP + bottom_height),
        egui::Sense::hover(),
    );
    let cell = |x: f32, y: f32, w: f32, h: f32| {
        Rect::from_min_size(Pos2::new(grid.left() + x, grid.top() + y), Vec2::new(w, h))
    };
    let right_x = left_width + CARD_GAP;
    let bottom_y = top_height + CARD_GAP;

    place_sub_ui(ui, cell(0.0, 0.0, left_width, top_height), |ui| {
        hero_chart::render_hero_chart(
            ui,
            Vec2::new(left_width, top_height),
            hero_chart::HeroChartParams {
                scores,
                scores_gen,
                stats,
                featured_id,
                featured_name,
            },
        );
    });
    place_sub_ui(ui, cell(right_x, 0.0, right_width, top_height), |ui| {
        task_roster::render_task_roster(
            ui,
            Vec2::new(right_width, top_height),
            task_roster::TaskRosterParams {
                registry,
                selected,
                duration,
                scores,
                search_query,
                next_state,
            },
        );
    });
    place_sub_ui(ui, cell(0.0, bottom_y, left_width, bottom_height), |ui| {
        twin_cards::render_twin_cards(ui, Vec2::new(left_width, bottom_height), CARD_GAP, stats);
    });
    place_sub_ui(ui, cell(right_x, bottom_y, right_width, bottom_height), |ui| {
        skill_breakdown::render_skill_breakdown(ui, Vec2::new(right_width, bottom_height), stats);
    });
}

fn place_sub_ui(ui: &mut egui::Ui, rect: Rect, add: impl FnOnce(&mut egui::Ui)) {
    let clip = ui.clip_rect().intersect(rect);
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::top_down(Align::Min)),
    );
    child.set_clip_rect(clip);
    add(&mut child);
}
