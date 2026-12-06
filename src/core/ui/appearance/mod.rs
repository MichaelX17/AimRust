//! Dedicated Appearance customization screen (`AppState::Appearance`).
//!
//! Lets players switch between Dark and Light modes, pick curated theme presets,
//! customize primary accent, highlight, and surface colors, tune corner roundness,
//! ambient glow, specular rims, and border contrast with instant live preview.

mod background_card;
mod controls;
mod presets;

use bevy::prelude::*;
use bevy::window::{PrimaryWindow, Window};
use bevy_egui::EguiContexts;
use bevy_egui::egui::{self, Align, Layout, RichText};

use crate::core::config::{AppearanceCfg, Settings};
use crate::core::state::AppState;
use crate::core::ui::icons::Icon;
use crate::core::ui::menu::sidebar;
use crate::core::ui::settings::components as settings_cmp;
use crate::core::ui::{fonts, theme, widgets};

const CARD_GAP: f32 = 16.0;
const MAX_WIDTH: f32 = 1120.0;

pub fn appearance_screen(
    mut contexts: EguiContexts,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut settings: ResMut<Settings>,
    mut next_state: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let Ok(window) = windows.single() else {
        return;
    };
    let size = crate::core::ui::page_size(ctx, window);
    let mut draft = settings.appearance;

    theme::launcher_shell(
        ctx,
        "appearance_screen",
        size,
        sidebar::NavTab::Appearance,
        &mut next_state,
        &mut exit,
        |content_ui, content_width, _next_state| {
            egui::ScrollArea::vertical()
                .id_salt("appearance_scroll")
                .max_width(content_width)
                .auto_shrink([false, false])
                .show(content_ui, |ui| {
                    let avail_w = ui.available_width();
                    let container_w = avail_w.min(MAX_WIDTH).floor().max(260.0);
                    let side_pad = ((avail_w - container_w) * 0.5).max(0.0);

                    ui.horizontal(|ui| {
                        if side_pad > 0.0 {
                            ui.add_space(side_pad);
                        }
                        ui.vertical(|ui| {
                            ui.set_width(container_w);

                            render_header(ui, &mut draft);
                            ui.add_space(16.0);

                            // 1. Theme Mode (Dark / Light) + Curated Presets
                            presets::render_theme_presets_card(ui, container_w, &mut draft);
                            ui.add_space(CARD_GAP);

                            // 2. Responsive 2-column customization grid
                            if container_w >= 780.0 {
                                let left_w = ((container_w - CARD_GAP) * 0.52).floor();
                                let right_w = (container_w - CARD_GAP - left_w).floor();
                                ui.horizontal_top(|ui| {
                                    ui.spacing_mut().item_spacing.x = CARD_GAP;
                                    ui.vertical(|ui| {
                                        ui.set_width(left_w);
                                        ui.spacing_mut().item_spacing.y = CARD_GAP;
                                        controls::render_colors_card(ui, left_w, &mut draft);
                                        background_card::render_background_card(ui, left_w, &mut draft);
                                    });
                                    ui.vertical(|ui| {
                                        ui.set_width(right_w);
                                        ui.spacing_mut().item_spacing.y = CARD_GAP;
                                        controls::render_detail_card(ui, right_w, &mut draft);
                                        controls::render_preview_card(ui, right_w);
                                    });
                                });
                            } else {
                                controls::render_colors_card(ui, container_w, &mut draft);
                                ui.add_space(CARD_GAP);
                                background_card::render_background_card(ui, container_w, &mut draft);
                                ui.add_space(CARD_GAP);
                                controls::render_detail_card(ui, container_w, &mut draft);
                                ui.add_space(CARD_GAP);
                                controls::render_preview_card(ui, container_w);
                            }

                            ui.add_space(20.0);
                        });
                    });
                });
        },
    );

    if draft != settings.appearance {
        settings.appearance = draft;
    }
}

fn render_header(ui: &mut egui::Ui, draft: &mut AppearanceCfg) {
    let is_narrow = ui.available_width() < 520.0;
    if is_narrow {
        ui.label(
            RichText::new("Appearance")
                .font(fonts::bold(23.0))
                .color(widgets::text()),
        );
        ui.label(
            RichText::new("Customize theme mode, colors, surfaces, and visual detail")
                .font(fonts::regular(12.0))
                .color(widgets::text_subtle()),
        );
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            settings_cmp::render_autosave_pill(ui);
            if theme::pill_action(
                ui,
                Some(Icon::Refresh),
                "Reset Appearance",
                theme::ButtonTone::Secondary,
                30.0,
            )
            .clicked()
            {
                *draft = AppearanceCfg::default();
            }
        });
    } else {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(
                    RichText::new("Appearance")
                        .font(fonts::bold(24.0))
                        .color(widgets::text()),
                );
                ui.label(
                    RichText::new("Customize theme mode, colors, surfaces, and visual detail")
                        .font(fonts::regular(12.5))
                        .color(widgets::text_subtle()),
                );
            });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                if theme::pill_action(
                    ui,
                    Some(Icon::Refresh),
                    "Reset Appearance",
                    theme::ButtonTone::Secondary,
                    32.0,
                )
                .clicked()
                {
                    *draft = AppearanceCfg::default();
                }
                settings_cmp::render_autosave_pill(ui);
            });
        });
    }
}

/// Shared responsive glass card wrapper for Appearance sections (auto-sizes to content height).
pub(super) fn section_card(
    ui: &mut egui::Ui,
    width: f32,
    icon: Icon,
    icon_color: egui::Color32,
    title: &str,
    subtitle: &str,
    body: impl FnOnce(&mut egui::Ui),
) {
    let pal = theme::palette();
    let frame = egui::Frame::new()
        .fill(pal.surface)
        .stroke(if pal.border_enabled {
            egui::Stroke::new(1.0, pal.border)
        } else {
            egui::Stroke::NONE
        })
        .corner_radius(egui::CornerRadius::same(pal.radius_panel))
        .inner_margin(egui::Margin::symmetric(20, 18));

    let resp = frame.show(ui, |ui| {
        ui.set_width((width - 40.0).max(180.0));
        ui.spacing_mut().item_spacing.y = 0.0;

        ui.horizontal(|ui| {
            let (icon_rect, _) =
                ui.allocate_exact_size(egui::Vec2::splat(30.0), egui::Sense::hover());
            let p = ui.painter_at(icon_rect);
            p.rect_filled(
                icon_rect,
                egui::CornerRadius::same(pal.radius_sm),
                theme::with_alpha(icon_color, 26),
            );
            crate::core::ui::icons::paint(&p, icon, icon_rect.center(), 15.0, icon_color);
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(RichText::new(title).font(fonts::bold(14.5)).color(pal.text));
                ui.label(
                    RichText::new(subtitle)
                        .font(fonts::regular(11.5))
                        .color(pal.text_subtle),
                );
            });
        });

        ui.add_space(12.0);
        theme::divider(ui);
        ui.add_space(14.0);

        body(ui);
    });

    if pal.specular_rim {
        let rect = resp.response.rect;
        let inset = pal.radius_panel as f32;
        if rect.width() > inset * 2.0 + 16.0 {
            ui.painter().line_segment(
                [
                    egui::pos2(rect.left() + inset, rect.top() + 0.75),
                    egui::pos2(rect.right() - inset, rect.top() + 0.75),
                ],
                egui::Stroke::new(1.0, pal.specular),
            );
        }
    }
}
