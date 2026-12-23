pub mod ads_sight;
mod ads_sight_gallery;
pub mod aim;
pub mod audio;
pub mod chrome;
pub mod colors;
pub mod components;
pub mod crosshair;
pub mod flick_assist;
pub mod flick_assist_preview;
pub mod gun;
pub mod panorama;
pub mod sections;
pub mod sliders;
pub mod state;
pub mod target_preview;
pub mod targets;
pub mod video_gameplay;

use bevy::prelude::*;
use bevy::window::{PrimaryWindow, Window};
use bevy_egui::EguiContexts;
use bevy_egui::egui::{
    self, Align, Color32, CornerRadius, Layout, Rect, Sense, Stroke, StrokeKind, pos2, vec2,
};

use crate::core::config::Settings;
use crate::core::state::AppState;
use crate::core::ui::menu::sidebar;
use crate::core::ui::{theme, widgets};

use state::SettingsUiState;

/// Responsive size caps for the frosted Panorama card so every tab fits without scrolling
/// on desktop displays while remaining bounded on large/ultrawide monitors.
const MAX_STAGE_WIDTH: f32 = 940.0;
const MAX_STAGE_HEIGHT: f32 = 760.0;
/// Inner settings column width inside the scrollable viewport.
const MAX_COLUMN_WIDTH: f32 = 820.0;
const HEADER_H: f32 = 54.0;
const FOOTER_H: f32 = 54.0;

pub fn settings_screen(
    mut contexts: EguiContexts,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut settings: ResMut<Settings>,
    mut next_state: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
    mut ui_state: Local<SettingsUiState>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let Ok(window) = windows.single() else {
        return;
    };
    let size = crate::core::ui::page_size(ctx, window);

    ui_state.sync_external(&settings);
    ui_state.dropdown_opened_this_frame = false;

    theme::launcher_shell(
        ctx,
        "settings_screen",
        size,
        sidebar::NavTab::Settings,
        &mut next_state,
        &mut exit,
        |content_ui, content_width, _next_state| {
            let avail_h = content_ui.available_height().max(320.0);
            let stage_w = content_width.min(MAX_STAGE_WIDTH).floor().max(280.0);
            let stage_h = avail_h.min(MAX_STAGE_HEIGHT).floor().max(320.0);
            let side_pad = ((content_width - stage_w) * 0.5).max(0.0);
            let top_pad = ((avail_h - stage_h) * 0.22).clamp(0.0, 56.0).floor();

    let stage_origin = pos2(content_ui.min_rect().left() + side_pad, content_ui.min_rect().top() + top_pad);
            let stage_rect = Rect::from_min_size(stage_origin, vec2(stage_w, stage_h));
            let _ = content_ui.allocate_exact_size(vec2(content_width, avail_h), Sense::hover());
            render_panorama_settings_card(content_ui, stage_rect, &mut ui_state, &mut settings, "GAME SETTINGS", None);
        },
    );
}

/// Renders the modern frosted Panorama settings card inside `stage_rect`.
/// Shared by the full Settings screen and the mid-round Pause Settings modal.
pub fn render_panorama_settings_card(
    content_ui: &mut egui::Ui,
    stage_rect: Rect,
    ui_state: &mut SettingsUiState,
    settings: &mut Settings,
    title: &str,
    modal_actions: Option<(&mut bool, &mut bool)>,
) {
    let ctx = content_ui.ctx().clone();
    let stage_w = stage_rect.width();
    let stage_h = stage_rect.height();

    paint_panorama_stage(content_ui.painter(), stage_rect);

    let mut stage_ui = content_ui.new_child(
        egui::UiBuilder::new()
            .max_rect(stage_rect)
            .layout(Layout::top_down(Align::Min)),
    );
    stage_ui.set_clip_rect(stage_rect);
    stage_ui.spacing_mut().item_spacing = vec2(0.0, 0.0);

    // 1. Header (`GAME SETTINGS` / `IN-GAME SETTINGS` + sync badge + optional Back/Resume)
    chrome::render_header_bar(&mut stage_ui, ui_state, settings, title, modal_actions);

    // 2. Primary category tabs + inline Search
    let nav_h = if stage_w < 780.0 { 82.0 } else { 48.0 };
    chrome::render_primary_nav(&mut stage_ui, ui_state);

    // 3. Pinned Live Preview Stage for Crosshair, ADS Sight, Targets, and Gun tabs
    let searching = !ui_state.search_query.trim().is_empty();
    let pinned_h = if searching {
        0.0
    } else {
        match ui_state.active_tab {
            state::SettingsTab::Crosshair => 154.0,
            state::SettingsTab::AdsSight => 206.0,
            state::SettingsTab::Targets => 150.0,
            state::SettingsTab::Gun => 140.0,
            state::SettingsTab::FlickAssist => 164.0,
            _ => 0.0,
        }
    };
    if pinned_h > 0.0 {
        let (pin_rect, _) = stage_ui.allocate_exact_size(vec2(stage_w, pinned_h), Sense::hover());
        let min_margin = if stage_w < 640.0 { 16.0 } else { 28.0 };
        let col_w = (stage_w - min_margin * 2.0).min(MAX_COLUMN_WIDTH).floor().max(240.0);
        let col_pad = ((stage_w - col_w) * 0.5).max(0.0);
        let inner_pin = Rect::from_min_size(
            pos2(pin_rect.left() + col_pad, pin_rect.top() + 12.0),
            vec2(col_w, (pinned_h - 14.0).max(80.0)),
        );
        let mut pin_ui = stage_ui.new_child(
            egui::UiBuilder::new().max_rect(inner_pin).layout(Layout::top_down(Align::Min)),
        );
        pin_ui.set_clip_rect(pin_rect);
        match ui_state.active_tab {
            state::SettingsTab::Crosshair => {
                let xhair = ui_state.draft.crosshair;
                crosshair::render_crosshair_stage(&mut pin_ui, &xhair, &mut ui_state.crosshair_backdrop);
            }
            state::SettingsTab::AdsSight => {
                let (ads_cfg, xhair) = (ui_state.draft.ads_sight, ui_state.draft.crosshair);
                ads_sight::render_ads_sight_preview_stage(&mut pin_ui, &ads_cfg, &xhair, &mut ui_state.ads_backdrop);
            }
            state::SettingsTab::Targets => {
                targets::render_target_preview_stage(&mut pin_ui, ui_state.draft.colors.target, &ui_state.draft.target);
            }
            state::SettingsTab::Gun => gun::render_gun_preview_stage(&mut pin_ui, ui_state.draft.show_gun, &mut ui_state.draft.gun),
            state::SettingsTab::FlickAssist => flick_assist_preview::render_flick_assist_preview_stage(
                &mut pin_ui, &ui_state.draft.flick_assist, &ui_state.draft.crosshair, ui_state.draft.colors.target,
            ),
            _ => {}
        }
        let pal = theme::palette();
        stage_ui.painter().line_segment(
            [pos2(pin_rect.left(), pin_rect.bottom() - 0.5), pos2(pin_rect.right(), pin_rect.bottom() - 0.5)],
            Stroke::new(1.0, pal.divider),
        );
    }

    // 4. Centered scrollable settings column
    let scroll_h = (stage_h - HEADER_H - nav_h - pinned_h - FOOTER_H).max(120.0);
    let (scroll_rect, _) =
        stage_ui.allocate_exact_size(vec2(stage_w, scroll_h), Sense::hover());
    let tab_order = if searching { 9 } else { ui_state.active_tab.order() };
    let tab_entrance = theme::content_entrance(
        &ctx,
        "aimrust_settings_tab_entrance",
        egui::Id::new((ui_state.active_tab, searching)),
        tab_order,
        false,
    );
    let mut scroll_ui = stage_ui.new_child(
        egui::UiBuilder::new().max_rect(scroll_rect.translate(vec2(tab_entrance.slide_x, 0.0))).layout(Layout::top_down(Align::Min)),
    );
    scroll_ui.set_clip_rect(scroll_rect);
    if tab_entrance.opacity < 0.999 {
        scroll_ui.multiply_opacity(tab_entrance.opacity);
    }

    egui::ScrollArea::vertical()
        .id_salt("panorama_settings_scroll")
        .max_width(stage_w)
        .max_height(scroll_h)
        .auto_shrink([false, false])
        .show(&mut scroll_ui, |ui| {
            let inner_w = ui.available_width();
            let min_margin = if inner_w < 640.0 { 16.0 } else { 28.0 };
            let col_w = (inner_w - min_margin * 2.0).min(MAX_COLUMN_WIDTH).floor().max(240.0);
            let col_pad = ((inner_w - col_w) * 0.5).max(0.0);

            ui.horizontal(|ui| {
                if col_pad > 0.0 {
                    ui.add_space(col_pad);
                }
                ui.vertical(|ui| {
                    ui.set_width(col_w);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.add_space(12.0);
                    sections::render_settings_body(ui, ui_state, settings);
                    ui.add_space(24.0);
                });
            });
        });

    // 5. Sticky bottom action bar (`RESET DEFAULTS`, `DISCARD CHANGES`, `APPLY CHANGES`)
    chrome::render_footer_bar(&mut stage_ui, ui_state, settings);
}

/// Paints the frosted Panorama glass panel with atmospheric header wash and specular rim.
fn paint_panorama_stage(painter: &egui::Painter, rect: Rect) {
    let pal = theme::palette();
    let cr = CornerRadius::same(pal.radius_panel);
    painter.rect_filled(rect, cr, pal.surface);

    if pal.ambient_glow > 0.01 {
        let wash_rect = Rect::from_min_size(rect.min, vec2(rect.width(), 190.0_f32.min(rect.height())));
        let left_a = ((if pal.dark_mode { 24.0 } else { 20.0 }) * pal.ambient_glow).round() as u8;
        let right_a = (10.0 * pal.ambient_glow).round() as u8;
        theme::paint_rounded_gradient(
            painter, wash_rect, pal.radius_panel as f32,
            theme::with_alpha(pal.accent, left_a), theme::with_alpha(pal.highlight, right_a),
            Color32::TRANSPARENT, Color32::TRANSPARENT,
        );
    }
    if pal.specular_rim && rect.width() > 48.0 {
        let inset = pal.radius_panel as f32;
        painter.line_segment(
            [pos2(rect.left() + inset, rect.top() + 0.75), pos2(rect.right() - inset, rect.top() + 0.75)],
            Stroke::new(1.0, pal.specular),
        );
    }
    if pal.border_enabled {
        painter.rect_stroke(rect, cr, Stroke::new(1.0, pal.border), StrokeKind::Inside);
    }
}

/// Stacked settings panel (retained for quick-panel reuse).
#[allow(dead_code)]
pub fn settings_panel(ui: &mut egui::Ui, settings: &mut Settings) {
    type PanelFn = fn(&mut egui::Ui, &mut Settings);
    let cards: [(&str, PanelFn); 10] = [
        ("Aim", aim::aim_controls),
        ("Audio", audio::audio_controls),
        ("Crosshair", crosshair::crosshair_controls),
        ("ADS Sight", ads_sight::ads_sight_controls),
        ("Targets", targets::target_controls),
        ("Gun", gun::gun_controls),
        ("Gameplay", video_gameplay::gameplay_controls),
        ("Video", video_gameplay::video_controls),
        ("Environment", colors::environment_controls),
        ("Interface", colors::ui_controls),
    ];
    for (idx, (title, render_fn)) in cards.into_iter().enumerate() {
        if idx > 0 {
            ui.add_space(12.0);
        }
        section(ui, title, |ui| render_fn(ui, settings));
    }
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        if components::reset_defaults_button(ui).clicked() {
            *settings = Settings::default();
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            widgets::muted(ui, "Changes are saved automatically");
        });
    });
}

fn section(ui: &mut egui::Ui, title: &str, add_contents: impl FnOnce(&mut egui::Ui)) {
    widgets::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = components::ROW_GAP;
        widgets::small_label(ui, title);
        ui.add_space(4.0);
        add_contents(ui);
    });
}
