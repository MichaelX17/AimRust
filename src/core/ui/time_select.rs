use bevy::prelude::*;
use bevy::window::{PrimaryWindow, Window};
use bevy_egui::egui::{
    self, Align, Align2, CornerRadius, Layout, Pos2, Rect, RichText, Sense, Stroke, StrokeKind,
    Vec2, pos2,
};
use bevy_egui::EguiContexts;

use crate::core::config::Settings;
use crate::core::round::RoundDuration;
use crate::core::state::AppState;
use crate::core::task_api::{ArenaKind, SelectedTask, TaskRegistry};
use crate::core::ui::icons::{self, Icon};
use crate::core::ui::menu::components;
use crate::core::ui::time_select_toggles::{render_hardcore_toggle, render_map_time_toggle};
use crate::core::ui::{fonts, theme, widgets};

const PRESETS: [(u32, &str, &str); 5] = [
    (30, "0:30", "30 sec"),
    (60, "1:00", "1 min"),
    (120, "2:00", "2 min"),
    (180, "3:00", "3 min"),
    (300, "5:00", "5 min"),
];

pub fn time_select_ui(
    mut contexts: EguiContexts,
    windows: Query<&Window, With<PrimaryWindow>>,
    registry: Res<TaskRegistry>,
    selected: Res<SelectedTask>,
    mut duration: ResMut<RoundDuration>,
    mut settings: ResMut<Settings>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let Ok(ctx) = contexts.ctx_mut() else { return; };
    let Ok(window) = windows.single() else { return; };
    let size = crate::core::ui::page_size(ctx, window);

    if !PRESETS.iter().any(|(secs, _, _)| *secs == duration.0) {
        duration.0 = 60;
    }

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        next_state.set(AppState::TaskSelect);
        return;
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
        next_state.set(AppState::Countdown);
        return;
    }

    let task_info = registry.0.iter().find(|t| t.id == selected.0);
    let task_name = task_info.map(|t| t.name).unwrap_or("Selected Task");
    let supports_day_night = task_info.is_none_or(|t| t.arena == ArenaKind::Default);

    widgets::page(ctx, "time_select_modal", size, |ui| {
        let inner = widgets::page_inner(size);
        let (page_rect, _) = ui.allocate_exact_size(inner, Sense::hover());

        let modal_w = (page_rect.width() - 32.0).clamp(360.0, 520.0);
        let desired_h: f32 = if supports_day_night { 456.0 } else { 376.0 };
        let modal_h = desired_h.min(page_rect.height() - 24.0).max(310.0);
        let modal_rect = Rect::from_center_size(page_rect.center(), Vec2::new(modal_w, modal_h));

        let mut modal_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(modal_rect)
                .layout(Layout::top_down(Align::Min)),
        );
        modal_ui.set_clip_rect(page_rect);

        widgets::fixed_card(&mut modal_ui, Vec2::new(modal_w, modal_h), |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;

            render_header(ui, task_name);
            ui.add_space(16.0);
            theme::divider(ui);
            ui.add_space(16.0);

            render_duration_selector(ui, &mut duration.0);
            ui.add_space(14.0);

            if supports_day_night {
                render_map_time_toggle(ui, &mut settings.map_time_of_day);
                ui.add_space(12.0);
            }

            render_hardcore_toggle(ui, &mut settings.doa_mode_enabled);

            let footer_h = 36.0;
            let bottom_padding = 8.0;
            let remaining = (ui.available_height() - footer_h - bottom_padding).max(18.0);
            ui.add_space(remaining);

            render_footer(ui, settings.doa_mode_enabled, &mut next_state);
            ui.add_space(bottom_padding);
        });
    });
}

fn render_header(ui: &mut egui::Ui, task_name: &str) {
    ui.horizontal(|ui| {
        let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
        let p = ui.painter_at(icon_rect);
        p.rect_filled(
            icon_rect,
            CornerRadius::same(10),
            theme::with_alpha(widgets::target_yellow(), 26),
        );
        icons::paint(&p, Icon::Clock, icon_rect.center(), 18.0, widgets::target_yellow());

        ui.add_space(8.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(
                RichText::new("Round Setup")
                    .font(fonts::bold(18.0))
                    .color(widgets::text()),
            );
            ui.label(
                RichText::new(task_name)
                    .font(fonts::regular(12.0))
                    .color(widgets::text_subtle()),
            );
        });
    });
}

fn render_duration_selector(ui: &mut egui::Ui, selected_secs: &mut u32) {
    ui.horizontal(|ui| {
        widgets::small_label(ui, "Time per round");
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let formatted = format!("{:02}:{:02}", *selected_secs / 60, *selected_secs % 60);
            ui.label(
                RichText::new(formatted)
                    .font(fonts::mono(13.0))
                    .color(widgets::target_yellow()),
            );
        });
    });
    ui.add_space(8.0);

    let gap = 8.0;
    let total_w = ui.available_width();
    let tile_w = ((total_w - gap * (PRESETS.len() - 1) as f32) / PRESETS.len() as f32).max(48.0);
    let tile_h = 60.0;

    let (row_rect, _) = ui.allocate_exact_size(Vec2::new(total_w, tile_h), Sense::hover());
    for (idx, (secs, time_str, caption)) in PRESETS.iter().enumerate() {
        let rect = Rect::from_min_size(
            Pos2::new(row_rect.left() + idx as f32 * (tile_w + gap), row_rect.top()),
            Vec2::new(tile_w, tile_h),
        );
        let response = ui
            .interact(rect, ui.id().with(("preset", *secs)), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let active = *selected_secs == *secs;
        let hover = ui.ctx().animate_bool_responsive(response.id, response.hovered());

        let fill = if active {
            theme::with_alpha(widgets::accent_cyan(), 28)
        } else {
            theme::lerp_color(widgets::surface_2(), widgets::surface_hover(), hover)
        };
        let stroke = if active {
            Stroke::new(1.5, widgets::accent_cyan())
        } else {
            Stroke::new(1.0, theme::lerp_color(widgets::border(), theme::border_hover(), hover))
        };

        let p = ui.painter_at(rect);
        p.rect_filled(rect, CornerRadius::same(12), fill);
        p.rect_stroke(rect, CornerRadius::same(12), stroke, StrokeKind::Inside);

        p.text(
            pos2(rect.center().x, rect.top() + 23.0),
            Align2::CENTER_CENTER,
            *time_str,
            fonts::mono(15.5),
            if active { widgets::text() } else { widgets::text_weak() },
        );
        p.text(
            pos2(rect.center().x, rect.bottom() - 14.0),
            Align2::CENTER_CENTER,
            *caption,
            fonts::medium(10.5),
            if active { widgets::accent_cyan() } else { widgets::text_subtle() },
        );

        if response.clicked() {
            *selected_secs = *secs;
        }
    }
}

fn render_footer(ui: &mut egui::Ui, hardcore: bool, next_state: &mut NextState<AppState>) {
    ui.horizontal(|ui| {
        if theme::pill_action(ui, Some(Icon::ChevronLeft), "Back", theme::ButtonTone::Secondary, 34.0)
            .clicked()
        {
            next_state.set(AppState::TaskSelect);
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let cta = if hardcore { "START HARDCORE" } else { "START ROUND" };
            if components::cta_button(ui, cta).clicked() {
                next_state.set(AppState::Countdown);
            }
        });
    });
}
