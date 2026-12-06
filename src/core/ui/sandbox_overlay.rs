//! Sandbox F1 debug overlay and quick-settings window, strictly confined to `src/core/ui`.

use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use bevy_egui::{EguiContexts, egui};

use crate::core::config::Settings;
use crate::core::hit::{Miss, TargetExpired, TargetHit};
use crate::core::input::CursorFree;
use crate::core::ui::settings::settings_panel;

#[derive(Resource)]
pub struct SandboxOverlayState {
    pub open: bool,
    pub last_event: &'static str,
}

impl Default for SandboxOverlayState {
    fn default() -> Self {
        Self {
            open: false,
            last_event: "-",
        }
    }
}

pub fn reset_sandbox_overlay(mut state: ResMut<SandboxOverlayState>) {
    state.open = false;
}

pub fn reset_sandbox_last_event(mut state: ResMut<SandboxOverlayState>) {
    state.open = false;
    state.last_event = "-";
}

pub fn track_sandbox_events(
    mut hits: MessageReader<TargetHit>,
    mut misses: MessageReader<Miss>,
    mut expired: MessageReader<TargetExpired>,
    mut state: ResMut<SandboxOverlayState>,
) {
    for _ in hits.read() {
        state.last_event = "Hit";
    }
    for _ in misses.read() {
        state.last_event = "Miss";
    }
    for _ in expired.read() {
        state.last_event = "Expired";
    }
}

pub fn toggle_sandbox_panel(
    keys: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<SandboxOverlayState>,
    mut cursor_free: ResMut<CursorFree>,
    mut cursors: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    if !keys.just_pressed(KeyCode::F1) {
        return;
    }
    state.open = !state.open;
    cursor_free.0 = state.open;

    for mut cursor in &mut cursors {
        cursor.visible = state.open;
        cursor.grab_mode = if state.open {
            CursorGrabMode::None
        } else {
            CursorGrabMode::Locked
        };
    }
}

#[derive(Default)]
pub struct SandboxDebugCache {
    smoothed_dt: f32,
    refresh_accum: f32,
    fps_text: String,
    last_sens: f32,
    sens_text: String,
    last_fov: f32,
    fov_text: String,
    last_event: &'static str,
    event_text: String,
}

pub fn sandbox_debug_overlay(
    mut contexts: EguiContexts,
    time: Res<Time>,
    settings: Res<Settings>,
    state: Res<SandboxOverlayState>,
    mut cache: Local<SandboxDebugCache>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };

    let dt = time.delta_secs();
    if dt > 0.0 {
        cache.smoothed_dt = if cache.smoothed_dt <= 0.0 {
            dt
        } else {
            cache.smoothed_dt * 0.9 + dt * 0.1
        };
    }
    cache.refresh_accum += dt;
    if cache.fps_text.is_empty() || cache.refresh_accum >= 0.25 {
        cache.refresh_accum = 0.0;
        let fps = if cache.smoothed_dt > 1e-6 {
            1.0 / cache.smoothed_dt
        } else {
            0.0
        };
        cache.fps_text = format!("FPS {fps:.0}");
    }
    if cache.sens_text.is_empty() || (cache.last_sens - settings.sens).abs() > 1e-4 {
        cache.last_sens = settings.sens;
        cache.sens_text = format!("sens {:.2}", settings.sens);
    }
    if cache.fov_text.is_empty() || (cache.last_fov - settings.fov_h).abs() > 1e-3 {
        cache.last_fov = settings.fov_h;
        cache.fov_text = format!("fov_h {:.1}", settings.fov_h);
    }
    if cache.event_text.is_empty() || cache.last_event != state.last_event {
        cache.last_event = state.last_event;
        cache.event_text = format!("last: {}", state.last_event);
    }

    egui::Area::new(egui::Id::new("sandbox_debug"))
        .anchor(egui::Align2::LEFT_TOP, egui::vec2(12.0, 52.0))
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.label(&cache.fps_text);
                ui.label(&cache.sens_text);
                ui.label(&cache.fov_text);
                ui.label(&cache.event_text);
                ui.label("F1: quick settings");
            });
        });
}

pub fn sandbox_settings_window(
    mut contexts: EguiContexts,
    mut settings: ResMut<Settings>,
    state: Res<SandboxOverlayState>,
) {
    if !state.open {
        return;
    }
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };

    let max_height = (ctx.content_rect().height() - 96.0).max(240.0);
    let mut draft = *settings;
    egui::Window::new("Sandbox settings")
        .resizable(true)
        .collapsible(false)
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-8.0, 52.0))
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .max_height(max_height)
                .show(ui, |ui| settings_panel(ui, &mut draft));
        });

    if draft != *settings {
        *settings = draft;
    }
}
