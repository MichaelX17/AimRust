//! Stage 1 setup cards: Mouse DPI & Physical Calibration, Game & Baseline Sensitivity.

use bevy_egui::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Sense, Stroke, Vec2};

use crate::core::sens_finder::calibration::DpiCalibrationState;
use crate::core::sens_finder::game_profiles::{GameId, cm_per_360, edpi};
use crate::core::sens_finder::history::SensFinderHistory;
use crate::core::ui::icons::Icon;
use crate::core::ui::sens_finder::{grid_option_button, paint_metric_tile, section_card, status_pill};
use crate::core::ui::{fonts, theme, widgets};

const DPI_PRESETS: [f32; 5] = [400.0, 800.0, 1200.0, 1600.0, 3200.0];
const CALIB_DISTANCES: [f32; 4] = [10.0, 15.0, 20.0, 30.0];

pub fn render_mouse_card(
    ui: &mut egui::Ui,
    width: f32,
    history: &mut SensFinderHistory,
    calib: &mut DpiCalibrationState,
    show_calibration: &mut bool,
) {
    let accent = widgets::accent_cyan();
    section_card(
        ui,
        width,
        Icon::Sliders,
        accent,
        "Mouse DPI & Calibration",
        "Enter your sensor DPI or calibrate physically across your mousepad",
        |ui| {
            let inner_w = ui.available_width();

            // Row 1: DPI DragValue + calibrated status pill.
            ui.horizontal(|ui| {
                ui.label(RichText::new("Sensor DPI").font(fonts::medium(13.0)).color(widgets::text()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_sized(
                        Vec2::new(88.0, 28.0),
                        egui::DragValue::new(&mut history.setup.dpi)
                            .range(100.0..=16000.0)
                            .speed(10.0)
                            .fixed_decimals(0),
                    );
                    if let Some(cal) = history.setup.calibrated_dpi {
                        ui.add_space(6.0);
                        status_pill(ui, &format!("Calibrated {cal:.0}"), widgets::positive());
                    }
                });
            });

            ui.add_space(12.0);
            ui.label(RichText::new("QUICK PRESETS").font(fonts::bold(10.0)).color(widgets::text_subtle()));
            ui.add_space(6.0);

            // Row 2: Full-width 5-column equal grid for DPI presets.
            let gap = 8.0;
            let col_w = ((inner_w - gap * 4.0) / 5.0).max(46.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for preset in DPI_PRESETS {
                    let sel = (history.setup.dpi - preset).abs() < 1.0;
                    if grid_option_button(ui, col_w, 34.0, &format!("{preset:.0}"), None, sel).clicked() {
                        history.setup.dpi = preset;
                    }
                }
            });

            ui.add_space(14.0);
            let toggle_label = if *show_calibration {
                "Hide Mousepad Calibration"
            } else {
                "Calibrate DPI on Mousepad"
            };
            if theme::pill_action(ui, Some(Icon::Crosshair), toggle_label, theme::ButtonTone::Secondary, 34.0)
                .clicked()
            {
                *show_calibration = !*show_calibration;
                if !*show_calibration {
                    calib.cancel();
                }
            }

            if *show_calibration {
                ui.add_space(12.0);
                render_calibration_box(ui, history, calib);
            }
        },
    );
}

fn render_calibration_box(
    ui: &mut egui::Ui,
    history: &mut SensFinderHistory,
    calib: &mut DpiCalibrationState,
) {
    let pal = theme::palette();
    egui::Frame::new()
        .fill(widgets::surface_2())
        .stroke(if pal.border_enabled {
            Stroke::new(1.0, widgets::border())
        } else {
            Stroke::NONE
        })
        .corner_radius(CornerRadius::same(pal.radius_md))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.set_width((ui.available_width()).max(160.0));
            ui.spacing_mut().item_spacing.y = 0.0;

            ui.label(
                RichText::new("Select a known ruler/mousepad distance, click Start Capture, swipe straight once, then click or press Space.")
                    .font(fonts::regular(11.5))
                    .color(widgets::text_weak()),
            );
            ui.add_space(10.0);

            let gap = 8.0;
            let dist_w = ((ui.available_width() - gap * 3.0) / 4.0).max(52.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for d in CALIB_DISTANCES {
                    let sel = (calib.target_distance_cm - d).abs() < 0.5;
                    if grid_option_button(ui, dist_w, 32.0, &format!("{d:.0} cm"), None, sel).clicked()
                        && !calib.capturing
                    {
                        calib.target_distance_cm = d;
                    }
                }
            });

            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                if calib.capturing {
                    status_pill(
                        ui,
                        &format!("CAPTURING · {:.0} counts", calib.accumulated_delta.length()),
                        widgets::target_yellow(),
                    );
                    if theme::pill_action(ui, Some(Icon::Check), "Stop Capture", theme::ButtonTone::Primary, 32.0)
                        .clicked()
                    {
                        calib.finish_capture();
                    }
                } else {
                    if theme::pill_action(ui, Some(Icon::Play), "Start Capture", theme::ButtonTone::Accent, 32.0)
                        .clicked()
                    {
                        calib.start_capture();
                    }
                    if let Some(measured) = calib.measured_dpi
                        && theme::pill_action(
                            ui,
                            Some(Icon::Check),
                            &format!("Apply {measured:.0} DPI"),
                            theme::ButtonTone::Secondary,
                            32.0,
                        )
                        .clicked()
                    {
                        history.setup.dpi = measured;
                        history.setup.calibrated_dpi = Some(measured);
                    }
                }
            });

            if !calib.status_msg.is_empty() {
                ui.add_space(8.0);
                ui.label(
                    RichText::new(&calib.status_msg)
                        .font(fonts::regular(11.5))
                        .color(widgets::text_weak()),
                );
            }
        });
}

pub fn render_game_card(ui: &mut egui::Ui, width: f32, history: &mut SensFinderHistory) {
    let accent = widgets::accent_cyan();
    let highlight = widgets::target_yellow();

    section_card(
        ui,
        width,
        Icon::Crosshair,
        highlight,
        "Target Game & Baseline",
        "Baseline sensitivity anchors the coarse-to-fine candidate search",
        |ui| {
            let inner_w = ui.available_width();
            let gap = 8.0;
            let game_w = ((inner_w - gap * 2.0) / 3.0).max(80.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for game in GameId::ALL {
                    let p = game.profile();
                    let sel = history.setup.game == game;
                    let label = if inner_w < 360.0 { p.short_name } else { p.name };
                    if grid_option_button(ui, game_w, 46.0, label, Some(p.short_name), sel).clicked() {
                        history.setup.game = game;
                        history.setup.baseline_game_sens = p.default_sens;
                    }
                }
            });

            ui.add_space(14.0);
            let profile = history.setup.game.profile();
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("Current {} Sensitivity", profile.short_name))
                        .font(fonts::medium(13.0))
                        .color(widgets::text()),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_sized(
                        Vec2::new(88.0, 28.0),
                        egui::DragValue::new(&mut history.setup.baseline_game_sens)
                            .range(0.02..=20.0)
                            .speed(0.01)
                            .fixed_decimals(3),
                    );
                });
            });

            ui.add_space(14.0);
            let base_cm = cm_per_360(
                history.setup.dpi,
                history.setup.baseline_game_sens,
                history.setup.game,
            );
            let base_edpi = edpi(history.setup.dpi, history.setup.baseline_game_sens);

            // Full-width twin metric readout matching Results session tiles.
            let tile_h = 84.0;
            let (area_rect, _) = ui.allocate_exact_size(Vec2::new(inner_w, tile_h), Sense::hover());
            let p = ui.painter_at(area_rect);
            let half_w = ((inner_w - 10.0) * 0.5).max(110.0);
            let left_r = egui::Rect::from_min_size(area_rect.min, Vec2::new(half_w, tile_h));
            let right_r = egui::Rect::from_min_size(
                egui::pos2(left_r.right() + 10.0, area_rect.top()),
                Vec2::new(half_w, tile_h),
            );
            paint_metric_tile(
                &p,
                left_r,
                "BASELINE CM/360°",
                &format!("{base_cm:.1} cm"),
                accent,
                accent,
                "Physical 360° swipe",
                None,
            );
            paint_metric_tile(
                &p,
                right_r,
                "EFFECTIVE DPI",
                &format!("{base_edpi:.0}"),
                widgets::text(),
                highlight,
                &format!("{} · {:.0} DPI", profile.short_name, history.setup.dpi),
                None,
            );

            ui.add_space(10.0);
            let pal = theme::palette();
            egui::Frame::new()
                .fill(theme::with_alpha(pal.surface_2, 180))
                .stroke(Stroke::new(1.0, theme::with_alpha(pal.border, 140)))
                .corner_radius(CornerRadius::same(pal.radius_sm))
                .inner_margin(Margin::symmetric(10, 7))
                .show(ui, |ui| {
                    ui.set_width((inner_w - 20.0).max(120.0));
                    ui.label(
                        RichText::new(profile.fov_note)
                            .font(fonts::regular(11.0))
                            .color(widgets::text_subtle()),
                    );
                });
        },
    );
}
