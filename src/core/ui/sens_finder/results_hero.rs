//! Hero Recommendation card for Stage 4 Results (3 inset metric tiles, game converter,
//! clipboard copy actions, and explicit-confirmation Apply to AimRust).

use bevy_egui::egui::{self, Rect, RichText, Sense, Vec2, pos2};

use crate::core::config::Settings;
use crate::core::sens_finder::game_profiles::{
    GameId, edpi, game_sens_from_cm360, internal_sens_from_cm360,
};
use crate::core::sens_finder::scoring::{AssessmentReport, ConfidenceLevel};
use crate::core::ui::icons::Icon;
use crate::core::ui::sens_finder::results::ResultsUiLocal;
use crate::core::ui::sens_finder::{grid_option_button, paint_metric_tile, section_card, status_pill};
use crate::core::ui::{fonts, theme, widgets};

pub fn render_hero_card(
    ui: &mut egui::Ui,
    width: f32,
    report: &AssessmentReport,
    settings: &mut Settings,
    local: &mut ResultsUiLocal,
) {
    let accent = widgets::accent_cyan();
    let view_game = local.preview_game.unwrap_or(report.game);
    let view_sens = game_sens_from_cm360(report.dpi, report.recommended_cm360, view_game);
    let view_edpi = edpi(report.dpi, view_sens);
    let conf_color = match report.confidence {
        ConfidenceLevel::High => widgets::positive(),
        ConfidenceLevel::Medium => accent,
        ConfidenceLevel::Low => widgets::target_yellow(),
        ConfidenceLevel::Inconclusive => widgets::negative(),
    };

    section_card(
        ui,
        width,
        Icon::Sparkles,
        accent,
        "Recommended Sensitivity Profile",
        "Estimated from your observed flick, tracking, and micro-adjustment consistency",
        |ui| {
            let inner_w = ui.available_width();
            let cm_delta = report.recommended_cm360 - report.baseline_cm360;
            let cm_badge = format!("{cm_delta:+.1} cm vs base");
            let cm_badge_col = if cm_delta.abs() < 1.5 { widgets::positive() } else { accent };
            let conf_pct_str = format!("{:.0}%", report.confidence_pct);

            let gap = 12.0;
            let tile_h = 94.0;
            let draw_tile = |p: &egui::Painter, rect: Rect, idx: usize| match idx {
                0 => paint_metric_tile(
                    p, rect, "RECOMMENDED CM/360°", &format!("{:.1} cm", report.recommended_cm360),
                    accent, accent, &format!("Baseline {:.1} cm/360°", report.baseline_cm360),
                    Some((&cm_badge, cm_badge_col)),
                ),
                1 => paint_metric_tile(
                    p, rect, &format!("{} SENSITIVITY", view_game.profile().short_name),
                    &format!("{view_sens:.3}"), widgets::text(), widgets::target_yellow(),
                    &format!("DPI {:.0} · eDPI {:.0}", report.dpi, view_edpi),
                    Some((view_game.name(), widgets::text_weak())),
                ),
                _ => paint_metric_tile(
                    p, rect, "DIAGNOSTIC CONFIDENCE", &conf_pct_str,
                    conf_color, conf_color, report.confidence.label(), None,
                ),
            };

            if inner_w >= 700.0 {
                let col_w = ((inner_w - gap * 2.0) / 3.0).floor();
                let (rect, _) = ui.allocate_exact_size(Vec2::new(inner_w, tile_h), Sense::hover());
                let p = ui.painter_at(rect);
                let r1 = Rect::from_min_size(rect.min, Vec2::new(col_w, tile_h));
                let r2 = Rect::from_min_size(pos2(r1.right() + gap, rect.top()), Vec2::new(col_w, tile_h));
                let r3 = Rect::from_min_size(pos2(r2.right() + gap, rect.top()), Vec2::new(inner_w - col_w * 2.0 - gap * 2.0, tile_h));
                draw_tile(&p, r1, 0);
                draw_tile(&p, r2, 1);
                draw_tile(&p, r3, 2);
            } else {
                for idx in 0..3 {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(inner_w, tile_h), Sense::hover());
                    draw_tile(&ui.painter_at(rect), rect, idx);
                    if idx < 2 { ui.add_space(10.0); }
                }
            }

            ui.add_space(10.0);
            ui.label(
                RichText::new(report.confidence.summary())
                    .font(fonts::regular(11.5))
                    .color(widgets::text_subtle()),
            );

            if !report.insufficient_data {
                ui.add_space(14.0);
                theme::divider(ui);
                ui.add_space(14.0);

                let g_gap = 8.0;
                let g_w = ((inner_w - g_gap * 2.0) / 3.0).max(86.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = g_gap;
                    for g in GameId::ALL {
                        let s = game_sens_from_cm360(report.dpi, report.recommended_cm360, g);
                        let sub = format!("{s:.3}");
                        let lbl = if inner_w < 420.0 { g.profile().short_name } else { g.name() };
                        if grid_option_button(ui, g_w, 44.0, lbl, Some(&sub), g == view_game).clicked() {
                            local.preview_game = Some(g);
                        }
                    }
                });

                ui.add_space(12.0);
                render_copy_and_apply_row(ui, report, view_game, view_sens, settings, local);
            }
        },
    );
}

fn render_copy_and_apply_row(
    ui: &mut egui::Ui,
    report: &AssessmentReport,
    view_game: GameId,
    view_sens: f32,
    settings: &mut Settings,
    local: &mut ResultsUiLocal,
) {
    let accent = widgets::accent_cyan();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
        if theme::pill_action(
            ui,
            Some(Icon::Check),
            &format!("Copy {} Sens", view_game.profile().short_name),
            theme::ButtonTone::Secondary,
            32.0,
        )
        .clicked()
        {
            ui.ctx().copy_text(format!("{view_sens:.3}"));
            local.copied_label = Some(format!("Copied {view_sens:.3}"));
        }
        if theme::pill_action(ui, None, "Copy cm/360°", theme::ButtonTone::Secondary, 32.0).clicked() {
            ui.ctx().copy_text(format!("{:.2}", report.recommended_cm360));
            local.copied_label = Some(format!("Copied {:.2} cm/360°", report.recommended_cm360));
        }
        if theme::pill_action(ui, None, "Copy Summary", theme::ButtonTone::Secondary, 32.0).clicked() {
            let summary = format!(
                "AimRust Sensitivity Report | {:.2} cm/360° | {}: {:.3} ({:.0} DPI, {:.0} eDPI) | {}",
                report.recommended_cm360, view_game.name(), view_sens, report.dpi,
                edpi(report.dpi, view_sens), report.confidence.label()
            );
            ui.ctx().copy_text(summary);
            local.copied_label = Some("Copied summary".into());
        }

        if !local.confirm_apply {
            if theme::pill_action(ui, Some(Icon::Sliders), "Apply to AimRust", theme::ButtonTone::Accent, 32.0)
                .clicked()
            {
                local.confirm_apply = true;
            }
        } else {
            let new_internal = internal_sens_from_cm360(report.dpi, report.recommended_cm360);
            let short = view_game.profile().short_name;
            if theme::pill_action(
                ui,
                Some(Icon::Check),
                &format!("Confirm ({short} {view_sens:.3})"),
                theme::ButtonTone::Primary,
                32.0,
            )
            .clicked()
            {
                settings.sens = new_internal;
                settings.sens_game = view_game;
                settings.mouse_dpi = report.dpi;
                local.confirm_apply = false;
                local.applied_notice = true;
            }
            if theme::pill_action(ui, Some(Icon::Close), "Cancel", theme::ButtonTone::Ghost, 32.0).clicked() {
                local.confirm_apply = false;
            }
        }

        if let Some(msg) = local.copied_label.as_ref() {
            status_pill(ui, msg, accent);
        }
        if local.applied_notice {
            status_pill(ui, "Applied to AimRust", widgets::positive());
        }
    });
}
