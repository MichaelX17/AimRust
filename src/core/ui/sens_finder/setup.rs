//! Stage 1 — Adaptive Sensitivity Finder Setup screen.
//!
//! Mirrors AimRust's Appearance/Dashboard Heronite layout: responsive header,
//! balanced 2-column grid (auto-stacking below 820px), full-width cards, and primary pill CTA.

use bevy::prelude::*;
use bevy::window::{PrimaryWindow, Window};
use bevy_egui::EguiContexts;
use bevy_egui::egui::{
    self, Align, Align2, CornerRadius, Layout, Margin, RichText, Sense, Stroke, StrokeKind, pos2,
    vec2,
};

use crate::core::sens_finder::SensFinderSession;
use crate::core::sens_finder::calibration::DpiCalibrationState;
use crate::core::sens_finder::history::{SensFinderHistory, TestDurationMode, save_history};
use crate::core::state::AppState;
use crate::core::ui::icons::{self, Icon};
use crate::core::ui::menu::sidebar;
use crate::core::ui::sens_finder::setup_cards::{render_game_card, render_mouse_card};
use crate::core::ui::sens_finder::{
    history_panel, primary_cta_pill, section_card_sized, status_pill,
};
use crate::core::ui::{fonts, theme, widgets};

const MAX_WIDTH: f32 = 1120.0;
const CARD_GAP: f32 = 16.0;

#[derive(Default)]
pub struct SetupUiLocal {
    show_history: bool,
    show_calibration: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn sens_finder_setup_ui(
    mut contexts: EguiContexts,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut history: ResMut<SensFinderHistory>,
    mut calib: ResMut<DpiCalibrationState>,
    mut session: ResMut<SensFinderSession>,
    mut next_state: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
    mut local: Local<SetupUiLocal>,
) {
    let Ok(ctx) = contexts.ctx_mut() else { return; };
    let Ok(window) = windows.single() else { return; };
    let size = crate::core::ui::page_size(ctx, window);

    theme::launcher_shell(
        ctx,
        "sens_finder_setup",
        size,
        sidebar::NavTab::SensFinder,
        &mut next_state,
        &mut exit,
        |content_ui, content_width, nav_next| {
            egui::ScrollArea::vertical()
                .id_salt("sens_finder_setup_scroll")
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
                            render_header(ui, container_w, &history, &mut local);
                            ui.add_space(16.0);

                            if local.show_history {
                                history_panel::render_history_view(ui, container_w, &history);
                                ui.add_space(24.0);
                                return;
                            }

                            if container_w >= 820.0 {
                                let left_w = ((container_w - CARD_GAP) * 0.50).floor();
                                let right_w = (container_w - CARD_GAP - left_w).floor();
                                ui.horizontal_top(|ui| {
                                    ui.spacing_mut().item_spacing.x = CARD_GAP;
                                    let left_resp = ui.vertical(|ui| {
                                        ui.set_width(left_w);
                                        render_mouse_card(ui, left_w, &mut history, &mut calib, &mut local.show_calibration);
                                        ui.add_space(CARD_GAP);
                                        render_game_card(ui, left_w, &mut history);
                                    });
                                    let target_h = left_resp.response.rect.height();
                                    ui.vertical(|ui| {
                                        ui.set_width(right_w);
                                        render_depth_and_launch_card(ui, right_w, Some(target_h), &mut history, &mut session, nav_next);
                                    });
                                });
                            } else {
                                render_mouse_card(ui, container_w, &mut history, &mut calib, &mut local.show_calibration);
                                ui.add_space(CARD_GAP);
                                render_game_card(ui, container_w, &mut history);
                                ui.add_space(CARD_GAP);
                                render_depth_and_launch_card(ui, container_w, None, &mut history, &mut session, nav_next);
                            }
                            ui.add_space(24.0);
                        });
                    });
                });
        },
    );
}

fn render_header(
    ui: &mut egui::Ui,
    container_w: f32,
    history: &SensFinderHistory,
    local: &mut SetupUiLocal,
) {
    let accent = widgets::accent_cyan();
    let title = "Adaptive Sensitivity Finder";
    let subtitle = "Discover your best-performing cm/360° via blinded flick, tracking, and precision drills";
    let has_history = !history.records.is_empty();

    if container_w < 640.0 {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.label(RichText::new(title).font(fonts::bold(22.0)).color(widgets::text()));
        ui.label(RichText::new(subtitle).font(fonts::regular(12.0)).color(widgets::text_subtle()));
        if has_history {
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                status_pill(ui, &format!("{} saved", history.records.len()), accent);
                let lbl = if local.show_history { "Back to Setup" } else { "Past Assessments" };
                if theme::pill_action(ui, Some(Icon::Clock), lbl, theme::ButtonTone::Secondary, 30.0)
                    .clicked()
                {
                    local.show_history = !local.show_history;
                }
            });
        }
    } else {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(RichText::new(title).font(fonts::bold(24.0)).color(widgets::text()));
                ui.label(
                    RichText::new(subtitle)
                        .font(fonts::regular(12.5))
                        .color(widgets::text_subtle()),
                );
            });
            if has_history {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    let lbl = if local.show_history { "Back to Setup" } else { "Past Assessments" };
                    if theme::pill_action(ui, Some(Icon::Clock), lbl, theme::ButtonTone::Secondary, 32.0)
                        .clicked()
                    {
                        local.show_history = !local.show_history;
                    }
                    status_pill(ui, &format!("{} saved", history.records.len()), accent);
                });
            }
        });
    }
}

fn render_depth_and_launch_card(
    ui: &mut egui::Ui,
    width: f32,
    min_outer_height: Option<f32>,
    history: &mut SensFinderHistory,
    session: &mut SensFinderSession,
    next_state: &mut NextState<AppState>,
) {
    let accent = widgets::accent_cyan();
    let card_top = ui.cursor().top();
    section_card_sized(
        ui,
        width,
        min_outer_height,
        Icon::Sparkles,
        accent,
        "Assessment Depth & Protocol",
        "Choose gauntlet duration — longer runs increase fine-tuning and validation repeats",
        |ui| {
            let inner_w = ui.available_width();
            for mode in TestDurationMode::ALL {
                let active = history.setup.duration_mode == mode;
                if duration_mode_card(ui, inner_w, mode, active).clicked() {
                    history.setup.duration_mode = mode;
                }
                ui.add_space(10.0);
            }

            ui.add_space(6.0);
            let pal = theme::palette();
            egui::Frame::new()
                .fill(widgets::surface_2())
                .stroke(if pal.border_enabled {
                    Stroke::new(1.0, widgets::border())
                } else {
                    Stroke::NONE
                })
                .corner_radius(CornerRadius::same(pal.radius_md))
                .inner_margin(Margin::symmetric(14, 12))
                .show(ui, |ui| {
                    ui.set_width((inner_w - 28.0).max(160.0));
                    ui.label(
                        RichText::new("DIAGNOSTIC PROTOCOL")
                            .font(fonts::bold(10.0))
                            .color(widgets::text_subtle()),
                    );
                    ui.add_space(6.0);
                    let bullets = [
                        ("Weighted evaluation:", "Flicking 35% · Tracking 35% · Micro-Adjust 30%"),
                        ("Blinded & counterbalanced:", "Sensitivities switch with unmeasured warm-ups"),
                        ("Distraction-free:", "Recoil, camera shake & gun viewmodel off during test"),
                        ("Non-destructive:", "Your AimRust sensitivity only changes if you apply it"),
                    ];
                    for (lead, desc) in bullets {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            ui.label(RichText::new("•").font(fonts::bold(11.5)).color(accent));
                            ui.label(RichText::new(lead).font(fonts::medium(11.5)).color(widgets::text()));
                            ui.label(RichText::new(desc).font(fonts::regular(11.5)).color(widgets::text_weak()));
                        });
                        ui.add_space(3.0);
                    }
                });

            let cta_h = 44.0;
            let gap_before_cta = min_outer_height.map_or(16.0, |target_h| {
                // Card inner bottom is `card_top + target_h - 18.0` (18px bottom margin).
                let target_inner_bottom = card_top + target_h - 18.0;
                (target_inner_bottom - ui.cursor().top() - cta_h).max(16.0)
            });
            ui.add_space(gap_before_cta);
            if primary_cta_pill(ui, inner_w, cta_h, Icon::Play, "Start Diagnostic Gauntlet").clicked() {
                save_history(history);
                session.start_new(
                    history.setup.game,
                    history.setup.dpi,
                    history.setup.baseline_game_sens,
                    history.setup.duration_mode,
                );
                next_state.set(AppState::SensFinderPlaying);
            }
        },
    );
}

fn duration_mode_card(
    ui: &mut egui::Ui,
    width: f32,
    mode: TestDurationMode,
    active: bool,
) -> egui::Response {
    let pal = theme::palette();
    let height = 64.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = ui.ctx().animate_bool_responsive(resp.id, resp.hovered());

    let fill = if active {
        theme::lerp_color(pal.surface_2, pal.accent, if pal.dark_mode { 0.16 } else { 0.14 })
    } else {
        theme::lerp_color(pal.surface_2, pal.surface_hover, hover)
    };
    let border = if active {
        pal.accent
    } else {
        theme::lerp_color(pal.border, pal.border_hover, hover)
    };
    let cr = CornerRadius::same(pal.radius_md);
    let p = ui.painter_at(rect);
    p.rect_filled(rect, cr, fill);
    if pal.border_enabled || active {
        p.rect_stroke(rect, cr, Stroke::new(if active { 1.5 } else { 1.0 }, border), StrokeKind::Inside);
    }

    let badge = egui::Rect::from_center_size(pos2(rect.left() + 30.0, rect.center().y), vec2(34.0, 34.0));
    let badge_col = if active { pal.accent } else { pal.text_weak };
    p.rect_filled(badge, CornerRadius::same(pal.radius_sm), theme::with_alpha(badge_col, 26));
    icons::paint(&p, Icon::Clock, badge.center(), 16.0, badge_col);

    let tx = badge.right() + 12.0;
    p.text(pos2(tx, rect.center().y - 9.0), Align2::LEFT_CENTER, mode.label(), fonts::bold(13.5), if active { pal.accent } else { pal.text });
    p.text(pos2(tx, rect.center().y + 10.0), Align2::LEFT_CENTER, mode.description(), fonts::regular(11.0), pal.text_weak);

    if active {
        let chk = pos2(rect.right() - 22.0, rect.center().y);
        p.circle_filled(chk, 10.0, theme::with_alpha(pal.accent, 34));
        icons::paint(&p, Icon::Check, chk, 12.0, pal.accent);
    }
    resp
}
