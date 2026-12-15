//! Game-aware Mouse & Aim settings controls, live cm/360° + eDPI profile card,
//! and Sandbox quick-settings panel.

use bevy_egui::egui::{
    self, Align2, CornerRadius, Id, Rect, RichText, Sense, Stroke, StrokeKind, Vec2, pos2, vec2,
};

use crate::core::config::Settings;
use crate::core::sens_finder::game_profiles::{
    CM_PER_INCH, GameId, cm_per_360_from_internal, edpi, game_sens_from_internal,
    internal_sens_from_game,
};
use crate::core::ui::theme_palette::UiPalette;
use crate::core::ui::{fonts, theme, widgets};

use super::components;
use super::panorama::{panorama_row, panorama_slider_f32_row};

const DPI_PRESETS: [f32; 5] = [400.0, 800.0, 1200.0, 1600.0, 3200.0];

/// Panorama row for selecting the active sensitivity game mode (`CS2` / `Valorant` / `Apex`).
pub fn render_game_mode_row(ui: &mut egui::Ui, draft: &mut Settings, committed: &Settings) {
    let modified = draft.sens_game != committed.sens_game;
    panorama_row(
        ui,
        "sens_game_mode",
        "Sensitivity Game Mode",
        Some("Converts displayed sensitivity & yaw scale"),
        modified,
        |ui, _hovered| {
            let pal = theme::palette();
            // Right-to-left layout: iterate in reverse so visual order is CS2 · Valorant · Apex.
            for (game, label) in [
                (GameId::ApexLegends, "Apex"),
                (GameId::Valorant, "Valorant"),
                (GameId::Cs2, "CS2"),
            ] {
                if render_mode_chip(
                    ui,
                    Id::new(("sens_game_chip", game)),
                    label,
                    draft.sens_game == game,
                    &pal,
                ) {
                    draft.sens_game = game;
                }
            }
        },
    );
}

/// Panorama sensitivity slider dynamically adapted to `draft.sens_game` (scale, label, precision).
pub fn render_sensitivity_row(ui: &mut egui::Ui, draft: &mut Settings, committed: &Settings) {
    let game = draft.sens_game;
    let label = format!("{} Sensitivity", game.profile().short_name);
    let before = game_sens_from_internal(draft.sens, game);
    let mut current = before;
    let baseline = game_sens_from_internal(committed.sens, game);

    panorama_slider_f32_row(
        ui,
        "sens",
        &label,
        Some(game.yaw_hint()),
        &mut current,
        baseline,
        game.sens_range(),
        game.sens_decimals(),
        "",
    );

    if (current - before).abs() > 1e-6 {
        draft.sens = internal_sens_from_game(current, game).clamp(0.05, 15.0);
    }
}

/// Panorama row for configuring Mouse DPI (quick presets + direct numeric DragValue).
pub fn render_dpi_row(ui: &mut egui::Ui, draft: &mut Settings, committed: &Settings) {
    let modified = (draft.mouse_dpi - committed.mouse_dpi).abs() > 0.5;
    panorama_row(
        ui,
        "mouse_dpi",
        "Mouse DPI",
        Some("Used for eDPI & cm/360° telemetry"),
        modified,
        |ui, _hovered| {
            let pal = theme::palette();
            ui.add_sized(
                vec2(74.0, 26.0),
                egui::DragValue::new(&mut draft.mouse_dpi)
                    .range(100.0..=16000.0)
                    .speed(10.0)
                    .fixed_decimals(0),
            );
            for &preset in DPI_PRESETS.iter().rev() {
                let selected = (draft.mouse_dpi - preset).abs() < 1.0;
                let id = Id::new(("dpi_chip", preset as u32));
                if render_mode_chip(ui, id, &format!("{preset:.0}"), selected, &pal) {
                    draft.mouse_dpi = preset;
                }
            }
        },
    );
}

/// Panorama Horizontal FOV slider with game-specific standard FOV hint.
pub fn render_fov_row(ui: &mut egui::Ui, draft: &mut Settings, committed: &Settings) {
    let p = draft.sens_game.profile();
    let hint = format!("{} standard: {:.1}°", p.short_name, p.default_fov_h);
    panorama_slider_f32_row(
        ui,
        "fov_h",
        "Horizontal Field of View",
        Some(&hint),
        &mut draft.fov_h,
        committed.fov_h,
        60.0..=130.0,
        1,
        "°",
    );
}

/// Live Game Profile & Sensitivity Telemetry card shown on the Mouse / Aim tab.
pub fn render_aim_profile_card(ui: &mut egui::Ui, draft: &mut Settings) {
    let pal = theme::palette();
    let game = draft.sens_game;
    let profile = game.profile();
    let dpi = draft.mouse_dpi.clamp(100.0, 16000.0);
    let game_sens = game_sens_from_internal(draft.sens, game);
    let cm360 = cm_per_360_from_internal(dpi, draft.sens);
    let cur_edpi = edpi(dpi, game_sens);
    let fov_matched = (draft.fov_h - profile.default_fov_h).abs() < 0.15;

    ui.add_space(16.0);
    let stroke = if pal.border_enabled { Stroke::new(1.0, pal.border) } else { Stroke::NONE };
    egui::Frame::new()
        .fill(pal.surface_2)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(pal.radius_md))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            let inner_w = ui.available_width().max(200.0);
            ui.set_width(inner_w);
            ui.spacing_mut().item_spacing.y = 10.0;

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{} PROFILE", profile.name.to_uppercase()))
                        .font(fonts::bold(11.5))
                        .color(pal.accent),
                );
                ui.label(
                    RichText::new(format!("· {}", game.yaw_hint()))
                        .font(fonts::regular(11.0))
                        .color(pal.text_subtle),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if fov_matched {
                        ui.label(
                            RichText::new(format!("FOV MATCHED ({:.1}°)", profile.default_fov_h))
                                .font(fonts::bold(10.5))
                                .color(widgets::positive()),
                        );
                    } else {
                        let lbl = format!("Match {} FOV ({:.1}°)", profile.short_name, profile.default_fov_h);
                        if render_mode_chip(ui, Id::new("match_game_fov_btn"), &lbl, false, &pal) {
                            draft.fov_h = (profile.default_fov_h * 10.0).round() / 10.0;
                        }
                    }
                });
            });

            let sens_str = format!("{game_sens:.*}", game.sens_decimals());
            let edpi_sub = format!("eDPI {cur_edpi:.0} · {dpi:.0} DPI");
            let cm_str = format!("{cm360:.1} cm");
            let in_sub = format!("{:.1} in/360°", cm360 / CM_PER_INCH);
            let fov_str = format!("{:.1}°", profile.default_fov_h);
            let fov_sub = format!("Current {:.1}°", draft.fov_h);

            let (gap, tile_h) = (10.0, 64.0);
            let col_w = ((inner_w - gap * 2.0) / 3.0).floor().max(80.0);
            let (row_rect, _) = ui.allocate_exact_size(vec2(inner_w, tile_h), Sense::hover());
            let p = ui.painter_at(row_rect);
            let r1 = Rect::from_min_size(row_rect.min, vec2(col_w, tile_h));
            let r2 = Rect::from_min_size(pos2(r1.right() + gap, row_rect.top()), vec2(col_w, tile_h));
            let r3 = Rect::from_min_size(
                pos2(r2.right() + gap, row_rect.top()),
                vec2((inner_w - col_w * 2.0 - gap * 2.0).max(80.0), tile_h),
            );
            paint_aim_tile(&p, r1, &format!("{} SENSITIVITY", profile.short_name), &sens_str, &edpi_sub, pal.text, &pal);
            paint_aim_tile(&p, r2, "PHYSICAL CM/360°", &cm_str, &in_sub, pal.accent, &pal);
            let fov_col = if fov_matched { widgets::positive() } else { pal.text };
            paint_aim_tile(&p, r3, &format!("{} STANDARD FOV", profile.short_name), &fov_str, &fov_sub, fov_col, &pal);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.label(RichText::new("EQUIVALENTS").font(fonts::bold(10.0)).color(pal.text_subtle));
                for g in [GameId::Cs2, GameId::Valorant, GameId::ApexLegends] {
                    let eq = game_sens_from_internal(draft.sens, g);
                    let text = format!("{} {:.*}", g.profile().short_name, g.sens_decimals(), eq);
                    if render_mode_chip(ui, Id::new(("aim_eq_chip", g)), &text, g == game, &pal) {
                        draft.sens_game = g;
                    }
                }
            });

            ui.label(RichText::new(profile.fov_note).font(fonts::regular(11.0)).color(pal.text_subtle));
        });
}

fn paint_aim_tile(
    p: &egui::Painter,
    rect: Rect,
    title: &str,
    value: &str,
    sub: &str,
    value_col: egui::Color32,
    pal: &UiPalette,
) {
    let cr = CornerRadius::same(pal.radius_sm);
    p.rect_filled(rect, cr, pal.surface);
    if pal.border_enabled {
        p.rect_stroke(rect, cr, Stroke::new(1.0, pal.border), StrokeKind::Inside);
    }
    p.text(pos2(rect.left() + 10.0, rect.top() + 14.0), Align2::LEFT_CENTER, title, fonts::bold(9.5), pal.text_subtle);
    p.text(pos2(rect.left() + 10.0, rect.center().y + 2.0), Align2::LEFT_CENTER, value, fonts::bold(17.0), value_col);
    p.text(pos2(rect.left() + 10.0, rect.bottom() - 11.0), Align2::LEFT_CENTER, sub, fonts::regular(10.5), pal.text_weak);
}

fn render_mode_chip(ui: &mut egui::Ui, id: Id, label: &str, selected: bool, pal: &UiPalette) -> bool {
    let font = fonts::bold(11.0);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font.clone(), pal.text);
    let desired = Vec2::new((galley.size().x + 18.0).max(46.0), 26.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = ui.ctx().animate_bool_responsive(id, resp.hovered());

    let bg = if selected {
        theme::with_alpha(pal.accent, if pal.dark_mode { 46 } else { 36 })
    } else if hover > 0.01 {
        theme::with_alpha(pal.surface_hover, (hover * 165.0).round() as u8)
    } else {
        pal.surface
    };
    let stroke_col = if selected { pal.accent } else { theme::lerp_color(pal.border, pal.accent, hover * 0.45) };
    let text_col = if selected { pal.accent } else { theme::lerp_color(pal.text_weak, pal.text, hover) };

    let cr = CornerRadius::same(pal.radius_sm);
    ui.painter().rect_filled(rect, cr, bg);
    ui.painter().rect_stroke(rect, cr, Stroke::new(1.0, stroke_col), StrokeKind::Inside);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, font, text_col);
    resp.clicked()
}

/// Compact Aim controls used by the Sandbox F1 quick-settings window.
pub fn aim_controls(ui: &mut egui::Ui, settings: &mut Settings) {
    let pal = theme::palette();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(RichText::new("Game Mode").font(fonts::medium(12.5)).color(pal.text_weak));
        for game in [GameId::Cs2, GameId::Valorant, GameId::ApexLegends] {
            let short = game.profile().short_name;
            if render_mode_chip(ui, Id::new(("sandbox_game_chip", game)), short, settings.sens_game == game, &pal) {
                settings.sens_game = game;
            }
        }
    });

    let game = settings.sens_game;
    let before = game_sens_from_internal(settings.sens, game);
    let mut game_sens = before;
    let sens_label = format!("{} Sensitivity", game.profile().short_name);
    components::slider_row(ui, &sens_label, &mut game_sens, game.sens_range(), game.sens_decimals(), None);
    if (game_sens - before).abs() > 1e-6 {
        settings.sens = internal_sens_from_game(game_sens, game).clamp(0.05, 15.0);
    }

    components::slider_row(ui, "FOV (Horizontal)", &mut settings.fov_h, 60.0..=130.0, 1, None);
}
