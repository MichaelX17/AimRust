//! Centered frosted-glass Self-Update modal card renderer.

use bevy_egui::egui::{
    self, Align, Color32, CornerRadius, Id, Key, Layout, Margin, Pos2, Rect, RichText, Sense,
    Stroke, Vec2, pos2, vec2,
};

use crate::core::ui::icons::{self, Icon};
use crate::core::ui::{fonts, theme, widgets};
use crate::core::updater::UpdaterPhase;

use super::update_modal::{
    UpdateUiAction, UpdateUiSnapshot, current_snapshot, is_open, request_action, set_open,
};

/// Centered frosted-glass modal for checking, downloading, verifying, and applying updates.
pub fn render_update_modal(ctx: &egui::Context, screen_size: Vec2) {
    let open = is_open(ctx);
    let anim = ctx.animate_bool_with_time(Id::new("aimrust_update_modal_anim"), open, 0.16);
    if !open && anim <= 0.005 {
        return;
    }

    if open && ctx.input(|i| i.key_pressed(Key::Escape)) {
        set_open(ctx, false);
        return;
    }

    let snap = current_snapshot(ctx);
    let pal = theme::palette();
    let screen = Rect::from_min_size(Pos2::ZERO, screen_size);

    let backdrop = egui::Area::new(Id::new("update_modal_backdrop"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            let alpha = (pal.backdrop.a() as f32 * anim).round() as u8;
            ui.painter().rect_filled(
                rect,
                CornerRadius::ZERO,
                theme::with_alpha(pal.backdrop, alpha),
            );
            resp
        });
    if open && backdrop.inner.clicked() {
        set_open(ctx, false);
        return;
    }

    let card_w = (screen.width() - 40.0).clamp(320.0, 500.0);
    let card_h_est = if snap.release_notes.is_some() { 200.0 } else { 145.0 };
    let slide_y = (1.0 - anim) * 10.0;
    let card_pos = pos2(
        screen.center().x - card_w * 0.5,
        (screen.center().y - card_h_est + slide_y).max(28.0),
    );

    let mut close_now = false;
    let mut queued_action: Option<UpdateUiAction> = None;

    egui::Area::new(Id::new("update_modal_card"))
        .order(egui::Order::Tooltip)
        .fixed_pos(card_pos)
        .show(ctx, |ui| {
            ui.multiply_opacity(anim.clamp(0.0, 1.0));
            let stroke = if pal.border_enabled {
                Stroke::new(1.0, theme::lerp_color(pal.border, pal.accent, 0.25))
            } else {
                Stroke::NONE
            };
            let frame_resp = egui::Frame::new()
                .fill(pal.surface)
                .stroke(stroke)
                .corner_radius(CornerRadius::same(pal.radius_panel))
                .inner_margin(Margin::symmetric(22, 20))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 16],
                    blur: 40,
                    spread: 0,
                    color: Color32::from_black_alpha(if pal.dark_mode { 170 } else { 48 }),
                })
                .show(ui, |ui| {
                    ui.set_width((card_w - 44.0).max(260.0));
                    ui.spacing_mut().item_spacing.y = 0.0;

                    render_modal_header(ui, &snap);
                    ui.add_space(14.0);
                    render_status_panel(ui, &snap);
                    ui.add_space(10.0);
                    render_auto_check_toggle(ui, &snap, &mut queued_action);

                    if let Some(notes) = snap.release_notes.as_deref()
                        && !notes.trim().is_empty()
                    {
                        ui.add_space(12.0);
                        render_release_notes(ui, notes);
                    }

                    if let Some(sha) = snap.verified_sha256.as_deref() {
                        ui.add_space(10.0);
                        let short_sha = &sha[..sha.len().min(16)];
                        ui.label(
                            RichText::new(format!(
                                "SHA-256 verified ({short_sha}...)  •  Config backup saved"
                            ))
                            .font(fonts::mono(11.0))
                            .color(widgets::positive()),
                        );
                    }

                    ui.add_space(16.0);
                    theme::divider(ui);
                    ui.add_space(14.0);
                    render_modal_actions(ui, &snap, &mut queued_action, &mut close_now);
                });

            if pal.specular_rim {
                let rect = frame_resp.response.rect;
                let inset = pal.radius_panel as f32;
                if rect.width() > inset * 2.0 + 12.0 {
                    ui.painter().line_segment(
                        [
                            pos2(rect.left() + inset, rect.top() + 0.75),
                            pos2(rect.right() - inset, rect.top() + 0.75),
                        ],
                        Stroke::new(1.0, theme::lerp_color(pal.specular, pal.accent, 0.2)),
                    );
                }
            }
        });

    if let Some(act) = queued_action {
        request_action(ctx, act);
    }
    if close_now {
        set_open(ctx, false);
    }
}

fn render_modal_header(ui: &mut egui::Ui, snap: &UpdateUiSnapshot) {
    let pal = theme::palette();
    let badge_tint = match snap.phase {
        UpdaterPhase::ReadyToInstall | UpdaterPhase::UpToDate => pal.positive,
        UpdaterPhase::Error => pal.negative,
        _ => pal.accent,
    };

    ui.horizontal(|ui| {
        let (badge, _) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::hover());
        let p = ui.painter_at(badge);
        p.rect_filled(
            badge,
            CornerRadius::same(theme::RADIUS_PILL),
            theme::with_alpha(badge_tint, 30),
        );
        icons::paint(&p, Icon::Download, badge.center(), 17.0, badge_tint);
        ui.add_space(10.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(
                RichText::new("AimRust Updates")
                    .font(fonts::bold(17.0))
                    .color(pal.text),
            );
            ui.label(
                RichText::new(format!(
                    "Current v{}  •  {}",
                    snap.current_version, snap.platform_key
                ))
                .font(fonts::regular(12.0))
                .color(pal.text_weak),
            );
        });
    });
}

fn render_status_panel(ui: &mut egui::Ui, snap: &UpdateUiSnapshot) {
    let pal = theme::palette();
    let tone = match snap.phase {
        UpdaterPhase::ReadyToInstall | UpdaterPhase::UpToDate => pal.positive,
        UpdaterPhase::Error => pal.negative,
        UpdaterPhase::UpdateAvailable
        | UpdaterPhase::Downloading { .. }
        | UpdaterPhase::Verifying => pal.accent,
        _ => pal.text_weak,
    };

    egui::Frame::new()
        .fill(pal.surface_2)
        .stroke(Stroke::new(1.0, theme::with_alpha(tone, 65)))
        .corner_radius(CornerRadius::same(pal.radius_sm))
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 6.0;
            ui.label(
                RichText::new(&snap.status_message)
                    .font(fonts::medium(12.5))
                    .color(pal.text),
            );

            if let UpdaterPhase::Downloading { downloaded, total } = snap.phase {
                let frac = if total > 0 {
                    (downloaded as f32 / total as f32).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let (bar_rect, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
                let p = ui.painter_at(bar_rect);
                p.rect_filled(bar_rect, CornerRadius::same(3), pal.surface);
                let fill_w = (bar_rect.width() * frac).max(if downloaded > 0 { 6.0 } else { 0.0 });
                let fill_rect = Rect::from_min_size(bar_rect.min, vec2(fill_w, bar_rect.height()));
                p.rect_filled(fill_rect, CornerRadius::same(3), pal.accent);

                let dl_mb = downloaded as f64 / (1024.0 * 1024.0);
                let tot_mb = total as f64 / (1024.0 * 1024.0);
                let detail = if total > 0 {
                    format!("{dl_mb:.1} MB / {tot_mb:.1} MB  ({:.0}%)", frac * 100.0)
                } else {
                    format!("{dl_mb:.1} MB downloaded...")
                };
                ui.label(
                    RichText::new(detail)
                        .font(fonts::mono(11.0))
                        .color(pal.text_subtle),
                );
            } else if let (Some(fname), UpdaterPhase::UpdateAvailable) =
                (snap.artifact_filename.as_deref(), &snap.phase)
            {
                let size_mb = snap.size_bytes as f64 / (1024.0 * 1024.0);
                ui.label(
                    RichText::new(format!("Artifact: {fname}  ({size_mb:.1} MB)"))
                        .font(fonts::mono(11.0))
                        .color(pal.text_subtle),
                );
            }
        });
}

fn render_auto_check_toggle(
    ui: &mut egui::Ui,
    snap: &UpdateUiSnapshot,
    queued_action: &mut Option<UpdateUiAction>,
) {
    let pal = theme::palette();
    egui::Frame::new()
        .fill(pal.surface_2)
        .stroke(Stroke::new(1.0, pal.border))
        .corner_radius(CornerRadius::same(pal.radius_sm))
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(
                        RichText::new("Automatic update checks on startup")
                            .font(fonts::medium(12.0))
                            .color(pal.text),
                    );
                    ui.label(
                        RichText::new(
                            "Turn off if you manage updates externally (e.g. AppImage manager)",
                        )
                        .font(fonts::regular(11.0))
                        .color(pal.text_subtle),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let enabled = snap.auto_update_check;
                    let lbl = if enabled { "ON" } else { "OFF" };
                    let tone = if enabled {
                        theme::ButtonTone::Accent
                    } else {
                        theme::ButtonTone::Secondary
                    };
                    if theme::pill_action(ui, None, lbl, tone, 26.0).clicked() {
                        *queued_action = Some(UpdateUiAction::SetAutoCheck(!enabled));
                    }
                });
            });
        });
}

fn render_release_notes(ui: &mut egui::Ui, notes: &str) {
    let pal = theme::palette();
    ui.label(
        RichText::new("Release Notes")
            .font(fonts::bold(11.5))
            .color(pal.text_weak),
    );
    ui.add_space(4.0);
    egui::Frame::new()
        .fill(pal.bg)
        .stroke(Stroke::new(1.0, pal.border))
        .corner_radius(CornerRadius::same(pal.radius_sm))
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .max_height(130.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(notes.trim())
                            .font(fonts::regular(11.5))
                            .color(pal.text_weak),
                    );
                });
        });
}

fn render_modal_actions(
    ui: &mut egui::Ui,
    snap: &UpdateUiSnapshot,
    queued_action: &mut Option<UpdateUiAction>,
    close_now: &mut bool,
) {
    let busy = matches!(
        snap.phase,
        UpdaterPhase::Checking { .. }
            | UpdaterPhase::Downloading { .. }
            | UpdaterPhase::Verifying
    );

    ui.horizontal(|ui| {
        if theme::pill_action(
            ui,
            Some(Icon::ArrowRight),
            "Releases",
            theme::ButtonTone::Ghost,
            34.0,
        )
        .clicked()
        {
            *queued_action = Some(UpdateUiAction::OpenReleasesPage);
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;

            match snap.phase {
                UpdaterPhase::ReadyToInstall => {
                    if theme::pill_action(
                        ui,
                        Some(Icon::Refresh),
                        "Install & Restart",
                        theme::ButtonTone::Primary,
                        34.0,
                    )
                    .clicked()
                    {
                        *queued_action = Some(UpdateUiAction::InstallAndRestart);
                    }
                }
                UpdaterPhase::UpdateAvailable => {
                    let lbl = snap
                        .latest_version
                        .as_deref()
                        .map(|v| format!("Download v{v}"))
                        .unwrap_or_else(|| "Download Update".into());
                    if theme::pill_action(
                        ui,
                        Some(Icon::Download),
                        &lbl,
                        theme::ButtonTone::Primary,
                        34.0,
                    )
                    .clicked()
                    {
                        *queued_action = Some(UpdateUiAction::DownloadAndStage);
                    }
                }
                _ => {
                    ui.add_enabled_ui(!busy, |ui| {
                        let lbl = if matches!(snap.phase, UpdaterPhase::Checking { .. }) {
                            "Checking..."
                        } else {
                            "Check for Updates"
                        };
                        if theme::pill_action(
                            ui,
                            Some(Icon::Refresh),
                            lbl,
                            theme::ButtonTone::Primary,
                            34.0,
                        )
                        .clicked()
                        {
                            *queued_action = Some(UpdateUiAction::CheckForUpdates);
                        }
                    });
                }
            }

            if theme::pill_action(ui, None, "Close", theme::ButtonTone::Secondary, 34.0).clicked() {
                *close_now = true;
            }
        });
    });
}
