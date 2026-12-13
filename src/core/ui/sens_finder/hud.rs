//! Stage 2 — Blinded Adaptive Sensitivity Finder HUD & Native Pause Modal.
//!
//! Strictly never reveals candidate sensitivity or cm/360° during testing.
//! Pause modal mirrors `src/core/ui/pause.rs` and `pause_widgets.rs` 1:1.

use bevy::prelude::*;
use bevy::window::{PrimaryWindow, Window};
use bevy_egui::EguiContexts;
use bevy_egui::egui::{
    self, Align, Align2, CornerRadius, Id, LayerId, Layout, Margin, Order, Pos2, Rect,
    RichText, Sense, Stroke, StrokeKind, Vec2, pos2, vec2,
};

use crate::core::sens_finder::optimizer::DrillKind;
use crate::core::sens_finder::{SensFinderSession, TrialStage};
use crate::core::state::AppState;
use crate::core::ui::icons::{self, Icon};
use crate::core::ui::sens_finder::paint_specular_rim;
use crate::core::ui::{fonts, theme, widgets};

fn drill_icon(drill: DrillKind) -> Icon {
    match drill {
        DrillKind::Flick => Icon::Crosshair,
        DrillKind::Tracking => Icon::TrendUp,
        DrillKind::MicroAdjust => Icon::Sparkles,
    }
}

/// Blinded Heronite glass HUD rendered during `AppState::SensFinderPlaying`.
pub fn sens_finder_hud_ui(mut contexts: EguiContexts, session: Res<SensFinderSession>) {
    let Ok(ctx) = contexts.ctx_mut() else { return; };
    let Some(trial) = session.current_trial() else { return; };
    let Some(sched) = session.scheduler.as_ref() else { return; };

    let rect = ctx.content_rect();
    let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("sens_finder_hud")));
    let pal = theme::palette();
    let accent = widgets::accent_cyan();

    let bar_w = 500.0f32.min(rect.width() - 36.0).max(280.0);
    let bar_rect = Rect::from_center_size(pos2(rect.center().x, rect.top() + 38.0), vec2(bar_w, 52.0));
    let cr = CornerRadius::same(pal.radius_panel);
    painter.rect_filled(bar_rect, cr, pal.capsule_bg);
    if pal.border_enabled {
        painter.rect_stroke(bar_rect, cr, Stroke::new(1.0, pal.border), StrokeKind::Inside);
    }
    paint_specular_rim(&painter, bar_rect, pal.radius_panel as f32);

    // Left: drill icon badge + title + phase.
    let icon_rect = Rect::from_center_size(pos2(bar_rect.left() + 28.0, bar_rect.center().y - 1.0), vec2(30.0, 30.0));
    painter.rect_filled(icon_rect, CornerRadius::same(pal.radius_sm), theme::with_alpha(accent, 28));
    icons::paint(&painter, drill_icon(trial.drill), icon_rect.center(), 15.0, accent);

    let tx = icon_rect.right() + 10.0;
    painter.text(pos2(tx, bar_rect.top() + 17.0), Align2::LEFT_CENTER, trial.drill.name(), fonts::bold(13.5), pal.text);
    painter.text(pos2(tx, bar_rect.top() + 33.0), Align2::LEFT_CENTER, trial.phase.label(), fonts::regular(10.5), pal.text_subtle);

    // Center: status badge pill.
    let (badge_txt, badge_col) = match session.stage {
        Some(TrialStage::DrillBanner) => ("GET READY", widgets::target_yellow()),
        Some(TrialStage::Warmup) => ("WARM-UP", widgets::target_yellow()),
        Some(TrialStage::Measuring) => ("MEASURING", widgets::positive()),
        None => ("...", pal.text_weak),
    };
    let pill_rect = Rect::from_center_size(pos2(bar_rect.center().x + 28.0, bar_rect.center().y - 1.0), vec2(92.0, 22.0));
    painter.rect_filled(pill_rect, CornerRadius::same(theme::RADIUS_PILL), theme::with_alpha(badge_col, 28));
    painter.rect_stroke(pill_rect, CornerRadius::same(theme::RADIUS_PILL), Stroke::new(1.0, theme::with_alpha(badge_col, 110)), StrokeKind::Inside);
    painter.text(pill_rect.center(), Align2::CENTER_CENTER, badge_txt, fonts::bold(10.5), badge_col);

    // Right: mono countdown + trial count.
    let rem = session.stage_timer.max(0.0);
    let done = sched.completed_trials() + 1;
    let total = sched.estimated_total_trials().max(done);
    painter.text(pos2(bar_rect.right() - 16.0, bar_rect.top() + 17.0), Align2::RIGHT_CENTER, format!("{rem:.1}s"), fonts::mono(14.0), pal.text);
    painter.text(pos2(bar_rect.right() - 16.0, bar_rect.top() + 33.0), Align2::RIGHT_CENTER, format!("Trial {done}/{total}"), fonts::mono(10.0), pal.text_subtle);

    // Progress bar inset along bottom edge.
    let track = Rect::from_min_max(
        pos2(bar_rect.left() + 14.0, bar_rect.bottom() - 5.0),
        pos2(bar_rect.right() - 14.0, bar_rect.bottom() - 2.0),
    );
    painter.rect_filled(track, CornerRadius::same(2), pal.surface_2);
    let fill = Rect::from_min_max(track.min, pos2(track.left() + track.width() * sched.progress_fraction(), track.max.y));
    painter.rect_filled(fill, CornerRadius::same(2), accent);

    // Brief centered drill transition banner.
    if session.stage == Some(TrialStage::DrillBanner) {
        let bw = 400.0f32.min(rect.width() - 40.0).max(260.0);
        let br = Rect::from_center_size(pos2(rect.center().x, rect.center().y - 96.0), vec2(bw, 78.0));
        painter.rect_filled(br, cr, pal.surface.gamma_multiply(0.95));
        painter.rect_stroke(br, cr, Stroke::new(1.2, accent), StrokeKind::Inside);
        paint_specular_rim(&painter, br, pal.radius_panel as f32);
        painter.text(
            pos2(br.center().x, br.top() + 27.0),
            Align2::CENTER_CENTER,
            format!("NEXT DRILL · {}", trial.drill.name().to_uppercase()),
            fonts::bold(15.5),
            accent,
        );
        painter.text(
            pos2(br.center().x, br.top() + 52.0),
            Align2::CENTER_CENTER,
            trial.drill.subtitle(),
            fonts::regular(12.5),
            pal.text_weak,
        );
    }
}

/// Native-style Pause modal rendered during `AppState::SensFinderPaused`.
pub fn sens_finder_pause_ui(
    mut contexts: EguiContexts,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut session: ResMut<SensFinderSession>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let Ok(ctx) = contexts.ctx_mut() else { return; };
    let Ok(window) = windows.single() else { return; };
    let size = crate::core::ui::page_size(ctx, window);

    let drill_name = session.current_trial().map_or("Sensitivity Finder", |t| t.drill.name());
    let trial_meta = session
        .scheduler
        .as_ref()
        .map(|s| format!("Trial {}/{}", s.completed_trials() + 1, s.estimated_total_trials()))
        .unwrap_or_else(|| "Diagnostic".into());

    egui::Area::new(Id::new("sens_finder_pause_overlay"))
        .fixed_pos(Pos2::ZERO)
        .order(Order::Foreground)
        .show(ctx, |ui| {
            let (screen_rect, _) = ui.allocate_exact_size(size, Sense::hover());
            ui.painter().rect_filled(
                screen_rect,
                CornerRadius::ZERO,
                theme::with_alpha(widgets::bg(), 200),
            );

            let modal_w = (screen_rect.width() - 48.0).clamp(320.0, 410.0);
            let modal_h = 332.0f32.min(screen_rect.height() - 32.0).max(296.0);
            let modal_rect = Rect::from_center_size(screen_rect.center(), vec2(modal_w, modal_h));

            let mut modal_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(modal_rect)
                    .layout(Layout::top_down(Align::Min)),
            );
            modal_ui.set_clip_rect(screen_rect);

            widgets::fixed_card(&mut modal_ui, vec2(modal_w, modal_h), |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;

                // Header mirroring `pause_widgets::render_pause_header`.
                ui.horizontal(|ui| {
                    let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                    let p = ui.painter_at(icon_rect);
                    p.rect_filled(
                        icon_rect,
                        CornerRadius::same(10),
                        theme::with_alpha(widgets::target_yellow(), 26),
                    );
                    icons::paint(&p, Icon::Pause, icon_rect.center(), 18.0, widgets::target_yellow());

                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(RichText::new("Paused").font(fonts::bold(19.0)).color(widgets::text()));
                        ui.label(
                            RichText::new(format!("{drill_name}  ·  {trial_meta}"))
                                .font(fonts::mono(11.5))
                                .color(widgets::text_subtle()),
                        );
                    });
                });

                ui.add_space(14.0);
                let pal = theme::palette();
                egui::Frame::new()
                    .fill(widgets::surface_2())
                    .stroke(Stroke::new(1.0, widgets::border()))
                    .corner_radius(CornerRadius::same(pal.radius_sm))
                    .inner_margin(Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.set_width((ui.available_width()).max(160.0));
                        ui.label(
                            RichText::new("Interrupted slice is excluded so paused frames never skew results.")
                                .font(fonts::regular(11.5))
                                .color(widgets::text_weak()),
                        );
                    });

                ui.add_space(16.0);
                let btn_size = vec2(ui.available_width(), 44.0);

                if pause_pill(ui, btn_size, PauseKind::Resume).clicked() {
                    next_state.set(AppState::SensFinderPlaying);
                }
                ui.add_space(10.0);
                if pause_pill(ui, btn_size, PauseKind::Restart).clicked() {
                    let (g, d, s, m) = (
                        session.game,
                        session.dpi,
                        session.baseline_game_sens,
                        session.duration_mode,
                    );
                    session.start_new(g, d, s, m);
                    next_state.set(AppState::SensFinderPlaying);
                }
                ui.add_space(10.0);
                if pause_pill(ui, btn_size, PauseKind::Exit).clicked() {
                    session.active = false;
                    next_state.set(AppState::SensFinderSetup);
                }
            });
            paint_specular_rim(ui.painter(), modal_rect, theme::palette().radius_panel as f32);
        });
}

#[derive(Clone, Copy)]
enum PauseKind { Resume, Restart, Exit }

fn pause_pill(ui: &mut egui::Ui, size: Vec2, kind: PauseKind) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = ui.ctx().animate_bool_responsive(response.id, response.hovered());
    let p = ui.painter_at(rect);

    let (fill, border, fg) = match kind {
        PauseKind::Resume => (
            theme::lerp_color(theme::play_fill(), theme::play_fill_hover(), hover),
            Stroke::NONE,
            theme::play_text(),
        ),
        PauseKind::Restart => (
            theme::lerp_color(widgets::surface_2(), widgets::surface_hover(), hover),
            Stroke::new(1.0, theme::lerp_color(widgets::border(), theme::border_hover(), hover)),
            widgets::text(),
        ),
        PauseKind::Exit => (
            theme::lerp_color(widgets::surface_2(), theme::with_alpha(widgets::negative(), 52), hover),
            Stroke::new(
                1.0,
                theme::lerp_color(widgets::border(), theme::with_alpha(widgets::negative(), 180), hover),
            ),
            widgets::text(),
        ),
    };

    let cr = CornerRadius::same(theme::RADIUS_PILL);
    p.rect_filled(rect, cr, fill);
    if border != Stroke::NONE {
        p.rect_stroke(rect, cr, border, StrokeKind::Inside);
    }

    let (label, keycap, icon, icon_col) = match kind {
        PauseKind::Resume => ("Resume Assessment", Some("ESC"), Icon::Play, theme::play_text()),
        PauseKind::Restart => ("Restart Assessment", None, Icon::Refresh, widgets::accent_cyan()),
        PauseKind::Exit => ("Exit to Setup", None, Icon::LogOut, widgets::negative()),
    };

    icons::paint(&p, icon, pos2(rect.left() + 22.0, rect.center().y), 15.5, icon_col);
    p.text(
        pos2(rect.left() + 44.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        if matches!(kind, PauseKind::Resume) { fonts::bold(14.0) } else { fonts::medium(13.5) },
        fg,
    );

    if let Some(key) = keycap {
        let key_rect = Rect::from_center_size(pos2(rect.right() - 33.0, rect.center().y), vec2(34.0, 20.0));
        theme::paint_keycap(
            ui.painter_at(key_rect),
            key_rect,
            key,
            theme::with_alpha(fg, 32),
            fg,
            false,
        );
    }
    response
}
