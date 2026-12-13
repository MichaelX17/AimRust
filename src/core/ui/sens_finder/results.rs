//! Stage 4 — Adaptive Sensitivity Finder Diagnostic Results Report.

use bevy::prelude::*;
use bevy::window::{PrimaryWindow, Window};
use bevy_egui::EguiContexts;
use bevy_egui::egui::{self, Align, Layout, RichText};

use crate::core::config::Settings;
use crate::core::sens_finder::SensFinderSession;
use crate::core::sens_finder::game_profiles::GameId;
use crate::core::sens_finder::history::SensFinderHistory;
use crate::core::sens_finder::scoring::AssessmentReport;
use crate::core::state::AppState;
use crate::core::ui::icons::Icon;
use crate::core::ui::menu::sidebar;
use crate::core::ui::sens_finder::results_charts::{
    render_breakdown_and_insights, render_candidate_chart_card,
};
use crate::core::ui::sens_finder::results_hero::render_hero_card;
use crate::core::ui::sens_finder::{history_panel, section_card};
use crate::core::ui::{fonts, theme, widgets};

const MAX_WIDTH: f32 = 1120.0;
const CARD_GAP: f32 = 16.0;

#[derive(Default)]
pub struct ResultsUiLocal {
    pub preview_game: Option<GameId>,
    pub confirm_apply: bool,
    pub applied_notice: bool,
    pub copied_label: Option<String>,
    pub show_history: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn sens_finder_results_ui(
    mut contexts: EguiContexts,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut session: ResMut<SensFinderSession>,
    history: Res<SensFinderHistory>,
    mut settings: ResMut<Settings>,
    mut next_state: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
    mut local: Local<ResultsUiLocal>,
) {
    let Ok(ctx) = contexts.ctx_mut() else { return; };
    let Ok(window) = windows.single() else { return; };
    let size = crate::core::ui::page_size(ctx, window);

    theme::launcher_shell(
        ctx,
        "sens_finder_results",
        size,
        sidebar::NavTab::SensFinder,
        &mut next_state,
        &mut exit,
        |content_ui, content_width, nav_next| {
            egui::ScrollArea::vertical()
                .id_salt("sens_finder_results_scroll")
                .max_width(content_width)
                .auto_shrink([false, false])
                .show(content_ui, |ui| {
                    let avail_w = ui.available_width();
                    let container_w = avail_w.min(MAX_WIDTH).floor().max(260.0);
                    let side_pad = ((avail_w - container_w) * 0.5).max(0.0);

                    ui.horizontal(|ui| {
                        if side_pad > 0.0 { ui.add_space(side_pad); }
                        ui.vertical(|ui| {
                            ui.set_width(container_w);
                            let Some(report) = session.latest_report.clone() else {
                                render_empty_report(ui, container_w, nav_next);
                                return;
                            };

                            render_header(ui, container_w, &report, &mut session, nav_next, &mut local);
                            ui.add_space(CARD_GAP);

                            if local.show_history {
                                history_panel::render_history_view(ui, container_w, &history);
                                ui.add_space(24.0);
                                return;
                            }

                            render_hero_card(ui, container_w, &report, &mut settings, &mut local);
                            ui.add_space(CARD_GAP);

                            if !report.insufficient_data {
                                render_breakdown_and_insights(ui, container_w, &report);
                                ui.add_space(CARD_GAP);
                                render_candidate_chart_card(ui, container_w, &report);
                            }
                            ui.add_space(24.0);
                        });
                    });
                });
        },
    );
}

fn render_empty_report(ui: &mut egui::Ui, width: f32, next_state: &mut NextState<AppState>) {
    section_card(
        ui,
        width,
        Icon::Sparkles,
        widgets::accent_cyan(),
        "No Assessment Yet",
        "Complete a diagnostic gauntlet to generate your sensitivity report",
        |ui| {
            if theme::pill_action(ui, Some(Icon::Play), "Open Setup", theme::ButtonTone::Primary, 36.0)
                .clicked()
            {
                next_state.set(AppState::SensFinderSetup);
            }
        },
    );
}

fn render_header(
    ui: &mut egui::Ui,
    container_w: f32,
    report: &AssessmentReport,
    session: &mut SensFinderSession,
    next_state: &mut NextState<AppState>,
    local: &mut ResultsUiLocal,
) {
    let title = format!("{} Sensitivity Report", report.game.name());
    let subtitle = format!(
        "{} · {:.0} DPI · {} candidates evaluated",
        report.duration_mode.label(),
        report.dpi,
        report.candidates.len()
    );

    let mut render_btns = |ui: &mut egui::Ui| {
        if theme::pill_action(ui, Some(Icon::Play), "Run Again", theme::ButtonTone::Primary, 34.0)
            .clicked()
        {
            local.confirm_apply = false;
            local.applied_notice = false;
            local.show_history = false;
            session.start_new(report.game, report.dpi, session.baseline_game_sens, report.duration_mode);
            next_state.set(AppState::SensFinderPlaying);
        }
        if theme::pill_action(ui, Some(Icon::Sliders), "Setup", theme::ButtonTone::Secondary, 34.0)
            .clicked()
        {
            next_state.set(AppState::SensFinderSetup);
        }
        let hist_lbl = if local.show_history { "Report" } else { "History" };
        if theme::pill_action(ui, Some(Icon::Clock), hist_lbl, theme::ButtonTone::Secondary, 34.0)
            .clicked()
        {
            local.show_history = !local.show_history;
        }
    };

    if container_w < 680.0 {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.label(RichText::new(title).font(fonts::bold(22.0)).color(widgets::text()));
        ui.label(RichText::new(subtitle).font(fonts::regular(12.0)).color(widgets::text_subtle()));
        ui.add_space(10.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            render_btns(ui);
        });
    } else {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(RichText::new(title).font(fonts::bold(24.0)).color(widgets::text()));
                ui.label(RichText::new(subtitle).font(fonts::regular(12.5)).color(widgets::text_subtle()));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                render_btns(ui);
            });
        });
    }
}
