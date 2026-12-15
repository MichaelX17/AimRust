use bevy::prelude::*;
use bevy::window::{PrimaryWindow, Window};
use bevy_egui::EguiContexts;
use bevy_egui::egui::{self, Align, Color32, CornerRadius, Layout, Pos2, Rect, Sense, Vec2};

use crate::core::config::Settings;
use crate::core::round::RoundTimer;
use crate::core::state::AppState;
use crate::core::task_api::{SelectedTask, TaskRegistry};
use crate::core::ui::hud::format_time;
use crate::core::ui::pause_widgets::{PauseAction, pause_action_button, render_pause_header};
use crate::core::ui::settings::{render_panorama_settings_card, state::SettingsUiState};
use crate::core::ui::widgets;

/// Tracks whether the pause modal is currently displaying inline settings.
#[derive(Resource, Default)]
pub struct PauseUiState {
    pub show_settings: bool,
}

/// Triggers a clean 1-frame Menu -> Countdown restart so every task's `OnEnter(Menu)` cleanup runs.
#[derive(Resource, Default)]
pub struct PendingRestart(pub bool);

/// Reset pause sub-view whenever entering Paused.
pub fn reset_pause_state(mut state: ResMut<PauseUiState>) {
    state.show_settings = false;
}

/// Complete a pending restart as soon as `OnEnter(Menu)` cleanup has executed.
pub fn handle_pending_restart(
    mut pending: ResMut<PendingRestart>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if pending.0 {
        pending.0 = false;
        next_state.set(AppState::Countdown);
    }
}

/// Esc in Playing opens the pause menu.
pub fn esc_pause(
    keys: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        next_state.set(AppState::Paused);
    }
}

/// Esc in Paused closes inline settings first, or resumes the round.
pub fn esc_resume(
    keys: Res<ButtonInput<KeyCode>>,
    mut pause_state: ResMut<PauseUiState>,
    mut pending_restart: ResMut<PendingRestart>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        if pause_state.show_settings {
            pause_state.show_settings = false;
        } else {
            next_state.set(AppState::Resuming);
        }
    } else if !pause_state.show_settings && keys.just_pressed(KeyCode::KeyR) {
        pending_restart.0 = true;
        next_state.set(AppState::Menu);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn pause_ui(
    mut contexts: EguiContexts,
    windows: Query<&Window, With<PrimaryWindow>>,
    registry: Res<TaskRegistry>,
    selected: Res<SelectedTask>,
    timer: Res<RoundTimer>,
    mut settings: ResMut<Settings>,
    mut pause_state: ResMut<PauseUiState>,
    mut pending_restart: ResMut<PendingRestart>,
    mut next_state: ResMut<NextState<AppState>>,
    mut settings_ui_state: Local<SettingsUiState>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let Ok(window) = windows.single() else {
        return;
    };
    let size = crate::core::ui::page_size(ctx, window);

    let task_name = registry
        .0
        .iter()
        .find(|t| t.id == selected.0)
        .map(|t| t.name)
        .unwrap_or("Training");
    let remaining = format_time(timer.remaining.ceil().max(0.0) as u32);

    egui::Area::new(egui::Id::new("pause_modal_overlay"))
        .fixed_pos(Pos2::ZERO)
        .show(ctx, |ui| {
            let (screen_rect, _) = ui.allocate_exact_size(size, Sense::hover());
            ui.painter().rect_filled(
                screen_rect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(13, 15, 20, 195),
            );

            if pause_state.show_settings {
                render_settings_modal(
                    ui,
                    screen_rect,
                    &mut settings,
                    &mut settings_ui_state,
                    &mut pause_state,
                    &mut next_state,
                );
            } else {
                render_main_pause_modal(
                    ui,
                    screen_rect,
                    task_name,
                    &remaining,
                    &mut pause_state,
                    &mut pending_restart,
                    &mut next_state,
                );
            }
        });
}

fn render_main_pause_modal(
    ui: &mut egui::Ui,
    screen_rect: Rect,
    task_name: &str,
    remaining: &str,
    pause_state: &mut PauseUiState,
    pending_restart: &mut PendingRestart,
    next_state: &mut NextState<AppState>,
) {
    let modal_w = (screen_rect.width() - 48.0).clamp(320.0, 410.0);
    let modal_h = 338.0_f32.min(screen_rect.height() - 32.0).max(296.0);
    let modal_rect = Rect::from_center_size(screen_rect.center(), Vec2::new(modal_w, modal_h));

    let mut modal_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(modal_rect)
            .layout(Layout::top_down(Align::Min)),
    );
    modal_ui.set_clip_rect(screen_rect);

    widgets::fixed_card(&mut modal_ui, Vec2::new(modal_w, modal_h), |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;

        render_pause_header(ui, task_name, remaining);
        ui.add_space(18.0);

        let btn_w = ui.available_width();
        let btn_size = Vec2::new(btn_w, 44.0);

        if pause_action_button(ui, btn_size, PauseAction::Resume).clicked() {
            next_state.set(AppState::Resuming);
        }
        ui.add_space(10.0);

        if pause_action_button(ui, btn_size, PauseAction::Restart).clicked() {
            pending_restart.0 = true;
            next_state.set(AppState::Menu);
        }
        ui.add_space(10.0);

        if pause_action_button(ui, btn_size, PauseAction::Settings).clicked() {
            pause_state.show_settings = true;
        }
        ui.add_space(10.0);

        if pause_action_button(ui, btn_size, PauseAction::Quit).clicked() {
            next_state.set(AppState::Menu);
        }
        ui.add_space(10.0);
    });
}

fn render_settings_modal(
    ui: &mut egui::Ui,
    screen_rect: Rect,
    settings: &mut Settings,
    settings_ui_state: &mut SettingsUiState,
    pause_state: &mut PauseUiState,
    next_state: &mut NextState<AppState>,
) {
    settings_ui_state.sync_external(settings);
    settings_ui_state.dropdown_opened_this_frame = false;

    let modal_w = (screen_rect.width() - 64.0).clamp(440.0, 940.0).floor();
    let modal_h = (screen_rect.height() - 64.0).clamp(380.0, 740.0).floor();
    let modal_rect = Rect::from_center_size(screen_rect.center(), Vec2::new(modal_w, modal_h));

    let mut back_clicked = false;
    let mut resume_clicked = false;
    render_panorama_settings_card(
        ui,
        modal_rect,
        settings_ui_state,
        settings,
        "IN-GAME SETTINGS",
        Some((&mut back_clicked, &mut resume_clicked)),
    );

    if back_clicked {
        pause_state.show_settings = false;
    } else if resume_clicked {
        if settings_ui_state.is_dirty(settings) {
            settings_ui_state.apply(settings);
        }
        pause_state.show_settings = false;
        next_state.set(AppState::Resuming);
    }
}
